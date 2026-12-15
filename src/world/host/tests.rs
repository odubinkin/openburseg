use super::*;
use crate::{
    emc::{Program, Step},
    mission::House,
    resources::EmcScript,
    world::{geometry::Direction, live::FieldClock, traversal::cell_cost},
};

mod callback_errors;

#[test]
fn operand_words_round_trip_entities_and_reserve_the_admission_indices() {
    let targets = [
        (
            Target::Unit(UnitId(0x3fff)),
            0x7fff,
            OperandClass::Unit,
            0x3fff,
        ),
        (
            Target::Building(BuildingId(7)),
            0x8007,
            OperandClass::Building,
            7,
        ),
        (
            Target::Building(BuildingId::dormant_admission(0)),
            0x8000 | BUILD_ENTITY_WORD_LIMIT as u16,
            OperandClass::Building,
            BUILD_ENTITY_WORD_LIMIT as u16,
        ),
        (
            Target::Cell(Cell { x: 63, y: 63 }),
            0xffff,
            OperandClass::Inline,
            4095,
        ),
    ];
    for (target, encoded, class, index) in targets {
        assert_eq!(target_word(target), Some(encoded));
        assert_eq!(decode_word(encoded), Some(target));
        assert_eq!(operand_class(encoded), class);
        assert_eq!(operand_index(encoded), index);
    }
    assert_eq!(operand_index(0x3fff), 0x3fff);
    assert_eq!(decode_word(0x3fff), None);
    assert_eq!(target_word(Target::Unit(UnitId(0x4000))), None);
    assert_eq!(
        target_word(Target::Building(BuildingId(BUILD_ENTITY_WORD_LIMIT))),
        None
    );
    assert_eq!(target_word(Target::Cell(Cell { x: 64, y: 0 })), None);
}

#[test]
fn retired_terrain_scripts_update_cargo_and_suspend_on_unsupported_status() {
    use crate::world::refinery::CargoStatus;

    let owner = House::Atreides;
    let wall = BuildingKind::from_id(14).unwrap();
    for (word, expected) in [
        (0x0002u16, Some(CargoStatus::Ready)),
        (0xfffe, Some(CargoStatus::Empty)),
        (0x00b3, None),
    ] {
        let script = EmcScript {
            order: vec![0; wall.id() + 1],
            // Push an immediate argument, set cargo status, then read it.
            bytecode: [0x2300, word, 0x4e04, 0x4e0d, 0x8000]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        };
        let mut assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, owner, 1).unwrap();
        assets.programs.insert(
            Module::Build,
            Program::decode(Module::Build, &script).unwrap(),
        );
        let mut random = GameRandom::new([0; 3]);
        world.terrain_admission_mut(wall).cargo_status = CargoStatus::Reserved;
        assert_eq!(
            world.run_retained_terrain_script(&assets, wall, owner, &mut random),
            Ok(ScriptRun::Finished {
                executed: 0,
                reason: PassEnd::Restarted
            })
        );
        let result = world
            .run_retained_terrain_script(&assets, wall, owner, &mut random)
            .unwrap();
        match expected {
            Some(status) => {
                assert_eq!(
                    result,
                    ScriptRun::Finished {
                        executed: 3,
                        reason: PassEnd::Budget
                    }
                );
                assert_eq!(world.terrain_admission_mut(wall).cargo_status, status);
            }
            None => {
                let ScriptRun::Pending {
                    request,
                    effect: None,
                    ..
                } = result
                else {
                    panic!("unsupported cargo value was accepted"); // coverage-exclude: The diagnostic runs only when the test fails.
                };
                assert_eq!(request.slot, 4);
                assert_eq!(
                    world.terrain_admission_mut(wall).cargo_status,
                    CargoStatus::Reserved
                );
                let source = Error("pending EMC callback requires its original pass");
                let error = world
                    .run_retained_terrain_script(&assets, wall, owner, &mut random)
                    .unwrap_err();
                assert_eq!(error, HostError::Script(source));
                assert!(error.to_string().contains(source.0));
            }
        }
        assert!(world.map.at(Cell { x: 0, y: 0 }).building.is_none());
    }
}

#[test]
fn retired_terrain_callbacks_run_a_demolition_without_restoring_a_building() {
    let owner = House::Atreides;
    let wall = BuildingKind::from_id(14).unwrap();
    let origin = Cell { x: 0, y: 0 };
    let mut assets = crate::test_fixtures::assets();
    let shape = usize::from(assets.catalog.buildings[wall.id()].footprint_id);
    assets.world_rules.demolition_waves[shape] = [vec![0], vec![64]];
    let script = EmcScript {
        order: vec![0; wall.id() + 1],
        // Delay, reveal sight, run both explosion waves, then retire the context.
        bytecode: [0x430f_u16, 0x4e00, 0x4e0f, 0x4e16, 0x4e17, 0x8005]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    assets.programs.insert(
        Module::Build,
        Program::decode(Module::Build, &script).unwrap(),
    );
    let mut world = World::from_assets(&assets, owner, 1).unwrap();
    let health = assets.catalog.buildings[wall.id()].stats.max_health;
    world.begin_terrain_placement(owner, wall, health);
    let mut random = GameRandom::new([37, 92, 151]);
    assert_eq!(
        world.run_retained_terrain_script(&assets, wall, owner, &mut random),
        Ok(ScriptRun::Finished {
            executed: 0,
            reason: PassEnd::Restarted,
        })
    );
    assert_eq!(
        world.run_retained_terrain_script(&assets, wall, owner, &mut random),
        Ok(ScriptRun::Finished {
            executed: 3,
            reason: PassEnd::Budget,
        })
    );
    for _ in 0..3 {
        assert_eq!(
            world.run_retained_terrain_script(&assets, wall, owner, &mut random),
            Ok(ScriptRun::Finished {
                executed: 0,
                reason: PassEnd::Countdown,
            })
        );
    }
    assert!(!world
        .sound_cues
        .contains(&crate::audio::dispatch::Cue::Effect(51)));
    assert_eq!(
        world.run_retained_terrain_script(&assets, wall, owner, &mut random),
        Ok(ScriptRun::Finished {
            executed: 2,
            reason: PassEnd::Halted,
        })
    );
    assert_eq!(world.map.building_at(origin), None);
    assert!(world
        .terrain_admission_mut(wall)
        .script
        .as_ref()
        .unwrap()
        .vm
        .pc()
        .is_none());
    assert!(world.rebuild_orders[owner.id()]
        .iter()
        .flatten()
        .any(|site| site.kind == wall && site.cell == origin));
    assert!(world
        .sound_cues
        .contains(&crate::audio::dispatch::Cue::Effect(51)));
}

fn program(words: &[u16]) -> Program {
    Program::decode(
        Module::Unit,
        &EmcScript {
            order: vec![0],
            bytecode: words.iter().flat_map(|v| v.to_be_bytes()).collect(),
        },
    )
    .unwrap()
}

#[test]
fn retry_reexecutes_callback_without_losing_arguments() {
    let p = program(&[0x4307, 0x4e16, 0x4c01, 0x8003]);
    let mut vm = Vm::new(&p, 0).unwrap();
    assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
    let call = vm.step(&p).unwrap();
    assert!(matches!(call, Step::Callback(_)));
    assert_eq!(vm.argument(0).unwrap(), 7);
    vm.complete_callback_with_retry(0, true).unwrap();
    assert_eq!(vm.pc(), Some(1));
    assert_eq!(vm.step(&p).unwrap(), call);
    assert_eq!(vm.argument(0).unwrap(), 7);
    vm.complete_callback(1).unwrap();
    assert_eq!(vm.pc(), Some(2));
}

#[test]
fn live_emc_route_pass_and_pending_host_boundary() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let start = Cell { x: 23, y: 26 };
    let goal = Cell { x: 23, y: 25 };
    let id = world.map.at(start).unit.unwrap();
    assert_eq!(world.unit(id).unwrap().owner, House::Atreides);
    assert!(world.map.active(goal));
    assert!(world.map.object_at(goal).is_none());
    let actor = world.traversal_actor(&assets, id, Some(Target::Cell(goal))).unwrap();
    let cell = world.traversal_at(&assets, goal).unwrap();
    assert!(cell_cost(&assets.world_rules, House::Atreides, actor, cell, false).score() < 256);
    let operand = target_word(Target::Cell(goal)).unwrap();
    // This test program sets a destination, then alternates the route
    // callback (slot 12) with the delay callback (slot 16).
    let p = program(&[
        0x2300, operand, 0x4e05, 0x4c01, 0x2300, operand, 0x4e0c, 0x4c01, 0x4305, 0x4e10, 0x4c01,
        0x8004,
    ]);
    world.scripts.units.get_mut(&id).unwrap().vm = Vm::new(&p, 0).unwrap();
    assets.programs.insert(Module::Unit, p);
    let mut clock = FieldClock::default();
    let mut random = GameRandom::new([0; 3]);
    let viewport = Viewport {
        origin: world.unit(id).unwrap().cell().unwrap(),
    };
    let mut arrived = false;
    let mut moved = 0;
    for now in 0..1000 {
        let report = world
            .field_unit_pass_elapsed(&assets, id, clock.advance(now), viewport, &mut random, 0)
            .unwrap();
        assert!(!matches!(report.script, Some(ScriptRun::Pending { .. })));
        if let Some(crate::world::live::MotionTick::Moved(motion)) = report.motion {
            moved += usize::from(motion.from != motion.to);
            if motion.arrived {
                arrived = true;
                break;
            }
        }
    }
    assert!(arrived && moved > 1);
    assert_eq!(world.unit(id).unwrap().cell(), Some(goal));
    assert_eq!(world.map.at(goal).unit, Some(id));
    // A real missing host instruction must stay pending, even when
    // resumed, and cannot consume the script instruction budget.
    let p = program(&[0x4e02, 0x8000]);
    let state = world.scripts.units.get_mut(&id).unwrap();
    state.vm = Vm::new(&p, 0).unwrap();
    state.delay = 0;
    assets.programs.insert(Module::Unit, p);
    let before = world.unit(id).unwrap().clone();
    let first = world
        .run_unit_script(&assets, id, viewport, &mut random, None)
        .unwrap();
    let ScriptRun::Pending {
        request,
        pass,
        effect,
    } = first.clone()
    else {
        panic!("missing callback completed") // coverage-exclude: The diagnostic runs only when the test fails.
    };
    assert_eq!(request.slot, 2);
    assert_eq!(effect, None);
    assert_eq!(
        world
            .run_unit_script(&assets, id, viewport, &mut random, Some(pass))
            .unwrap(),
        first
    );
    assert_eq!(world.unit(id).unwrap(), &before);
}

fn vm_with_argument(module: Module, argument: u16) -> Vm {
    let code = EmcScript {
        order: vec![0],
        bytecode: [0x2300, argument, 0x8002]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    let program = Program::decode(module, &code).unwrap();
    let mut vm = Vm::new(&program, 0).unwrap();
    assert_eq!(vm.step(&program).unwrap(), Step::Advanced);
    vm
}

#[test]
fn unit_callbacks_preserve_operand_identity_delay_and_heading_across_release() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut random = GameRandom::new([72, 29, 181]);
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let other = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    let heading = i16::from(world.unit(other).unwrap().heading().units());
    let operand = target_word(Target::Unit(other)).unwrap();
    let from = world.unit(actor).unwrap().position().unwrap();
    let to = world.unit(other).unwrap().position().unwrap();
    let delay = vm_with_argument(Module::Unit, 37);
    let request = |slot| CallbackRequest {
        module: Module::Unit,
        slot,
    };
    assert_eq!(
        world
            .unit_callback(&assets, actor, request(16), &delay, &mut random)
            .unwrap()
            .unwrap()
            .reply,
        CallbackReply {
            value: 7,
            delay: Some(7)
        }
    );
    assert_eq!(
        world.unit_callback(
            &assets,
            UnitId(usize::MAX),
            request(16),
            &delay,
            &mut random
        ),
        Err(HostError::Live(LiveError::MissingUnit))
    );
    assert_eq!(
        world.unit_callback(
            &assets,
            actor,
            request(16),
            &vm_with_argument(Module::Build, 38),
            &mut random
        ),
        Err(HostError::WrongModule)
    );

    let context = vm_with_argument(Module::Unit, operand);
    for (slot, expected) in [
        (3, from.source_word_distance(to) as i16),
        (6, i16::from(assets.geometry.bearing(from, to).units())),
        (13, 0),
        (17, 1),
        (45, OperandClass::Unit as i16),
        (46, operand_index(operand) as i16),
        (56, heading),
        (59, 0),
    ] {
        let reply = world
            .unit_callback(&assets, actor, request(slot), &context, &mut random)
            .unwrap();
        assert_eq!(reply.unwrap().reply.value, expected, "UNIT[{slot}]");
    }

    world.release_unit(&assets, other).unwrap();
    let own_heading = i16::from(world.unit(actor).unwrap().heading().units());
    for (slot, expected) in [
        (3, -1),
        (6, own_heading),
        (45, -1),
        (56, heading),
        (59, 0),
        (62, -1),
    ] {
        let reply = world
            .unit_callback(&assets, actor, request(slot), &context, &mut random)
            .unwrap();
        assert_eq!(reply.unwrap().reply.value, expected, "UNIT[{slot}]");
    }
}

#[test]
fn reissuing_a_destination_keeps_the_route_but_a_retired_map_marker_clears_it() {
    use crate::world::route::Route;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let victim = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    let alias = Cell { x: 35, y: 36 };
    world.map.at_mut(alias).unit = Some(victim);
    world.release_unit(&assets, victim).unwrap();
    assert_eq!(world.map.at(alias).unit, Some(victim));
    let waypoint = Target::Cell(Cell { x: 29, y: 31 });
    world.request_unit_destination(&assets, actor, Some(waypoint)).unwrap();
    let route = Route {
        steps: vec![Direction::East, Direction::South],
        cost: 27,
        terminated: true,
    };
    world.unit_mut(actor).unwrap().motion.route.install(&route);
    for target in [Some(waypoint), Some(Target::Unit(victim)), None] {
        world.request_unit_destination(&assets, actor, target).unwrap();
        let unit = world.unit(actor).unwrap();
        assert_eq!(unit.movement_target, Some(waypoint));
        assert_eq!(unit.motion.route.directions().collect::<Vec<_>>(), route.steps);
    }

    world.request_unit_destination(&assets, actor, Some(Target::Cell(alias))).unwrap();
    let unit = world.unit(actor).unwrap();
    assert_eq!(unit.movement_target, None);
    assert_eq!(unit.motion.route.next(), None);
}

#[test]
fn field_queries_keep_entity_and_admission_words_distinct_and_read_the_selected_axis() {
    use crate::world::motion::Orientation;

    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let actor = world.map.at(cell).unit.unwrap();
    let kind = world.unit(actor).unwrap().kind.id();
    let rank = world.field_allocations.issued_global_rank(actor).unwrap();
    let waypoint = Target::Cell(Cell { x: 34, y: 39 });
    world.reveal_radius(&assets, cell, 1).unwrap();
    let unit = world.unit_mut(actor).unwrap();
    unit.motion.primary = Orientation::new(Heading::from_byte(31));
    unit.motion.primary.desired = Heading::from_byte(75);
    unit.motion.secondary = Orientation::new(Heading::from_byte(143));
    unit.motion.secondary.desired = Heading::from_byte(178);
    unit.motion.destination = waypoint.inline_position();
    unit.movement_target = Some(waypoint);
    unit.attack_target = Some(waypoint);
    unit.home = Some(waypoint);
    unit.motion.speed.throttle = 67;
    unit.combat.reload = 11;
    unit.scenario_linked = true;
    assets.catalog.fields[kind].movement_flags |= 4;
    let word = target_word(waypoint).unwrap() as i16;
    for (selector, expected) in [
        (1, word),
        (3, actor.0 as i16),
        (4, 31),
        (5, word),
        (6, word),
        (7, kind as i16),
        (8, target_word(Target::Unit(actor)).unwrap() as i16),
        (9, 67),
        (10, 44),
        (11, 1),
        (12, 0),
        (13, 4),
        (14, house.id() as i16),
        (15, 1),
        (16, 31),
        (17, 44),
        (18, 0),
        (19, 1),
        (41, 0),
    ] {
        assert_eq!(
            world.query_unit_with_words(&assets, actor, selector, OperandWords::Entity),
            Ok(Some(expected)),
            "UNIT query {selector}" // coverage-exclude: The diagnostic is formatted only when the assertion fails.
        );
    }
    assets.catalog.fields[kind].stats.flags |= 0x40;
    for (selector, expected) in [(3, rank as i16), (16, 143), (17, 35), (18, 1)] {
        assert_eq!(
            world.query_unit_with_words(&assets, actor, selector, OperandWords::Admission),
            Ok(Some(expected))
        );
    }
}

#[test]
fn harvesters_keep_raw_waypoints_and_leave_a_reserved_refinery_link_alone() {
    use crate::mission::FieldKind;

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let refinery = world
        .buildings()
        .iter()
        .find(|b| b.owner == house && b.kind.id() == 12)
        .unwrap()
        .id;
    let mut random = GameRandom::new([55, 163, 114]);
    let incumbent = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let harvester = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(16).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let waypoint = Target::Cell(world.unit(incumbent).unwrap().cell().unwrap());
    assert_eq!(
        world.assign_script_destination(&assets, harvester, Some(waypoint)),
        Ok(())
    );
    assert_eq!(
        world.unit(harvester).unwrap().movement_target,
        Some(waypoint)
    );
    assert_eq!(
        world.set_script_attack_target(&assets, harvester, Some(waypoint)),
        Ok(None)
    );
    assert_eq!(world.unit(harvester).unwrap().attack_target, None);

    world.link_facility(&assets, incumbent, refinery).unwrap();
    let building = Target::Building(refinery);
    assert_eq!(
        world.assign_script_destination(&assets, harvester, Some(building)),
        Ok(())
    );
    assert_eq!(
        world.unit(harvester).unwrap().movement_target,
        Some(waypoint)
    );
    assert_eq!(world.facility_link(refinery), Some(incumbent));

    world.unlink_transport(&assets, incumbent);
    assert_eq!(
        world.assign_script_destination(&assets, harvester, Some(building)),
        Ok(())
    );
    assert_eq!(
        world.unit(harvester).unwrap().movement_target,
        Some(building)
    );
}

#[test]
fn a_scripted_sandworm_keeps_its_approach_until_it_reaches_the_waypoint() {
    use crate::mission::{FieldKind, MissionDefinition, Order, Setup, UnitSpawn};

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    let kind = FieldKind::from_id(25).unwrap();
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind,
        cell: Cell { x: 34, y: 32 },
        health: HealthRatio::from_raw(256),
        heading: Heading::from_byte(0),
        order: Order::Guard,
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let worm = world
        .units()
        .iter()
        .find(|unit| unit.kind == kind)
        .unwrap()
        .id;
    let approach = Cell { x: 36, y: 32 };
    let old = Target::Cell(approach);
    let next = Target::Cell(Cell { x: 39, y: 35 });
    assert_eq!(
        world.set_script_attack_target(&assets, worm, Some(old)),
        Ok(Some(old))
    );
    assert_eq!(
        world.set_script_attack_target(&assets, worm, Some(next)),
        Ok(Some(old))
    );
    assert_eq!(world.unit(worm).unwrap().movement_target, Some(old));

    world.unit_mut(worm).unwrap().location = UnitLocation::Deployed(Position {
        x: i32::from(approach.x) * 256,
        y: i32::from(approach.y) * 256,
    });
    assert_eq!(
        world.set_script_attack_target(&assets, worm, Some(next)),
        Ok(Some(next))
    );
    assert_eq!(world.unit(worm).unwrap().movement_target, Some(next));
    assert_eq!(
        world.set_script_attack_target(&assets, worm, None),
        Ok(Some(next))
    );
    world.unit_mut(worm).unwrap().location = UnitLocation::Deployed(Position {
        x: 39 * 256,
        y: 35 * 256,
    });
    assert_eq!(
        world.set_script_attack_target(&assets, worm, None),
        Ok(None)
    );
    assert_eq!(world.unit(worm).unwrap().attack_target, None);
    assert_eq!(world.unit(worm).unwrap().movement_target, Some(next));
}

#[test]
fn movement_callbacks_clear_destination_and_stop_speed_independently() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut random = GameRandom::new([72, 29, 181]);
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let waypoint = Target::Cell(Cell { x: 31, y: 30 });
    let waypoint_word = target_word(waypoint).unwrap();
    let mut invoke = |world: &mut World, slot, arg| {
        let vm = vm_with_argument(Module::Unit, arg);
        world
            .unit_callback(
                &assets,
                actor,
                CallbackRequest {
                    module: Module::Unit,
                    slot,
                },
                &vm,
                &mut random,
            )
            .unwrap()
            .unwrap()
            .reply
            .value
    };
    assert_eq!(invoke(&mut world, 5, waypoint_word), 0);
    assert_eq!(world.unit(actor).unwrap().movement_target, Some(waypoint));
    world.unit_mut(actor).unwrap().scenario_linked = true;
    assert!(invoke(&mut world, 27, 460) > 0);
    let speed = world.unit(actor).unwrap().motion.speed;
    assert_eq!(speed.throttle, 191);
    assert_eq!(invoke(&mut world, 5, 0), 0);
    assert_eq!(world.unit(actor).unwrap().movement_target, None);
    assert_eq!(world.unit(actor).unwrap().motion.speed, speed);

    assert_eq!(invoke(&mut world, 26, 0), 0);
    assert_eq!(world.unit(actor).unwrap().motion.speed, Speed::default());
    assert_eq!(invoke(&mut world, 19, (-15i16) as u16), 0);
    assert_eq!(world.unit(actor).unwrap().animation_frame, 15);
    assert_eq!(invoke(&mut world, 48, 0), 0);
    assert_eq!(
        operand_class(invoke(&mut world, 48, waypoint_word) as u16),
        OperandClass::Inline
    );
    assert_eq!(invoke(&mut world, 50, 9), 1);
    assert_eq!(invoke(&mut world, 47, waypoint_word), 1);
}

#[test]
fn building_callbacks_report_the_current_cargo_state_and_gate_audio_by_owner() {
    use crate::{audio::dispatch::Cue, world::refinery::CargoStatus};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut random = GameRandom::new([72, 29, 181]);
    let friendly = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let rival = world.map.at(Cell { x: 45, y: 43 }).building.unwrap();
    let mut invoke = |world: &mut World, id, slot, arg| {
        let vm = vm_with_argument(Module::Build, arg);
        world
            .building_callback_with_words(
                &assets,
                id,
                CallbackRequest {
                    module: Module::Build,
                    slot,
                },
                &vm,
                &mut random,
                OperandWords::Entity,
                None,
            )
            .unwrap()
    };
    assert_eq!(
        invoke(&mut world, friendly, 0, 18).unwrap().reply.delay,
        Some(3)
    );
    assert_eq!(invoke(&mut world, friendly, 4, 2).unwrap().reply.value, 0);
    assert_eq!(
        invoke(&mut world, friendly, 13, 0).unwrap().reply.value,
        CargoStatus::Ready as i16
    );
    assert_eq!(
        invoke(&mut world, friendly, 4, 0xfffe).unwrap().reply.value,
        0
    );
    assert_eq!(
        invoke(&mut world, friendly, 13, 0).unwrap().reply.value,
        CargoStatus::Empty as i16
    );
    assert!(invoke(&mut world, friendly, 4, 96).is_none());
    assert_eq!(invoke(&mut world, friendly, 14, 19).unwrap().reply.value, 0);
    assert_eq!(invoke(&mut world, rival, 14, 31).unwrap().reply.value, 0);
    assert!(world.sound_cues.contains(&Cue::Effect(19)));
    assert!(!world.sound_cues.contains(&Cue::Effect(31)));
    assert_eq!(invoke(&mut world, friendly, 15, 0).unwrap().reply.value, 0);
}

#[test]
fn facility_callbacks_resolve_direct_and_classless_operands_then_release_the_link() {
    use crate::mission::Order;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let refinery_word = target_word(Target::Building(refinery)).unwrap();
    let actor_word = target_word(Target::Unit(actor)).unwrap();
    let mut random = GameRandom::new([43, 97, 189]);

    let mut unit = |world: &mut World, slot, argument| {
        world
            .unit_callback(
                &assets,
                actor,
                CallbackRequest { module: Module::Unit, slot },
                &vm_with_argument(Module::Unit, argument),
                &mut random,
            )
            .unwrap()
            .map(|result| result.reply.value)
    };
    assert_eq!(unit(&mut world, 24, refinery_word), Some(1));
    assert_eq!(unit(&mut world, 24, 12), Some(refinery_word as i16));
    assert_eq!(unit(&mut world, 24, actor_word), Some(0));
    assert_eq!(unit(&mut world, 31, 0), Some(0));
    world.unit_mut(actor).unwrap().spice.has_load = true;
    assert_eq!(unit(&mut world, 31, 0), Some(1));

    world.unit_mut(actor).unwrap().combat.queued_order = Some(Order::Retreat);
    assert_eq!(unit(&mut world, 1, 5), Some(0));
    assert_eq!(world.unit(actor).unwrap().combat.queued_order, Some(Order::Retreat));
    assert_eq!(unit(&mut world, 29, 0), Some(0));
    assert_eq!(unit(&mut world, 59, refinery_word), Some(0));
    let missing = target_word(Target::Building(BuildingId(325))).unwrap();
    assert_eq!(unit(&mut world, 59, missing), Some(1));

    world.link_facility(&assets, actor, refinery).unwrap();
    world.unit_mut(actor).unwrap().movement_target = Some(Target::Building(refinery));
    let mut building = |world: &mut World, slot, argument| {
        world
            .building_callback_with_words(
                &assets,
                refinery,
                CallbackRequest { module: Module::Build, slot },
                &vm_with_argument(Module::Build, argument),
                &mut random,
                OperandWords::Entity,
                None,
            )
            .unwrap()
            .unwrap()
            .reply
            .value
    };
    assert_eq!(building(&mut world, 2, 0), actor_word as i16);
    assert_eq!(building(&mut world, 6, actor_word), 0);
    assert_eq!(world.unit(actor).unwrap().movement_target, None);
    assert_eq!(world.building(refinery).unwrap().access.reserved_for, None);
    world.release_unit(&assets, actor).unwrap();
    assert_eq!(building(&mut world, 6, actor_word), 0);
    assert!(world.unit(actor).is_none());
}

#[test]
fn building_vm_publishes_turret_and_reservation_registers_before_pending_callback() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let turret = world.map.at(Cell { x: 34, y: 27 }).building.unwrap();
    let aircraft_target = Target::Cell(Cell { x: 33, y: 32 });
    let unit = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let aim = world.script_target_word(aircraft_target).unwrap();
    let reservation = world.script_target_word(Target::Unit(unit)).unwrap();
    let program = Program::decode(
        Module::Build,
        &EmcScript {
            order: vec![0],
            bytecode: [0x2300, aim, 0x4902, 0x2300, reservation, 0x4904, 0x4e15, 0x4801]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        },
    )
    .unwrap();
    world.scripts.buildings.get_mut(&turret).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Build, program);
    let mut random = GameRandom::new([73, 87, 191]);

    assert_eq!(
        world.run_building_script(&assets, turret, &mut random, None),
        Ok(ScriptRun::Finished { executed: 3, reason: PassEnd::Budget })
    );
    let state = world.building(turret).unwrap();
    assert_eq!(state.construction.turret_target, Some(aircraft_target));
    assert_eq!(state.access.reserved_for, None);

    let pending = world.run_building_script(&assets, turret, &mut random, None).unwrap();
    let ScriptRun::Pending { request, pass, effect } = pending.clone() else {
        panic!("turret executed a refinery-only callback"); // coverage-exclude: The diagnostic runs only when the test fails.
    };
    assert_eq!(request.slot, 21);
    assert_eq!(effect, None);
    assert_eq!(world.building(turret).unwrap().access.reserved_for, Some(unit));
    assert_eq!(world.run_building_script(&assets, turret, &mut random, Some(pass)), Ok(pending));

    let program = Program::decode(Module::Build, &EmcScript {
        order: vec![0],
        bytecode: [0x2300, aim, 0x4904, 0x4801].into_iter().flat_map(u16::to_be_bytes).collect(),
    }).unwrap();
    world.scripts.buildings.get_mut(&turret).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Build, program);
    assert!(world.run_building_script(&assets, turret, &mut random, None).is_ok());
    assert_eq!(world.building(turret).unwrap().access.reserved_for, None);
}

#[test]
fn field_vm_store_publishes_its_transport_operand_without_dispatching_a_callback() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let unit = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let destination = Target::Building(refinery);
    let reservation = world.script_target_word(destination).unwrap();
    let program = program(&[0x2300, reservation, 0x4904, 0x4801]);
    world.scripts.units.get_mut(&unit).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Unit, program);
    let mut random = GameRandom::new([73, 87, 191]);
    let viewport = Viewport { origin: Cell { x: 20, y: 22 } };

    assert!(matches!(
        world.run_unit_script(&assets, unit, viewport, &mut random, None),
        Ok(ScriptRun::Finished { .. })
    ));
    assert_eq!(world.unit(unit).unwrap().transport.link, Some(destination));
    assert_eq!(world.building(refinery).unwrap().access.reserved_for, None);
}

#[test]
fn a_blocked_building_callback_resumes_before_the_structure_retires() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let origin = Cell { x: 27, y: 24 };
    let id = world.map.at(origin).building.unwrap();
    let kind = world.building(id).unwrap().kind;
    let shape = usize::from(assets.catalog.buildings[kind.id()].footprint_id);
    let correct_waves = assets.world_rules.demolition_waves[shape].clone();
    assets.world_rules.demolition_waves[shape][0] = vec![i16::MAX];
    let script = EmcScript {
        order: vec![0],
        bytecode: [0x4e16_u16, 0x4e17, 0x8002]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    let program = Program::decode(Module::Build, &script).unwrap();
    world.scripts.buildings.get_mut(&id).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Build, program);
    let seed = GameRandom::new([27, 69, 239]);
    let mut random = seed;
    let ScriptRun::Pending {
        request,
        pass,
        effect,
    } = world
        .run_building_script(&assets, id, &mut random, None)
        .unwrap()
    else {
        panic!("out-of-range explosion executed"); // coverage-exclude: The diagnostic runs only when the test fails.
    };
    assert_eq!(request.slot, 22);
    assert_eq!(
        effect,
        Some(crate::world::live::PendingEffect::Construction)
    );
    assert_eq!(world.map.at(origin).building, Some(id));
    assert_eq!(random, seed);

    assets.world_rules.demolition_waves[shape] = correct_waves;
    assert_eq!(
        world.run_building_script(&assets, id, &mut random, Some(pass)),
        Ok(ScriptRun::Finished {
            executed: 2,
            reason: PassEnd::Halted,
        })
    );
    assert_eq!(world.map.at(origin).building, None);
    assert!(world.building(id).is_none());
    assert!(!world.scripts.buildings.contains_key(&id));
    assert_ne!(random, seed);
}

#[test]
fn unit_script_reports_transport_pending_and_preserves_the_original_callback() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let origin = Cell { x: 23, y: 26 };
    let id = world.map.at(origin).unit.unwrap();
    let program = program(&[0x4e14, 0x4801]);
    world.scripts.units.get_mut(&id).unwrap().vm = Vm::new(&program, 0).unwrap();
    assets.programs.insert(Module::Unit, program);
    let viewport = Viewport { origin };
    let seed = GameRandom::new([31, 163, 47]);
    let mut random = seed;
    let result = world
        .run_unit_script(&assets, id, viewport, &mut random, None)
        .unwrap();
    let ScriptRun::Pending {
        request,
        pass,
        effect,
    } = result.clone()
    else {
        panic!("a ground vehicle cannot unload carrier cargo"); // coverage-exclude: The diagnostic runs only when the test fails.
    };
    assert_eq!(request.slot, 20);
    assert_eq!(effect, Some(crate::world::live::PendingEffect::Transport));
    assert_eq!(
        world.run_unit_script(&assets, id, viewport, &mut random, Some(pass)),
        Ok(result)
    );
    assert_eq!(world.map.at(origin).unit, Some(id));
    assert_eq!(random, seed);
}

mod dispatch_tests;
