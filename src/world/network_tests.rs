//! Authored observations exercise the same wire bytes and renderer as guests.
use super::*;
use crate::{
    mission::{Heading, HealthRatio, StructureSpawn, UnitSpawn},
    network::*,
    presentation::live::{network::LocalView, MissionFrames},
};

fn fixture() -> (GameAssets, World) {
    let assets = crate::test_fixtures::assets();
    let mut setup = vec![];
    for (owner, x) in [
        (House::Atreides, 24),
        (House::Ordos, 26),
        (House::Harkonnen, 50),
    ] {
        setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(9).unwrap(),
            heading: Heading::from_byte(0),
            health: HealthRatio::from_raw(256),
            cell: Cell { x, y: 24 },
            order: Order::Guard,
        }));
    }
    setup.push(Setup::Structure(StructureSpawn {
        owner: House::Atreides,
        kind: BuildingKind::from_id(8).unwrap(),
        cell: Cell { x: 22, y: 21 },
        mode: StructureMode::Direct,
    }));
    let mission = crate::test_fixtures::mission(House::Atreides, 5, setup);
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    (assets, world)
}
fn projection(assets: &GameAssets, world: &World, seat: u8) -> Projection {
    Projection::new(
        Identity {
            room: 5,
            match_id: 1 << 45,
            seat,
            stream: (1 << 44) + u64::from(seat),
            setup: [42; 32],
        },
        Settings {
            schema: SCHEMA,
            rules: RULES,
            preset: 1,
            houses: [1, 0, 2],
            bot: EMPTY,
            fast: false,
        },
        world,
        assets,
    )
    .unwrap()
}
fn deliver(s: &Snapshot) -> Snapshot {
    let (manifest, bytes) = s.encode().unwrap();
    let mut t = Transfer::begin(manifest, &s.view.identity, 100).unwrap();
    for (i, p) in bytes.chunks(CHUNK).enumerate().rev() {
        for _ in 0..2 {
            t.chunk(s.id, i as u16, p, 101).unwrap()
        }
    }
    t.finish(s.id, 102).unwrap()
}
fn running() -> Status {
    Status {
        eliminated: 0,
        winner: None,
    }
}

#[test]
fn two_renderers_blind_refresh_and_revoked_contacts() {
    let (assets, mut world) = fixture();
    let mut a = projection(&assets, &world, 0);
    let mut b = projection(&assets, &world, 1);
    let mut stream = Stream::new(a.view()).unwrap();
    let mut distant = Stream::new(b.view()).unwrap();
    let mut guest = WorldReplica::default();
    let snapshot = stream.cut(1, 0).unwrap();
    guest.install(deliver(&snapshot)).unwrap();
    guest.caught_up(a.view().identity.stream, 0, 0).unwrap();
    let handle = |p: &Projection, owner| {
        p.view()
            .entities
            .iter()
            .find_map(|(&id, e)| (id.kind == UNIT && e.owner == owner).then_some(id))
    };
    let enemy = handle(&a, 2).unwrap();
    let own = handle(&a, 1).unwrap();
    let building = *a
        .view()
        .entities
        .keys()
        .find(|id| id.kind == BUILDING)
        .unwrap();
    let local = LocalView {
        origin: (20, 20),
        selection: vec![building, own, enemy],
        cursor: Some(Cell { x: 25, y: 25 }),
        placement: Some((2, 2)),
    };
    assert_eq!(handle(&b, 2), None);
    let hidden = Cell { x: 26, y: 24 };
    for tick in 1..=10 {
        world.impact_cues.clear();
        let u = &mut world.units[0];
        u.motion.primary.current = Heading::from_byte(tick as u8 * 8);
        u.location = UnitLocation::Deployed(Position {
            x: 24 * 256 + 128 + tick as i32 * 5,
            y: 24 * 256 + 128,
        });
        u.spice.load = tick as u8;
        world.houses[1].technology |= 1 << 18;
        world.houses[1].power_produced = 500;
        world.buildings[0].construction.production = Some(construction::ProductionOrder {
            product: construction::Product::Field(FieldKind::from_id(9).unwrap()),
            unit: None,
            structure: None,
            dependency_managed: false,
            remaining: 10 - tick as u16,
            completion_observed: false,
            pickup_dispatched: false,
            fraction: 3,
            paid: 20,
            paused: false,
        });
        match tick {
            2 => world.impact_cues.push(combat::ImpactCue {
                effect: 2,
                position: Position::center(hidden),
                owner: House::Ordos,
                duration: Some(2),
            }),
            3 => {
                world.units[1].location =
                    UnitLocation::Deployed(Position::center(Cell { x: 35, y: 24 }))
            }
            5 => world.units[1].location = UnitLocation::Deployed(Position::center(hidden)),
            7 => world.units[1].health = 0,
            8 => world.units[1].location = UnitLocation::Released(Position::center(hidden)),
            _ => (),
        }
        let cues = a.observe(&world, &assets, tick, running()).unwrap();
        assert!(b
            .observe(&world, &assets, tick, running())
            .unwrap()
            .is_empty());
        assert!(distant.observe(b.view(), &[], tick * 20).unwrap().is_none());
        let batch = stream
            .observe(a.view(), &cues, tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
            .unwrap();
        let batch = Batch::parse(&batch.encode()).unwrap();
        assert_eq!(guest.apply(&batch).unwrap(), cues);
        assert!(guest.apply(&batch).unwrap().is_empty());
        let fresh = deliver(&stream.cut(tick + 1, tick * 20).unwrap());
        assert_eq!(guest.view(), Some(a.view()));
        assert_eq!(&fresh.view, a.view());
        let direct = MissionFrames::seat_frame(&assets.battlefield, a.view(), &local, tick + 2);
        let remote =
            MissionFrames::seat_frame(&assets.battlefield, guest.view().unwrap(), &local, tick + 2);
        assert_eq!(direct, remote);
        assert!(!remote.radar.is_empty());
        assert!(remote.facility.unwrap().production.is_some());
        if tick >= 3 {
            assert!(a.resolve(enemy).is_none());
            assert!(!remote.selected.contains(&enemy))
        }
        if tick == 5 {
            assert_ne!(handle(&a, 2).unwrap(), enemy)
        }
    }
    assert_eq!(distant.sequence(), 0);
}

#[test]
fn idle_then_atomic_cutover_and_missing_tail() {
    let (assets, world) = fixture();
    let mut v = projection(&assets, &world, 1).view().clone();
    let mut stream = Stream::new(&v).unwrap();
    for tick in 1..=500 {
        v.tick = tick;
        assert_eq!(stream.observe(&v, &[], tick * 20).unwrap(), None)
    }
    let cut = stream.cut(7, 10000).unwrap();
    assert_eq!(cut.seq, 0);
    let mut guest = WorldReplica::default();
    guest.install(deliver(&cut)).unwrap();
    for tick in 501..=503 {
        v.tick = tick;
        v.economy.credits += 1;
        stream.observe(&v, &[], tick * 20).unwrap();
        stream.seal(tick * 20).unwrap();
    }
    let tail = stream.tail(0, 10100).unwrap();
    assert_eq!(tail.len(), 3);
    guest.apply(&tail[0]).unwrap();
    let saved = guest.view().cloned();
    assert_eq!(guest.apply(&tail[2]), Err(crate::network::Error::Gap));
    assert_eq!(guest.view(), saved.as_ref());
    let mut malformed = tail[1].encode();
    malformed.extend([0; 10]);
    assert!(guest.apply(&Batch::parse(&malformed).unwrap()).is_err());
    assert_eq!(guest.view(), saved.as_ref());
    for b in &tail {
        guest.apply(b).unwrap();
    }
    guest.caught_up(v.identity.stream, 3, 503).unwrap();
    assert_eq!(guest.view(), Some(&v));
    assert!(guest.can_order());
    let mut conflict = tail[2].encode();
    *conflict.last_mut().unwrap() ^= 1;
    assert_eq!(
        guest.apply(&Batch::parse(&conflict).unwrap()),
        Err(crate::network::Error::Conflict)
    );
    assert!(!guest.can_order());
    assert!(stream.tail(0, 41000).is_err());
    guest
        .install(deliver(&stream.cut(8, 41000).unwrap()))
        .unwrap();
    assert!(guest.apply(&tail[0]).unwrap().is_empty());
    assert_eq!(guest.view(), Some(&v));
}

#[test]
fn snapshot_integrity_limits_and_timeouts() {
    let (assets, world) = fixture();
    let mut v = projection(&assets, &world, 0).view().clone();
    for i in 0..4096 {
        v.cells.insert(
            i,
            Terrain {
                ground: i,
                overlay: 0,
                visible: true,
            },
        );
    }
    for i in 100..350 {
        let e = v.entities.values().next().unwrap().clone();
        v.entities.insert(
            Handle {
                kind: UNIT,
                serial: i,
            },
            e,
        );
    }
    let s = Snapshot::new(55, 123, v).unwrap();
    assert_eq!(deliver(&s), s);
    let (m, mut bytes) = s.encode().unwrap();
    assert!(m.chunks > 1);
    let begin = || Transfer::begin(m.clone(), &s.view.identity, 0).unwrap();
    let mut t = begin();
    assert!(t.chunk(56, 0, &bytes[..CHUNK], 0).is_err());
    assert!(t.chunk(55, 0, &bytes[..CHUNK], 15000).is_err());
    t.chunk(55, 0, &bytes[..CHUNK], 1).unwrap();
    bytes[2] ^= 1;
    assert!(t.chunk(55, 0, &bytes[..CHUNK], 2).is_err());
    assert!(t.finish(55, 3).is_err());
    let mut t = begin();
    for (i, p) in bytes.chunks(CHUNK).enumerate() {
        t.chunk(55, i as u16, p, 1).unwrap()
    }
    assert_eq!(t.finish(55, 2), Err(crate::network::Error::Digest));
}
