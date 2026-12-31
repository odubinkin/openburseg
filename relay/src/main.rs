//! Standalone WebSocket relay. Production WSS terminates at a reverse proxy.
mod telemetry;
use openburseg_relay::{socket::Socket, *};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    net::{IpAddr, TcpListener},
    sync::Arc,
    time::{Duration, Instant},
};
use tracing::{info, warn};

/// Relay-side routing state for one room.
struct Room {
    /// Original host connection number, independent of invitation credentials.
    log_id: u64,
    /// Connection ID of the attached host.
    host: Option<u64>,
    /// Token used to verify a host reattachment.
    token: [u8; 16],
    /// Connections currently attached as guests.
    guests: BTreeSet<u64>,
    /// Number of seats advertised as available by the host.
    free: u8,
    /// Expiration deadline in relay milliseconds.
    expires: u64,
    /// Most recent phase reported by the host.
    phase: u8,
}
/// Registry of rooms and attached connections.
#[derive(Default)]
struct Rooms {
    /// Whether the relay has disabled new room creation.
    draining: bool,
    /// Cumulative loop counters. Gauges are sampled on demand.
    metrics: telemetry::Metrics,
    /// Active rooms keyed by invitation code.
    rooms: BTreeMap<Code, Room>,
    /// Reverse map from a connection ID to its room.
    attached: BTreeMap<u64, Code>,
}
/// Socket work emitted by a room state transition.
enum Effect {
    /// Send a binary message to the specified connection.
    Send(u64, Vec<u8>),
    /// Close the specified connection.
    Close(u64, &'static str),
}
use Effect::*;
/// Obtain random bytes from the operating system.
/// Returns the array, or `None` if the random source fails.
fn secret<const N: usize>() -> Option<[u8; N]> {
    let mut data = [0; N];
    getrandom::fill(&mut data).ok()?;
    Some(data)
}
/// Check whether a game packet may travel in the sender's direction.
///
/// - `host` whether the sender is the host.
/// - `packet` game protocol bytes inside the relay envelope.
///
/// Returns whether the header, message kind, and size are allowed for the sender.
fn direction(packet: &[u8], host: bool) -> bool {
    if packet.len() < GAME_HEADER || packet[..2] != GAME_VERSION.to_le_bytes() {
        return false;
    }
    match packet[2] {
        1 | 3 | 7 | 8 | 12 | 15 | 17 | 18 | 20 | 24 | 27 | 31 | 33 => {
            !host && packet.len() <= 16384
        }
        2 | 4..=6 | 9..=11 | 13 | 14 | 16 | 19 | 21..=23 | 25 | 26 | 28..=30 | 32 | 34 => {
            host && packet.len() <= 65536
        }
        _ => false,
    }
}
impl Rooms {
    /// Process one message and update the room registry.
    ///
    /// - `id` sending connection ID.
    /// - `limit` maximum number of rooms.
    /// - `msg` incoming binary message.
    /// - `now` elapsed relay time in milliseconds.
    ///
    /// Returns socket actions for a recognized message, or `None` for a rejected message.
    fn dispatch(&mut self, id: u64, msg: &[u8], now: u64, limit: usize) -> Option<Vec<Effect>> {
        let Some(&code) = self.attached.get(&id) else {
            return match msg {
                [CREATE] if !self.draining && self.rooms.len() < limit => {
                    let mut code = secret::<8>()?.map(|b| ALPHABET[usize::from(b & 31)]);
                    while self.rooms.contains_key(&code) {
                        code = secret::<8>()?.map(|b| ALPHABET[usize::from(b & 31)])
                    }
                    let token = secret()?;
                    self.rooms.insert(
                        code,
                        Room {
                            log_id: id,
                            host: Some(id),
                            token,
                            guests: BTreeSet::new(),
                            free: 2,
                            expires: now + 600000,
                            phase: 0,
                        },
                    );
                    self.attached.insert(id, code);
                    info!(event = "room_created", room = id, connection = id);
                    let mut response = vec![CREATED];
                    response.extend(code);
                    response.extend(token);
                    return Some(vec![Send(id, response)]);
                }
                [JOIN | RESUME, rest @ ..] => {
                    let code: Code = rest.try_into().ok()?;
                    let Some(room) = self.rooms.get_mut(&code) else {
                        info!(event = "join_rejected", connection = id);
                        return Some(vec![Send(id, vec![ROOM_MISSING])]);
                    };
                    if room.host.is_none() {
                        return Some(vec![Send(id, vec![HOST_AWAY])]);
                    }
                    if msg[0] == JOIN && room.phase != 0 {
                        return Some(vec![Send(id, vec![ROOM_CLOSED])]);
                    }
                    if room.guests.len() >= 2 || (msg[0] == JOIN && room.free == 0) {
                        info!(event = "join_rejected", connection = id);
                        return Some(vec![Send(id, vec![FULL])]);
                    }
                    let host = room.host?;
                    room.guests.insert(id);
                    info!(
                        event = "guest_attached",
                        room = room.log_id,
                        connection = id,
                        resumed = msg[0] == RESUME
                    );
                    self.attached.insert(id, code);
                    Some(vec![
                        Send(id, vec![JOINED]),
                        Send(host, routed(OPENED, id, &[])),
                    ])
                }
                [REBIND, rest @ ..] if rest.len() == 24 => {
                    let code: Code = rest[..8].try_into().ok()?;
                    let room = self.rooms.get_mut(&code)?;
                    if room.host.is_some() || rest[8..] != room.token || now >= room.expires {
                        return None;
                    }
                    room.token = secret()?;
                    room.host = Some(id);
                    info!(event = "host_rebound", room = room.log_id, connection = id);
                    room.expires = now + 600000;
                    self.attached.insert(id, code);
                    let mut response = vec![CREATED];
                    response.extend(code);
                    response.extend(room.token);
                    Some(vec![Send(id, response)])
                }
                _ => None,
            };
        };
        let room = self.rooms.get_mut(&code)?;
        let host = room.host?;
        if id == host {
            match msg {
                [CAPACITY, free, phase] if *free <= 2 && *phase <= 5 => {
                    if *phase != room.phase {
                        room.phase = *phase;
                        info!(event = "phase_changed", room = room.log_id, phase = *phase);
                        room.expires = match phase {
                            4 => now + 120000,
                            5 => now,
                            _ => now + 600000,
                        };
                    }
                    // Solo hosts have no guest traffic to renew the lobby.
                    if *phase == 0 {
                        room.expires = now + 600000;
                    }
                    room.free = *free;
                    Some(Vec::new())
                }
                [DATA | DROP, ..] => {
                    let (guest, payload) = route(msg)?;
                    if !room.guests.contains(&guest) {
                        return Some(vec![]);
                    }
                    if msg[0] == DROP {
                        return Some(vec![Close(guest, "host_drop")]);
                    }
                    if !direction(payload, true) {
                        return None;
                    }
                    if room.phase == 3 || (room.phase < 3 && !matches!(payload[2], 16 | 32)) {
                        room.expires = now + 600000
                    }
                    Some(vec![Send(guest, payload.to_vec())])
                }
                _ => None,
            }
        } else if room.guests.contains(&id) && direction(msg, false) {
            if room.phase < 4 && !matches!(msg[2], 15 | 17) {
                room.expires = now + 600000
            }
            Some(vec![Send(host, routed(DATA, id, msg))])
        } else {
            None
        }
    }
    /// Detach a connection and notify the remaining participants.
    ///
    /// - `id` connection ID to remove.
    /// - `now` elapsed relay time in milliseconds.
    ///
    /// Returns the resulting socket actions.
    fn detach(&mut self, id: u64, now: u64) -> Vec<Effect> {
        let Some(code) = self.attached.remove(&id) else {
            return vec![];
        };
        let Some(room) = self.rooms.get_mut(&code) else {
            return vec![];
        };
        if room.host == Some(id) {
            info!(event = "host_detached", room = room.log_id, connection = id);
            room.host = None;
            room.expires = now + 60000;
            std::mem::take(&mut room.guests)
                .into_iter()
                .map(|guest| Close(guest, "host_disconnected"))
                .collect()
        } else if room.guests.remove(&id) {
            info!(
                event = "guest_detached",
                room = room.log_id,
                connection = id
            );
            room.host
                .map_or_else(Vec::new, |host| vec![Send(host, routed(LOST, id, &[]))])
        } else {
            vec![]
        }
    }
    /// Remove expired rooms.
    ///
    /// - `now` elapsed relay time used to compare room deadlines.
    ///
    /// Returns close actions for their attached connections.
    fn expire(&mut self, now: u64) -> Vec<Effect> {
        let mut closed = vec![];
        self.rooms.retain(|_, room| {
            if now < room.expires {
                return true;
            }
            info!(
                event = "room_expired",
                room = room.log_id,
                phase = room.phase
            );
            closed.extend(
                room.host
                    .into_iter()
                    .chain(room.guests.iter().copied())
                    .map(|id| Close(id, "room_expired")),
            );
            false
        });
        closed
    }
}
/// Connection and accounting state for a relay peer.
struct Peer {
    /// WebSocket transport owned by the peer.
    socket: Socket,
    /// Relay timestamp at which the connection was accepted.
    started: u64,
    /// Remaining allowance in the connection's rate limiter.
    credit: u64,
    /// Timestamp of the last rate-limit update.
    last: u64,
}
/// Apply room actions and propagate disconnections.
///
/// - `actions` queued sends and closes.
/// - `now` elapsed relay time in milliseconds.
/// - `peers` current peer sockets and accounting.
/// - `rooms` routing registry to update when a socket closes.
fn apply(mut actions: Vec<Effect>, peers: &mut BTreeMap<u64, Peer>, rooms: &mut Rooms, now: u64) {
    while let Some(effect) = actions.pop() {
        let (id, reason) = match effect {
            Send(id, data) => {
                let Some(peer) = peers.get(&id) else { continue };
                if peer.socket.send(data) {
                    continue;
                }
                (id, peer.socket.close_reason().unwrap_or("output_overflow"))
            }
            Close(id, reason) => (id, reason),
        };
        let Some(peer) = peers.remove(&id) else {
            continue;
        };
        if matches!(
            reason,
            "relay_protocol" | "unexpected_frame" | "empty_message" | "websocket_protocol"
        ) {
            rooms.metrics.protocol_errors += 1;
        }
        info!(
            event = "disconnected",
            connection = id,
            reason,
            duration_ms = now - peer.started
        );
        actions.extend(rooms.detach(id, now))
    }
}
/// Run the standalone WebSocket relay.
/// Returns a failure exit code on a fatal listener error.
fn main() -> std::process::ExitCode {
    let level = std::env::var("RUST_LOG")
        .ok()
        .and_then(|v| v.parse::<tracing::level_filters::LevelFilter>().ok())
        .unwrap_or(tracing::level_filters::LevelFilter::INFO);
    // Whitelist our binary so verbose third-party WebSocket logs cannot expose payloads.
    use tracing_subscriber::prelude::*;
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().json().with_filter(
            tracing_subscriber::filter::Targets::new().with_target("openburseg_relay", level),
        ))
        .init();
    match run() {
        Ok(()) => {
            info!(event = "stopped");
            std::process::ExitCode::SUCCESS
        }
        Err(e) => {
            tracing::error!(event="relay_failed",kind=?e.kind());
            std::process::ExitCode::FAILURE
        }
    }
}

/// Serve WebSocket connections until shutdown or drain completion.
/// Returns an error if the listeners cannot start.
fn run() -> io::Result<()> {
    let bind = std::env::var("BURSEG_BIND").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let limit = std::env::var("BURSEG_ROOMS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(128)
        .clamp(1, 4096);
    let origins = Arc::new(
        std::env::var("BURSEG_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect::<Vec<_>>(),
    );
    let listener = TcpListener::bind(bind)?;
    listener.set_nonblocking(true)?;
    let probes = telemetry::listen()?;
    info!(event="started",address=%listener.local_addr()?,room_limit=limit);
    let start = Instant::now();
    let mut peers = BTreeMap::new();
    let mut rooms = Rooms::default();
    let mut attempts: BTreeMap<IpAddr, (u64, u32)> = BTreeMap::new();
    // Optional operator control via a private supervisor pipe. EOF has no effect.
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    if std::env::var("BURSEG_CONTROL").as_deref() == Ok("stdin") {
        std::thread::spawn(move || {
            for line in io::stdin().lines().map_while(Result::ok) {
                let terminate = match line.trim() {
                    "drain" => false,
                    "shutdown" => true,
                    _ => continue,
                };
                if tx.send(terminate).is_err() || terminate {
                    break;
                }
            }
        });
    }
    let mut serial = 0;
    let mut next_accept_warning = 0;
    loop {
        let now = start.elapsed().as_millis() as u64;
        if let Ok(stop) = rx.try_recv() {
            if stop {
                return Ok(());
            }
            info!(event = "draining");
            rooms.draining = true;
        }
        if rooms.draining && rooms.rooms.is_empty() {
            return Ok(());
        }
        if let Ok(reply) = probes.try_recv() {
            let _ = reply.try_send(telemetry::Metrics {
                rooms: rooms.rooms.len(),
                players: rooms.attached.len(),
                sent: Socket::sent_bytes(),
                connections: peers.len(),
                ..rooms.metrics
            });
        }
        attempts.retain(|_, (t, _)| now - *t < 10000);
        match listener.accept() {
            Ok((tcp, addr)) => {
                let (_, count) = attempts.entry(addr.ip()).or_insert((now, 0));
                *count += 1;
                if *count <= 32 && peers.len() < limit * 3 + 16 {
                    serial += 1;
                    info!(event = "tcp_accepted", connection = serial);
                    peers.insert(
                        serial,
                        Peer {
                            socket: Socket::accept(tcp, 65545, origins.clone()),
                            started: now,
                            credit: 128000,
                            last: now,
                        },
                    );
                } else if *count > 32 {
                    rooms.metrics.connection_limits += 1;
                    if *count == 33 {
                        warn!(event = "connection_rate_limit");
                    }
                } else {
                    warn!(event = "connection_capacity");
                }
            }
            Err(e) if e.kind() != io::ErrorKind::WouldBlock && now >= next_accept_warning => {
                warn!(event="accept_failed", kind=?e.kind());
                next_accept_warning = now + 1000;
            }
            Err(_) => {}
        }
        apply(rooms.expire(now), &mut peers, &mut rooms, now);
        // Round-robin, one packet per connection and iteration.
        for id in peers.keys().copied().collect::<Vec<_>>() {
            let Some(peer) = peers.get_mut(&id) else {
                continue;
            };
            let host = rooms
                .attached
                .get(&id)
                .and_then(|c| rooms.rooms.get(c))
                .is_some_and(|r| r.host == Some(id));
            let result = match peer.socket.receive() {
                Ok(Some(bytes)) => {
                    rooms.metrics.received += bytes.len() as u64;
                    peer.credit = (peer.credit + (now - peer.last) * 64).min(128000);
                    peer.last = now;
                    if !host && peer.credit < 1000 {
                        rooms.metrics.message_limits += 1;
                        warn!(event = "message_rate_limit", connection = id);
                        Err("message_rate_limit")
                    } else if !rooms.attached.contains_key(&id)
                        && bytes == [CREATE]
                        && (rooms.draining || rooms.rooms.len() >= limit)
                    {
                        Err("creation_unavailable")
                    } else {
                        if !host {
                            peer.credit -= 1000
                        }
                        rooms
                            .dispatch(id, &bytes, now, limit)
                            .ok_or("relay_protocol")
                    }
                }
                Ok(None) if now - peer.started < 5000 || rooms.attached.contains_key(&id) => {
                    continue
                }
                Ok(None) => Err("attach_timeout"),
                Err(_) => Err(peer.socket.close_reason().unwrap_or("transport_closed")),
            };
            apply(
                result.unwrap_or_else(|reason| vec![Close(id, reason)]),
                &mut peers,
                &mut rooms,
                now,
            )
        }
        std::thread::sleep(Duration::from_millis(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_blocks_only_travel_from_host() {
        let mut packet = [0; GAME_HEADER];
        packet[..2].copy_from_slice(&GAME_VERSION.to_le_bytes());
        for (tag, host) in [(33, false), (34, true)] {
            packet[2] = tag;
            assert!(direction(&packet, host));
            assert!(!direction(&packet, !host));
        }
    }
    #[test]
    fn current_version_direction_and_frame_limits() {
        for (host, tag, limit) in [(false, 1, 16384), (true, 14, 65536)] {
            let mut packet = vec![0; limit];
            packet[2] = tag;
            for version in [0u16, 1, 2, 3, 258] {
                packet[..2].copy_from_slice(&version.to_le_bytes());
                assert_eq!(direction(&packet, host), version == 2);
                assert!(!direction(&packet, !host));
            }
            packet[..2].copy_from_slice(&2u16.to_le_bytes());
            assert!(!direction(&packet[..GAME_HEADER - 1], host));
            assert_eq!(routed(DATA, 1, &packet).len(), limit + 9);
            packet.push(0);
            assert!(!direction(&packet, host));
        }
    }
    #[test]
    fn drain_blocks_new_rooms_but_keeps_active_heartbeats() {
        let mut rooms = Rooms::default();
        let response = rooms.dispatch(1, &[CREATE], 0, 4).unwrap();
        let Send(_, created) = &response[0] else {
            panic!()
        };
        let mut join = vec![JOIN];
        join.extend(&created[1..9]);
        rooms.draining = true;
        assert!(rooms.dispatch(3, &[CREATE], 1, 4).is_none());
        rooms.dispatch(2, &join, 1, 4).unwrap();
        rooms.dispatch(1, &[CAPACITY, 0, 3], 2, 4).unwrap();
        let mut ping = vec![0; 19];
        ping[..2].copy_from_slice(&GAME_VERSION.to_le_bytes());
        ping[2] = 16;
        rooms
            .dispatch(1, &routed(DATA, 2, &ping), 590000, 4)
            .unwrap();
        assert!(rooms.expire(610000).is_empty());
        rooms.dispatch(1, &[CAPACITY, 0, 4], 610001, 4).unwrap();
        assert_eq!(rooms.expire(730001).len(), 2);
    }
    #[test]
    fn solo_lobby_renewal_and_admission_errors() {
        let mut rooms = Rooms::default();
        let response = rooms.dispatch(1, &[CREATE], 0, 4).unwrap();
        let Send(_, created) = &response[0] else {
            panic!()
        };
        let mut join = vec![JOIN];
        join.extend(&created[1..9]);
        rooms.dispatch(1, &[CAPACITY, 2, 0], 590000, 4).unwrap();
        assert!(rooms.expire(600001).is_empty());
        let check = |rooms: &mut Rooms, id, expected, now| {
            assert!(matches!(&rooms.dispatch(id, &join, now, 4).unwrap()[0],
                Send(_, bytes) if bytes == &[expected]));
        };
        check(&mut rooms, 2, JOINED, 600002);
        rooms.dispatch(1, &[CAPACITY, 0, 0], 600002, 4).unwrap();
        check(&mut rooms, 3, FULL, 600002);
        rooms.dispatch(1, &[CAPACITY, 0, 3], 600002, 4).unwrap();
        check(&mut rooms, 3, ROOM_CLOSED, 600002);
        rooms.detach(1, 600002);
        check(&mut rooms, 3, HOST_AWAY, 600002);
        rooms.expire(660003);
        check(&mut rooms, 3, ROOM_MISSING, 660003);
    }

    #[test]
    fn isolation_capacity_and_owner_rotation() {
        let mut rooms = Rooms::default();
        let response = rooms.dispatch(1, &[CREATE], 0, 4).unwrap();
        let Send(_, created) = &response[0] else {
            panic!()
        };
        let mut join = vec![JOIN];
        join.extend(&created[1..9]);
        rooms.dispatch(2, &join, 1, 4).unwrap();
        rooms.dispatch(3, &join, 1, 4).unwrap();
        assert!(matches!(
            rooms.dispatch(4, &join, 2, 4).unwrap()[0],
            Send(4, _)
        ));
        let mut state = vec![0; 19];
        state[..2].copy_from_slice(&GAME_VERSION.to_le_bytes());
        state[2] = 14;
        assert!(rooms.dispatch(2, &state, 3, 4).is_none());
        assert!(rooms.dispatch(2, &routed(DATA, 3, &state), 3, 4).is_none());
        assert!(matches!(
            rooms.dispatch(1, &routed(DATA, 3, &state), 3, 4).unwrap()[0],
            Send(3, _)
        ));
        assert!(rooms
            .dispatch(1, &routed(DATA, 4, &state), 3, 4)
            .unwrap()
            .is_empty());
        rooms.detach(1, 4);
        let mut rebind = created.clone();
        rebind[0] = REBIND;
        rooms.dispatch(5, &rebind, 5, 4).unwrap();
        rooms.detach(5, 6);
        assert!(rooms.dispatch(6, &rebind, 7, 4).is_none());
        rooms.expire(60007);
        assert!(rooms.rooms.is_empty());
    }
}
