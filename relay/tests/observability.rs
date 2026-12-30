//! Exercise the real binary with ephemeral loopback listeners.
#![cfg(not(target_arch = "wasm32"))]
use openburseg_relay::*;
use serde_json::Value;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket};

struct Relay(Child);
impl Drop for Relay {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn get(addr: &str, path: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(stream, "GET /{path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

fn wait_for(addr: &str, metric: &str, value: u64) -> String {
    let deadline = Instant::now() + Duration::from_secs(3);
    let expected = format!("burseg_relay_{metric} {value}");
    loop {
        let response = get(addr, "metrics");
        if response.lines().any(|l| l == expected) {
            return response;
        }
        assert!(
            Instant::now() < deadline,
            "missing {expected} in {response}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn exchange(ws: &mut WebSocket<TcpStream>, request: Vec<u8>) -> Vec<u8> {
    ws.send(Message::Binary(request.into())).unwrap();
    ws.read().unwrap().into_data().to_vec()
}

#[test]
fn observe_room_recovery_and_protocol_errors_without_payloads() {
    let mut relay = Relay(
        Command::new(env!("CARGO_BIN_EXE_openburseg-relay"))
            .env("BURSEG_BIND", "127.0.0.1:0")
            .env("BURSEG_MONITOR_BIND", "127.0.0.1:0")
            .env("BURSEG_CONTROL", "stdin")
            .env("RUST_LOG", "trace")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut logs = BufReader::new(relay.0.stdout.take().unwrap()).lines();
    let mut address = |event: &str| {
        let line: Value = serde_json::from_str(&logs.next().unwrap().unwrap()).unwrap();
        assert_eq!(line["fields"]["event"], event);
        line["fields"]["address"].as_str().unwrap().to_owned()
    };
    let monitor = address("monitor_started");
    let addr = address("started");
    assert!(get(&monitor, "health").ends_with("\r\n\r\nok\n"));
    assert!(get(&monitor, "unknown").starts_with("HTTP/1.1 404"));
    let reader = std::thread::spawn(move || logs.collect::<Vec<_>>());
    let connect = || {
        let tcp = TcpStream::connect(&addr).unwrap();
        tcp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        tungstenite::client(format!("ws://{addr}"), tcp).unwrap().0
    };
    let mut host = connect();
    let mut created = exchange(&mut host, vec![CREATE]);
    assert_eq!(created[0], CREATED);
    let code = std::str::from_utf8(&created[1..9]).unwrap().to_owned();
    let mut guest = connect();
    assert_eq!(
        exchange(&mut guest, invitation(&code, false).unwrap()),
        [JOINED]
    );
    let metrics = wait_for(&monitor, "sent_bytes_total", 35);
    assert!(metrics.contains("burseg_relay_players 2\n"));
    assert!(metrics.contains("burseg_relay_rooms 1\n"));
    assert!(metrics.contains("burseg_relay_received_bytes_total 10\n"));
    assert!(!metrics.contains(&code));
    host.close(None).unwrap();
    wait_for(&monitor, "connections", 0);
    let mut new_host = connect();
    created[0] = REBIND;
    assert_eq!(exchange(&mut new_host, created)[0], CREATED);
    let mut resumed = connect();
    assert_eq!(
        exchange(&mut resumed, invitation(&code, true).unwrap()),
        [JOINED]
    );
    resumed
        .send(Message::Binary(b"secret-payload".to_vec().into()))
        .unwrap();
    wait_for(&monitor, "protocol_errors_total", 1);
    let mut noisy = connect();
    assert_eq!(
        exchange(&mut noisy, invitation(&code, false).unwrap()),
        [JOINED]
    );
    let mut packet = vec![0; GAME_HEADER];
    packet[..2].copy_from_slice(&GAME_VERSION.to_le_bytes());
    packet[2] = 1;
    for _ in 0..240 {
        if noisy.send(Message::Binary(packet.clone().into())).is_err() {
            break;
        }
    }
    wait_for(&monitor, "message_rate_limits_total", 1);
    new_host
        .send(Message::Binary(vec![CAPACITY, 0, 5].into()))
        .unwrap();
    wait_for(&monitor, "rooms", 0);
    // Five WebSocket handshakes above. Attempt 33 exceeds the per-address limit.
    for _ in 5..33 {
        drop(TcpStream::connect(&addr).unwrap());
    }
    wait_for(&monitor, "connection_rate_limits_total", 1);
    writeln!(relay.0.stdin.as_mut().unwrap(), "shutdown").unwrap();
    assert!(relay.0.wait().unwrap().success());
    let events: Vec<Value> = reader
        .join()
        .unwrap()
        .into_iter()
        .map(|line| {
            let line = line.unwrap();
            assert!(!line.contains(&code) && !line.contains("secret-payload"));
            let json: Value = serde_json::from_str(&line).unwrap();
            assert!(json["fields"].as_object().unwrap().keys().all(|k| matches!(
                k.as_str(),
                "event" | "room" | "connection" | "reason" | "duration_ms" | "phase" | "resumed"
            )));
            json["fields"].clone()
        })
        .collect();
    for event in ["room_created", "host_rebound", "room_expired"] {
        assert!(events.iter().any(|e| e["event"] == event && e["room"] == 1));
    }
    assert!(events.iter().any(|e| e["reason"] == "relay_protocol"));
    assert!(events.iter().any(|e| e["resumed"] == true));
}
