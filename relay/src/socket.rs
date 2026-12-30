//! Each handshake and socket runs on a worker. The simulation only touches
//! bounded queues, and a write timeout tears down just this connection.
use std::{
    io::{self, Read, Write},
    net::TcpStream,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc, OnceLock,
    },
    thread,
    time::Duration,
};
use tungstenite::{
    handshake::server::{ErrorResponse, Request, Response},
    protocol::WebSocketConfig,
    Message, WebSocket,
};

/// Payload bytes successfully written by WebSocket workers in this process.
static SENT: AtomicU64 = AtomicU64::new(0);

/// Maximum number of queued bytes in one channel direction.
pub const LIMIT: usize = 1024 * 1024;
/// Bounded producer for binary WebSocket messages.
struct Channel {
    /// Nonblocking sender for queued messages.
    tx: SyncSender<Vec<u8>>,
    /// Shared count of bytes awaiting delivery.
    bytes: Arc<AtomicUsize>,
}
/// Consumer for a bounded binary-message channel.
struct Inbox {
    /// Receiver for pending messages.
    rx: Receiver<Vec<u8>>,
    /// Shared count of bytes awaiting delivery.
    bytes: Arc<AtomicUsize>,
}
/// Create both ends of a bounded message channel.
/// Returns the producer and its matching consumer.
fn channel() -> (Channel, Inbox) {
    let (tx, rx) = mpsc::sync_channel(512);
    let bytes = Arc::new(AtomicUsize::new(0));
    (
        Channel {
            tx,
            bytes: bytes.clone(),
        },
        Inbox { rx, bytes },
    )
}
impl Channel {
    /// Attempt to enqueue one binary message.
    ///
    /// - `data` binary message to transfer to the consumer.
    ///
    /// Returns whether the message was accepted by the queue.
    fn push(&self, data: Vec<u8>) -> bool {
        let n = data.len();
        if n == 0 || n > 65545 {
            return false;
        }
        let old = self.bytes.fetch_add(n, Ordering::Relaxed);
        if old + n > LIMIT || self.tx.try_send(data).is_err() {
            self.bytes.fetch_sub(n, Ordering::Relaxed);
            return false;
        }
        true
    }
}
impl Inbox {
    /// Poll the channel for its next message.
    /// Returns an available message, `None` while empty, or an error when disconnected.
    fn pop(&self) -> io::Result<Option<Vec<u8>>> {
        match self.rx.try_recv() {
            Ok(bytes) => {
                self.bytes.fetch_sub(bytes.len(), Ordering::Relaxed);
                Ok(Some(bytes))
            }
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(_) => Err(io::ErrorKind::ConnectionAborted.into()),
        }
    }
}
/// Application endpoints for a WebSocket worker.
pub struct Socket {
    /// Channel for messages sent to the peer.
    out: Channel,
    /// Channel for messages received from the peer.
    input: Inbox,
    /// Fixed terminal category set before the worker drops its channels.
    reason: Arc<OnceLock<&'static str>>,
}
/// Create the WebSocket configuration for one endpoint.
///
/// - `max` maximum accepted message size in bytes.
///
/// Returns a configuration with bounded message and frame sizes.
fn config(max: usize) -> WebSocketConfig {
    WebSocketConfig::default()
        .max_frame_size(Some(max))
        .max_message_size(Some(max))
        .write_buffer_size(0)
        .max_write_buffer_size(LIMIT)
}
/// Configure the underlying TCP stream for WebSocket polling.
///
/// - `stream` stream to configure.
///
/// Returns success or a TCP configuration error.
fn setup(stream: &TcpStream) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_millis(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))
}
/// Classify transient read errors that permit continued polling.
///
/// - `e` WebSocket error raised by a read.
///
/// Returns whether the I/O error is a timeout, interruption, or would-block condition.
fn would_block(e: tungstenite::Error) -> bool {
    matches!(e,tungstenite::Error::Io(e) if matches!(e.kind(),io::ErrorKind::TimedOut|io::ErrorKind::WouldBlock|io::ErrorKind::Interrupted))
}
impl Socket {
    /// Spawn a worker that opens and polls a WebSocket.
    ///
    /// - `open` callback that establishes the WebSocket or reports failure.
    ///
    /// Returns the application's send and receive endpoints.
    fn worker<S, F>(open: F) -> Self
    where
        S: Read + Write,
        F: FnOnce() -> Option<WebSocket<S>> + Send + 'static,
    {
        let (out, rx) = channel();
        let (tx, input) = channel();
        let reason = Arc::new(OnceLock::new());
        let closed = reason.clone();
        thread::spawn(move || {
            let Some(mut ws) = open() else {
                let _ = closed.set("handshake_failed");
                return;
            };
            loop {
                for _ in 0..16 {
                    match rx.pop() {
                        Ok(Some(data)) => {
                            let size = data.len();
                            if ws.send(Message::Binary(data.into())).is_err() {
                                let _ = closed.set("write_failed");
                                return;
                            }
                            SENT.fetch_add(size as u64, Ordering::Relaxed);
                        }
                        Ok(None) => break,
                        Err(_) => {
                            let _ = ws.close(None);
                            return;
                        }
                    }
                }
                match ws.read() {
                    Ok(Message::Binary(data)) => {
                        if !tx.push(data.to_vec()) {
                            let _ = closed.set(if data.is_empty() {
                                "empty_message"
                            } else {
                                "input_overflow"
                            });
                            return;
                        }
                    }
                    Ok(Message::Ping(_) | Message::Pong(_)) => (),
                    Err(e) => {
                        let reason = match &e {
                            tungstenite::Error::Protocol(
                                tungstenite::error::ProtocolError::ResetWithoutClosingHandshake,
                            ) => "connection_reset",
                            tungstenite::Error::Protocol(_) | tungstenite::Error::Capacity(_) => {
                                "websocket_protocol"
                            }
                            _ => "read_failed",
                        };
                        if !would_block(e) {
                            let _ = closed.set(reason);
                            return;
                        }
                    }
                    Ok(Message::Close(_)) => {
                        let _ = closed.set("peer_closed");
                        return;
                    }
                    _ => {
                        let _ = closed.set("unexpected_frame");
                        return;
                    }
                }
            }
        });
        Self { out, input, reason }
    }
    /// Read the process-wide outbound payload counter.
    ///
    /// Returns bytes written successfully, excluding WebSocket framing.
    pub fn sent_bytes() -> u64 {
        SENT.load(Ordering::Relaxed)
    }
    /// Returns a fixed diagnostic category, never a peer-provided close message.
    pub fn close_reason(&self) -> Option<&'static str> {
        self.reason.get().copied()
    }
    /// Accept an incoming WebSocket on a worker thread.
    ///
    /// - `max` maximum accepted message size.
    /// - `origins` allowed browser Origin values.
    /// - `stream` accepted TCP stream.
    ///
    /// Returns the endpoint through which the application exchanges messages.
    pub fn accept(stream: TcpStream, max: usize, origins: Arc<Vec<String>>) -> Self {
        Self::worker(move || {
            // Accepted sockets can inherit the listener's nonblocking mode on
            // macOS. This worker relies on bounded blocking reads for the handshake.
            stream.set_nonblocking(false).ok()?;
            stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
            stream
                .set_write_timeout(Some(Duration::from_secs(5)))
                .ok()?;
            let check = move |req: &Request, resp: Response| -> Result<Response, ErrorResponse> {
                if let Some(origin) = req.headers().get("origin") {
                    if !origins.iter().any(|s| s.as_bytes() == origin.as_bytes()) {
                        return Err(tungstenite::http::Response::builder()
                            .status(403)
                            .body(None)
                            .unwrap());
                    }
                }
                Ok(resp)
            };
            let ws = tungstenite::accept_hdr_with_config(stream, check, Some(config(max))).ok()?;
            setup(ws.get_ref()).ok()?;
            Some(ws)
        })
    }
    /// Open a relay WebSocket using the default trust configuration.
    ///
    /// - `url` relay WebSocket URL.
    ///
    /// Returns the endpoint for the connection worker.
    #[cfg(feature = "tls")]
    pub fn connect(url: String) -> Self {
        Self::dial(url, None)
    }
    /// Explicit trust store for isolated private deployments and test networks.
    ///
    /// - `certificate` DER-encoded trust anchor.
    /// - `url` relay WebSocket URL.
    ///
    /// Returns the endpoint for the connection worker.
    #[cfg(feature = "tls")]
    pub fn with_ca(url: String, certificate: Vec<u8>) -> Self {
        Self::dial(url, Some(certificate))
    }
    /// Start a worker that connects to the relay.
    ///
    /// - `ca` optional DER trust anchor in place of the default trust configuration.
    /// - `url` relay WebSocket URL.
    ///
    /// Returns the endpoint for the connection worker.
    #[cfg(feature = "tls")]
    fn dial(url: String, ca: Option<Vec<u8>>) -> Self {
        Self::worker(move || {
            use std::net::ToSocketAddrs;
            use tungstenite::{client::IntoClientRequest, Connector};
            let request = url.into_client_request().ok()?;
            let uri = request.uri();
            let port = uri
                .port_u16()
                .unwrap_or(if uri.scheme_str() == Some("wss") {
                    443
                } else {
                    80
                });
            let host = uri.host()?.trim_matches(&['[', ']'][..]);
            let timeout = Duration::from_secs(5);
            let tcp = (host, port)
                .to_socket_addrs()
                .ok()?
                .take(4)
                .find_map(|addr| TcpStream::connect_timeout(&addr, timeout).ok())?;
            tcp.set_read_timeout(Some(timeout)).ok()?;
            tcp.set_write_timeout(Some(timeout)).ok()?;
            let connector = if let Some(cert) = ca {
                let mut roots = rustls::RootCertStore::empty();
                roots.add(cert.into()).ok()?;
                let cfg = rustls::ClientConfig::builder_with_provider(Arc::new(
                    rustls::crypto::aws_lc_rs::default_provider(),
                ))
                .with_safe_default_protocol_versions()
                .ok()?
                .with_root_certificates(roots)
                .with_no_client_auth();
                Some(Connector::Rustls(Arc::new(cfg)))
            } else {
                None
            };
            let (ws, _) =
                tungstenite::client_tls_with_config(request, tcp, Some(config(65545)), connector)
                    .ok()?;
            match ws.get_ref() {
                tungstenite::stream::MaybeTlsStream::Plain(tcp) => setup(tcp).ok()?,
                #[cfg(feature = "tls")]
                tungstenite::stream::MaybeTlsStream::Rustls(stream) => {
                    setup(stream.get_ref()).ok()?
                }
                _ => return None,
            }
            Some(ws)
        })
    }
    /// Queue an outgoing binary message.
    ///
    /// - `data` bytes to send to the connected peer.
    ///
    /// Returns whether the bounded channel accepted the message.
    pub fn send(&self, data: Vec<u8>) -> bool {
        self.out.push(data)
    }
    /// Poll for an incoming binary message.
    /// Returns the message, `None` while waiting, or an error after disconnection.
    pub fn receive(&self) -> io::Result<Option<Vec<u8>>> {
        self.input.pop()
    }
    /// Measure the outbound queue.
    /// Returns the number of queued bytes.
    pub fn queued(&self) -> usize {
        self.out.bytes.load(Ordering::Relaxed)
    }
}

#[test]
fn delayed_handshake_on_nonblocking_accepted_stream() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let client = TcpStream::connect(addr).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let (stream, _) = listener.accept().unwrap();
    stream.set_nonblocking(true).unwrap();
    let socket = Socket::accept(stream, 65545, Arc::default());
    thread::sleep(Duration::from_millis(50));
    let (mut ws, _) = tungstenite::client(format!("ws://{addr}"), client).unwrap();
    assert!(socket.send(vec![1]));
    assert_eq!(ws.read().unwrap(), Message::Binary(vec![1].into()));
}
