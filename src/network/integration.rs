use super::{client::Client, lobby::*, orders::Intent, replay::Replay, server::Server, *};
pub(super) fn exchange(
    server: &mut Server,
    mut game: Option<&mut Authority>,
    client: &mut Client,
    id: u64,
    now: u64,
) {
    for _ in 0..64 {
        if let Some(bytes) = client.pop() {
            server
                .receive(id, &bytes, now, game.as_deref_mut())
                .unwrap();
            continue;
        }
        if let Some(bytes) = server.pop(id) {
            client.receive(&bytes, now).unwrap();
            continue;
        }
        return;
    }
    panic!("unbounded response loop")
}
pub(super) fn ready_room() -> (crate::assets::GameAssets, Server, Client, Client) {
    let assets = crate::test_fixtures::assets();
    let compat = Compatibility::local(&assets).unwrap();
    let mut server = Server::new(compat).unwrap();
    let mut a = Client::new(&assets, "Alpha".into(), 0).unwrap();
    let mut b = Client::new(&assets, "Bravo".into(), 0).unwrap();
    server.configure(Action::Choose(0), 0).unwrap();
    for (id, client) in [(1, &mut a), (2, &mut b)] {
        server.connect(id, 0).unwrap();
        exchange(&mut server, None, client, id, 0);
        server.confirm(id, true).unwrap();
        exchange(&mut server, None, client, id, 0);
        client.choose(id as u8).unwrap();
        exchange(&mut server, None, client, id, 0);
    }
    exchange(&mut server, None, &mut a, 1, 0);
    a.ready(true).unwrap();
    b.ready(true).unwrap();
    exchange(&mut server, None, &mut a, 1, 0);
    exchange(&mut server, None, &mut b, 2, 0);
    server.configure(Action::Ready(true), 0).unwrap();
    server.configure(Action::Start, 0).unwrap();
    (assets, server, a, b)
}
#[test]
fn session_lifecycle_independent_refresh_resume_and_replay() {
    use crate::{
        mission::House,
        presentation::live::{navigation::Navigation, Camera},
        save::Snapshot as CampaignSave,
        world::{control::Control, scheduler::MissionSimulation, scripts::GameRandom, World},
    };
    let (mut assets, mut server, mut a, mut b) = ready_room();
    // Reuse exactly the assets that the network scenario prepares and releases.
    let saved = {
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let camera = Camera::new(&world);
        let navigation = Navigation::new(camera.initial_cursor(&world));
        let control = Control::for_mission(&world);
        let mut simulation = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
        simulation.world_mut().unwrap().spice_income[0] = 1234;
        assert!(simulation.begin_pause(&assets));
        CampaignSave {
            simulation,
            control,
            camera,
            navigation,
            tick: 12,
            selection: 2,
        }
        .encode(123)
        .unwrap()
    };
    let mut game = server.prepare(&mut assets, 0).unwrap();
    for now in (0..=4000).step_by(20) {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, 1, now);
        exchange(&mut server, Some(&mut game), &mut b, 2, now);
    }
    assert!(a.can_order() && b.can_order());
    assert!(a.replica.view().unwrap().status.totals.is_none());
    a.request(0).unwrap();
    exchange(&mut server, Some(&mut game), &mut a, 1, 4000);
    assert!(!a.can_order());
    let id = b
        .replica
        .view()
        .unwrap()
        .entities
        .keys()
        .find(|h| h.kind == UNIT)
        .copied()
        .unwrap();
    b.order(vec![id], Intent::Move(65)).unwrap();
    exchange(&mut server, Some(&mut game), &mut b, 2, 4000);
    for now in [4020, 4040, 4060] {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut b, 2, now);
    }
    assert!(b.pending.is_empty());
    assert!(b.can_order());
    server.disconnect(1, 4070);
    server.connect(3, 4080).unwrap();
    a.resume(4080).unwrap();
    let old = a.pop().unwrap();
    server.receive(3, &old, 4080, Some(&mut game)).unwrap();
    exchange(&mut server, Some(&mut game), &mut a, 3, 4080);
    assert!(!a.can_order());
    for now in [4081, 4082, 4083] {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, 3, now);
    }
    assert!(a.can_order());
    assert_eq!(a.fetch_replay(), Err(Error::Unavailable));
    let forged = protocol::Packet {
        room: server.room,
        match_id: server.state().match_id,
        message: protocol::Message::FetchReplay { offset: 0 },
    }
    .encode()
    .unwrap();
    assert_eq!(
        server.receive(3, &forged, 4084, Some(&mut game)),
        Err(Error::Invalid)
    );
    assert!(server.replay.is_none());
    assert_eq!(a.diagnostics.requests[0], 1);
    assert!(a.diagnostics.up.payload > 0 && a.diagnostics.down.payload > 0);
    assert!(a.diagnostics.reconnect_ms <= 3);
    server.connect(4, 4090).unwrap();
    assert!(server.receive(4, &old, 4090, Some(&mut game)).is_err());
    server.disconnect(4, 4090);
    server.outage(4100);
    let tick = game.tick();
    server.poll(6000, Some(&mut game)).unwrap();
    assert_eq!(tick, game.tick());
    server.rebind(6000).unwrap();
    b.order(vec![], Intent::Surrender).unwrap();
    exchange(&mut server, Some(&mut game), &mut b, 2, 6000);
    game.forfeit(0);
    server.poll(6020, Some(&mut game)).unwrap();
    exchange(&mut server, Some(&mut game), &mut a, 3, 6020);
    let end = recordings::finish(
        &mut server,
        &mut game,
        6020,
        &mut [(&mut a, 3), (&mut b, 2)],
    );
    assert_eq!(a.phase(), RESULTS);
    assert_eq!(a.replica.view(), Some(game.view(1).unwrap()));
    let totals = a.replica.view().unwrap().status.totals.as_ref().unwrap();
    for seat in [0, 1, 2] {
        let view = game.view(seat).unwrap();
        assert_eq!(view.status.totals.as_ref(), Some(totals));
        let snapshot = Snapshot::new(1, 0, view.clone()).unwrap();
        assert_eq!(
            Snapshot::parse(&snapshot.encode().unwrap().1).unwrap().view,
            *view
        );
        let mut invalid = view.clone();
        invalid.status.totals = None;
        assert_eq!(invalid.validate(), Err(Error::Invalid));
        let frame =
            crate::presentation::campaign::match_statistics(game.assets(), view, u32::MAX).unwrap();
        assert_eq!((frame.width, frame.height), (320, 224));
    }
    recordings::check_download(&mut server, &mut game, &mut a, end);
    server.configure(Action::Rematch, end + 10).unwrap();
    exchange(&mut server, None, &mut b, 2, end + 10);
    assert_eq!(b.phase(), OPEN);
    assert_eq!(b.state.as_ref(), Some(server.state()));
    assert!(b.replica.view().is_none());
    drop(game);
    let restored = CampaignSave::decode(&assets, &saved).unwrap();
    assert_eq!(restored.simulation.world().spice_income[0], 1234);
    assert!(restored.encode(123).unwrap() == saved);
}

mod links;
mod recordings;
fn socket_match(endpoint: Option<&str>, bot: bool, browser: bool) {
    trial(endpoint, bot, browser, 3, false, 0, 18788)
}
fn trial(
    endpoint: Option<&str>,
    bot: bool,
    browser: bool,
    seats: u8,
    fast: bool,
    rtt: u64,
    port: usize,
) {
    let mut links = links::Links::default();
    let measure = rtt != 0;
    let case = format!(
        "lan={} browser={browser} fast={fast} seats={seats} rtt={rtt}",
        endpoint.is_none()
    );
    let mut probes: Vec<_> = (1..seats).map(|_| links::Probe::default()).collect();
    let delay = Duration::from_micros(rtt * if endpoint.is_some() { 250 } else { 500 });
    use super::native::{GuestSocket, HostIo};
    use std::time::{Duration, Instant};
    let mut assets = crate::test_fixtures::assets();
    let mut server = Server::new(Compatibility::local(&assets).unwrap()).unwrap();
    if measure {
        server.fixture();
        server
            .configure(
                Action::Configure {
                    credits: 5000,
                    fast,
                },
                0,
            )
            .unwrap();
        qualification::profile::start();
    }
    let mut io = if let Some(url) = endpoint {
        let host = if measure {
            links.via(url, delay, "host", 1)
        } else {
            url.to_string()
        };
        HostIo::online(&host).unwrap()
    } else {
        HostIo::lan("127.0.0.1:0".parse().unwrap()).unwrap()
    };
    let clock = Instant::now();
    let wait = || {
        assert!(clock.elapsed() < Duration::from_secs(if browser || measure { 60 } else { 15 }));
        std::thread::sleep(Duration::from_millis(3));
    };
    while io.address().is_none() {
        io.pump(&mut server, None, 0).unwrap();
        wait()
    }
    let address = io.address().unwrap();
    server.configure(Action::Choose(0), 0).unwrap();
    if bot {
        server.configure(Action::AddBot(1), 0).unwrap()
    }
    let mut clients = Vec::new();
    for seat in (if bot { 2 } else { 1 })..seats - u8::from(browser) {
        let client = Client::new(&assets, format!("guest{seat}"), 0).unwrap();
        let target = endpoint.unwrap_or(&address);
        let target = if measure {
            links.via(target, delay, &format!("guest{seat}"), 1)
        } else {
            target.to_string()
        };
        let socket = if endpoint.is_some() {
            GuestSocket::online(&target, &address, false).unwrap()
        } else {
            GuestSocket::lan(target.parse().unwrap()).unwrap()
        };
        clients.push((client, socket));
        loop {
            let now = clock.elapsed().as_millis() as u64;
            io.pump(&mut server, None, now).unwrap();
            let pending = server.pending().map(|(id, _)| id).collect::<Vec<_>>();
            for id in pending {
                server.confirm(id, true).unwrap()
            }
            for (guest, socket) in &mut clients {
                socket.pump(guest, now).unwrap()
            }
            if clients
                .iter()
                .all(|(g, _)| g.seat != EMPTY && g.state.as_ref() == Some(server.state()))
            {
                break;
            }
            wait()
        }
        clients.last_mut().unwrap().0.choose(seat).unwrap();
        while server.state().houses[seat as usize] == EMPTY {
            let now = clock.elapsed().as_millis() as u64;
            io.pump(&mut server, None, now).unwrap();
            for (guest, socket) in &mut clients {
                socket.pump(guest, now).unwrap()
            }
            wait()
        }
    }
    let mut child = None;
    if browser {
        use std::{
            io::Write,
            process::{Command, Stdio},
        };
        let mut driver = Command::new("node")
            .arg("tools/network_chromium.cjs")
            .env("BURSEG_TEST_PORT", port.to_string())
            .env("BURSEG_TEST_CASE", &case)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        write!(
            driver.stdin.take().unwrap(),
            "{}\n{}",
            if measure {
                links.via(endpoint.unwrap(), delay, "browser", 2)
            } else {
                endpoint.unwrap().to_string()
            },
            address
        )
        .unwrap();
        while server.state().houses[seats as usize - 1] != seats - 1 {
            let now = clock.elapsed().as_millis() as u64;
            io.pump(&mut server, None, now).unwrap();
            let pending = server.pending().map(|(id, _)| id).collect::<Vec<_>>();
            for id in pending {
                server.confirm(id, true).unwrap()
            }
            for (guest, socket) in &mut clients {
                socket.pump(guest, now).unwrap()
            }
            assert!(driver.try_wait().unwrap().is_none());
            wait()
        }
        child = Some(driver);
    }
    server.configure(Action::Ready(true), 0).unwrap();
    loop {
        let now = clock.elapsed().as_millis() as u64;
        io.pump(&mut server, None, now).unwrap();
        for (guest, socket) in &mut clients {
            socket.pump(guest, now).unwrap();
            let s = guest.state.as_ref().unwrap();
            if s.revision == server.state().revision && s.ready & (1 << guest.seat) == 0 {
                guest.ready(true).unwrap()
            }
        }
        if server.state().ready == server.state().humans() {
            break;
        }
        wait()
    }
    let now = clock.elapsed().as_millis() as u64;
    server.configure(Action::Start, now).unwrap();
    let mut game = server.prepare(&mut assets, now).unwrap();
    let mut sent = false;
    let mut play = None;
    let mut host_work = vec![];
    loop {
        let now = clock.elapsed().as_millis() as u64;
        let start = Instant::now();
        io.pump(&mut server, Some(&mut game), now).unwrap();
        if server.state().phase == PLAY {
            play.get_or_insert(now);
            host_work.push(start.elapsed().as_nanos());
        }
        let elapsed = now - play.unwrap_or(now);
        for (i, (guest, socket)) in clients.iter_mut().enumerate() {
            if measure {
                if i == 0 && !browser && (3000..5000).contains(&elapsed) {
                    continue;
                }
                probes[i].pump(guest, socket, now, elapsed);
            } else {
                socket.pump(guest, now).unwrap()
            }
        }
        if !sent
            && (!measure || elapsed >= 8000)
            && clients
                .iter()
                .all(|(g, _)| g.can_order() && g.pending.is_empty())
        {
            for (g, _) in &mut clients {
                g.order(vec![], Intent::Surrender).unwrap();
            }
            if bot {
                game.forfeit(0)
            }
            sent = true;
        }
        if let Some(driver) = child.as_mut() {
            if let Some(status) = driver.try_wait().unwrap() {
                assert!(status.success());
            }
        }
        if server.state().phase == RESULTS && clients.iter().all(|(g, _)| g.phase() == RESULTS) {
            if !measure && !browser && clients.iter().any(|(g, _)| g.replay.is_none()) {
                for (g, _) in &mut clients {
                    g.fetch_replay().unwrap();
                }
            } else {
                break;
            }
        }
        wait()
    }
    if let Some(mut driver) = child {
        while let None = driver.try_wait().unwrap() {
            io.pump(
                &mut server,
                Some(&mut game),
                clock.elapsed().as_millis() as u64,
            )
            .unwrap();
            wait()
        }
        assert!(driver.wait().unwrap().success());
    }
    if measure {
        let mut profile = qualification::profile::finish();
        profile.steps.sort_unstable();
        host_work.sort_unstable();
        println!(
            "{case} step_p95_us={} pump_p95_ns={} overdue_ms={}",
            profile.steps[(profile.steps.len() - 1) * 95 / 100],
            host_work[(host_work.len() - 1) * 95 / 100],
            server.overdue
        );
        links.report(&case);
        for (i, p) in probes.iter_mut().take(clients.len()).enumerate() {
            p.report(&case, i + 1);
        }
    }
    for (guest, _) in clients {
        if !measure && !browser {
            let replay = guest.replay.unwrap().open().unwrap();
            assert_eq!(
                replay.encode(),
                server.replay.as_ref().unwrap().open().unwrap().encode()
            );
            assert_eq!(replay.result(), game.status().winner);
        }
        assert_eq!(guest.replica.view(), Some(game.view(guest.seat).unwrap()));
        assert_eq!(
            guest.replica.view().unwrap().status.winner,
            Some(if bot { 1 } else { 0 })
        );
    }
}
#[test]
fn offline_lan_real_websockets() {
    socket_match(None, false, false);
    trial(None, false, false, 2, false, 0, 18789)
}
#[test]
#[ignore = "requires a running test relay configured with BURSEG_TEST_RELAY"]
fn relay_real_websockets() {
    let url = std::env::var("BURSEG_TEST_RELAY").unwrap();
    socket_match(Some(&url), false, false);
    socket_match(Some(&url), true, false)
}

#[test]
#[ignore = "requires a running relay, the network_guest WASM example and Chromium"]
fn chromium_crossplay() {
    socket_match(
        Some(&std::env::var("BURSEG_TEST_RELAY").unwrap()),
        false,
        true,
    )
}

#[test]
fn disconnects_before_and_after_commit_and_during_terminal_transfer() {
    let (mut assets, mut server, mut a, mut b) = ready_room();
    let mut game = server.prepare(&mut assets, 0).unwrap();
    for t in (0..=4000).step_by(20) {
        server.poll(t, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, 1, t);
        exchange(&mut server, Some(&mut game), &mut b, 2, t);
    }
    let h = *a
        .replica
        .view()
        .unwrap()
        .entities
        .keys()
        .find(|h| h.kind == UNIT)
        .unwrap();
    let mut route = 1;
    for (n, now) in [(1, 4000), (2, 4100)] {
        assert_eq!(a.order(vec![h], Intent::Move(101)).unwrap(), n);
        server
            .receive(route, &a.pop().unwrap(), now, Some(&mut game))
            .unwrap();
        if n == 2 {
            server.poll(now + 20, Some(&mut game)).unwrap();
        }
        server.disconnect(route, now + 21);
        server.poll(now + 40, Some(&mut game)).unwrap();
        route = n + 2;
        server.connect(route, now + 41).unwrap();
        a.resume(now + 41).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, route, now + 41);
        assert!(a.can_order() && a.pending.is_empty());
        assert_eq!(game.next_id(1).unwrap(), n + 1);
        assert_eq!(game.view(1).unwrap().economy.finalized, n);
    }
    a.request(0).unwrap();
    exchange(&mut server, Some(&mut game), &mut a, route, 4160);
    server.poll(4180, Some(&mut game)).unwrap();
    exchange(&mut server, Some(&mut game), &mut a, route, 4180);
    assert!(!a.can_order());
    server.disconnect(route, 4181);
    game.forfeit(0);
    game.forfeit(2);
    server.poll(4200, Some(&mut game)).unwrap();
    server.connect(5, 4201).unwrap();
    a.resume(4201).unwrap();
    exchange(&mut server, Some(&mut game), &mut a, 5, 4201);
    assert_eq!(
        server.configure(Action::Rematch, 4202),
        Err(Rejection::NotReady)
    );
    for now in [4220, 4240, 4260] {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, 5, now);
    }
    let end = recordings::finish(&mut server, &mut game, 4260, &mut [(&mut a, 5)]);
    assert_eq!(a.phase(), RESULTS);
    assert_eq!(a.replica.view(), Some(game.view(1).unwrap()));
    assert!(!a.can_order());
    a.fetch_replay().unwrap();
    exchange(&mut server, Some(&mut game), &mut a, 5, end + 10);
    assert_eq!(a.replay.as_ref().unwrap().open().unwrap().result(), Some(1));
}

#[test]
fn expired_seat_cannot_rejoin_or_stop_the_other_two() {
    let (mut assets, mut server, mut a, mut b) = ready_room();
    let mut game = server.prepare(&mut assets, 0).unwrap();
    for now in (0..=4000).step_by(20) {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, 1, now);
        exchange(&mut server, Some(&mut game), &mut b, 2, now);
    }
    server.disconnect(1, 4000);
    for now in (4020..=64000).step_by(20) {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut b, 2, now);
    }
    assert_eq!(game.status().eliminated, 2);
    assert_eq!(b.phase(), PLAY);
    assert_eq!(b.replica.view().unwrap().status, game.status().clone());
    server.connect(3, 64001).unwrap();
    a.resume(64001).unwrap();
    assert!(server
        .receive(3, &a.pop().unwrap(), 64001, Some(&mut game))
        .is_err());
    assert!(b.can_order());
    assert_eq!(server.state().bot, EMPTY);
}

/// Run in three separate containers. Only the invitation crosses the
/// read-only handoff volume. Gameplay and recovery must use the relay.
#[test]
#[ignore = "started by tools/network-compose/run.sh"]
fn isolated_wss() {
    use super::native::{GuestSocket, HostIo};
    use std::{
        fs,
        net::ToSocketAddrs,
        time::{Duration, Instant},
    };
    let role = std::env::var("PLAYER").unwrap();
    let endpoint = std::env::var("BURSEG_TEST_RELAY").unwrap();
    assert_eq!(endpoint, "wss://edge");
    for other in ["creator", "first", "second", "relay"] {
        if other != role {
            assert!(
                (other, 443).to_socket_addrs().is_err(),
                "unexpected route to {other}"
            );
        }
    }
    let mut assets = crate::test_fixtures::assets();
    for bot in [false, true] {
        if bot && role == "second" {
            break;
        }
        let clock = Instant::now();
        let poll = || {
            std::thread::sleep(Duration::from_millis(5));
            let ms = clock.elapsed().as_millis() as u64;
            assert!(ms < 35000, "{role} timed out, bot={bot}");
            ms
        };
        let invitation = format!("/invite/round-{}", u8::from(bot));
        let winner = Some(u8::from(bot));
        if role == "creator" {
            let mut server = Server::new(Compatibility::local(&assets).unwrap()).unwrap();
            let mut io = HostIo::online(&endpoint).unwrap();
            server.configure(Action::Choose(0), 0).unwrap();
            if bot {
                server.configure(Action::AddBot(1), 0).unwrap();
            }
            while io.address().is_none() {
                io.pump(&mut server, None, poll()).unwrap();
            }
            fs::write("/invite/tmp", io.address().unwrap()).unwrap();
            fs::rename("/invite/tmp", &invitation).unwrap();
            loop {
                let now = poll();
                io.pump(&mut server, None, now).unwrap();
                let pending: Vec<_> = server.pending().map(|(id, _)| id).collect();
                for id in pending {
                    server.confirm(id, true).unwrap();
                }
                if server.state().houses == [0, 1, 2] {
                    server.configure(Action::Ready(true), now).unwrap();
                    if server.state().ready == server.state().humans() {
                        server.configure(Action::Start, now).unwrap();
                        break;
                    }
                }
            }
            let mut game = server.prepare(&mut assets, poll()).unwrap();
            while server.state().phase != RESULTS {
                io.pump(&mut server, Some(&mut game), poll()).unwrap();
                if bot && game.tick() >= 15 && game.status().eliminated & 1 == 0 {
                    game.forfeit(0);
                }
            }
            assert_eq!(game.status().winner, winner);
            let end = poll() + 1200;
            while poll() < end {
                io.pump(&mut server, Some(&mut game), poll()).unwrap();
            }
        } else {
            let code = loop {
                if let Ok(s) = fs::read_to_string(&invitation) {
                    break s;
                }
                poll();
            };
            let mut guest = Client::new(&assets, role.clone(), poll()).unwrap();
            let mut socket = GuestSocket::online(&endpoint, &code, false).unwrap();
            let mut revision = None;
            let mut stage = 0;
            loop {
                let now = poll();
                socket.pump(&mut guest, now).unwrap();
                let Some(s) = &guest.state else { continue };
                if guest.seat == EMPTY {
                    continue;
                }
                if s.phase == OPEN && revision != Some(s.revision) {
                    revision = Some(s.revision);
                    if s.houses[guest.seat as usize] == EMPTY {
                        guest.choose(guest.seat).unwrap();
                    } else if s.houses == [0, 1, 2] {
                        guest.ready(true).unwrap();
                    }
                } else if guest.can_order() && guest.pending.is_empty() {
                    match stage {
                        0 => {
                            let unit = *guest
                                .replica
                                .view()
                                .unwrap()
                                .entities
                                .keys()
                                .find(|h| h.kind == UNIT)
                                .unwrap();
                            guest.order(vec![unit], Intent::Move(130)).unwrap();
                            stage += 1;
                        }
                        1 => {
                            guest.request(0).unwrap();
                            stage += 1;
                        }
                        2 if guest.observed_tick >= 3 => {
                            guest.order(vec![], Intent::Surrender).unwrap();
                            stage += 1;
                        }
                        _ => (),
                    }
                } else if guest.phase() == RESULTS {
                    assert_eq!(stage, 3);
                    assert_eq!(guest.replica.view().unwrap().status.winner, winner);
                    assert_eq!(guest.diagnostics.installations, 2);
                    assert_eq!(guest.diagnostics.rejected, 0);
                    break;
                }
            }
        }
        println!("verified isolated WSS role={role} bot={bot}");
    }
}

#[test]
fn admission_review_and_compatibility_diagnostics() {
    let assets = crate::test_fixtures::assets();
    for code in [0, 4, 10, 11] {
        let mut server = Server::new(Compatibility::local(&assets).unwrap()).unwrap();
        let mut guest = Client::new(&assets, "Guest".into(), 0).unwrap();
        let mut hello =
            protocol::Packet::parse(&guest.pop().unwrap(), protocol::Sender::Guest).unwrap();
        let protocol::Message::Hello {
            compat: expected, ..
        } = &mut hello.message
        else {
            unreachable!()
        };
        match code {
            4 => expected.rules += 1,
            10 => expected.catalog[0] ^= 1,
            11 => expected.layouts[0] ^= 1,
            _ => (),
        }
        server.connect(1, 0).unwrap();
        server
            .receive(1, &hello.encode().unwrap(), 0, None)
            .unwrap();
        exchange(&mut server, None, &mut guest, 1, 0);
        if code != 0 {
            assert_eq!(guest.error, Some((code, 0)));
            assert!(server.pending().next().is_none());
        } else {
            assert!(server.poll(15000, None).unwrap().is_empty());
            assert!(!guest.timed_out(15000));
            server.confirm(1, true).unwrap();
            exchange(&mut server, None, &mut guest, 1, 15000);
            assert_eq!(guest.seat, 1);
        }
    }
}

#[test]
fn host_and_bots_start_without_guest_installations() {
    let mut assets = crate::test_fixtures::assets();
    for count in 1..=2 {
        let mut server = Server::new(Compatibility::local(&assets).unwrap()).unwrap();
        server.configure(Action::Choose(0), 0).unwrap();
        for house in 1..=count {
            server.configure(Action::AddBot(house), 0).unwrap();
        }
        assert_eq!(server.configure(Action::Start, 0), Err(Rejection::NotReady));
        server.configure(Action::Ready(true), 0).unwrap();
        assert_eq!(
            server.configure(Action::Choose(0), 0),
            Err(Rejection::NotReady)
        );
        assert_eq!(server.state().ready_seats(), server.state().occupied);
        server.configure(Action::Start, 0).unwrap();
        let mut game = server.prepare(&mut assets, 0).unwrap();
        assert_eq!(server.state().phase, COUNTDOWN);
        for now in [3000, 3100, 3200] {
            server.poll(now, Some(&mut game)).unwrap();
        }
        assert_eq!(server.state().phase, PLAY);
        assert!(game.tick() > 0);
        for seat in 1..=count {
            assert!(game.stream(seat).is_err());
            game.view(seat).unwrap().validate().unwrap();
        }
        let mut early = game.view(0).unwrap().clone();
        for seat in 1..=count {
            game.forfeit(seat);
        }
        server.poll(3300, Some(&mut game)).unwrap();
        recordings::finish(&mut server, &mut game, 3300, &mut []);
        let final_view = game.view(0).unwrap();
        early.status.totals = final_view.status.totals.clone();
        assert_eq!(early.validate(), Err(Error::Invalid));
        let window =
            crate::campaign::match_window(&game.assets().campaign, final_view, 200).unwrap();
        let width = crate::campaign::MAP_WIDTH;
        let rows = if count == 1 {
            [13, 18, 23]
        } else {
            [10, 16, 22]
        };
        for first in rows {
            for seat in 0..=count {
                let row = first + usize::from(seat);
                assert_ne!(window[row * width + 1], 0);
            }
            if count == 1 {
                assert_eq!(window[(first + 2) * width + 1], 0);
            }
        }
    }
}

#[test]
fn confirmed_start_excludes_only_the_reviewed_unready_guest() {
    let mut assets = crate::test_fixtures::assets();
    let mut server = Server::new(Compatibility::local(&assets).unwrap()).unwrap();
    let mut guest = Client::new(&assets, "Guest".into(), 0).unwrap();
    server.configure(Action::Choose(0), 0).unwrap();
    server.connect(1, 0).unwrap();
    exchange(&mut server, None, &mut guest, 1, 0);
    server.confirm(1, true).unwrap();
    exchange(&mut server, None, &mut guest, 1, 0);
    server.configure(Action::Ready(true), 0).unwrap();
    let confirm = |s: &RoomState| Action::StartWithout {
        revision: s.revision,
        guests: s.unready_guests(),
    };
    let stale = confirm(server.state());
    assert_eq!(server.configure(stale, 0), Err(Rejection::NotReady));
    server.configure(Action::AddBot(2), 0).unwrap();
    assert_eq!(server.state().ready, 1);
    assert_eq!(server.configure(stale, 0), Err(Rejection::NotReady));
    assert_eq!(server.configure(Action::Start, 0), Err(Rejection::NotReady));
    assert_eq!(server.state().occupied, 7);
    server.configure(confirm(server.state()), 0).unwrap();
    assert_eq!(server.state().occupied, 5);
    exchange(&mut server, None, &mut guest, 1, 0);
    assert_eq!(guest.error, Some((12, 0)));
    let mut game = server.prepare(&mut assets, 0).unwrap();
    server.poll(3000, Some(&mut game)).unwrap();
    assert_eq!(server.state().phase, PLAY);
}

#[test]
fn readiness_changes_invalidate_exclusion_and_lock_guest_house() {
    let assets = crate::test_fixtures::assets();
    let compat = Compatibility::local(&assets).unwrap();
    let mut lobby = Lobby::new(1, compat.clone()).unwrap();
    lobby.join(1, &compat).unwrap();
    lobby.action(0, 2, Action::Choose(0), 0).unwrap();
    lobby.action(1, 3, Action::Choose(1), 0).unwrap();
    lobby.action(0, 4, Action::AddBot(2), 0).unwrap();
    lobby.action(0, 5, Action::Ready(true), 0).unwrap();
    let confirm = lobby.state().start_action().unwrap();
    assert_eq!(lobby.action(1, 5, confirm, 0), Err(Rejection::HostOnly));
    lobby.action(1, 5, Action::Ready(true), 0).unwrap();
    assert_eq!(
        lobby.action(1, 5, Action::Choose(1), 0),
        Err(Rejection::NotReady)
    );
    assert_eq!(lobby.action(0, 5, confirm, 0), Err(Rejection::NotReady));
    assert_eq!(lobby.state().start_action(), Some(Action::Start));
    assert_eq!(lobby.state().occupied, 7);
    lobby.action(1, 5, Action::Ready(false), 0).unwrap();
    lobby.action(1, 5, Action::Choose(1), 0).unwrap();
    assert_eq!(lobby.state().ready, 1);
    assert_eq!(
        lobby.state().start_action(),
        Some(Action::StartWithout {
            revision: 6,
            guests: 2
        })
    );
    assert_eq!(lobby.action(0, 6, confirm, 0), Err(Rejection::NotReady));
}

#[test]
fn roster_edits_preserve_ready_players_and_vacated_seats_start_unready() {
    let assets = crate::test_fixtures::assets();
    let compat = Compatibility::local(&assets).unwrap();
    let mut lobby = Lobby::new(1, compat.clone()).unwrap();
    lobby.action(0, 1, Action::Choose(0), 0).unwrap();
    lobby.action(0, 2, Action::Ready(true), 0).unwrap();
    assert_eq!(lobby.state().free(), 2);
    lobby.join(2, &compat).unwrap();
    lobby.action(1, 3, Action::Choose(1), 0).unwrap();
    lobby.action(1, 4, Action::Ready(true), 0).unwrap();
    for seat in [0, 1] {
        assert_eq!(
            lobby.action(seat, 4, Action::Choose(2), 0),
            Err(Rejection::NotReady)
        );
    }
    lobby.action(0, 4, Action::Ready(false), 0).unwrap();
    lobby.action(0, 4, Action::Choose(2), 0).unwrap();
    assert_eq!(lobby.state().ready, 2);
    lobby.action(0, 5, Action::Ready(true), 0).unwrap();
    lobby.action(0, 5, Action::AddBot(0), 0).unwrap();
    assert_eq!(lobby.state().ready_seats(), 7);
    lobby.action(0, 6, Action::RemoveBot, 0).unwrap();
    assert_eq!(lobby.state().ready, 3);
    assert_eq!(lobby.join(7, &compat), Ok(2));
    assert_eq!(lobby.state().ready, 3);
    lobby.action(2, 8, Action::Choose(0), 0).unwrap();
    lobby.action(2, 9, Action::Ready(true), 0).unwrap();
    lobby.action(1, 9, Action::Leave, 0).unwrap();
    assert_eq!(lobby.state().ready, 5);
    assert_eq!(lobby.join(10, &compat), Ok(1));
    assert_eq!(lobby.state().ready, 5);
}

#[test]
fn partial_context_orders_reach_both_players_without_guest_recordings() {
    let (mut assets, mut server, mut guest, mut observer) = ready_room();
    let mut game = server.prepare(&mut assets, 0).unwrap();
    for now in (0..=4000).step_by(20) {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut guest, 1, now);
        exchange(&mut server, Some(&mut game), &mut observer, 2, now);
    }
    let click = |view: &PlayerWorldView| {
        let (&h, e) = view
            .entities
            .iter()
            .find(|(h, e)| h.kind == UNIT && e.owner == view.house())
            .unwrap();
        let p = e.pose.as_ref().unwrap();
        let c = crate::world::geometry::Position { x: p.x, y: p.y }
            .cell()
            .unwrap();
        (
            vec![
                h,
                Handle {
                    kind: UNIT,
                    serial: u32::MAX,
                },
            ],
            Intent::Click(c.index() as u16, Some(h)),
        )
    };
    let (subjects, intent) = click(game.view(0).unwrap());
    game.submit(
        0,
        orders::Order {
            match_id: game.view(0).unwrap().identity.match_id,
            id: 1,
            subjects,
            intent,
        },
    )
    .unwrap();
    let (ids, action) = click(guest.replica.view().unwrap());
    guest.cues.clear();
    observer.cues.clear();
    guest.order(ids, action).unwrap();
    exchange(&mut server, Some(&mut game), &mut guest, 1, 4000);
    server.poll(4020, Some(&mut game)).unwrap();
    exchange(&mut server, Some(&mut game), &mut guest, 1, 4020);
    exchange(&mut server, Some(&mut game), &mut observer, 2, 4020);
    for results in [&mut guest.results, &mut server.results] {
        assert_eq!(
            results
                .drain()
                .filter_map(|r| r.partial())
                .collect::<Vec<_>>(),
            [(1, 2)]
        );
    }
    assert!(!guest.cues.is_empty());
    assert_eq!(server.cues, guest.cues);
    assert!(observer.cues.is_empty());
    assert!(guest.replay.is_none() && observer.replay.is_none());
    assert!(server.replay.is_none());
}

#[test]
fn refresh_synchronizes_terrain_and_clears_readiness() {
    let assets = crate::test_fixtures::assets();
    let compat = Compatibility::local(&assets).unwrap();
    let mut server = Server::new(compat.clone()).unwrap();
    let mut guest = Client::new(&assets, "Guest".into(), 0).unwrap();
    server.configure(Action::Choose(0), 0).unwrap();
    server.configure(Action::Ready(true), 0).unwrap();
    server.connect(1, 0).unwrap();
    exchange(&mut server, None, &mut guest, 1, 0);
    server.confirm(1, true).unwrap();
    exchange(&mut server, None, &mut guest, 1, 0);
    assert_eq!(server.state().ready, 1);
    guest.choose(1).unwrap();
    exchange(&mut server, None, &mut guest, 1, 0);
    guest.ready(true).unwrap();
    exchange(&mut server, None, &mut guest, 1, 0);
    assert_eq!(server.state().ready, 3);
    for _ in 0..32 {
        let before = server.state().clone();
        server.configure(Action::RefreshMap, 0).unwrap();
        exchange(&mut server, None, &mut guest, 1, 0);
        let after = server.state();
        assert_ne!(before.map_id, after.map_id);
        assert_ne!(before.setup_digest(&compat), after.setup_digest(&compat));
        assert_eq!(after.ready, 0);
        assert_eq!(after.houses, before.houses);
        assert_eq!(guest.state.as_ref(), Some(after));
    }
}
