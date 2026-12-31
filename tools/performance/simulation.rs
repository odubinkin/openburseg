//! Measure synthetic simulation workloads.
/// Synthetic performance inputs v1. Installed in archived sources only.
///
/// - `assets` Game rules and entity definitions.
/// - `mode` Selected measurement workload.
/// - `clock` Monotonic timer for measuring elapsed time.
/// - `emit` Receives each formatted observation.
/// - `allocation` Samples the allocation counter.
pub fn measure(
    assets: &GameAssets,
    mode: &str,
    clock: fn() -> f64,
    emit: impl Fn(&str),
    allocation: fn() -> usize,
) {
    use crate::{
        mission::{FieldKind, Heading},
        world::{allocation::FieldPresence, combat::Shot, geometry::Position, traversal::Target},
    };
    let trace = mode == "trace";

    for (name, extra, ticks) in [
        ("S1idle", 0, 240),
        ("S1mid", 16, 240),
        ("S1cap", 256, 240),
        ("S2", 8, 240),
        ("S3", 1, 90000),
        ("S4normal", 0, 240),
        ("S4fast", 0, 240),
    ] {
        for run in 0..=if mode == "time" { 5 } else { 0 } {
            let mut samples = Vec::with_capacity(ticks);
            let mut visits = 0;
            let mut moves = 0;
            let mut routes = 0;
            let mut shots = 0;
            let mut records = 0;
            let mut live = 0;
            let mut clones = 0;
            let mut allocs = 0;
            if name.starts_with("S4") {
                use crate::network::{
                    lobby::{RoomState, LOADING},
                    orders::{Intent, Order},
                    *,
                };
                let mut pack = crate::test_fixtures::assets();
                let fast = name == "S4fast";
                let room = RoomState {
                    match_id: 8,
                    revision: 1,
                    phase: LOADING,
                    occupied: 7,
                    houses: [0, 1, 2],
                    bot: EMPTY,
                    credits: 2000,
                    fast,
                    map_id: 18,
                    ready: 7,
                };
                let mut host = Authority::prepare(&mut pack, 4, room, [1; 32], [2; 3]).unwrap();
                host.go();
                let scout = *host
                    .view(1)
                    .unwrap()
                    .entities
                    .keys()
                    .find(|h| h.kind == UNIT)
                    .unwrap();
                for tick in 1..=ticks as u64 {
                    let now = tick * if fast { 16 } else { 20 };
                    let a = allocation();
                    let c = clone_sample();
                    let start = clock();
                    if tick == 41 {
                        host.submit(
                            1,
                            Order {
                                match_id: 8,
                                id: 1,
                                subjects: vec![scout],
                                intent: Intent::Move(20 * 64 + 20),
                            },
                        )
                        .unwrap();
                    }
                    if tick == 121 {
                        let mut replica = WorldReplica::default();
                        replica
                            .install(host.stream(1).unwrap().cut(1, now).unwrap())
                            .unwrap();
                        assert_eq!(replica.view().unwrap(), host.view(1).unwrap());
                    }
                    if tick == 201 {
                        host.forfeit(2);
                    }
                    let out = host.step(now).unwrap();
                    samples.push((clock() - start) * 1e6);
                    clones += clone_sample() - c;
                    allocs += allocation() - a;
                    live = host.view(1).unwrap().entities.len();
                    if trace {
                        let mut hash = blake3::Hasher::new();
                        for (seat, events) in out.iter().enumerate() {
                            hash.update(
                                &host
                                    .view(seat as u8)
                                    .unwrap()
                                    .digest(tick, host.tick())
                                    .unwrap(),
                            );
                            hash.update(
                                format!("{:?}{:?}", events.cues, events.receipts).as_bytes(),
                            );
                        }
                        emit(&format!("perf {name} {tick} seats={}", hash.finalize()));
                    }
                }
            } else {
                let mut sim = Scenario::new(assets, false).simulation;
                if name == "S3" {
                    sim.schedule = Schedule::Match;
                }
                let viewport = Camera::new(sim.world()).viewport();
                let kind = FieldKind::from_id(3).unwrap();
                let spawn = |s: &mut MissionSimulation, cell| {
                    s.world
                        .create_positioned_ground(
                            assets,
                            House::Atreides,
                            kind,
                            cell,
                            Heading::from_byte(64),
                            FieldPresence::Deployed,
                            &mut s.random,
                        )
                        .unwrap()
                };
                let mut group = Vec::new();
                for i in 0..1024 {
                    if group.len() == extra || !sim.world.field_capacity_available(kind) {
                        break;
                    }
                    let cell = Cell {
                        x: 12 + (i % 32) as u8,
                        y: 12 + (i / 32) as u8,
                    };
                    if let Some(id) = spawn(&mut sim, cell) {
                        group.push((id, cell));
                    }
                }
                assert!(group.len() == extra || !sim.world.field_capacity_available(kind));
                let mut state = Vec::new();
                let mut boundaries = Vec::new();
                for tick in 1..=ticks as u64 {
                    boundaries.clear();
                    let a = allocation();
                    let c = clone_sample();
                    let start = clock();
                    if name == "S3" && tick % 300 == 0 {
                        let (id, cell) = group[0];
                        sim.world.release_unit(assets, id).unwrap();
                        group[0].0 = spawn(&mut sim, cell).unwrap();
                    }
                    if name == "S2" && tick % 30 == 1 {
                        let target = Target::Cell(Cell { x: 26, y: 14 });
                        for &(id, _) in &group {
                            sim.world
                                .route_unit(assets, id, Some(target), &mut sim.random)
                                .unwrap();
                            routes += 1;
                        }
                        for x in 21..24 {
                            let shot = Shot {
                                origin: Position::center(Cell { x, y: 14 }),
                                kind: FieldKind::from_id(23).unwrap(),
                                owner: House::Atreides,
                                strength: 30,
                                target,
                                source: None,
                                heavy_bullet: false,
                            };
                            shots += usize::from(
                                sim.world
                                    .spawn_projectile(assets, shot, &mut sim.random)
                                    .unwrap()
                                    .is_some(),
                            );
                        }
                    }
                    let progress = sim.advance_observed(assets, tick, viewport, |b| {
                        if trace {
                            boundaries.push(b);
                        }
                        name == "S2" && tick % 50 == 0
                    });
                    let audio = sim.take_sound_commands();
                    samples.push((clock() - start) * 1e6);
                    clones += clone_sample() - c;
                    allocs += allocation() - a;
                    assert!(
                        matches!(progress, Progress::Completed(_)),
                        "{name} {tick}: {progress:?}"
                    );
                    if let Progress::Completed(report) = progress {
                        visits += report.units;
                        moves += report.moved;
                    }
                    if trace {
                        state.clear();
                        sim.write(&mut state);
                        let events = format!("{progress:?}{boundaries:?}{audio:?}");
                        emit(&format!(
                            "perf {name} {tick} rng={} state={} events={}",
                            blake3::hash(&sim.random.state()),
                            blake3::hash(&state),
                            blake3::hash(events.as_bytes())
                        ));
                    }
                }
                records = sim.world.units().len();
                live = sim.world.field_active_order().len();
            }
            emit(&format!("stats {name} run={run} live={live} records={records} clones={clones} allocs={allocs} visits={visits} moves={moves} routes={routes} shots={shots}"));
            if mode == "time" && run > 0 {
                for chunk in samples.chunks(200) {
                    emit(&format!("times {name} {run} {chunk:.3?}"));
                }
            }
        }
    }
}

/// Control shroud coverage without modifying the original fixture.
///
/// - `world` Fixture to update.
/// - `fraction` Number of revealed checkerboard halves, from zero to two.
pub fn coverage(world: &mut World, fraction: u8) {
    for y in 0..64 {
        for x in 0..64 {
            world.map.at_mut(Cell { x, y }).revealed = (x + y) % 2 < fraction;
        }
    }
}
