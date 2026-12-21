//! Each handshake and socket runs on a worker. The simulation only touches
//! bounded queues, and a write timeout tears down just this connection.
use std::{
    io::{self, Read, Write},
    net::TcpStream,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender},
        Arc,
    },
    thread,
    time::Duration,
};
use tungstenite::{
    handshake::server::{ErrorResponse, Request, Response},
    protocol::WebSocketConfig,
    Message, WebSocket,
};

pub const LIMIT: usize = 1024 * 1024;
struct Channel {
    tx: SyncSender<Vec<u8>>,
    bytes: Arc<AtomicUsize>,
}
struct Inbox {
    rx: Receiver<Vec<u8>>,
    bytes: Arc<AtomicUsize>,
}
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
pub struct Socket {
    out: Channel,
    input: Inbox,
}
fn config(max: usize) -> WebSocketConfig {
    WebSocketConfig::default()
        .max_frame_size(Some(max))
        .max_message_size(Some(max))
        .write_buffer_size(0)
        .max_write_buffer_size(LIMIT)
}
fn setup(stream: &TcpStream) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_millis(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))
}
fn would_block(e: tungstenite::Error) -> bool {
    matches!(e,tungstenite::Error::Io(e) if matches!(e.kind(),io::ErrorKind::TimedOut|io::ErrorKind::WouldBlock|io::ErrorKind::Interrupted))
}
impl Socket {
    fn worker<S, F>(open: F) -> Self
    where
        S: Read + Write,
        F: FnOnce() -> Option<WebSocket<S>> + Send + 'static,
    {
        let (out, rx) = channel();
        let (tx, input) = channel();
        thread::spawn(move || {
            let Some(mut ws) = open() else { return };
            loop {
                for _ in 0..16 {
                    match rx.pop() {
                        Ok(Some(data)) => {
                            if ws.send(Message::Binary(data.into())).is_err() {
                                return;
                            }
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
                            return;
                        }
                    }
                    Ok(Message::Ping(_) | Message::Pong(_)) => (),
                    Err(e) => {
                        if !would_block(e) {
                            return;
                        }
                    }
                    _ => return,
                }
            }
        });
        Self { out, input }
    }
    pub fn accept(stream: TcpStream, max: usize, origins: Arc<Vec<String>>) -> Self {
        Self::worker(move || {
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
    #[cfg(feature = "tls")]
    pub fn connect(url: String) -> Self {
        Self::dial(url, None)
    }
    /// Explicit trust store for isolated private deployments and test networks.
    #[cfg(feature = "tls")]
    pub fn with_ca(url: String, certificate: Vec<u8>) -> Self {
        Self::dial(url, Some(certificate))
    }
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
                    rustls::crypto::ring::default_provider(),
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
    pub fn send(&self, data: Vec<u8>) -> bool {
        self.out.push(data)
    }
    pub fn receive(&self) -> io::Result<Option<Vec<u8>>> {
        self.input.pop()
    }
    pub fn queued(&self) -> usize {
        self.out.bytes.load(Ordering::Relaxed)
    }
}
