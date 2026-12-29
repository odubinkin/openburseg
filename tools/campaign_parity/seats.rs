//! Disposable observer for the pinned and candidate builds.
#[test]
fn paired_seats() {
    use crate::save::Save;
    use orders::{Admission, Intent, Order as Cmd};
    use protocol::{Message, Packet, Sender};
    let root = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    let mut assets = crate::test_fixtures::assets();
    let two = std::env::var_os("PAIR_ONLY").is_some();
    let houses = [0, 1, if two { EMPTY } else { 2 }];
    let count = if two { 2 } else { 3 };
    let mut wire = Vec::new();
    let mut record_wire = |bytes: &[u8]| {
        wire.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        wire.extend_from_slice(bytes);
    };
    let mut host =
        Authority::prepare(&mut assets, 4, room(houses, EMPTY), [1; 32], [2; 3]).unwrap();
    let mut replicas: [WorldReplica; 3] = Default::default();
    let packet = |message, sender| {
        let bytes = Packet {
            room: 4,
            match_id: 8,
            message,
        }
        .encode()
        .unwrap();
        (Packet::parse(&bytes, sender).unwrap().message, bytes)
    };
    host.go();
    for tick in 0..=150u64 {
        let mut commands = Vec::new();
        if matches!(tick, 1 | 2 | 76) {
            for seat in 0..count {
                let v = host.view(seat).unwrap();
                let subject = if tick == 2 {
                    Handle {
                        kind: UNIT,
                        serial: 400,
                    }
                } else {
                    v.entities
                        .iter()
                        .filter(|(h, e)| h.kind == UNIT && e.owner == v.house())
                        .map(|(&h, _)| h)
                        .min_by_key(|&h| host.fixture_actor(seat, h))
                        .unwrap()
                };
                let order = Cmd {
                    match_id: 8,
                    id: tick.min(3),
                    subjects: vec![subject],
                    intent: if tick == 76 {
                        Intent::Stop
                    } else {
                        Intent::Move(20 * 64 + 20)
                    },
                };
                let (Message::Submit { order }, bytes) =
                    packet(Message::Submit { order }, Sender::Guest)
                else {
                    panic!()
                };
                record_wire(&bytes);
                assert_eq!(host.submit(seat, order.clone()).unwrap(), Admission::Queued);
                assert_eq!(
                    host.submit(seat, order.clone()).unwrap(),
                    Admission::Pending
                );
                commands.push(order);
            }
        }
        let outputs = if tick == 0 {
            Default::default()
        } else {
            host.step(tick * 20).unwrap()
        };
        assert_eq!(host.tick(), tick);
        let mut truth = Vec::new();
        let sim = host.fixture_simulation();
        sim.write(&mut truth);
        truth.extend(format!("{:?} {:?}", sim.random(), sim.world().skirmish).as_bytes());
        std::fs::write(root.join(format!("{tick:03}-host")), truth).unwrap();
        for (i, guest) in replicas.iter_mut().take(count as usize).enumerate() {
            let seat = i as u8;
            let out = &outputs[i];
            let record = |name: &str, data: &[u8]| {
                std::fs::write(root.join(format!("{tick:03}-{seat}-{name}")), data).unwrap()
            };
            assert_eq!(out.receipts.len(), usize::from(!commands.is_empty()));
            if let Some(r) = out.receipts.first() {
                let (Message::Result { receipt }, bytes) =
                    packet(Message::Result { receipt: r.clone() }, Sender::Host)
                else {
                    panic!()
                };
                record_wire(&bytes);
                assert_eq!(&receipt, r);
                assert_eq!(receipt.accepted, tick != 2);
                assert_eq!(
                    host.submit(seat, commands[i].clone()).unwrap(),
                    Admission::Cached(receipt.clone())
                );
                record("accepted", &[u8::from(receipt.accepted)]);
                record("receipt", format!("{receipt:?}").as_bytes());
            }
            assert!(!out.refresh);
            let mut cues = Vec::new();
            if let Some(batch) = &out.batch {
                let bytes = batch.encode();
                record_wire(&bytes);
                let delta = Batch::parse(&bytes).unwrap();
                cues = guest.apply(&delta).unwrap();
                assert!(guest.apply(&delta).unwrap().is_empty());
                assert_eq!(guest.view(), Some(host.view(seat).unwrap()));
            }
            if tick == 0 || tick == 75 {
                let cut = host.stream(seat).unwrap().cut(tick + 1, tick * 20).unwrap();
                record_wire(&cut.encode().unwrap().1);
                guest.install(deliver(&cut)).unwrap();
                guest
                    .caught_up(cut.view.identity.stream, cut.seq, tick)
                    .unwrap();
                assert_eq!(guest.view(), Some(host.view(seat).unwrap()));
            }
            record("cues", format!("{:?} {cues:?}", out.cues).as_bytes());
            let view = host.view(seat).unwrap();
            record("view", &view.digest(0, tick).unwrap());
            record("replica", &guest.view().unwrap().digest(0, tick).unwrap());
            let handles: Vec<_> = view
                .entities
                .keys()
                .map(|&h| (h, host.fixture_actor(seat, h)))
                .collect();
            record("handles", format!("{handles:?}").as_bytes());
            let mut markers: Vec<_> = view
                .entities
                .iter()
                .map(|(&h, e)| (host.fixture_actor(seat, h), e))
                .collect();
            markers.sort_by_key(|p| p.0);
            record("markers", format!("{markers:?}").as_bytes());
        }
    }
    std::fs::write(root.join("wire"), wire).unwrap();
}
