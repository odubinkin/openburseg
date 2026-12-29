//! Accelerated, deterministic ordered-link qualification. Loss delays delivery
//! by one RTT (TCP retransmission), never silently drops an application event.
pub(super) mod profile;
use super::{
    client::Client, integration::exchange, lobby::*, orders::Intent, protocol::*, server::Server,
    transport::*, *,
};
use std::time::Instant;

fn percentile(v: &mut [u64], p: usize) -> u64 {
    v.sort_unstable();
    v[(v.len() - 1) * p / 100]
}
struct Route {
    id: u64,
    guest: Client,
    up: Link,
    down: Link,
    sent: Option<u64>,
    latency: Vec<u64>,
    refresh: Option<u64>,
    last_frame: u64,
    gap: u64,
    retries: u64,
    seed: u64,
    frames: Vec<u64>,
    waiting: [std::collections::VecDeque<u64>; 2],
    depth: [usize; 2],
    age: [u64; 2],
    stages: Vec<[u64; 6]>,
    trace: Option<blake3::Hasher>,
}
impl Route {
    fn send(&mut self, bytes: Vec<u8>, sender: Sender, now: u64, rtt: u64, loss: u64) {
        if let Some(trace) = &mut self.trace {
            trace.update(&now.to_le_bytes()).update(&bytes);
        }
        let p = Packet::parse(&bytes, sender).unwrap();
        let direction = usize::from(sender == Sender::Guest);
        self.waiting[direction].push_back(now);
        self.depth[direction] = self.depth[direction].max(self.waiting[direction].len());
        if matches!(p.message, Message::Begin { .. }) {
            self.stages.push([profile::cut(self.id), 0, 0, 0, 0, 0]);
        }
        if let Some(s) = self.stages.last_mut() {
            match p.message {
                Message::Chunk { index: 0, .. } => s[1] = now,
                Message::End { .. } => s[2] = now,
                _ => (),
            }
        }
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut due = now + rtt.div_ceil(2) + (self.seed >> 32) % 31;
        if self.seed % 100 < loss {
            due += rtt;
            self.retries += bytes.len() as u64
        }
        let link = if sender == Sender::Host {
            &mut self.down
        } else {
            &mut self.up
        };
        link.send(&p, due, false, false).unwrap();
    }
}
#[test]
#[ignore = "30 virtual minutes per speed and network profile"]
fn load() {
    for fast in [false, true] {
        for (rtt, loss) in [(5, 0), (80, 1), (180, 3)] {
            for seats in [2, 3] {
                session(fast, rtt, loss, seats, false);
            }
        }
    }
}
#[test]
fn parity() {
    let first = session(false, 80, 1, 3, true);
    assert_eq!(first, session(false, 80, 1, 3, true));
    assert_eq!(
        first,
        "302b17f410d64bb71dcabb921a4075adb3e0079b7fdb34fe57c0ae0fc337ba51"
    );
}
fn session(fast: bool, rtt: u64, loss: u64, seats: u64, short: bool) -> String {
    profile::start();
    let mut trace = blake3::Hasher::new();
    let mut assets = crate::test_fixtures::assets();
    let mut server = Server::new(Compatibility::local(&assets).unwrap()).unwrap();
    server.fixture();
    server.configure(Action::Choose(0), 0).unwrap();
    server
        .configure(
            Action::Configure {
                credits: 5000,
                fast,
            },
            0,
        )
        .unwrap();
    let mut routes = Vec::new();
    for id in 1..seats {
        let mut guest = Client::new(&assets, format!("seat{id}"), 0).unwrap();
        server.connect(id, 0).unwrap();
        exchange(&mut server, None, &mut guest, id, 0);
        server.confirm(id, true).unwrap();
        exchange(&mut server, None, &mut guest, id, 0);
        guest.choose(id as u8).unwrap();
        exchange(&mut server, None, &mut guest, id, 0);
        routes.push(Route {
            id,
            guest,
            up: Link::default(),
            down: Link::default(),
            sent: None,
            latency: vec![],
            refresh: None,
            last_frame: 0,
            gap: 0,
            retries: 0,
            seed: id,
            frames: vec![],
            waiting: Default::default(),
            depth: [0; 2],
            age: [0; 2],
            stages: vec![],
            trace: short.then(blake3::Hasher::new),
        });
    }
    for r in &mut routes {
        exchange(&mut server, None, &mut r.guest, r.id, 0);
        r.guest.ready(true).unwrap();
        exchange(&mut server, None, &mut r.guest, r.id, 0);
    }
    server.configure(Action::Ready(true), 0).unwrap();
    server.configure(Action::Start, 0).unwrap();
    let mut game = server.prepare(&mut assets, 0).unwrap();
    let mut times = vec![];
    let mut refresh_ms = 0;
    let step = if fast { 16 } else { 20 };
    let end = if short { 20000 } else { 1810000 };
    for now in (0..=end).step_by(step) {
        let start = Instant::now();
        assert!(server.poll(now, Some(&mut game)).unwrap().is_empty());
        times.push(start.elapsed().as_micros() as u64);
        if short {
            for seat in 0..seats as u8 {
                let seq = game.stream(seat).unwrap().sequence();
                let v = game.view(seat).unwrap();
                trace.update(&v.digest(seq, v.tick).unwrap());
            }
        }
        for r in &mut routes {
            while let Some(b) = server.pop(r.id) {
                r.send(b, Sender::Host, now, rtt, loss)
            }
            if r.id == 1 && (600000..602000).contains(&now) {
                continue;
            }
            let frame = Instant::now();
            r.gap = r.gap.max(now - r.last_frame);
            r.last_frame = now;
            while let Some(p) = r.down.receive(now, Sender::Host).unwrap() {
                r.age[0] = r.age[0].max(now - r.waiting[0].pop_front().unwrap());
                if matches!(p.message, Message::CaughtUp { .. }) {
                    r.stages.last_mut().unwrap()[4] = now;
                }
                if let Message::Result { receipt } = &p.message {
                    assert_eq!(receipt.id, 1 + r.latency.len() as u64);
                    r.latency.push(now - r.sent.take().unwrap());
                }
                r.guest.receive(&p.encode().unwrap(), now).unwrap()
            }
            if r.guest.can_order() {
                let stage = r.stages.last_mut().unwrap();
                if stage[5] == 0 {
                    stage[5] = now;
                }
                if let Some(t) = r.refresh.take() {
                    refresh_ms = now - t
                }
                if now == (if short { 10000 } else { 900000 }) && r.id == 1 {
                    r.guest.request(0).unwrap();
                    r.refresh = Some(now)
                } else if now % 4000 == 0 && (8000..1808000).contains(&now) && now < end {
                    let h = *r
                        .guest
                        .replica
                        .view()
                        .unwrap()
                        .entities
                        .keys()
                        .find(|h| h.kind == UNIT)
                        .unwrap();
                    r.guest
                        .order(vec![h], Intent::Move(130 + (now / 4000 % 50) as u16))
                        .unwrap();
                    assert!(r.sent.replace(now).is_none())
                }
            }
            while let Some(b) = r.guest.pop() {
                r.send(b, Sender::Guest, now, rtt, loss)
            }
            r.frames.push(frame.elapsed().as_nanos() as u64);
            while let Some(p) = r.up.receive(now, Sender::Guest).unwrap() {
                r.age[1] = r.age[1].max(now - r.waiting[1].pop_front().unwrap());
                if matches!(p.message, Message::Installed { .. }) {
                    r.stages.last_mut().unwrap()[3] = now;
                }
                server
                    .receive(r.id, &p.encode().unwrap(), now, Some(&mut game))
                    .unwrap()
            }
        }
    }
    let p95 = percentile(&mut times, 95);
    assert!(refresh_ms > 0 && (short || p95 < step as u64 * 1000));
    assert!(game.tick() >= (end - 10000) / step as u64);
    assert_eq!(server.overdue, 0);
    let mut stats = profile::finish();
    let missed = stats
        .steps
        .iter()
        .filter(|&&t| t >= step as u64 * 1000)
        .count();
    let work = percentile(&mut stats.steps, 95);
    assert!(short || work < step as u64 * 1000);
    println!("ordered-link seats={seats} seed=1,2,3 step_p95_us={work} missed={missed} projection_ns={} encode_ns={} apply_ns={} retries_install_integrity_deadline={:?}",stats.projection_ns,stats.encode_ns,stats.apply_ns,stats.retries);
    if short {
        trace.update(&server.replay.unwrap().encode());
    }
    for mut r in routes {
        assert!(
            r.guest.pending.is_empty()
                && r.latency.len()
                    == if short {
                        3
                    } else if r.id == 1 {
                        448
                    } else {
                        450
                    }
        );
        if let Some(h) = r.trace {
            trace
                .update(h.finalize().as_bytes())
                .update(&r.guest.replay.as_ref().unwrap().encode())
                .update(format!("{:?}", r.guest.cues).as_bytes());
        }
        println!("seat={} frame_p95_ns={} peak_messages_down_up={:?} oldest_ms={:?} cut_chunk_end_installed_caught_order_ms={:?}",r.id,percentile(&mut r.frames,95),r.depth,r.age,r.stages);
        let v = game.view(r.id as u8).unwrap();
        let seq = r.guest.replica.sequence();
        assert_eq!(
            r.guest.replica.view().unwrap().digest(seq, v.tick).unwrap(),
            v.digest(seq, v.tick).unwrap()
        );
        println!("fast={fast} rtt={rtt} loss={loss} seat={} poll_us={p95} order_ms={}/{} gap={} refresh={} up={:?} down={:?} simulated_retry_payload={}",r.id,percentile(&mut r.latency,50),percentile(&mut r.latency,95),r.gap,if r.id==1 {refresh_ms} else {0},r.up.metrics,r.down.metrics,r.retries);
    }
    trace.finalize().to_hex().to_string()
}

#[derive(Default)]
struct Traffic {
    down: Metrics,
    up: Metrics,
    reference: u64,
    batches: u64,
}
impl Traffic {
    fn packet(&mut self, v: &PlayerWorldView, message: Message) {
        let guest = message.sender() == Sender::Guest;
        let bytes = Packet {
            room: v.identity.room,
            match_id: v.identity.match_id,
            message,
        }
        .encode()
        .unwrap();
        if guest { &mut self.up } else { &mut self.down }.sent(bytes.len(), guest);
    }
    fn snapshot(&mut self, s: Snapshot) {
        let v = &s.view;
        let id = s.id;
        let (manifest, data) = s.encode().unwrap();
        self.packet(
            v,
            Message::Request {
                request: id,
                reason: 0,
                stream: v.identity.stream,
                seq: s.seq,
            },
        );
        self.packet(
            v,
            Message::Begin {
                request: id,
                manifest,
            },
        );
        for (i, chunk) in data.chunks(CHUNK).enumerate() {
            self.packet(
                v,
                Message::Chunk {
                    id,
                    index: i as u16,
                    bytes: chunk.to_vec(),
                },
            );
        }
        self.packet(v, Message::End { id });
        self.packet(v, Message::Installed { id, seq: s.seq });
        self.packet(
            v,
            Message::CaughtUp {
                stream: v.identity.stream,
                seq: s.seq,
                tick: v.tick,
            },
        );
    }
}
#[test]
#[ignore = "ten minute mixed bandwidth trace at 50 Hz"]
fn bandwidth() {
    for seats in [2, 3] {
        let mut assets = crate::test_fixtures::assets();
        let state = RoomState {
            revision: 1,
            match_id: 1,
            phase: LOADING,
            occupied: (1 << seats) - 1,
            houses: [0, 1, if seats == 3 { 2 } else { EMPTY }],
            bot: EMPTY,
            ready: (1 << seats) - 1,
            credits: 2000,
            fast: false,
            rotation: 0,
        };
        let game = Authority::prepare(&mut assets, 1, state, [0; 32], [1, 2, 3]).unwrap();
        let mut combined = [0u64; 2];
        for seat in 1..seats {
            let mut v = game.view(seat).unwrap().clone();
            let mut stream = Stream::new(&v).unwrap();
            let mut replica = WorldReplica::default();
            replica.install(stream.cut(1, 0).unwrap()).unwrap();
            let mut total = 0;
            let mut reference = 0;
            let mut pose_error = 0;
            for phase in 0..3 {
                profile::start();
                let mut traffic = Traffic::default();
                for frame in 1..=10000 {
                    v.tick += 1;
                    let now = v.tick * 20;
                    let mut cues = vec![];
                    if phase == 1 && frame % 10 == 0 {
                        v.economy.credits -= 1;
                        if frame % 500 == 0 {
                            let mut building = v
                                .entities
                                .iter()
                                .find(|(h, _)| h.kind == BUILDING)
                                .unwrap()
                                .1
                                .clone();
                            let pose = building.pose.as_mut().unwrap();
                            pose.x += (frame / 500 % 5) * 256;
                            pose.y += (frame / 2500) * 256;
                            v.entities.insert(
                                Handle {
                                    kind: BUILDING,
                                    serial: 100 + frame as u32,
                                },
                                building,
                            );
                        }
                    }
                    if phase == 2 {
                        let unit = v
                            .entities
                            .iter()
                            .find(|(h, _)| h.kind == UNIT)
                            .unwrap()
                            .1
                            .clone();
                        for i in 0..96 {
                            let actor = v
                                .entities
                                .entry(Handle {
                                    kind: UNIT,
                                    serial: 20000 + i,
                                })
                                .or_insert_with(|| unit.clone());
                            let pose = actor.pose.as_mut().unwrap();
                            if frame == 1 || frame % 512 == 0 || (frame + i as i32) % 4 == 0 {
                                pose.tick = v.tick;
                                pose.dx = 4;
                                // One linear segment per anchor, with periodic wrap corrections.
                                pose.x = 2560 + (frame * 4) % 2048 + (i as i32 % 12) * 256;
                                pose.y = 2560 + (i as i32 / 12) * 256;
                            }
                            if (frame + i as i32) % 80 == 0 {
                                actor.health = actor.health.wrapping_sub(1).max(1)
                            }
                        }
                        if frame % 10 == 0 {
                            cues.push(Cue::Impact {
                                effect: 1,
                                cell: *v.cells.keys().next().unwrap(),
                            })
                        }
                    }
                    if let Some(batch) = stream.observe(&v, &cues, now).unwrap() {
                        replica.apply(&batch).unwrap();
                        traffic.batches += 1;
                        traffic.packet(&v, Message::Events { batch });
                        if stream.sequence() % 10 == 0 {
                            traffic.packet(
                                &v,
                                Message::Progress {
                                    stream: v.identity.stream,
                                    seq: stream.sequence(),
                                    tick: v.tick,
                                },
                            )
                        }
                        assert_eq!(replica.view(), Some(&v));
                        for h in v.entities.keys() {
                            if h.serial >= 20000 {
                                let x = replica.view().unwrap().entities[h]
                                    .pose
                                    .as_ref()
                                    .unwrap()
                                    .sample(v.tick)
                                    .0;
                                let expected = 2560
                                    + (frame * 4) % 2048
                                    + (h.serial as i32 - 20000) % 12 * 256;
                                pose_error = pose_error.max(x.abs_diff(expected));
                            }
                        }
                    }
                    if frame % 2 == 0 {
                        traffic.reference += Snapshot::new(1, stream.sequence(), v.clone())
                            .unwrap()
                            .encode()
                            .unwrap()
                            .1
                            .len() as u64;
                    }
                    if now % 2000 == 0 {
                        traffic.packet(
                            &v,
                            Message::Ping {
                                time: now,
                                tick: stream.sealed_tick(),
                                seq: stream.sequence(),
                                digest: stream.diagnostic().unwrap(),
                            },
                        );
                        traffic.packet(
                            &v,
                            Message::Pong {
                                time: now,
                                seq: stream.sequence(),
                            },
                        );
                        for other in 1..seats {
                            traffic.packet(&v, Message::Latency { seat: other, ms: 5 })
                        }
                    }
                    if v.tick == 15000 {
                        let cut = stream.cut(2, now).unwrap();
                        replica.install(cut.clone()).unwrap();
                        traffic.snapshot(cut);
                    }
                }
                if phase == 0 {
                    assert_eq!(traffic.batches, 0)
                }
                println!("producer_candidate_ns={:?}", profile::finish().copies);
                println!("seats={seats} seat={seat} phase={phase} batches={} ref={} down={}/{} up={}/{} max_pose={pose_error}",traffic.batches,traffic.reference,traffic.down.payload,traffic.down.transport,traffic.up.payload,traffic.up.transport);
                total += traffic.down.payload + traffic.up.payload;
                reference += traffic.reference;
            }
            assert!(total * 5 <= reference);
            assert_eq!(pose_error, 0);
            combined[0] += total;
            combined[1] += reference;
        }
        println!("normal seed=1,2,3 seats={seats} host_total_payload_reference={combined:?}");
    }
}
