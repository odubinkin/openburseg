//! Scheduler retries against generated actor programs.

use super::*;
use crate::{
    emc::Module,
    mission::{Cell, TeamSpawn},
    presentation::live::Camera,
    test_fixtures,
    world::control::Control,
};

#[test]
fn repairing_a_missing_team_program_resumes_the_original_pass_without_replaying_fields() {
    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|setup| !matches!(setup, Setup::Team(_)));
    mission.setup.push(Setup::Team(TeamSpawn {
        owner: house,
        script_entry: 0,
        movement_class: 1,
        min_members: 1,
        max_members: 4,
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let unit = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    world.scripts.units.get_mut(&unit).unwrap().delay = 8;
    let viewport = Camera::new(&world).viewport();
    let mut resumed = MissionSimulation::new(world, GameRandom::new([47, 183, 137]), 0, u64::MAX);
    assert!(resumed.set_automated(house, true));
    let mut continuous = resumed.clone();
    let expected = continuous.advance(&assets, 1, viewport);
    let Progress::Completed(report) = expected else {
        panic!("generated reference mission must finish the actor pass"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(report.teams, 1);
    assert!(report.units > 0);

    let program = assets.programs.remove(&Module::Team).unwrap();
    let blocked = resumed.advance(&assets, 1, viewport);
    let Progress::Blocked { report, at } = blocked else {
        panic!("the unloaded team program did not suspend its actor pass"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(report.tick, 1);
    assert_eq!(report.teams, 0);
    assert_eq!(at.actor, Actor::Team(0));
    assert_eq!(at.reason, BlockReason::Host(HostError::MissingContext));
    assert_eq!(resumed.world().scripts.units[&unit].delay, 7);
    assert!(!resumed.set_automated(house, false));
    assert!(resumed
        .leave_control_mode(&assets, &mut Control::default())
        .unwrap_err()
        .to_string()
        .contains("control exit during frame work"));
    let other_viewport = Viewport {
        origin: Cell { x: 46, y: 38 },
    };
    let frozen_random = resumed.random();
    assert_eq!(resumed.advance(&assets, 500, other_viewport), blocked);
    assert_eq!(resumed.random(), frozen_random);

    let team_before = resumed.world().scripts.teams[0].clone();
    // A generated randomized wait with no operand reaches the callback,
    // then fails. The attempted instruction must leave its VM unchanged.
    let invalid_wait = crate::resources::EmcScript {
        order: vec![0],
        bytecode: [0x4e0au16, 0x8000]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    };
    assets.programs.insert(
        Module::Team,
        crate::emc::Program::decode(Module::Team, &invalid_wait).unwrap(),
    );
    let Progress::Blocked { at, .. } = resumed.advance(&assets, 501, other_viewport) else {
        panic!("the wait without an operand must block the team callback"); // coverage-exclude: Only reached when the assertion fails.
    };
    assert_eq!(at.actor, Actor::Team(0));
    assert_eq!(
        at.reason,
        BlockReason::Host(HostError::Script(crate::emc::Error("missing EMC argument")))
    );
    assert_eq!(resumed.world().scripts.teams[0], team_before);
    assert_eq!(resumed.random(), frozen_random);

    assets.programs.insert(Module::Team, program);
    assert_eq!(resumed.advance(&assets, 502, other_viewport), expected);
    assert_eq!(resumed.tick(), 1);
    assert_eq!(resumed.random(), continuous.random());
    assert_eq!(resumed.world().scripts.units[&unit].delay, 7);
    assert_eq!(
        resumed.world().scripts.teams,
        continuous.world().scripts.teams
    );
}

#[test]
fn a_retired_terrain_queue_entry_blocks_and_retries_its_own_build_callback() {
    use crate::mission::BuildingKind;

    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|entry| matches!(entry, Setup::Map(_) | Setup::House(_) | Setup::Unit(_)));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let kind = BuildingKind::from_id(14).unwrap();
    let rank = world.begin_terrain_placement(house, kind, 43);
    assert_eq!(world.begin_terrain_placement(house, kind, 47), rank);
    world.release_terrain_admission(rank);
    assert_eq!(world.retained_terrain_health(kind), Some((47, 47)));
    let viewport = Camera::new(&world).viewport();
    let mut simulation = MissionSimulation::new(world, GameRandom::new([51, 93, 177]), 0, u64::MAX);
    simulation.phase = Phase::Buildings;
    let program = assets.programs.remove(&Module::Build).unwrap();

    let mut before_deadline = simulation.clone();
    before_deadline.building.deadlines[2] = 8;
    let Progress::Completed(early) = before_deadline.advance(&assets, 1, viewport) else {
        panic!("a retained BUILD without a due callback should complete"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert!(!early.building_due.unwrap().scripts);
    assert_eq!(early.buildings, 1);
    assert_eq!(
        before_deadline.world().retained_terrain_health(kind),
        Some((47, 47))
    );

    let first = simulation.advance(&assets, 1, viewport);
    let Progress::Blocked { report, at } = first else {
        panic!("the retained BUILD visit must wait for its program"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(report.buildings, 0);
    assert_eq!(at.actor, Actor::RetainedTerrain(kind));
    assert_eq!(at.reason, BlockReason::Host(HostError::MissingContext));
    assert!(report.units > 0);
    let frozen = simulation.random();
    assert_eq!(simulation.advance(&assets, 11, viewport), first);
    assert_eq!(simulation.random(), frozen);

    assets.programs.insert(Module::Build, program);
    let Progress::Completed(completed) = simulation.advance_observed(&assets, 12, viewport, |at| {
        at == PassBoundary::Actor(Actor::RetainedTerrain(kind))
    }) else {
        panic!("the restored program must finish the original pass"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(completed.tick, 1);
    assert_eq!(completed.buildings, 1);
    assert_eq!(completed.units, report.units);
    assert!(completed.interrupted);
    assert_eq!(
        simulation.world().retained_terrain_health(kind),
        Some((47, 47))
    );
    assert_eq!(simulation.outcome(), MissionOutcome::Defeat);
    assert_eq!(
        simulation.advance(&assets, 2, viewport),
        Progress::Ended(MissionOutcome::Defeat)
    );
}

#[test]
fn a_suspended_product_panel_keeps_observed_actor_passes_waiting() {
    use crate::world::control::{Input, InputResult};

    let assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut simulation = MissionSimulation::new(world, GameRandom::new([51, 93, 177]), 0, u64::MAX);
    let yard = Cell { x: 27, y: 24 };
    let mut control = Control::default();
    for expected in [InputResult::Changed, InputResult::Panel] {
        assert!(simulation.observe_gameplay_tick(&assets, |_| ()).is_some());
        assert_eq!(
            simulation.apply_input_with_panel_wait(
                &assets,
                &mut control,
                Input::A(yard),
                viewport,
                true,
            ),
            Ok(expected)
        );
    }
    assert!(simulation.suspended_panel.is_some());
    let random = simulation.random();
    assert_eq!(
        simulation.advance_observed(&assets, 93, viewport, |_| {
            panic!("an actor was visited while the product panel was active"); // coverage-exclude: Suspended modal passes return before invoking the observation callback.
        }), // coverage-exclude: The observation callback cannot complete during a suspended modal pass.
        Progress::Waiting
    );
    assert_eq!(simulation.tick(), 0);
    assert_eq!(simulation.random(), random);
}

#[test]
fn a_repaired_building_visual_retries_the_same_build_visit() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let yard = world.map.building_at(Cell { x: 27, y: 24 }).unwrap();
    let kind = world.building(yard).unwrap().kind;
    let visual = &mut world.buildings[yard.0].construction.visual;
    visual.initialized = true;
    visual.marker_timer = 1;
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([51, 93, 177]), 0, u64::MAX);
    sim.phase = Phase::Buildings;
    let mut reference = sim.clone();
    let expected = reference.advance(&assets, 1, viewport);
    assert!(matches!(expected, Progress::Completed(_)));

    let shape = usize::from(assets.catalog.buildings[kind.id()].footprint_id);
    let offset = assets.world_rules.building_marker_offsets[shape];
    assets.world_rules.building_marker_offsets[shape] = i16::MAX;
    let blocked = sim.advance(&assets, 1, viewport);
    let Progress::Blocked { report, at } = blocked else {
        panic!("the invalid marker offset must block the BUILD visit"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(at.actor, Actor::Building(yard));
    assert_eq!(
        at.reason,
        BlockReason::Host(HostError::Live(LiveError::InvalidPosition))
    );
    assert_eq!(report.buildings, 0);
    assert_eq!(
        sim.world()
            .building(yard)
            .unwrap()
            .construction
            .visual
            .marker_timer,
        1
    );
    let random = sim.random();
    assert_eq!(sim.advance(&assets, 13, viewport), blocked);
    assert_eq!(sim.random(), random);
    assets.world_rules.building_marker_offsets[shape] = offset;
    assert_eq!(sim.advance(&assets, 14, viewport), expected);
    assert_eq!(sim.random(), reference.random());
    assert_eq!(
        sim.world().building(yard).unwrap().construction.visual,
        reference
            .world()
            .building(yard)
            .unwrap()
            .construction
            .visual,
    );
}

#[test]
fn a_missing_unit_program_blocks_the_house_before_committing_a_harvester_delivery() {
    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission.setup.retain(|record| match record {
        Setup::Map(_) | Setup::House(_) => true,
        Setup::Structure(spawn) => spawn.owner == house && spawn.kind.id() == 12,
        _ => false,
    });
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([51, 93, 177]), 0, u64::MAX);
    sim.phase = Phase::Houses;
    let mut reference = sim.clone();
    let expected = reference.advance(&assets, 1, viewport);
    assert!(matches!(expected, Progress::Completed(_)));
    assert_eq!(reference.world().units().len(), 2);

    let program = assets.programs.remove(&Module::Unit).unwrap();
    let blocked = sim.advance(&assets, 1, viewport);
    let Progress::Blocked { report, at } = blocked else {
        panic!("the missing UNIT program must suspend the delivery"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(report.houses, 0);
    assert_eq!(at.actor, Actor::House(house));
    assert!(sim.world().units().is_empty());
    let random = sim.random();
    assert_eq!(sim.advance(&assets, 7, viewport), blocked);
    assert_eq!(sim.random(), random);

    assets.programs.insert(Module::Unit, program);
    assert_eq!(sim.advance(&assets, 8, viewport), expected);
    assert_eq!(sim.random(), reference.random());
    assert_eq!(sim.world().units(), reference.world().units());
}

#[test]
fn a_failed_palace_target_search_preserves_the_missile_and_countdown() {
    use crate::mission::{
        BuildingKind, FieldKind, HealthRatio, Region, Reinforcement, StructureMode, StructureSpawn,
    };

    let assets = test_fixtures::assets();
    let house = House::Harkonnen;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission.region = Region::Full;
    mission
        .setup
        .retain(|record| matches!(record, Setup::Map(_) | Setup::House(_)));
    let palace_cell = Cell { x: 29, y: 30 };
    let obstruction = Cell { x: 1, y: 1 };
    for (cell, kind) in [(palace_cell, 2), (obstruction, 9)] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: house,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    mission.setup.push(Setup::Reinforcement(Reinforcement {
        slot: 0,
        owner: house,
        kind: FieldKind::from_id(9).unwrap(),
        location_code: 1,
        delay_passes: 31,
        repeat: false,
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let palace = world.map.building_at(palace_cell).unwrap();
    assert!(world.map.building_at(obstruction).is_some());
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([0x55; 3]);
    assert!(world
        .palace_action(&assets, palace, None, viewport, &mut random)
        .unwrap());
    let missile = world.palace.missile.unwrap();
    assert_eq!(world.palace.missile_countdown, 7);
    for remaining in (1..7).rev() {
        world
            .palace_house_tick(&assets, viewport, &mut random)
            .unwrap();
        assert_eq!(world.palace.missile_countdown, remaining);
    }
    for y in 1..=62 {
        for x in 1..=62 {
            world.map.at_mut(Cell { x, y }).unit = Some(missile);
        }
    }
    let seed = GameRandom::controlled(0, 0, 0);
    let mut sim = MissionSimulation::new(world, seed, 0, u64::MAX);
    sim.phase = Phase::Houses;
    sim.house.stock_deadline = 60;
    let blocked = sim.advance(&assets, 1, viewport);
    let Progress::Blocked { report, at } = blocked else {
        // coverage-exclude-start: This diagnostic runs only when the gameplay test fails.
        panic!("the full destination domain must block the Palace visit");
        // coverage-exclude-end
    };
    assert_eq!(report.houses, 0);
    assert_eq!(at.actor, Actor::Palace);
    assert_eq!(
        at.reason,
        BlockReason::Host(HostError::Live(LiveError::Pending(
            PendingEffect::Transport
        )))
    );
    assert_eq!(sim.world().palace.missile, Some(missile));
    assert!(sim.world().unit(missile).is_some());
    assert_eq!(sim.world().palace.missile_countdown, 1);
    assert_eq!(sim.random(), seed);
    assert_eq!(sim.advance(&assets, 21, viewport), blocked);
}

#[test]
fn a_nonconverging_music_selector_blocks_display_and_warm_entry_without_advancing_them() {
    let assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let seed = GameRandom::controlled(0, 0, 0);
    let mut sim = MissionSimulation::new(world, seed, 17, u64::MAX);
    sim.enable_sound(Preferences::default());
    let audio = sim.audio.as_mut().unwrap();
    assert!(audio.music(&assets.audio.maps, 8, &mut sim.random));
    audio.music_deadline = u16::MAX;
    let old_audio = audio.clone();
    let timing = sim.timing();
    assert!(!sim.sound_tick_projected(&assets, |_, _, _| {
        panic!("blocked music must prevent display projection"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    }));
    assert_eq!(sim.display_tick(), 17);
    assert_eq!(sim.timing(), timing);
    assert_eq!(sim.random(), seed);
    assert_eq!(sim.audio.as_ref(), Some(&old_audio));
    assert!(sim
        .finish_mission_entry(&assets, false)
        .unwrap_err()
        .to_string()
        .contains("entry music selection blocked"));
    assert_eq!(sim.timing(), timing);
    assert_eq!(sim.random(), seed);
    assert!(!sim.resume_pause(&assets));

    sim.random = GameRandom::new([97, 145, 242]);
    assert!(sim.resume_pause(&assets));
    let mut observed = false;
    assert!(sim.sound_tick_projected(&assets, |_, _, _| observed = true));
    assert!(observed);
    assert_eq!(sim.display_tick(), 18);
}

#[test]
fn retained_briefing_input_defers_the_first_gameplay_callback_for_one_pass() {
    use crate::{
        presentation::live::navigation::{Button, MissionEntryInput, Navigation},
        world::control::{Input, InputResult},
    };

    let assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let camera = Camera::new(&world);
    let viewport = camera.viewport();
    let mut simulation =
        MissionSimulation::new(world, GameRandom::new([59, 101, 223]), 0, u64::MAX);
    simulation.finish_mission_entry(&assets, true).unwrap();
    let mut control = Control::for_mission(simulation.world());
    let mut navigation = Navigation::cold_after_briefing(
        camera.initial_cursor(simulation.world()),
        MissionEntryInput {
            button: Some(Button::A),
            held: 64,
        },
    );
    let input = navigation
        .take_mission_entry_input(&mut simulation)
        .unwrap();
    assert_eq!(input, Input::A(Cell { x: 0, y: 0 }));
    assert_eq!(navigation.take_mission_entry_input(&mut simulation), None);
    assert_eq!(
        simulation.apply_input(&assets, &mut control, input, viewport),
        Ok(InputResult::Rejected)
    );
    assert!(simulation.first_callback_pending());

    let mut projected = false;
    simulation.project_gameplay_tick(|_, _, _| projected = true);
    assert!(!projected);
    assert!(matches!(
        simulation.advance(&assets, 1, viewport),
        Progress::Completed(_)
    ));
    assert!(simulation.first_callback_pending());
    assert_eq!(simulation.timing().credit_now, 0);
    assert!(matches!(
        simulation.advance(&assets, 2, viewport),
        Progress::Completed(_)
    ));
    assert!(!simulation.first_callback_pending());
    assert_eq!(simulation.game_tick(), 0);
    simulation.project_gameplay_tick(|_, _, _| projected = true);
    assert!(projected);
    assert!(matches!(
        simulation.advance(&assets, 3, viewport),
        Progress::Completed(_)
    ));
    assert_eq!(simulation.timing().credit_now, 1);
}

#[test]
fn a_blocked_reinforcement_retries_the_same_delivery_without_aging_its_reserve() {
    use crate::{
        mission::{FieldKind, Reinforcement},
        world::UnitLocation,
    };

    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission.setup.retain(|entry| {
        !matches!(
            entry,
            Setup::Unit(_) | Setup::Team(_) | Setup::Reinforcement(_)
        )
    });
    mission.setup.push(Setup::Reinforcement(Reinforcement {
        slot: 12,
        owner: house,
        kind: FieldKind::from_id(9).unwrap(),
        location_code: 6,
        delay_passes: 1,
        repeat: false,
    }));
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let payload = world.reinforcements()[0].unit;
    let viewport = Camera::new(&world).viewport();
    let mut stalled = MissionSimulation::new(world, GameRandom::new([77, 119, 193]), 0, u64::MAX);
    stalled.phase = Phase::Houses;
    let mut continuous = stalled.clone();
    let expected = continuous.advance(&assets, 1, viewport);
    let Progress::Completed(report) = expected else {
        panic!("the authored reinforcement should complete with its carrier program");
        // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(report.reinforcement.unwrap().loaded, 1);

    let program = assets.programs.remove(&Module::Unit).unwrap();
    let blocked = stalled.advance(&assets, 1, viewport);
    let Progress::Blocked { report, at } = blocked else {
        panic!("missing carrier program did not block the delivery"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(at.actor, Actor::Reinforcements);
    assert!(report.reinforcement.is_none());
    assert_eq!(stalled.tick(), 0);
    assert_eq!(stalled.world().reinforcements()[0].remaining_passes, 1);
    assert_eq!(
        stalled.world().unit(payload).unwrap().location,
        UnitLocation::Reserve
    );
    let before_retry = stalled.random();
    assert_eq!(stalled.advance(&assets, 973, viewport), blocked);
    assert_eq!(stalled.random(), before_retry);

    assets.programs.insert(Module::Unit, program);
    assert_eq!(stalled.advance(&assets, 974, viewport), expected);
    assert_eq!(stalled.tick(), 1);
    assert!(stalled.world().reinforcements().is_empty());
    assert_eq!(stalled.random(), continuous.random());
    let UnitLocation::InCarrier(carrier) = stalled.world().unit(payload).unwrap().location else {
        panic!("the original payload should be aboard its carrier"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(stalled.world().cargo_head(carrier), Some(payload));
}
