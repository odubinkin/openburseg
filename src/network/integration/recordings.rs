//! Results-only replay delivery and spectator independence.
use super::*;

pub(super) fn check_download(server: &mut Server, game: &mut Authority, a: &mut Client, end: u64) {
    assert!(a.replay.is_none());
    a.fetch_replay().unwrap();
    exchange(server, Some(game), a, 3, end);
    let bytes = a.replay.as_ref().unwrap().open().unwrap().encode();
    assert_eq!(
        bytes,
        server.replay.as_ref().unwrap().open().unwrap().encode()
    );
    a.fetch_replay().unwrap();
    assert!(a.pop().is_none());
    assert!(Replay::parse(&bytes[..bytes.len() - 1]).is_err());
    let replay = Replay::parse(&bytes).unwrap();
    let summary = Replay::summary(&bytes[..128]).unwrap();
    assert_eq!(
        summary.houses,
        replay
            .player()
            .unwrap()
            .view()
            .settings
            .houses
            .iter()
            .copied()
            .filter(|&h| h != EMPTY)
            .collect::<Vec<_>>()
    );
    assert!(Replay::summary(&bytes[..20]).is_err());
    assert_eq!(replay.result(), Some(1));
    let mut player = replay.player().unwrap();
    assert!(player.view().status.winner.is_none());
    for house in 0..3 {
        assert!(player.view().entities.values().any(|e| e.owner == house));
    }
    assert!(game.view(1).unwrap().cells.len() < player.view().cells.len());
    player.advance(replay.end()).unwrap();
    assert_eq!(player.view().status, a.replica.view().unwrap().status);
    assert_eq!(player.view().cells.len(), 4096);
    assert!(player.view().cells.values().all(|c| c.visible));
    player.seek(0).unwrap();
    assert!(player.view().status.winner.is_none());
    assert!(player.advance(replay.end() + 1).is_err());
    let disk = a.replay.as_ref().unwrap().open().unwrap();
    assert_eq!(
        replay.seek(game.tick()).unwrap().view(),
        disk.seek(game.tick()).unwrap().view()
    );
}

#[test]
fn recorder_keeps_following_survivors_after_host_defeat() {
    let (mut assets, mut server, mut a, mut b) = ready_room();
    let mut game = server.prepare(&mut assets, 0).unwrap();
    for t in (0..=4060).step_by(20) {
        if t == 4000 {
            game.forfeit(0)
        }
        if t == 4060 {
            game.forfeit(2)
        }
        server.poll(t, Some(&mut game)).unwrap();
        exchange(&mut server, Some(&mut game), &mut a, 1, t);
        exchange(&mut server, Some(&mut game), &mut b, 2, t);
        if t == 4020 {
            assert!(game.view(0).unwrap().defeated());
            assert!(server.replay.is_none());
            assert_eq!(a.fetch_replay(), Err(Error::Unavailable));
        }
    }
    let end = finish(
        &mut server,
        &mut game,
        4060,
        &mut [(&mut a, 1), (&mut b, 2)],
    );
    let archive = server.replay.as_ref().unwrap();
    let replay = archive.open().unwrap();
    assert_eq!(replay.result(), Some(1));
    assert_eq!(replay.end(), game.tick());
    let mut player = replay.player().unwrap();
    player.seek(replay.end()).unwrap();
    assert!(player.view().cells.values().all(|t| t.visible));
    assert_eq!(player.view().status, *game.status());
    for house in 0..3 {
        for kind in [UNIT, BUILDING] {
            assert_eq!(
                player
                    .view()
                    .entities
                    .iter()
                    .any(|(id, e)| id.kind == kind && e.owner == house),
                house != 0
            );
        }
    }
    b.fetch_replay().unwrap();
    exchange(&mut server, Some(&mut game), &mut b, 2, end + 20);
    assert_eq!(
        b.replay.as_ref().unwrap().open().unwrap().encode(),
        replay.encode()
    );
    server.configure(Action::Rematch, end + 40).unwrap();
    exchange(&mut server, None, &mut b, 2, end + 40);
    assert!(server.replay.is_none() && b.replay.is_none());
}

pub(super) fn finish(
    server: &mut Server,
    game: &mut Authority,
    start: u64,
    guests: &mut [(&mut Client, u64)],
) -> u64 {
    for now in (start + 20..=start + 20000).step_by(20) {
        assert!(server.replay.is_none());
        assert!(game.status().ending.is_some());
        assert!(game.status().winner.is_none());
        server.poll(now, Some(game)).unwrap();
        for (guest, id) in guests.iter_mut() {
            exchange(server, Some(game), guest, *id, now);
            assert!(!guest.can_order());
            assert_eq!(guest.replica.view().unwrap().status, *game.status());
        }
        if server.state().phase == RESULTS {
            return now;
        }
    }
    panic!("ceremony failed to finish")
}
