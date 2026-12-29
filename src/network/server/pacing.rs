//! Exercise the real polling and acknowledgement paths with a virtual clock.
use super::*;
use crate::network::integration::{exchange, ready_room};

fn pace(size: usize, hz: u64, burst: u64, blocked: u64) -> Option<u64> {
    let (mut assets, mut host, _, _) = ready_room();
    let mut game = host.prepare(&mut assets, 0).unwrap();
    for id in 1..=2 {
        while host.pop(id).is_some() {}
    }
    let t = host.peers.get_mut(&1).unwrap().transfer.as_mut().unwrap();
    t.bytes = vec![7; size];
    t.manifest.length = size as u32;
    t.manifest.chunks = size.div_ceil(CHUNK) as u16;
    let id = t.manifest.id;
    let mut rx = Transfer::begin(t.manifest.clone(), &t.manifest.identity, 0).unwrap();
    let mut chunks = 0;
    for poll in 0..=15 * hz {
        let now = poll * 1000 / hz;
        for peer in host.peers.values_mut() {
            peer.seen = now
        }
        if poll < blocked {
            host.peers
                .get_mut(&1)
                .unwrap()
                .out
                .push(vec![0; CHUNK * 2])
                .unwrap();
        }
        for _ in 0..burst {
            host.poll(now, Some(&mut game)).unwrap();
            if now == 15000 {
                assert_eq!(host.peers[&1].retries, 1);
                assert_eq!(rx.chunk(id, 0, &[], now), Err(Error::Timeout));
                return None;
            }
            if poll < blocked {
                break;
            }
            let mut sent = false;
            while let Some(b) = host.pop(1) {
                match Packet::parse(&b, Sender::Host).unwrap().message {
                    Message::Chunk { id, index, bytes } => {
                        assert!(!sent);
                        sent = true;
                        assert_eq!(index, chunks);
                        rx.chunk(id, index, &bytes, now).unwrap();
                        chunks += 1;
                    }
                    Message::End { id: end } => {
                        assert!(!sent);
                        assert_eq!(end, id);
                        assert_eq!(usize::from(chunks), size.div_ceil(CHUNK));
                        return Some(now);
                    }
                    Message::Ping { .. } => (),
                    _ => panic!("unexpected transfer packet"),
                }
            }
        }
        if poll < blocked {
            while host.pop(1).is_some() {}
        }
        while host.pop(2).is_some() {}
    }
    unreachable!()
}
#[test]
fn polling_and_blocked_output() {
    for size in [CHUNK, CHUNK + 1, MAX_STATE] {
        for hz in [8, 10, 30, 60] {
            let ms = size.div_ceil(CHUNK) as u64 * 1000 / hz;
            assert_eq!(pace(size, hz, 1, 0), (ms < 15000).then_some(ms));
        }
    }
    assert_eq!(pace(MAX_STATE, 10, 1, 21), Some(14900));
    assert_eq!(pace(MAX_STATE, 10, 1, 22), None);
    // Two eligible calls per interval only in this experiment.
    assert_eq!(pace(MAX_STATE, 8, 2, 0), Some(8000));
}
#[test]
fn superseded_install_cannot_unlock_play() {
    let (mut assets, mut host, mut a, mut b) = ready_room();
    let mut game = host.prepare(&mut assets, 0).unwrap();
    for now in (0..=4000).step_by(20) {
        host.poll(now, Some(&mut game)).unwrap();
        exchange(&mut host, Some(&mut game), &mut a, 1, now);
        exchange(&mut host, Some(&mut game), &mut b, 2, now);
    }
    a.request(0).unwrap();
    exchange(&mut host, Some(&mut game), &mut a, 1, 4000);
    let mut delayed = None;
    for now in (4020..=19000).step_by(20) {
        if now == 5000 {
            let h = *b
                .replica
                .view()
                .unwrap()
                .entities
                .keys()
                .find(|h| h.kind == UNIT)
                .unwrap();
            b.order(vec![h], Intent::Guard).unwrap();
        }
        host.poll(now, Some(&mut game)).unwrap();
        exchange(&mut host, Some(&mut game), &mut b, 2, now);
        while let Some(bytes) = host.pop(1) {
            a.receive(&bytes, now).unwrap();
        }
        while let Some(bytes) = a.pop() {
            if matches!(
                Packet::parse(&bytes, Sender::Guest).unwrap().message,
                Message::Installed { .. }
            ) {
                assert!(delayed.replace(bytes).is_none());
            } else {
                host.receive(1, &bytes, now, Some(&mut game)).unwrap();
            }
        }
        assert!(!a.can_order() && b.can_order());
    }
    assert_eq!(host.peers[&1].retries, 1);
    assert!(game.receipt(2, 1).unwrap().is_some() && b.pending.is_empty());
    host.receive(1, &delayed.unwrap(), 19000, Some(&mut game))
        .unwrap();
    assert!(host.peers[&1].transfer.is_some() && !a.can_order());
    for now in (19020..=19200).step_by(20) {
        host.poll(now, Some(&mut game)).unwrap();
        exchange(&mut host, Some(&mut game), &mut a, 1, now);
        exchange(&mut host, Some(&mut game), &mut b, 2, now);
    }
    assert!(a.can_order() && a.cues.is_empty());
}

#[test]
fn recovery_cues_are_silent_even_after_duplicate_delivery() {
    let (mut assets, mut host, mut guest, mut sibling) = ready_room();
    let mut game = host.prepare(&mut assets, 0).unwrap();
    for now in (0..=4000).step_by(20) {
        host.poll(now, Some(&mut game)).unwrap();
        exchange(&mut host, Some(&mut game), &mut guest, 1, now);
        exchange(&mut host, Some(&mut game), &mut sibling, 2, now);
    }
    guest.cues.clear();
    guest.request(0).unwrap();
    exchange(&mut host, Some(&mut game), &mut guest, 1, 4000);
    let mut v = game.view(1).unwrap().clone();
    v.tick += 1;
    let cue = Cue::Impact {
        effect: 1,
        cell: *v.cells.keys().next().unwrap(),
    };
    let batch = game
        .stream(1)
        .unwrap()
        .observe(&v, &[cue], 4001)
        .unwrap()
        .unwrap();
    let duplicate = Packet {
        room: host.room,
        match_id: host.state().match_id,
        message: Message::Events {
            batch: batch.clone(),
        },
    }
    .encode()
    .unwrap();
    for now in [4002, 4003] {
        host.poll(now, Some(&mut game)).unwrap();
        exchange(&mut host, Some(&mut game), &mut guest, 1, now);
    }
    assert_eq!(guest.replica.sequence(), batch.seq);
    assert!(guest.can_order() && guest.cues.is_empty());
    guest.receive(&duplicate, 4004).unwrap();
    assert!(guest.cues.is_empty());
}
