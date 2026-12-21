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
#[test]
fn session_lifecycle_independent_refresh_resume_and_replay() {
    let mut assets = crate::test_fixtures::assets();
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
    let mut game = server.prepare(&mut assets, 0).unwrap();
    for now in (0..=4000).step_by(20) {
        server.poll(now, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, 1, now);
        exchange(&mut server, Some(&mut game), &mut b, 2, now);
    }
    assert!(a.can_order() && b.can_order());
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
    assert!(a.can_order());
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
    assert_eq!(a.phase(), RESULTS);
    assert_eq!(a.replica.view(), Some(game.view(1).unwrap()));
    let bytes = a.replay.unwrap().encode();
    assert!(Replay::parse(&bytes[..bytes.len() - 1]).is_err());
    let replay = Replay::parse(&bytes).unwrap();
    assert_eq!(replay.result(), Some(1));
    assert_eq!(replay.seek(game.tick()).unwrap().view(), a.replica.view());
}

fn socket_match(endpoint: Option<&str>, bot: bool, browser: bool) {
    use super::native::{GuestSocket, HostIo};
    use std::time::{Duration, Instant};
    let mut assets = crate::test_fixtures::assets();
    let mut server = Server::new(Compatibility::local(&assets).unwrap()).unwrap();
    let mut io = if let Some(url) = endpoint {
        HostIo::online(url).unwrap()
    } else {
        HostIo::lan("127.0.0.1:0".parse().unwrap()).unwrap()
    };
    let clock = Instant::now();
    let wait = || {
        assert!(clock.elapsed() < Duration::from_secs(if browser { 45 } else { 15 }));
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
    for seat in if bot {
        2..3
    } else if browser {
        1..2
    } else {
        1..3
    } {
        let client = Client::new(&assets, format!("guest{seat}"), 0).unwrap();
        let socket = if let Some(url) = endpoint {
            GuestSocket::online(url, &address, false).unwrap()
        } else {
            GuestSocket::lan(address.parse().unwrap()).unwrap()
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
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        write!(
            driver.stdin.take().unwrap(),
            "{}\n{}",
            endpoint.unwrap(),
            address
        )
        .unwrap();
        while server.state().houses[2] != 2 {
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
    loop {
        let now = clock.elapsed().as_millis() as u64;
        io.pump(&mut server, Some(&mut game), now).unwrap();
        for (guest, socket) in &mut clients {
            socket.pump(guest, now).unwrap()
        }
        if !sent && clients.iter().all(|(g, _)| g.can_order()) {
            for (g, _) in &mut clients {
                g.order(vec![], Intent::Surrender).unwrap();
            }
            if bot {
                game.forfeit(0)
            }
            sent = true;
        }
        if clients.iter().all(|(g, _)| g.phase() == RESULTS) {
            break;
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
    for (guest, _) in clients {
        assert_eq!(guest.replica.view(), Some(game.view(guest.seat).unwrap()));
        assert_eq!(
            guest.replay.unwrap().result(),
            Some(if bot { 1 } else { 0 })
        );
    }
}
#[test]
fn offline_lan_real_websockets() {
    socket_match(None, false, false)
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
