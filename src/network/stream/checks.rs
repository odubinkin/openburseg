use super::*;
use crate::network::{
    integration::ready_room,
    protocol::{Message, Packet, Sender},
};

fn view() -> PlayerWorldView {
    let (mut assets, mut server, _, _) = ready_room();
    let game = server.prepare(&mut assets, 0).unwrap();
    game.view(1).unwrap().clone()
}

#[test]
fn generated_lengths_and_oversize_gap() {
    let mut s = Stream::new(&view()).unwrap();
    for n in (1..65435).step_by(791).chain([65435, 65436, 65437]) {
        let previous = s.sequence();
        let batch = Batch {
            identity: s.last.identity.clone(),
            previous,
            seq: previous + 1,
            tick: s.last.tick,
            events: (0..n).map(|i| i as u8).collect(),
        };
        assert_eq!(batch.encode().len(), batch.encoded_len());
        let packet = Packet {
            room: batch.identity.room,
            match_id: batch.identity.match_id,
            message: Message::Events {
                batch: batch.clone(),
            },
        };
        s.pending = batch.events.clone();
        if n == 65437 {
            assert_eq!(packet.encode(), Err(Error::Limit));
            assert_eq!(s.seal(0), Err(Error::Limit));
            assert_eq!(s.used, 0);
            assert_eq!(s.sequence(), previous + 1);
            assert_eq!(s.tail(previous, 0), Err(Error::Gap));
            let cut = s.cut(42, 1).unwrap();
            assert_eq!(cut.seq, previous + 1);
            assert_eq!(cut.view, s.last);
        } else {
            let bytes = packet.encode().unwrap();
            assert_eq!(bytes.len(), batch.packet_len());
            assert!(Packet::parse(&bytes, Sender::Host).unwrap() == packet);
            let used = s.used;
            assert_eq!(s.seal(0).unwrap(), Some(batch.clone()));
            assert_eq!(s.used, used + batch.encode().len());
        }
    }
}

#[test]
fn late_failure_does_not_commit_removal_or_emit_cues() {
    let mut v = view();
    let mut stream = Stream::new(&v).unwrap();
    let mut replica = WorldReplica::default();
    replica.install(stream.cut(1, 0).unwrap()).unwrap();
    replica.caught_up(v.identity.stream, 0, v.tick).unwrap();
    let old = v.clone();
    let h = *v.entities.keys().find(|h| h.kind == UNIT).unwrap();
    v.entities.remove(&h);
    v.tick += 1;
    let cues = [Cue::Effect(1), Cue::Shake(16)];
    let batch = stream.observe(&v, &cues, 20).unwrap().unwrap();
    let mut broken = batch.clone();
    broken.events.push(0);
    let mut output = vec![Cue::Effect(2)];
    let result = replica.apply(&broken).map(|extra| output.extend(extra));
    assert!(result.is_err());
    assert_eq!(replica.sequence(), 0);
    assert_eq!(replica.view(), Some(&old));
    assert_eq!(output, [Cue::Effect(2)]);
    assert!(!replica.can_order());
    replica.caught_up(v.identity.stream, 0, old.tick).unwrap();
    assert_eq!(replica.apply(&batch).unwrap(), cues);
    assert_eq!(replica.view(), Some(&v));
    assert!(replica.apply(&batch).unwrap().is_empty());
    assert_eq!(replica.view(), Some(&v));
}

#[test]
#[ignore = "release timing comparison of retained history sizing"]
fn sizing_cost() {
    use std::{hint::black_box, time::Instant};
    let mut s = Stream::new(&view()).unwrap();
    for i in 1..=512 {
        s.pending = vec![i as u8; 1 + i * 5];
        s.seal(0).unwrap();
    }
    for _ in 0..5 {
        let tail = s.retained(0, 0).unwrap();
        let measure = |length: fn(&Batch) -> usize| {
            let start = Instant::now();
            let mut bytes = 0;
            for _ in 0..100 {
                bytes += tail.clone().map(|b| length(black_box(b))).sum::<usize>();
            }
            (bytes, start.elapsed().as_micros())
        };
        let (before, old) = measure(|b| black_box(b.encode()).len() + GAME_HEADER);
        let (after, new) = measure(Batch::packet_len);
        assert_eq!(before, after);
        println!("512 batches x100 encode_us={old} length_us={new}");
    }
}
