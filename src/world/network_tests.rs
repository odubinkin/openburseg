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
            preset: 3,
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
            product: construction::Product::Structure(BuildingKind::from_id(9).unwrap()),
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
                spice: false,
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

use super::skirmish::Host;
use crate::network::lobby::*;

fn compatibility() -> Compatibility {
    Compatibility {
        protocol: 1,
        schema: 1,
        rules: 1,
        catalog: [1; 32],
        layouts: [2; 32],
    }
}
fn room(houses: [u8; 3], bot: u8) -> RoomState {
    let occupied = if houses[2] == EMPTY { 3 } else { 7 };
    RoomState {
        match_id: 8,
        revision: 1,
        phase: LOADING,
        occupied,
        houses,
        bot,
        credits: 2000,
        fast: false,
        rotation: 0,
        ready: if bot == EMPTY {
            occupied
        } else {
            occupied & !(1 << bot)
        },
    }
}

#[test]
fn lobby_authority_revision_loading_and_rematch() {
    let c = compatibility();
    let mut l = Lobby::new(31, c.clone()).unwrap();
    assert_eq!(l.join(1, &c), Ok(1));
    assert_eq!(
        l.action(1, 2, Action::AddBot(0), 0),
        Err(Rejection::HostOnly)
    );
    l.action(0, 2, Action::Choose(0), 0).unwrap();
    assert_eq!(
        l.action(1, 3, Action::Choose(0), 0),
        Err(Rejection::Duplicate)
    );
    l.action(1, 3, Action::Choose(1), 0).unwrap();
    l.action(1, 4, Action::Ready(true), 0).unwrap();
    l.action(0, 4, Action::AddBot(2), 0).unwrap();
    assert_eq!(l.join(4, &c), Err(Rejection::Stale(5)));
    assert_eq!(l.join(5, &c), Err(Rejection::Full));
    assert_eq!(
        l.action(0, 5, Action::AddBot(1), 0),
        Err(Rejection::Occupied)
    );
    assert_eq!(l.state().ready, 0);
    assert_eq!(
        l.action(1, 5, Action::RemoveBot, 0),
        Err(Rejection::HostOnly)
    );
    l.action(0, 5, Action::RemoveBot, 0).unwrap();
    assert_eq!(l.state().free(), 1);
    for seat in 0..2 {
        l.action(seat, 6, Action::Ready(true), 0).unwrap()
    }
    l.action(0, 6, Action::Start, 0).unwrap();
    l.poll(60000).unwrap();
    assert_eq!(l.state().phase, OPEN);
    l.action(0, 7, Action::AddBot(2), 60000).unwrap();
    for seat in 0..2 {
        l.action(seat, 8, Action::Ready(true), 60000).unwrap()
    }
    l.action(0, 8, Action::Start, 60000).unwrap();
    l.installed(1, 32, 60005).unwrap();
    assert_eq!(l.state().phase, COUNTDOWN);
    l.poll(63005).unwrap();
    assert_eq!(l.state().phase, PLAY);
    assert_eq!(
        l.action(0, 8, Action::RemoveBot, 64000),
        Err(Rejection::Phase)
    );
    l.end(false).unwrap();
    l.action(0, 8, Action::Rematch, 65000).unwrap();
    assert_eq!(
        (
            l.state().match_id,
            l.state().bot,
            l.state().rotation,
            l.state().ready
        ),
        (33, EMPTY, 1, 0)
    )
}
#[test]
fn all_house_assignments_share_limits_and_keep_their_own_technology() {
    let mut assets = crate::test_fixtures::assets();
    let campaign = assets.world_rules.relations;
    for a in 0..3 {
        for b in 0..3 {
            if a == b {
                continue;
            }
            for c in [EMPTY, 3 - a - b] {
                for rotation in 0..if c == EMPTY { 2 } else { 3 } {
                    let mut roster = room([a, b, c], EMPTY);
                    roster.rotation = rotation;
                    let mut host = Host::new(&mut assets, roster, [7; 3]).unwrap();
                    for &id in &[a, b, c] {
                        if id == EMPTY {
                            continue;
                        }
                        let state = host.world().houses[id as usize];
                        assert!(state.active);
                        assert_eq!(state.technology, (1 << 8) | (1 << 12));
                        assert_eq!(
                            (state.credits, state.unit_count, state.harvester_retry),
                            (2000, 1, 0)
                        );
                        assert_eq!(state.unit_limit, if c == EMPTY { 30 } else { 20 });
                    }
                    for _ in 0..8 {
                        assert!(host.step().unwrap());
                    }
                    assert!(!host.world().house_automation.iter().any(|&v| v));
                }
            }
        }
    }
    assert_eq!(assets.world_rules.relations, campaign)
}
#[test]
fn simultaneous_losses_bot_victory_and_terminal_freeze() {
    let mut assets = crate::test_fixtures::assets();
    for houses in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
        for draw in [false, true] {
            let mut host = Host::new(&mut assets, room(houses, 2), [6; 3]).unwrap();
            host.surrender(0);
            host.step().unwrap();
            assert_eq!(host.status().eliminated, 1);
            assert!(host.status().winner.is_none());
            assert_eq!(
                host.world().buildings.iter().filter(|b| b.placed()).count(),
                4
            );
            host.surrender(1);
            if draw {
                host.surrender(2)
            }
            host.step().unwrap();
            assert_eq!(host.status().winner, Some(if draw { DRAW } else { 2 }));
            assert!(!host.step().unwrap());
            assert_eq!(host.tick(), 2);
        }
    }
}

#[test]
fn network_unit_pass_ignores_camera_and_binds_actor_controller() {
    use host::ScriptRun;
    use scripts::{GameRandom, PassEnd, Viewport};
    let mut assets = crate::test_fixtures::assets();
    let words = std::iter::repeat_n(0x4101u16, 39).chain([0x430a, 0x4e10, 0x8000]);
    let program = Program::decode(
        Module::Unit,
        &crate::resources::EmcScript {
            order: vec![0; 27],
            bytecode: words.flat_map(u16::to_be_bytes).collect(),
        },
    )
    .unwrap();
    assets.programs.insert(Module::Unit, program);
    assets.catalog.fields[16].stats.flags &= !0x800;
    let mut random = GameRandom::new([1; 3]);
    let mut campaign = None;
    for origin in [Cell { x: 1, y: 1 }, Cell { x: 50, y: 30 }] {
        let h = Host::new(&mut assets, room([1, 2, EMPTY], EMPTY), [2; 3]).unwrap();
        let mut w = h.world().clone();
        let id = w.units[1].id;
        campaign = Some(w.clone());
        let result = w
            .run_unit_script(h.assets(), id, Viewport { origin }, &mut random, None)
            .unwrap();
        assert_eq!(
            result,
            ScriptRun::Finished {
                executed: 41,
                reason: PassEnd::Waiting
            }
        );
        assert_eq!(w.scripts.units[&id].vm.registers[3], 2);
    }
    let mut w = campaign.unwrap();
    w.skirmish = None;
    let id = w.units[1].id;
    let outside = Viewport {
        origin: Cell { x: 1, y: 1 },
    };
    let mut visible = w.clone();
    let mut flagged = w.clone();
    for _ in 0..2 {
        assert_eq!(
            w.run_unit_script(&assets, id, outside, &mut random, None)
                .unwrap(),
            ScriptRun::Finished {
                executed: 17,
                reason: PassEnd::Budget
            }
        );
    }
    let inside = Viewport {
        origin: w.units[1].cell().unwrap(),
    };
    let expected = ScriptRun::Finished {
        executed: 41,
        reason: PassEnd::Waiting,
    };
    assert_eq!(
        visible
            .run_unit_script(&assets, id, inside, &mut random, None)
            .unwrap(),
        expected
    );
    assets.catalog.fields[16].stats.flags |= 0x800;
    assert_eq!(
        flagged
            .run_unit_script(&assets, id, outside, &mut random, None)
            .unwrap(),
        expected
    );
}

#[test]
fn two_guest_queues_have_private_receipts_and_independent_cuts() {
    use crate::network::orders::{Admission, Intent, Order as Cmd};
    let mut assets = crate::test_fixtures::assets();
    let mut host =
        Authority::prepare(&mut assets, 4, room([0, 1, 2], EMPTY), [1; 32], [2; 3]).unwrap();
    let mut replicas: [WorldReplica; 2] = Default::default();
    for (i, guest) in replicas.iter_mut().enumerate() {
        let seat = i as u8 + 1;
        let s = host.stream(seat).unwrap().cut(1, 0).unwrap();
        let stream = s.view.identity.stream;
        guest.install(deliver(&s)).unwrap();
        guest.caught_up(stream, 0, 0).unwrap();
    }
    let handle = *host
        .view(1)
        .unwrap()
        .entities
        .keys()
        .find(|h| h.kind == UNIT)
        .unwrap();
    let command = Cmd {
        match_id: 8,
        id: 1,
        subjects: vec![handle],
        intent: Intent::Move(20 * 64 + 20),
    };
    assert!(host.submit(1, command.clone()).is_err());
    host.go();
    assert_eq!(
        host.submit(
            1,
            Cmd {
                id: 3,
                ..command.clone()
            }
        ),
        Ok(Admission::Expected(1))
    );
    assert_eq!(host.submit(1, command.clone()), Ok(Admission::Queued));
    assert_eq!(host.submit(1, command.clone()), Ok(Admission::Pending));
    assert!(host
        .submit(
            1,
            Cmd {
                intent: Intent::Stop,
                ..command.clone()
            }
        )
        .is_err());
    assert_eq!(
        host.submit(
            2,
            Cmd {
                subjects: vec![Handle {
                    kind: UNIT,
                    serial: 400
                }],
                ..command.clone()
            }
        ),
        Ok(Admission::Queued)
    );
    for t in 1..=150 {
        let outputs = host.step(t * 20).unwrap();
        if t == 1 {
            let result = outputs[1].receipts[0].clone();
            assert!(result.accepted);
            assert_eq!(
                host.submit(1, command.clone()),
                Ok(Admission::Cached(result))
            );
            assert!(!outputs[2].receipts[0].accepted);
            assert!(outputs[0].receipts.is_empty());
        }
        for (i, guest) in replicas.iter_mut().enumerate() {
            let seat = i as u8 + 1;
            if let Some(batch) = &outputs[seat as usize].batch {
                guest
                    .apply(&Batch::parse(&batch.encode()).unwrap())
                    .unwrap();
                assert_eq!(guest.view(), Some(host.view(seat).unwrap()));
            }
            if i == 0 || t % 15 == 0 {
                let cut = host.stream(seat).unwrap().cut(t + 1, t * 20).unwrap();
                guest.install(deliver(&cut)).unwrap();
                guest
                    .caught_up(cut.view.identity.stream, cut.seq, t)
                    .unwrap();
                assert_eq!(guest.view(), Some(host.view(seat).unwrap()));
            }
        }
    }
    let surrender = Cmd {
        match_id: 8,
        id: 1,
        subjects: vec![],
        intent: Intent::Surrender,
    };
    host.submit(0, surrender).unwrap();
    host.step(3100).unwrap();
    let frozen = host.view(0).unwrap().entities.clone();
    assert_eq!(host.status().eliminated, 1);
    host.step(3120).unwrap();
    assert_eq!(host.view(0).unwrap().entities, frozen);
}
