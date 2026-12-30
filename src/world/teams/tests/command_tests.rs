//! TEAM callbacks and acquisition with authored mission actors.

use super::*;
use crate::{
    emc::{Program, Step},
    resources::EmcScript,
    world::BuildingId,
};

const OWNER: House = House::Atreides;

fn team(world: &mut World, assets: &GameAssets) -> TeamId {
    world
        .create_team(
            assets,
            TeamSpawn {
                owner: OWNER,
                script_entry: 0,
                movement_class: 1,
                min_members: 1,
                max_members: 3,
            },
        )
        .unwrap()
        .unwrap()
}

#[test]
fn team_callbacks_share_the_outer_script_transaction() {
    use crate::world::WORLD_CLONES;

    for slot in 5..=7u16 {
        let mut assets = test_fixtures::assets();
        let program = Program::decode(
            Module::Team,
            &EmcScript {
                order: vec![0; 5],
                bytecode: [0x440a, 0x4e00 | slot, 0x4801]
                    .into_iter()
                    .flat_map(u16::to_be_bytes)
                    .collect(),
            },
        )
        .unwrap();
        assets.programs.insert(Module::Team, program);
        let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
        let team = team(&mut world, &assets);
        let mut random = GameRandom::new([86, 23, 151]);
        let seed = random;
        // The TEAM budget is one instruction, so push the argument first.
        world
            .run_team_script(&assets, team, &mut random, None)
            .unwrap();
        let clones = WORLD_CLONES.with(|count| count.get());
        assert!(world
            .run_team_script(&assets, team, &mut random, None)
            .is_ok());
        assert_eq!(
            WORLD_CLONES.with(|count| count.get()) - clones,
            1,
            "slot {slot}"
        );
        assert_eq!(world.scripts.teams[team.0].vm.pc(), Some(2));
        assert_eq!(random, seed);
    }
}

#[test]
fn team_recruitment_keeps_the_roster_when_the_source_relation_has_the_wrong_owner() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let own = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let rival = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            crate::mission::FieldKind::from_id(10).unwrap(),
            Cell { x: 22, y: 26 },
            Heading::from_byte(52),
            FieldPresence::Deployed,
            &mut GameRandom::new([93, 196, 46]),
        )
        .unwrap()
        .unwrap();
    for (actor, other) in [(own, rival), (rival, own)] {
        let owner = world.unit(actor).unwrap().owner;
        let group = assets.world_rules.related(OWNER, owner, OWNER);
        assert!(world
            .related_fields(&assets.world_rules, !group)
            .any(|unit| unit.id == other));
        let team = world
            .create_team(
                &assets,
                TeamSpawn {
                    owner,
                    script_entry: 0,
                    movement_class: 1,
                    min_members: 0,
                    max_members: 2,
                },
            )
            .unwrap()
            .unwrap();
        assert_eq!(world.recruit_team(&assets, team), Ok(0));
        assert!(world.team_state(team).unwrap().members().is_empty());
        assert_eq!(world.team_of(actor), None);
        assert_eq!(world.team_of(other), None);
    }
}

#[test]
fn a_team_script_resumes_its_pending_callback_without_restarting_the_entry() {
    let mut assets = test_fixtures::assets();
    let program = Program::decode(
        Module::Team,
        &EmcScript {
            order: vec![0; 5],
            bytecode: vec![0x4e, 1, 0x80, 0],
        },
    )
    .unwrap();
    assets.programs.insert(Module::Team, program.clone());
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let team = team(&mut world, &assets);
    let state = &mut world.scripts.teams[team.0];
    state.vm.result = 291;
    let mut pass = state.begin_pass(&program, PassPolicy::Team).unwrap();
    assert!(matches!(
        pass.advance(state, &program),
        Ok(PassStep::Callback(CallbackRequest { slot: 1, .. }))
    ));
    let mut random = GameRandom::new([52, 77, 218]);
    let seed = random;
    assert!(matches!(
        world.run_team_script(&assets, team, &mut random, Some(pass)),
        Ok(ScriptRun::Finished { executed: 1, .. })
    ));
    assert_eq!(world.scripts.teams[team.0].vm.result, 0);
    assert_eq!(world.scripts.teams[team.0].vm.pc(), Some(1));
    assert_eq!(random, seed);
}

#[test]
fn team_callback_reenters_another_entry_and_can_restore_its_initial_order() {
    let mut assets = test_fixtures::assets();
    let code = EmcScript {
        order: vec![0, 3],
        bytecode: [0x4401u16, 0x4e08, 0x8002, 0x4e09, 0x8004]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    let program = Program::decode(Module::Team, &code).unwrap();
    assets.programs.insert(Module::Team, program.clone());
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let team = team(&mut world, &assets);
    let mut argument = Vm::new(&program, 0).unwrap();
    assert_eq!(argument.step(&program).unwrap(), Step::Advanced);
    let request = |slot| CallbackRequest {
        module: Module::Team,
        slot,
    };
    let mut random = GameRandom::new([37, 105, 172]);
    assert_eq!(
        world.team_callback(&assets, team, &argument, request(8), &mut random),
        Ok(CallbackReply::value(0))
    );
    assert_eq!(world.team_state(team).unwrap().order, 1);
    assert_eq!(world.scripts.teams[team.0].vm.pc(), Some(3));
    assert_eq!(
        world.team_callback(&assets, team, &argument, request(9), &mut random),
        Ok(CallbackReply::value(0))
    );
    assert_eq!(world.team_state(team).unwrap().order, 0);
    assert_eq!(world.scripts.teams[team.0].vm.pc(), Some(0));
    assert_eq!(
        world.team_callback(&assets, team, &argument, request(9), &mut random),
        Ok(CallbackReply::value(0))
    );
    assert_eq!(world.scripts.teams[team.0].vm.pc(), Some(0));
    assert_eq!(
        world.team_callback(
            &assets,
            team,
            &Vm::inactive(Module::Unit),
            request(2),
            &mut random
        ),
        Err(HostError::WrongModule)
    );
}

#[test]
fn team_acquires_a_visible_hostile_actor_and_retains_its_shared_target_for_attack() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let team = team(&mut world, &assets);
    let member = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let target_cell = Cell { x: 22, y: 26 };
    let mut random = GameRandom::new([37, 105, 172]);
    world.attach_team(team, member).unwrap();
    let seed = random;
    assert_eq!(world.find_team_target(&assets, team, &mut random), Ok(None));
    assert_eq!(random, seed);
    let enemy = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            crate::mission::FieldKind::from_id(10).unwrap(),
            target_cell,
            Heading::from_byte(52),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let target = Target::Unit(enemy);
    assert_eq!(
        world.set_team_target(
            team,
            Some(Target::Building(BuildingId(usize::MAX / 2))),
            Staging::None
        ),
        Err(LiveError::InvalidPosition)
    );
    world.reveal_radius(&assets, target_cell, 2).unwrap();
    assert!(world.combat_visible(OWNER, target));
    assert_eq!(
        world.find_team_target(&assets, team, &mut random),
        Ok(Some(target))
    );
    assert_eq!(world.team_state(team).unwrap().target, Some(target));
    assert_eq!(world.team_state(team).unwrap().staging, Staging::None);
    let old = random;
    world
        .set_team_target(team, Some(target), Staging::Ready)
        .unwrap();
    assert_eq!(
        world.find_team_target(&assets, team, &mut random),
        Ok(Some(target))
    );
    assert_eq!(world.team_state(team).unwrap().staging, Staging::Ready);
    assert_eq!(random, old);

    let vm = Vm::inactive(Module::Team);
    let inspect = |slot| CallbackRequest {
        module: Module::Team,
        slot,
    };
    assert_eq!(
        world.team_callback(&assets, team, &vm, inspect(2), &mut random),
        Ok(CallbackReply::value(1))
    );
    assert_eq!(
        world
            .team_callback(&assets, team, &vm, inspect(13), &mut random)
            .unwrap()
            .value as u16,
        world.team_target_word(Some(target))
    );
    assert_eq!(
        world.team_callback(&assets, team, &vm, inspect(7), &mut random),
        Ok(CallbackReply::value(0))
    );
    assert_eq!(world.unit(member).unwrap().attack_target, Some(target));
}

#[test]
fn a_team_can_prioritize_structures_and_reject_invalid_script_entry_changes() {
    let mut assets = test_fixtures::assets();
    assets.world_rules.buildings[8].target_weight = 1700;
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let team = team(&mut world, &assets);
    let member = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let center = Cell { x: 45, y: 43 };
    let target = Target::Building(world.map.at(center).building.unwrap());
    let mut random = GameRandom::new([39, 127, 191]);
    world.attach_team(team, member).unwrap();
    world.reveal_radius(&assets, center, 4).unwrap();
    world.team_states[team.0].order = 3;
    assert_eq!(
        world.find_team_target(&assets, team, &mut random),
        Ok(Some(target))
    );

    let state = world.team_state(team).unwrap().clone();
    let seed = random;
    let code = EmcScript {
        order: vec![0],
        bytecode: [0x2300_u16, 0x02dd, 0x4e08, 0x4801]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    let program = Program::decode(Module::Team, &code).unwrap();
    let mut vm = Vm::new(&program, 0).unwrap();
    assert_eq!(vm.step(&program), Ok(Step::Advanced));
    let request = |slot| CallbackRequest {
        module: Module::Team,
        slot,
    };
    assert!(matches!(
        world.team_callback(&assets, team, &vm, request(8), &mut random),
        Err(HostError::Script(_))
    ));
    assert_eq!(
        world.team_callback(&assets, team, &vm, request(15), &mut random),
        Err(HostError::WrongModule)
    );
    assert_eq!(world.team_state(team), Some(&state));
    assert_eq!(random, seed);
}

#[test]
fn staging_rejects_the_zero_operand_and_spends_four_attempts_on_inactive_cells() {
    use crate::mission::{MissionDefinition, Region};

    let assets = test_fixtures::assets();
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    mission.region = Region::Centered;
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let from = Cell { x: 44, y: 42 };
    let mut random = GameRandom::new([53, 71, 211]);
    let initial = random;
    assert_eq!(
        world.team_staging_cell(&assets, from, Cell { x: 0, y: 0 }, &mut random),
        None
    );
    assert_eq!(random, initial);
    let invalid = Cell { x: 1, y: 1 };
    assert_eq!(
        world.team_staging_cell(&assets, from, invalid, &mut random),
        None
    );
    let mut expected = initial;
    for _ in 0..8 {
        expected.next_byte();
    }
    assert_eq!(random, expected);
}

#[test]
fn team_attack_leaves_an_existing_order_and_random_stream_intact() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let team = team(&mut world, &assets);
    let member = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let mut random = GameRandom::new([53, 71, 211]);
    let rival = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            crate::mission::FieldKind::from_id(10).unwrap(),
            Cell { x: 22, y: 26 },
            Heading::from_byte(52),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let target = Some(Target::Unit(rival));
    let waypoint = Some(Target::Cell(Cell { x: 36, y: 30 }));
    let initial = random;
    world.attach_team(team, member).unwrap();
    world.attack_team(&assets, team, &mut random).unwrap();
    assert_eq!(random, initial);

    let site = Cell { x: 45, y: 43 };
    let building = world.map.at(site).building.unwrap();
    let kind = world.building(building).unwrap().kind;
    let absent = Target::Building(building);
    world
        .set_team_target(team, Some(absent), Staging::None)
        .unwrap();
    let shape = assets.catalog.buildings[kind.id()].footprint_id;
    assets.catalog.buildings[kind.id()].footprint_id = u16::MAX;
    assert_eq!(world.team_state(team).unwrap().target, Some(absent));
    world.attack_team(&assets, team, &mut random).unwrap();
    assert_eq!(world.team_state(team).unwrap().target, Some(absent));
    assert_eq!(random, initial);
    assets.catalog.buildings[kind.id()].footprint_id = shape;

    world.set_team_target(team, target, Staging::None).unwrap();
    world.request_combat_order(&assets, member, 0).unwrap();
    let actor = world.unit_mut(member).unwrap();
    actor.attack_target = target;
    actor.movement_target = waypoint;
    world.attack_team(&assets, team, &mut random).unwrap();
    assert_eq!(random, initial);
    assert_eq!(world.unit(member).unwrap().movement_target, waypoint);
    assert_eq!(world.unit(member).unwrap().attack_target, target);

    let kind = world.unit(member).unwrap().kind;
    world.unit_mut(member).unwrap().movement_target = None;
    assets.catalog.fields[kind.id()].attack_range = 1;
    world.attack_team(&assets, team, &mut random).unwrap();
    assert_eq!(random, initial);
    assert_eq!(world.unit(member).unwrap().movement_target, None);

    assets.catalog.fields[kind.id()].attack_range = 3;
    let mut expected = random;
    expected.range(0, 127);
    world.attack_team(&assets, team, &mut random).unwrap();
    assert_eq!(random, expected);
    assert_eq!(world.unit(member).unwrap().attack_target, target);
    assert_eq!(world.unit(member).unwrap().order, Order::Move);
}

#[test]
fn team_rally_callback_preserves_a_member_already_in_formation() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let program = Program::decode(
        Module::Team,
        &EmcScript {
            order: vec![0],
            bytecode: [0x440au16, 0x4e05, 0x4801]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        },
    )
    .unwrap();
    assets.programs.insert(Module::Team, program);
    let team = team(&mut world, &assets);
    let member = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    world.attach_team(team, member).unwrap();
    world.team_centroid(team).unwrap();
    let seed = GameRandom::new([66, 151, 248]);
    let mut random = seed;
    for _ in 0..2 {
        assert!(matches!(
            world.run_team_script(&assets, team, &mut random, None),
            Ok(ScriptRun::Finished { executed: 1, .. })
        ));
    }
    assert_eq!(world.scripts.teams[team.0].vm.result, 0);
    assert_eq!(world.unit(member).unwrap().order, Order::AreaGuard);
    assert_eq!(world.unit(member).unwrap().movement_target, None);
    assert_eq!(random, seed);
}

#[test]
fn team_attack_uses_the_target_cell_when_the_formation_offset_is_occupied() {
    use crate::mission::FieldKind;

    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let team = team(&mut world, &assets);
    let member = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let unit = world.unit(member).unwrap();
    let kind = unit.kind;
    let dest = Position::center(Cell { x: 35, y: 34 });
    let mut random = GameRandom::new([19, 137, 203]);
    let mut expected_random = random;
    let angle = Heading::from_byte(
        assets
            .geometry
            .bearing(dest, unit.position().unwrap())
            .units()
            .wrapping_add(expected_random.range(0, 127))
            .wrapping_sub(64),
    );
    let target_cell = dest.cell().unwrap();
    let (range, offset) = (2..=12)
        .filter_map(|range| {
            assets
                .geometry
                .fixed_motion(dest, range << 8, angle)
                .impact_cell()
                .map(|cell| (range, cell))
        })
        .find(|&(_, cell)| cell != target_cell && !world.map.at(cell).has_registered_object())
        .unwrap();
    let meta = &mut assets.catalog.fields[kind.id()];
    meta.stats.flags |= 0x40;
    meta.attack_range = range;
    let target = Some(Target::Cell(target_cell));
    world.attach_team(team, member).unwrap();
    world.set_team_target(team, target, Staging::None).unwrap();
    let mut open_ground = world.clone();
    open_ground
        .attack_team(&assets, team, &mut random.clone())
        .unwrap();
    assert_eq!(
        open_ground.unit(member).unwrap().movement_target,
        Some(Target::Cell(offset))
    );

    assert!(world
        .create_positioned_ground(
            &assets,
            OWNER,
            FieldKind::from_id(10).unwrap(),
            offset,
            Heading::from_byte(0),
            FieldPresence::Deployed,
            &mut GameRandom::new([33, 125, 187]),
        )
        .unwrap()
        .is_some());
    world.attack_team(&assets, team, &mut random).unwrap();

    let unit = world.unit(member).unwrap();
    assert_eq!(unit.movement_target, target);
    assert_eq!(unit.attack_target, target);
    assert_eq!(random, expected_random);
}
