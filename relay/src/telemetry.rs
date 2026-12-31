//! Private HTTP probes. Only the relay loop can answer a liveness request.
use std::{
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    sync::mpsc::{self, Receiver, SyncSender},
    time::{Duration, Instant},
};

/// One snapshot of relay activity without per-peer labels.
#[derive(Default, Clone, Copy)]
pub struct Metrics {
    /// Rooms including those awaiting rebind.
    pub rooms: usize,
    /// Attached hosts and guests.
    pub players: usize,
    /// Active TCP peers including handshakes.
    pub connections: usize,
    /// Binary payload bytes processed.
    pub received: u64,
    /// Binary payload bytes written.
    pub sent: u64,
    /// Protocol violations causing disconnection.
    pub protocol_errors: u64,
    /// TCP attempts over the per-address quota.
    pub connection_limits: u64,
    /// Peers exceeding their message quota.
    pub message_limits: u64,
}

impl Metrics {
    /// Returns a Prometheus text exposition of this snapshot.
    fn render(self) -> String {
        let mut text = String::new();
        for (name, kind, value) in [
            ("rooms", "gauge", self.rooms as u64),
            ("players", "gauge", self.players as u64),
            ("connections", "gauge", self.connections as u64),
            ("received_bytes_total", "counter", self.received),
            ("sent_bytes_total", "counter", self.sent),
            ("protocol_errors_total", "counter", self.protocol_errors),
            (
                "connection_rate_limits_total",
                "counter",
                self.connection_limits,
            ),
            ("message_rate_limits_total", "counter", self.message_limits),
        ] {
            text.push_str(&format!(
                "# TYPE burseg_relay_{name} {kind}\nburseg_relay_{name} {value}\n"
            ));
        }
        text
    }
}

/// One-shot reply channel for an HTTP request.
type Probe = SyncSender<Metrics>;

/// Keep HTTP reads, formatting and writes off the game loop. Bound both the
/// number of outstanding probes and the time spent serving a slow client.
/// Returns the probe receiver or a listener setup error.
pub fn listen() -> io::Result<Receiver<Probe>> {
    let (tx, rx) = mpsc::sync_channel(1);
    let bind = std::env::var("BURSEG_MONITOR_BIND").unwrap_or_else(|_| "127.0.0.1:8788".into());
    if bind.is_empty() {
        return Ok(rx);
    }
    let listener = TcpListener::bind(bind)?;
    tracing::info!(event="monitor_started", address=%listener.local_addr()?);
    std::thread::Builder::new()
        .name("relay-monitor".into())
        .spawn(move || {
            for incoming in listener.incoming() {
                match incoming {
                    Ok(stream) => {
                        let _ = serve(stream, &tx);
                    }
                    Err(e) => {
                        tracing::warn!(event="monitor_accept_failed", kind=?e.kind());
                        std::thread::sleep(Duration::from_secs(1));
                    }
                }
            }
        })?;
    Ok(rx)
}

/// Handle one bounded request and close the connection.
///
/// - `stream` incoming HTTP connection.
/// - `probes` channel to the relay loop.
///
/// Returns an error on transport failure.
fn serve(mut stream: TcpStream, probes: &SyncSender<Probe>) -> io::Result<()> {
    let timeout = Duration::from_secs(1);
    let deadline = Instant::now() + timeout;
    let mut buf = [0; 8192];
    let mut len = 0;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() || len == buf.len() {
            return Ok(());
        }
        stream.set_read_timeout(Some(remaining))?;
        let n = stream.read(&mut buf[len..])?;
        if n == 0 {
            return Ok(());
        }
        len += n;
        if buf[..len].windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let line = buf[..len].split(|b| *b == b'\r').next().unwrap_or_default();
    let (status, body) = match line {
        b"GET /health HTTP/1.1"
        | b"GET /health HTTP/1.0"
        | b"GET /metrics HTTP/1.1"
        | b"GET /metrics HTTP/1.0" => {
            let (reply, result) = mpsc::sync_channel(1);
            match probes
                .try_send(reply)
                .ok()
                .and_then(|_| result.recv_timeout(timeout).ok())
            {
                None => ("503 Service Unavailable", "unavailable\n".into()),
                Some(_) if line.starts_with(b"GET /health ") => ("200 OK", "ok\n".into()),
                Some(snapshot) => ("200 OK", snapshot.render()),
            }
        }
        _ => ("404 Not Found", "not found\n".into()),
    };
    stream.set_write_timeout(Some(timeout))?;
    let response = format!("HTTP/1.1 {status}\r\nContent-Type: text/plain; version=0.0.4; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    stream.write_all(response.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_fails_when_relay_loop_does_not_answer() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        client.write_all(b"GET /health HTTP/1.0\r\n\r\n").unwrap();
        let (tx, _unresponsive) = mpsc::sync_channel(1);
        serve(listener.accept().unwrap().0, &tx).unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 503"));
    }
}
