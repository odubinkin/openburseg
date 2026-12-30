//! Opt-in loopback qualification. Delay ordered TCP reads without capturing traffic.
use super::*;
use std::{
    io::{Read, Write},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Default)]
struct Hop {
    bytes: usize,
    queued: usize,
    peak: usize,
    oldest_ms: u128,
}
#[derive(Default)]
pub(super) struct Links(Vec<(String, Arc<Mutex<Hop>>)>);
impl Links {
    pub(super) fn via(
        &mut self,
        target: &str,
        delay: Duration,
        label: &str,
        connections: usize,
    ) -> String {
        let prefix = if target.starts_with("ws://") {
            "ws://"
        } else {
            ""
        };
        let remote: SocketAddr = target.trim_start_matches(prefix).parse().unwrap();
        assert!(remote.ip().is_loopback());
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let mut counter = |direction: &str| {
            let hop = Arc::new(Mutex::new(Hop::default()));
            self.0.push((format!("{label}_{direction}"), hop.clone()));
            hop
        };
        let up = counter("up");
        let down = counter("down");
        thread::spawn(move || {
            for stream in listener.incoming().take(connections) {
                let local = stream.unwrap();
                let far = TcpStream::connect(remote).unwrap();
                local.set_nodelay(true).unwrap();
                far.set_nodelay(true).unwrap();
                pipe(
                    local.try_clone().unwrap(),
                    far.try_clone().unwrap(),
                    delay,
                    up.clone(),
                );
                pipe(far, local, delay, down.clone());
            }
        });
        format!("{prefix}{addr}")
    }
    pub(super) fn report(&self, case: &str) {
        for (label, hop) in &self.0 {
            let h = hop.lock().unwrap();
            assert!(h.bytes > 0);
            println!(
                "{case} {label} tcp_bytes={} peak_bytes={} oldest_ms={}",
                h.bytes, h.peak, h.oldest_ms
            );
        }
    }
}
fn pipe(mut input: TcpStream, mut output: TcpStream, delay: Duration, stats: Arc<Mutex<Hop>>) {
    let (tx, rx) = mpsc::sync_channel::<(Instant, Duration, Vec<u8>)>(64);
    let writer = stats.clone();
    thread::spawn(move || {
        for (start, ms, bytes) in rx {
            thread::sleep(ms.saturating_sub(start.elapsed()));
            if output.write_all(&bytes).is_err() {
                break;
            }
            let mut h = writer.lock().unwrap();
            h.bytes += bytes.len();
            h.queued -= bytes.len();
            h.oldest_ms = h.oldest_ms.max(start.elapsed().as_millis());
        }
        let _ = output.shutdown(Shutdown::Write);
    });
    thread::spawn(move || {
        let mut buf = [0; 16384];
        let mut seed = 1u64;
        while let Ok(n) = input.read(&mut buf) {
            if n == 0 {
                break;
            }
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut h = stats.lock().unwrap();
            h.queued += n;
            h.peak = h.peak.max(h.queued);
            drop(h);
            if tx
                .send((
                    Instant::now(),
                    delay + Duration::from_millis((seed >> 32) % 8),
                    buf[..n].to_vec(),
                ))
                .is_err()
            {
                break;
            }
        }
    });
}

#[derive(Default)]
pub(super) struct Probe {
    frames: Vec<u128>,
    latencies: Vec<u64>,
    pending: Option<u64>,
    refresh: Option<u64>,
    recovery: u64,
}
impl Probe {
    pub(super) fn pump(
        &mut self,
        g: &mut Client,
        s: &mut native::GuestSocket,
        now: u64,
        elapsed: u64,
    ) {
        let start = Instant::now();
        s.pump(g, now).unwrap();
        self.frames.push(start.elapsed().as_nanos());
        if !g.can_order() || !g.pending.is_empty() {
            return;
        }
        if let Some(at) = self.pending.take() {
            self.latencies.push(now - at)
        }
        if let Some(at) = self.refresh.take() {
            self.recovery = now - at;
        }
        if elapsed > 1000 && self.recovery == 0 {
            g.request(0).unwrap();
            self.refresh = Some(now);
        } else if elapsed < 7000 {
            let h = *g
                .replica
                .view()
                .unwrap()
                .entities
                .keys()
                .find(|h| h.kind == UNIT)
                .unwrap();
            g.order(vec![h], Intent::Guard).unwrap();
            self.pending = Some(now);
        }
    }
    pub(super) fn report(&mut self, case: &str, seat: usize) {
        self.frames.sort_unstable();
        self.latencies.sort_unstable();
        let last = self.latencies.len() - 1;
        assert!(self.recovery > 0);
        println!(
            "{case} guest={seat} orders={} order_ms={}/{} frame_p95_ns={} recovery_ms={}",
            last + 1,
            self.latencies[last / 2],
            self.latencies[last * 95 / 100],
            self.frames[(self.frames.len() - 1) * 95 / 100],
            self.recovery
        );
    }
}

#[test]
#[ignore = "real time LAN qualification"]
fn socket_matrix_lan() {
    matrix(None, false)
}
#[test]
#[ignore = "loopback relay required"]
fn socket_matrix_relay() {
    matrix(Some(std::env::var("BURSEG_TEST_RELAY").unwrap()), false)
}
#[test]
#[ignore = "loopback relay, Chromium and network_guest WASM required"]
fn socket_matrix_browser() {
    matrix(Some(std::env::var("BURSEG_TEST_RELAY").unwrap()), true)
}
fn matrix(url: Option<String>, browser: bool) {
    for fast in [false, true] {
        for seats in [2, 3] {
            thread::scope(|scope| {
                for (index, rtt) in [5, 80, 180].into_iter().enumerate() {
                    let url = url.as_deref();
                    scope
                        .spawn(move || trial(url, false, browser, seats, fast, rtt, 18788 + index));
                }
            });
        }
    }
}
