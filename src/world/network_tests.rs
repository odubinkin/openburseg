//! Authored observations exercise the same wire bytes and renderer as guests.
use super::*;
use crate::{
    mission::{Heading, HealthRatio, StructureSpawn, UnitSpawn},
    network::*,
    presentation::live::{navigation::Navigation, Camera, MissionFrames},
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
            credits: 2000,
            rotation: 0,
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
    let camera = Camera { x: 640, y: 640 };
    let navigation = Navigation::new((160, 160));
    let mut remote = control::SeatScene::new(&assets, guest.view().unwrap(), 0).unwrap();
    remote.click(&assets, a.view(), Cell { x: 22, y: 21 });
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
        let mut direct = control::SeatScene::new(&assets, a.view(), tick + 2).unwrap();
        direct.click(&assets, a.view(), Cell { x: 22, y: 21 });
        remote
            .sync(&assets, guest.view().unwrap(), tick + 2)
            .unwrap();
        let render = |scene: &control::SeatScene| {
            let mut frames = MissionFrames::default();
            frames.seed_battlefield(
                &assets,
                scene.world(),
                camera,
                &scene.control,
                &navigation,
                0,
                tick as u32,
            );
            assert!(frames.published().unwrap().radar_visible());
            frames.raster(&assets).unwrap().rgba
        };
        assert_eq!(render(&direct), render(&remote));
        assert!(remote.world().buildings()[0]
            .construction
            .production
            .is_some());
        assert!(a.view().entities.contains_key(&building));
        assert!(a.view().entities.contains_key(&own));
        if tick >= 3 {
            assert!(a.resolve(enemy).is_none());
            assert!(!guest.view().unwrap().entities.contains_key(&enemy));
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
                owner: None,
                marker: None,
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
        schema: SCHEMA,
        rules: RULES,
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
                        let w = host.world();
                        let owner = House::ALL[id as usize];
                        let mut buildings = w.buildings().iter().filter(|b| b.owner == owner);
                        let yard = buildings.next().unwrap();
                        assert_eq!((yard.kind.id(), yard.construction.upgrade_level), (8, 1));
                        assert_eq!(
                            yard.health,
                            host.assets().catalog.buildings[8].stats.max_health
                        );
                        assert!(!yard.construction.foundation_damage);
                        assert!(buildings.next().is_none());
                        assert_eq!(
                            w.units()
                                .iter()
                                .filter(|u| u.owner == owner
                                    && u.kind.id() == 15
                                    && u.order == Order::Guard)
                                .count(),
                            3
                        );
                        assert_eq!(state.technology, 1 << 8);
                        assert_eq!(
                            (state.credits, state.unit_count, state.harvester_retry),
                            (2000, 3, 0)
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
                2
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
    assets.catalog.fields[15].stats.flags &= !0x800;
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
    assets.catalog.fields[15].stats.flags |= 0x800;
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

#[test]
fn bot_builds_from_an_ordinary_yard() {
    let mut assets = crate::test_fixtures::assets();
    for b in &mut assets.catalog.buildings {
        b.stats.build_duration = 1
    }
    for u in &mut assets.catalog.fields {
        u.stats.build_duration = 1
    }
    // The generic fixture's BUILD program immediately returns. Give factories
    // a synthetic delivery loop so completed orders reach the battlefield.
    let mut entries = vec![0; 19];
    entries[3] = 1;
    entries[4] = 1;
    assets.programs.insert(
        Module::Build,
        Program::decode(
            Module::Build,
            &crate::resources::EmcScript {
                order: entries,
                bytecode: [0x4801u16, 0x4e07, 0x8001]
                    .into_iter()
                    .flat_map(u16::to_be_bytes)
                    .collect(),
            },
        )
        .unwrap(),
    );
    let mut game = Authority::prepare(&mut assets, 1, room([0, 1, 2], 2), [1; 32], [7; 3]).unwrap();
    game.go();
    for t in 1..=12000 {
        game.step(t * 20).unwrap();
        let v = game.view(2).unwrap();
        if v.entities
            .iter()
            .filter(|(h, e)| h.kind == UNIT && e.model < 16 && e.pose.is_some())
            .count()
            > 3
        {
            assert!(v.economy.power >= v.economy.usage);
            return;
        }
    }
    panic!("no fielded force");
}

#[test]
fn simultaneous_structure_losses_and_recoverable_mcv() {
    let mut assets = crate::test_fixtures::assets();
    for mcv in [false, true] {
        let mut host = Host::new(&mut assets, room([0, 1, 2], EMPTY), [2, 3, 4]).unwrap();
        let world = host.simulation.world_mut().unwrap();
        for i in 0..world.buildings.len() {
            let b = &mut world.buildings[i];
            b.health = 0;
            b.destroying = true;
        }
        if mcv {
            let vehicle = &mut world.units[2];
            vehicle.kind = FieldKind::from_id(17).unwrap();
        }
        assert!(host.step().unwrap());
        assert_eq!(host.status().winner, Some(if mcv { 2 } else { DRAW }));
        assert!(!host.step().unwrap());
    }
}

#[test]
fn hidden_occupancy_never_turns_cell_orders_into_tracking() {
    let mut assets = crate::test_fixtures::assets();
    let host = Host::new(&mut assets, room([0, 1, 2], EMPTY), [2, 3, 4]).unwrap();
    let w = host.world();
    let actor = w.units[0].id;
    for c in [w.units[1].cell().unwrap(), w.buildings[2].origin] {
        let target = traversal::Target::Cell(c);
        for movement in [false, true] {
            assert_eq!(
                w.inline_assignment_target(actor, target, movement, c),
                Some(target)
            );
        }
    }
}

#[test]
fn last_market_item_commits_once_without_a_loser_debit() {
    use crate::network::orders::{Intent, Order as Cmd};
    let mut assets = crate::test_fixtures::assets();
    let mut host = Host::new(&mut assets, room([0, 1, 2], EMPTY), [2, 3, 4]).unwrap();
    let w = host.simulation.world_mut().unwrap();
    for i in 0..w.buildings.len() {
        let b = &mut w.buildings[i];
        if b.kind.id() == 8 {
            b.kind = BuildingKind::from_id(11).unwrap()
        }
    }
    w.starport_stock[9] = Some(1);
    let market = w.current_market();
    let price = market.quotes.iter().find(|q| q.product == 9).unwrap().price;
    let revision = market.revision;
    let views = [0, 1, 2].map(|seat| {
        Projection::new(
            Identity {
                room: 1,
                match_id: 8,
                seat,
                stream: seat as u64 + 1,
                setup: [1; 32],
            },
            host.room().settings(),
            host.world(),
            host.assets(),
        )
        .unwrap()
    });
    for seat in [1, 0] {
        let view = &views[seat];
        let id = *view
            .view()
            .entities
            .iter()
            .find(|(h, e)| h.kind == BUILDING && e.model == 11)
            .unwrap()
            .0;
        let receipt = host.execute(
            view,
            &Cmd {
                match_id: 8,
                id: 1,
                subjects: vec![id],
                intent: Intent::Purchase {
                    revision,
                    items: vec![(9, 1)],
                },
            },
        );
        assert_eq!(receipt.accepted, seat == 1);
    }
    let w = host.world();
    assert_eq!(w.houses[1].credits, 2000 - i32::from(price));
    assert_eq!(w.houses[0].credits, 2000);
    assert_eq!(w.starport.pending[1].len(), 1);
    assert_eq!(w.starport.pending[0].len(), 0);
    assert_eq!(
        w.current_market()
            .quotes
            .iter()
            .find(|q| q.product == 9)
            .unwrap()
            .stock,
        0
    );
}

#[test]
fn control_and_damage_are_projected_per_house() {
    let mut assets = crate::test_fixtures::assets();
    assets.catalog.fields[16].movement_flags = 0x8000;
    assets.world_rules.infantry_guard_threshold[1] = 256;
    // Damage shortens control according to the *current* owner.
    assets.world_rules.infantry_guard_threshold[2] = 1;
    let host = Host::new(&mut assets, room([1, 0, 2], EMPTY), [7; 3]).unwrap();
    let mut world = host.world().clone();
    let assets = host.assets();
    let id = world
        .units
        .iter()
        .find(|u| u.owner == House::Atreides)
        .unwrap()
        .id;
    let mut random = scripts::GameRandom::new([1, 2, 3]);
    let mut projections = [0, 1, 2].map(|seat| projection(assets, &world, seat));
    let mut streams = projections
        .each_ref()
        .map(|p| Stream::new(p.view()).unwrap());
    let mut replicas = streams.each_mut().map(|stream| {
        let mut replica = WorldReplica::default();
        replica
            .install(deliver(&stream.cut(1, 0).unwrap()))
            .unwrap();
        replica
    });
    for tick in 1..=6 {
        match tick {
            1 => assert!(world
                .acquire_control(assets, id, House::Ordos, &mut random)
                .unwrap()),
            3 => {
                let pos = Position::center(world.unit(id).unwrap().cell().unwrap());
                world.impact(assets, 2, pos, 1, None, &mut random).unwrap();
            }
            5 => assert!(world.expire_control(assets, id, 120).unwrap()),
            _ => {}
        }
        for (i, p) in projections.iter_mut().enumerate() {
            let cues = p.observe(&world, assets, tick, running()).unwrap();
            let contact = p
                .view()
                .entities
                .keys()
                .find(|&&h| p.resolve(h) == Some(Actor::Unit(id)));
            if i == 1 {
                assert!(contact.is_none() && cues.is_empty());
            } else if (i == 2) == (tick < 5) {
                assert_eq!(
                    p.view().entities[contact.unwrap_or_else(|| panic!("seat {i} tick {tick}"))]
                        .owner,
                    p.view().house()
                );
            }
            if let Some(batch) = streams[i].observe(p.view(), &cues, tick * 20).unwrap() {
                replicas[i].apply(&batch).unwrap();
                assert_eq!(replicas[i].view(), Some(p.view()));
            }
        }
    }
}

#[test]
fn off_map_impacts_ignore_local_camera_material() {
    let mut assets = crate::test_fixtures::assets();
    let host = Host::new(&mut assets, room([0, 1, 2], EMPTY), [7; 3]).unwrap();
    let run = |cursor| {
        let mut w = host.world().clone();
        w.battlefield_cursor_y = cursor;
        let mut random = scripts::GameRandom::new([1, 2, 3]);
        for y in [-256, 64 * 256, 65 * 256] {
            for x in 0..64 {
                w.impact(
                    host.assets(),
                    2,
                    Position { x: x * 256, y },
                    1,
                    None,
                    &mut random,
                )
                .unwrap();
            }
        }
        assert_eq!(w.battlefield_cursor_y, cursor);
        (
            random,
            [0, 1, 2].map(|seat| projection(host.assets(), &w, seat).view().clone()),
        )
    };
    assert_eq!(run(None), run(Some(host.assets().world_rules.wall_base)));
}

#[test]
fn seat_scene_shares_campaign_selection_and_emits_visible_handles() {
    use crate::world::control::{SeatScene, Selection};
    let (a, w) = fixture();
    let p = projection(&a, &w, 0);
    let v = p.view();
    let mut s = SeatScene::new(&a, v, 0).unwrap();
    assert!(!s.world().map.at(Cell { x: 50, y: 24 }).revealed);
    assert!(s.click(&a, v, Cell { x: 24, y: 24 }).is_none());
    assert!(matches!(s.control.selection, Some(Selection::Unit(_))));
    let (ids, intent) = s.click(&a, v, Cell { x: 26, y: 24 }).unwrap();
    assert_eq!(v.entities[&ids[0]].owner, v.house());
    assert!(matches!(intent,orders::Intent::Click(_,Some(h)) if v.entities[&h].owner==2));
}

#[test]
fn seat_yard_uses_campaign_panel_and_submits_without_local_production() {
    let mut assets = crate::test_fixtures::assets();
    let mut game = Authority::prepare(&mut assets, 1, room([0, 1, 2], 2), [1; 32], [7; 3]).unwrap();
    game.go();
    for seat in [0, 1] {
        let v = game.view(seat).unwrap();
        let a = game.assets();
        let (&yard, e) = v
            .entities
            .iter()
            .find(|(h, e)| h.kind == BUILDING && e.model == 8 && e.owner == v.house())
            .unwrap();
        let pose = e.pose.as_ref().unwrap();
        let cell = Position {
            x: pose.x,
            y: pose.y,
        }
        .cell()
        .unwrap();
        let mut scene = control::SeatScene::new(a, v, 0).unwrap();
        scene.cancel();
        scene.click(a, v, cell);
        // Both seats route a lower portrait press through the quick-production order.
        let (subjects, intent) = scene.secondary(a, false).unwrap();
        assert_eq!(subjects, vec![yard]);
        assert!(matches!(intent, orders::Intent::Produce(_)));
        assert!(scene.control.panel.is_none());
        scene.click(a, v, cell);
        let id = scene.control.panel.unwrap();
        assert!(scene.world().building(id).unwrap().construction.production.is_none());
        let maximum = a.catalog.buildings[8].stats.max_health;
        assert_eq!(e.health, maximum);
        assert_eq!(scene.world().building(id).unwrap().health, maximum);
        let grid = a.live.product_grid(a, scene.world(), id);
        let slot = grid.iter().position(|&k| (0..19).contains(&k)).unwrap();
        let modal = control::product::ProductModal::new(0, 0, a.live.modal_positions(false)[slot]);
        crate::presentation::live::production_panel_frame_observed(
            a,
            scene.world(),
            id,
            slot,
            0,
            Some(modal.cursor),
            Some(&modal),
            None,
        )
        .unwrap();
        let (subjects, intent) = scene.product(v, grid[slot]).unwrap();
        assert_eq!(subjects, vec![yard]);
        assert_eq!(intent, orders::Intent::Produce(grid[slot] as u8));
        assert!(scene
            .world()
            .building(id)
            .unwrap()
            .construction
            .production
            .is_none());
        assert!(scene.control.panel.is_none());
    }
}

#[test]
fn seat_selection_survives_roster_compaction_but_not_replacement() {
    let (a, w) = fixture();
    let mut v = projection(&a, &w, 0).view().clone();
    let own = *v
        .entities
        .iter()
        .find(|(h, e)| h.kind == UNIT && e.owner == v.house())
        .unwrap()
        .0;
    let mut extra = v.entities[&own].clone();
    let other = Handle {
        kind: UNIT,
        serial: own.serial + 100,
    };
    extra.pose.as_mut().unwrap().x += 256;
    v.entities.insert(other, extra);
    let mut scene = control::SeatScene::new(&a, &v, 0).unwrap();
    scene.rectangle((24 * 32, 24 * 32), (26 * 32, 25 * 32));
    assert_eq!(scene.group.members().len(), 2);
    v.entities.remove(&own);
    scene.sync(&a, &v, 1).unwrap();
    let (ids, _) = scene.click(&a, &v, Cell { x: 28, y: 24 }).unwrap();
    assert_eq!(ids, vec![other]);
    let replacement = v.entities.remove(&other).unwrap();
    v.entities.insert(own, replacement);
    scene.sync(&a, &v, 2).unwrap();
    assert!(scene.control.selection.is_none());
    assert!(scene.group.members().is_empty());
}

#[test]
fn seat_placement_matches_owned_and_foreign_concrete() {
    let (mut assets, mut world) = fixture();
    assets.battlefield.classes[usize::from(assets.world_rules.concrete)] = 10;
    let house = House::Atreides;
    let origin = Cell { x: 24, y: 22 };
    let kind = BuildingKind::from_id(9).unwrap();
    let shape = &assets.battlefield.animations.footprints
        [assets.catalog.buildings[kind.id()].footprint_id as usize];
    let footprint = cells(origin, shape).unwrap();
    world.buildings[0].construction.production = Some(construction::ProductionOrder {
        product: construction::Product::Structure(kind),
        unit: None,
        structure: None,
        dependency_managed: false,
        remaining: 0,
        completion_observed: true,
        pickup_dispatched: false,
        fraction: 0,
        paid: 20,
        paused: false,
    });
    let mut p = projection(&assets, &world, 0);
    assert!(footprint
        .iter()
        .all(|cell| p.view().visible(cell.index() as u16)));
    let mut stream = Stream::new(p.view()).unwrap();
    let mut replica = WorldReplica::default();
    replica
        .install(deliver(&stream.cut(1, 0).unwrap()))
        .unwrap();
    replica.caught_up(p.view().identity.stream, 0, 0).unwrap();
    let mut scene = control::SeatScene::new(&assets, replica.view().unwrap(), 0).unwrap();
    scene.control.selection = Some(control::Selection::Building(BuildingId(0)));
    for (tick, owner) in [(1, house), (2, House::Ordos), (3, house)] {
        for &cell in &footprint {
            let tile = world.map.at_mut(cell);
            tile.ground = assets.world_rules.concrete;
            tile.overlay = 0;
            tile.owner = Some(owner);
        }
        p.observe(&world, &assets, tick, running()).unwrap();
        let batch = stream
            .observe(p.view(), &[], tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
            .unwrap();
        replica
            .apply(&Batch::parse(&batch.encode()).unwrap())
            .unwrap();
        let v = replica.view().unwrap();
        scene.sync(&assets, v, tick).unwrap();
        let expected = world.placement(&assets, house, kind, origin);
        assert_eq!(
            expected.valid,
            owner == house,
            "host placement {expected:?}"
        );
        assert_eq!(
            scene.world().placement(&assets, house, kind, origin),
            expected
        );
        assert_eq!(scene.world().map.at(origin).owner, Some(owner));
        let mut frames = MissionFrames::default();
        frames.request_pointer(Some(origin));
        let mut nav = Navigation::new((128, 64));
        nav.mouse(Some((128, 64)), true);
        frames.seed_battlefield(
            &assets,
            scene.world(),
            Camera { x: 640, y: 640 },
            &scene.control,
            &nav,
            0,
            tick as u32,
        );
        assert_eq!(
            frames.cursor_state().geometry()[0],
            crate::presentation::live::cursor::CursorShape::Slot(
                shape.placement_selectors[usize::from(!expected.valid)]
            )
        );
        assert!(!v
            .cells
            .contains_key(&(Cell { x: 50, y: 24 }.index() as u16)));
    }
}

#[test]
fn seat_sprite_and_tile_clocks_follow_campaign_with_skips_and_seeks() {
    let (assets, mut world) = fixture();
    let mut p = projection(&assets, &world, 0);
    let mut scene = control::SeatScene::new(&assets, p.view(), 0).unwrap();
    let initial = scene.world().units()[0].sprite;
    let marker = Cell { x: 22, y: 22 };
    for tick in 1..=66 {
        world.map.advance_marker_display(1);
        world.advance_visual_animations(&assets, 1);
        if !matches!(tick, 1 | 11 | 16 | 30 | 31 | 66) {
            continue;
        }
        // BUILD stamps the flag after the initial construction tiles settle.
        if tick == 66 {
            world.map.paint_owner_marker(marker, House::Atreides);
        }
        let u = &mut world.units[0];
        u.motion.primary.current = Heading::from_byte(64);
        u.motion.secondary.current = Heading::from_byte(128);
        u.combat.firing = tick == 16;
        if u.combat.firing {
            world.publish_firing_sprite(&assets, UnitId(0)).unwrap();
        } else {
            world.refresh_unit_sprite(&assets, UnitId(0)).unwrap();
        }
        p.observe(&world, &assets, tick, running()).unwrap();
        let view = deliver(&Snapshot::new(tick, 0, p.view().clone()).unwrap()).view;
        for _ in 0..2 {
            scene.sync(&assets, &view, tick).unwrap();
            let display = scene.world();
            assert_eq!(display.units()[0].sprite, world.units()[0].sprite);
            assert_ne!(display.units()[0].sprite, initial);
            assert_eq!(
                display.map.periodic_tile_phases(),
                world.map.periodic_tile_phases()
            );
            assert_eq!(
                display.map.building_marker_frame(),
                world.map.building_marker_frame()
            );
            assert_eq!(display.map.owner_marker_stamp(marker).is_some(), tick == 66);
        }
    }
    scene.sync(&assets, p.view(), 1).unwrap();
    assert_eq!(scene.world().map.periodic_tile_phases(), [Some(2); 2]);
    assert_eq!(scene.world().map.building_marker_frame(), 0);
}

#[test]
fn seat_terrain_animation_matches_running_host_after_snapshot_and_deltas() {
    let mut assets = crate::test_fixtures::assets();
    let mut host = Host::new(&mut assets, room([1, 0, 2], EMPTY), [7; 3]).unwrap();
    let mut p = projection(host.assets(), host.world(), 0);
    let mut stream = Stream::new(p.view()).unwrap();
    let mut replica = WorldReplica::default();
    replica
        .install(deliver(&stream.cut(1, 0).unwrap()))
        .unwrap();
    replica.caught_up(p.view().identity.stream, 0, 0).unwrap();
    let mut scene = control::SeatScene::new(host.assets(), p.view(), 0).unwrap();
    let camera = Camera {
        x: 8 * 32,
        y: 8 * 32,
    };
    for _ in 0..95 {
        host.step().unwrap();
        let tick = host.tick();
        let world = host.world();
        let assets = host.assets();
        let cues = p
            .observe(world, assets, tick, host.status().clone())
            .unwrap();
        if let Some(batch) = stream
            .observe(p.view(), &cues, tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
        {
            replica
                .apply(&Batch::parse(&batch.encode()).unwrap())
                .unwrap();
        }
        scene.sync(assets, replica.view().unwrap(), tick).unwrap();
        let terrain =
            |w: &World| crate::presentation::live::TerrainSnapshot::capture(assets, w, camera);
        let original = terrain(world);
        let projected = terrain(scene.world());
        assert_eq!(projected.phases(), original.phases(), "tick {tick}");
        assert_eq!(
            projected.marker_image(),
            original.marker_image(),
            "tick {tick}"
        );
    }
}

mod parity;
mod visuals;

#[test]
fn multiplayer_presets_reuse_only_the_selected_terrain() {
    let mut assets = crate::test_fixtures::assets();
    for (players, map) in [(2, 9), (3, 18)] {
        let marker = Cell { x: 30, y: 30 };
        assets.battlefield.maps[map - 1].cells[marker.index()] = 81;
        let preset = skirmish::Preset::authored(&assets, players).unwrap();
        assert_eq!(&preset.template, assets.battlefield.map(map).unwrap());
        assert!(preset.spice.contains(&marker));
        let digest = preset.digest();
        assets.battlefield.maps[map - 1].cells[marker.index()] = 5;
        assert_ne!(
            digest,
            skirmish::Preset::authored(&assets, players)
                .unwrap()
                .digest()
        );
    }
}
