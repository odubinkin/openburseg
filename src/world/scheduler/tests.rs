use super::*;
use crate::mission::{MissionDefinition, Setup};

fn fixture(assets: GameAssets, stage: u8) -> (GameAssets, World, Viewport) {
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, stage).unwrap();
    mission.setup.retain(|item| {
        !matches!(
            item,
            Setup::Unit(_) | Setup::Reinforcement(_) | Setup::Team(_)
        ) && !matches!(item, Setup::Structure(b) if b.kind.id() == 2)
    });
    mission.conditions.ending_flags = 0;
    let viewport = Viewport {
        origin: mission.initial_cells[0],
    };
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    for state in world.scripts.buildings.values_mut() {
        state.delay = 100;
    }
    for h in &mut world.houses {
        h.active = false;
    }
    world.houses[House::Atreides.id()].credits = 1000;
    world.starport_stock.fill(Some(3));
    (assets, world, viewport)
}

fn completed(progress: Progress) -> FrameReport {
    match progress {
        Progress::Completed(report) => report,
        other => panic!("unexpected progress: {other:?}"), // coverage-exclude: This diagnostic runs only when the test fails.
    }
}

#[test]
fn result_reload_retains_the_wrapped_outcome_deadline() {
    let (assets, world, _) = fixture(crate::test_fixtures::assets(), 5);
    let now = 0xffff_fff0;
    let mut simulation = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), now, u64::MAX);
    simulation.finish_mission_entry(&assets, false).unwrap();
    simulation.result = MissionOutcome::Defeat;
    simulation.finish_result_music(&assets);
    // 022CAA–022CBA stores C598 + 300 as a longword before the warm reload.
    assert_eq!(simulation.timing().outcome, 0x11c);

    let mut reloaded = simulation.reload_after_result(&assets).unwrap();
    assert_eq!(reloaded.timing().outcome, 0x11c);
    assert_eq!(reloaded.poll_outcome(0x1_0000_011c), None);
    assert!(reloaded.poll_outcome(0x1_0000_011d).is_some());
}

fn live_field_fixture(callback: u16, count: u8) -> (GameAssets, World, Viewport) {
    use crate::{
        emc::{Module, Program},
        mission::{Cell, FieldKind, Heading, HealthRatio, Order, Region, UnitSpawn},
        resources::EmcScript,
    };
    let (mut assets, _, _) = fixture(crate::test_fixtures::assets(), 5);
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
    mission.region = Region::Full;
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    mission.conditions.ending_flags = 0;
    for i in 0..count {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner: House::Atreides,
            kind: FieldKind::from_id(9).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: Cell {
                x: 24 + i * 3,
                y: 24,
            },
            heading: Heading::from_byte(64),
            order: Order::Guard,
        }));
    }
    for map in &mut assets.battlefield.maps {
        map.cells.fill(127);
    }
    // First actor executes exactly one real host callback; all
    // subsequent instructions stay at a harmless jump.
    let program = Program::decode(
        Module::Unit,
        &EmcScript {
            order: vec![0; 27],
            bytecode: [0x4e00 | callback, 0x8001u16]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        },
    )
    .unwrap();
    assets.programs.insert(Module::Unit, program);
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let view = Viewport {
        origin: Cell { x: 20, y: 20 },
    };
    (assets, world, view)
}

#[test]
fn native_field_lifecycle_display_before_input() {
    use crate::world::combat::effect::EffectPurpose;
    let (assets, mut world, viewport) = live_field_fixture(15, 3);
    let ids = world.field_active_order().to_vec();
    for id in &ids {
        world.scripts.units.get_mut(id).unwrap().delay = 100;
        assert!(world
            .map
            .sprite_publication(crate::world::map::MissionSprite::Body(*id))
            .is_some());
    }
    let (old, new, hidden) = (ids[0], ids[1], ids[2]);
    for id in [old, hidden] {
        world
            .start_field_effect(id, EffectPurpose::TargetFeedback, 24, 6, 36)
            .unwrap();
    }
    world.unit_mut(hidden).unwrap().combat.body_hidden = true;
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    sim.ending.next_poll = 1000;
    // The display callback happens before command input. The effect
    // armed by that input cannot consume the preceding observation.
    assert!(sim.sound_tick(&assets, 1));
    assert_eq!(
        sim.world()
            .unit(old)
            .unwrap()
            .combat
            .effect
            .display_countdown(),
        5
    );
    assert_eq!(
        sim.world()
            .unit(hidden)
            .unwrap()
            .combat
            .effect
            .display_countdown(),
        6
    );
    sim.world_mut()
        .unwrap()
        .start_field_effect(new, EffectPurpose::TargetFeedback, 24, 6, 36)
        .unwrap();
    completed(sim.advance(&assets, 1, viewport));
    for (id, pulse) in [(old, 5), (new, 6), (hidden, 6)] {
        let effect = sim.world().unit(id).unwrap().combat.effect;
        assert_eq!(effect.display_countdown(), pulse);
        assert_eq!(effect.remaining(), 23);
    }
    // Headless advance supplies precisely the missing observations.
    completed(sim.advance(&assets, 3, viewport));
    for (id, pulse) in [(old, 3), (new, 4), (hidden, 6)] {
        let effect = sim.world().unit(id).unwrap().combat.effect;
        assert_eq!(effect.display_countdown(), pulse);
        assert_eq!(effect.remaining(), 21);
    }
}

#[test]
fn native_scheduler_observed_field_interruption_holds_secondary() {
    let (assets, mut world, viewport) = live_field_fixture(15, 3);
    let ids = world.field_active_order().to_vec();
    for id in &ids {
        world.scripts.units.get_mut(id).unwrap().delay = 9;
    }
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    sim.ending.next_poll = 1000;
    for phase in [
        Phase::Teams,
        Phase::Buildings,
        Phase::Houses,
        Phase::BuildingsAgain,
    ] {
        let mut trial = sim.clone();
        trial.phase = phase;
        let before_rng = trial.random;
        let r = completed(trial.advance_observed(&assets, 1, viewport, |boundary| {
            boundary == PassBoundary::Actor(Actor::Unit(ids[0]))
        }));
        assert_eq!(r.units, 1);
        assert!(r.interrupted && r.secondary_skipped);
        assert_eq!(trial.phase(), phase);
        assert_eq!(trial.tick(), 1);
        assert_eq!(trial.world.scripts.units[&ids[0]].delay, 8);
        assert_eq!(trial.world.scripts.units[&ids[1]].delay, 9);
        assert_eq!(trial.world.scripts.units[&ids[2]].delay, 9);
        assert!(!r.team_due && r.building_due.is_none() && r.house_due.is_none());
        assert_eq!(trial.building, sim.building);
        assert_eq!(trial.house, sim.house);
        assert_eq!(trial.random, before_rng);
        let next = completed(trial.advance(&assets, 2, viewport));
        assert_eq!(next.units, 3);
        assert!(!next.interrupted && !next.secondary_skipped);
        assert_eq!(trial.phase(), phase.next(false));
        // No missed script deadline is replayed at the next tick.
        assert_eq!(trial.world.scripts.units[&ids[1]].delay, 9);
    }
    let (assets, world, viewport) = fixture(crate::test_fixtures::assets(), 5);
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    sim.phase = Phase::Buildings;
    sim.ending.next_poll = 1000;
    let r = completed(sim.advance_observed(&assets, 1, viewport, |boundary| {
        boundary == PassBoundary::FieldsFinished
    }));
    assert_eq!(r.units, 0);
    assert!(r.secondary_skipped && r.building_due.is_none());
    assert_eq!(sim.phase(), Phase::Buildings);
}

#[test]
fn native_scheduler_observed_secondary_interruption_rules() {
    let (assets, world, viewport) = fixture(crate::test_fixtures::assets(), 5);
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    sim.ending.next_poll = 1000;
    sim.phase = Phase::Buildings;
    let placed: Vec<_> = sim
        .world
        .buildings()
        .iter()
        .filter(|b| b.placed())
        .collect();
    let actors = placed.len();
    let first = placed[0].id;
    let side = |b: &crate::world::Building| {
        usize::from(b.owner != sim.world.mission.house || b.health == 0)
    };
    let countable = |b: &crate::world::Building| !matches!(b.kind.id(), 0 | 1 | 14 | 15 | 16);
    let first_side = countable(placed[0]).then(|| side(placed[0]));
    let expected = [0, 1].map(|group| {
        let visited = placed
            .iter()
            .filter(|b| side(b) == group && countable(b))
            .count();
        let restored = first_side != Some(group)
            && sim
                .world
                .related_buildings(&assets.world_rules, group == 0)
                .next()
                .is_some();
        visited + usize::from(restored)
    });
    let r = completed(sim.advance_observed(&assets, 1, viewport, |boundary| {
        boundary == PassBoundary::Actor(Actor::Building(first))
    }));
    assert!(r.interrupted && !r.secondary_skipped);
    assert_eq!(r.buildings, actors);
    assert_eq!(sim.building_counts, expected);
    assert_eq!(sim.phase(), Phase::Houses);
    sim.world.houses[House::Harkonnen.id()].active = true;
    sim.world.houses[House::Atreides.id()].active = true;
    sim.world.houses[House::Atreides.id()].credits = 999;
    sim.world.credit_floor = 0;
    sim.house.deadlines = [1000; 6];
    sim.house.stock_deadline = 1000;
    let r = completed(sim.advance_observed(&assets, 2, viewport, |boundary| {
        matches!(boundary, PassBoundary::Actor(Actor::House(_)))
    }));
    assert_eq!(r.houses, 1);
    assert!(r.interrupted && !r.secondary_skipped);
    assert_eq!(sim.current_owner, House::Harkonnen);
    assert_eq!(sim.world.credit_floor, 1000);
    assert_eq!(sim.phase(), Phase::BuildingsAgain);

    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_) | Setup::Team(_)));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    assert!(world.teams().len() > 1);
    world.house_automation.fill(true);
    for state in &mut world.scripts.teams {
        state.delay = 9;
    }
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    sim.ending.next_poll = 1000;
    let r = completed(sim.advance_observed(&assets, 1, viewport, |boundary| {
        boundary == PassBoundary::Actor(Actor::Team(0))
    }));
    assert_eq!(r.teams, 1);
    assert!(r.interrupted && !r.secondary_skipped);
    assert_eq!(sim.world.scripts.teams[0].delay, 8);
    assert_eq!(sim.world.scripts.teams[1].delay, 9);
    assert_eq!(sim.phase(), Phase::Buildings);
}

#[test]
fn native_scheduler_waiting_frigate_and_suspended_field_skip() {
    use crate::mission::{Cell, FieldKind, Heading};
    use crate::world::{combat::effect::EffectPurpose, geometry::Position, UnitLocation};
    let (assets, mut world, viewport) = live_field_fixture(15, 1);
    let actor = world.field_active_order()[0];
    world.scripts.units.get_mut(&actor).unwrap().delay = 9;
    let mut rng = GameRandom::new([0, 6, 0]);
    world
        .relink_owner(&assets, actor, House::Harkonnen, false)
        .unwrap();
    let ship = world
        .create_transport_actor(
            &assets,
            House::Atreides,
            FieldKind::from_id(26).unwrap(),
            UnitLocation::Deployed(Position::center(Cell { x: 30, y: 30 })),
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let reserve = world
        .create_transport_actor(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(9).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(ship).unwrap().transport.frigate_waiting = true;
    world.starport.outstanding = 1;
    for id in [ship, reserve] {
        world
            .start_field_effect(id, EffectPurpose::TargetFeedback, 20, 8, 38)
            .unwrap();
        world.scripts.units.get_mut(&id).unwrap().delay = 9;
    }
    let mut sim = MissionSimulation::new(world, rng, 0, 10000);
    sim.ending.next_poll = 1000;
    let r = completed(sim.advance(&assets, 1, viewport));
    assert_eq!((r.units, r.skipped_frigates), (1, 1));
    assert_eq!(sim.current_owner, House::Harkonnen);
    for id in [ship, reserve] {
        assert_eq!(sim.world.unit(id).unwrap().combat.effect.remaining(), 20);
        assert_eq!(sim.world.scripts.units[&id].delay, 9);
    }
    sim.world.starport.outstanding = 0;
    let r = completed(sim.advance(&assets, 2, viewport));
    assert_eq!((r.units, r.skipped_frigates), (2, 0));
    assert!(!sim.world.unit(ship).unwrap().transport.frigate_waiting);
    assert_eq!(sim.world.unit(ship).unwrap().combat.effect.remaining(), 19);
    assert_eq!(
        sim.world.unit(reserve).unwrap().combat.effect.remaining(),
        20
    );
}

#[test]
fn native_scheduler_live_roster_compaction_and_blocked_retry() {
    let (assets, mut world, viewport) = live_field_fixture(15, 4);
    let ids = world.field_active_order().to_vec();
    for &id in &ids[1..] {
        world.scripts.units.get_mut(&id).unwrap().delay = 9;
    }
    // Actor 0 releases itself through UNIT[15]. The source increments
    // its positional cursor and skips actor 1, shifted into index 0.
    // Actor 2 blocks after the release has already committed.
    world.scripts.units.remove(&ids[2]);
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    let blocked = sim.advance(&assets, 1, viewport);
    let Progress::Blocked { report, at } = blocked else {
        panic!("expected a blocked actor after compaction: {blocked:?}"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    assert_eq!(report.units, 1);
    assert_eq!(at.actor, Actor::Unit(ids[2]));
    assert_eq!(at.reason, BlockReason::Host(HostError::MissingContext));
    assert!(sim.world().unit(ids[0]).is_none());
    assert_eq!(sim.world().field_active_order(), &ids[1..]);
    assert_eq!(sim.world().scripts.units[&ids[1]].delay, 9);
    assert_eq!(sim.world().scripts.units[&ids[3]].delay, 9);
    let rng = sim.random().state();
    assert_eq!(sim.advance(&assets, 100, viewport), blocked);
    assert_eq!(sim.random().state(), rng);
    // Repair the deliberately missing test context without exposing
    // a mutable world during a blocked pass to gameplay callers.
    sim.world.scripts.units.insert(
        ids[2],
        super::super::scripts::ScriptState {
            vm: crate::emc::Vm::inactive(crate::emc::Module::Unit),
            delay: 9,
        },
    );
    let report = completed(sim.advance(&assets, 100, viewport));
    assert_eq!((report.tick, report.units), (1, 3));
    assert_eq!(sim.world().scripts.units[&ids[1]].delay, 9);
    assert_eq!(sim.world().scripts.units[&ids[2]].delay, 8);
    assert_eq!(sim.world().scripts.units[&ids[3]].delay, 8);
}

#[test]
fn native_scheduler_live_roster_visits_new_projectile_in_same_pass() {
    use crate::mission::{Cell, Heading};
    use crate::world::{geometry::Position, traversal::Target};
    let (assets, mut world, viewport) = live_field_fixture(8, 1);
    let shooter = world.field_active_order()[0];
    let from = world.unit(shooter).unwrap().position().unwrap();
    let target = Cell { x: 27, y: 24 };
    let bearing = assets.geometry.bearing(from, Position::center(target));
    let actor = world.unit_mut(shooter).unwrap();
    actor.motion.primary.current = Heading::from_byte(bearing.units());
    actor.motion.primary.desired = actor.motion.primary.current;
    actor.motion.secondary.current = actor.motion.primary.current;
    actor.motion.secondary.desired = actor.motion.primary.current;
    actor.attack_target = Some(Target::Cell(target));
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    let report = completed(sim.advance(&assets, 1, viewport));
    assert_eq!(sim.world().units().len(), 2, "UNIT[8] created a shot");
    assert_eq!(
        report.units, 2,
        "the appended projectile participates immediately" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    let shot = &sim.world().units()[1];
    assert!((18..=24).contains(&shot.kind.id()));
}

#[test]
fn native_scheduler_runs_repair_stock_and_phase_cadence() {
    let (assets, mut world, viewport) = fixture(crate::test_fixtures::assets(), 1);
    let id = world
        .buildings
        .iter()
        .find(|b| b.owner == House::Atreides && b.kind.id() == 8)
        .unwrap()
        .id;
    let max = world.building(id).unwrap().health;
    world.damage_building(&assets, id, 28).unwrap();
    world.set_building_repair(&assets, id, true).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    assert_eq!(sim.advance(&assets, 0, viewport), Progress::Waiting);
    assert_eq!(
        completed(sim.advance(&assets, 1, viewport)).phase,
        Phase::Teams
    );
    assert_eq!(sim.world().building(id).unwrap().health, max - 28);
    let build = completed(sim.advance(&assets, 2, viewport));
    assert!(build.building_due.unwrap().economy);
    assert_eq!(sim.world().building(id).unwrap().health, max - 14);
    assert_eq!(sim.world().scripts.buildings[&id].delay, 99);
    assert_eq!(sim.advance(&assets, 2, viewport), Progress::Waiting);
    let house = completed(sim.advance(&assets, 3, viewport));
    assert!(house.house_due.unwrap().stock);
    assert_eq!(
        sim.world().starport_stock[house.replenished.unwrap()],
        Some(4)
    );
    let build = completed(sim.advance(&assets, 4, viewport));
    assert_eq!(build.phase, Phase::BuildingsAgain);
    assert!(!build.building_due.unwrap().economy);
    assert_eq!(sim.world().building(id).unwrap().health, max - 14);
    let gap = completed(sim.advance(&assets, 100, viewport));
    assert_eq!(gap.phase, Phase::Teams);
    assert_eq!(gap.elapsed_ticks, 96);
    let build = completed(sim.advance(&assets, 101, viewport));
    assert!(build.building_due.unwrap().economy);
    assert_eq!(sim.world().building(id).unwrap().health, max);
    assert_eq!(sim.world().scripts.buildings[&id].delay, 98);
}

#[test]
fn native_scheduler_field_and_team_automation_gate() {
    let assets = crate::test_fixtures::assets();
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 4).unwrap();
    mission.setup.push(Setup::Team(crate::mission::TeamSpawn {
        owner: House::Harkonnen,
        script_entry: 0,
        movement_class: 1,
        min_members: 2,
        max_members: 3,
    }));
    let mut retained_unit = false;
    let mut retained_team = false;
    mission.setup.retain(|item| match item {
        Setup::Unit(u) => {
            let keep = !retained_unit && u.owner == House::Atreides;
            retained_unit |= keep;
            keep
        }
        Setup::Team(_) => {
            let keep = !retained_team;
            retained_team = true;
            keep
        }
        Setup::Reinforcement(_) => false,
        _ => true,
    });
    assert!(retained_unit && retained_team);
    mission.conditions.ending_flags = 0;
    let viewport = Viewport {
        origin: mission.initial_cells[0],
    };
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let unit = world.units[0].id;
    let team_owner = world.teams[0].owner;
    world.scripts.units.get_mut(&unit).unwrap().delay = 5;
    world.scripts.teams[0].delay = 3;
    let mut inactive = MissionSimulation::new(world.clone(), GameRandom::new([0, 6, 0]), 0, 10000);
    let mut active = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    assert!(active.set_automated(team_owner, true));
    let a = completed(inactive.advance(&assets, 1, viewport));
    let b = completed(active.advance(&assets, 1, viewport));
    assert_eq!(a, b);
    assert_eq!(a.units, 1);
    assert_eq!(a.teams, 1);
    assert!(a.team_due);
    assert_eq!(active.world().scripts.units[&unit].delay, 4);
    assert_eq!(inactive.world().scripts.units[&unit].delay, 4);
    assert_eq!(inactive.world().scripts.teams[0].delay, 3);
    assert_eq!(active.world().scripts.teams[0].delay, 2);
    assert_eq!(active.random().state(), inactive.random().state());
}

#[test]
fn native_scheduler_blocked_actor_does_not_replay_completed_work() {
    let (assets, mut world, viewport) = fixture(crate::test_fixtures::assets(), 4);
    let first = world.buildings[0].id;
    let second = world.buildings[1].id;
    world.scripts.buildings.remove(&second);
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, 10000);
    completed(sim.advance(&assets, 1, viewport));
    let blocked = sim.advance(&assets, 2, viewport);
    let Progress::Blocked { report, at } = blocked else {
        panic!("unexpected {blocked:?}") // coverage-exclude: This diagnostic runs only when the test fails.
    };
    assert_eq!(report.buildings, 1);
    assert_eq!(at.actor, Actor::Building(second));
    assert_eq!(at.reason, BlockReason::Host(HostError::MissingContext));
    assert_eq!(sim.world().scripts.buildings[&first].delay, 99);
    let rng = sim.random().state();
    assert!(sim.world_mut().is_none());
    assert_eq!(sim.advance(&assets, 200, viewport), blocked);
    assert_eq!(sim.world().scripts.buildings[&first].delay, 99);
    assert_eq!(sim.random().state(), rng);
    assert_eq!(sim.tick(), 1);
    assert_eq!(sim.phase(), Phase::Buildings);
}
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_interactive_first_mission_commands() {
    use crate::mission::Cell;
    use crate::presentation::live::Camera;
    use crate::world::{
        control::{Control, Input, InputResult, Selection},
        geometry::cell_distance,
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let mut checked = 0;
    let mut repeated = 0;
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        let initial = World::from_assets(&assets, house, 1).unwrap();
        let viewport = Camera::new(&initial).viewport();
        for unit in initial.units().iter().filter(|u| {
            u.owner == house
                && u.position().is_some()
                && matches!(u.kind.id(), 2..=5|7..=10|12..=16)
        }) {
            let from = unit.cell().unwrap();
            let targets: Vec<_> = initial
                .map
                .cells()
                .iter()
                .enumerate()
                .filter_map(|(i, t)| {
                    let c = Cell::new((i % 64) as u8, (i / 64) as u8).unwrap();
                    (initial.map.active(c)
                        && t.unit.is_none()
                        && t.building.is_none()
                        && cell_distance(from, c) >= 5)
                        .then_some(c)
                })
                .collect();
            for &target in targets.iter().step_by((targets.len() / 4).max(1)).take(4) {
                let mut sim = MissionSimulation::new(
                    initial.clone(),
                    GameRandom::new([0, 6, 0]),
                    0,
                    u64::MAX,
                );
                let mut control = Control::default();
                let a = sim.apply_input(&assets, &mut control, Input::A(from), viewport);
                assert_eq!(a, Ok(InputResult::Changed));
                assert_eq!(
                    control.selection,
                    Some(Selection::Unit(unit.id)),
                    "{house:?} {from:?} initial selection" // coverage-exclude: This diagnostic runs only when the test fails.
                );
                assert_eq!(
                    sim.apply_input(&assets, &mut control, Input::A(target), viewport),
                    Ok(InputResult::Changed)
                );
                for tick in 1..=600 {
                    let progress = sim.advance(&assets, tick, viewport);
                    assert!(
                        matches!(progress, Progress::Completed(_)),
                        "{house:?} {:?} {from:?} -> {target:?} stopped at {tick}: {progress:?}", // coverage-exclude: This diagnostic runs only when the test fails.
                        unit.id
                    );
                }
                checked += 1;
                // After the original UNIT[59] boundary, verify that a
                // further real mouse-equivalent selection and order commit.
                let next = sim
                    .world()
                    .units()
                    .iter()
                    .find(|u| {
                        u.owner == house
                            && u.alive()
                            && matches!(u.kind.id(),2..=5|7..=10|12..=16)
                            && u.cell().is_some_and(|c| {
                                sim.world().map.at(c).unit == Some(u.id)
                                    && sim.world().map.at(c).building.is_none()
                                    && super::super::control::selectable(&assets, sim.world(), c)
                            })
                    })
                    .map(|u| (u.id, u.cell().unwrap()));
                let (next_id, next_cell) = next.expect("stock mission has a selectable actor");
                assert_eq!(
                    sim.apply_input(&assets, &mut control, Input::A(next_cell), viewport),
                    Ok(InputResult::Changed)
                );
                assert_eq!(control.selection, Some(Selection::Unit(next_id)));
                assert_eq!(
                    sim.apply_input(&assets, &mut control, Input::A(target), viewport),
                    Ok(InputResult::Changed)
                );
                for tick in 601..=1200 {
                    let progress = sim.advance(&assets, tick, viewport);
                    assert!(matches!(progress,Progress::Completed(_)), "{house:?} repeated order {next_cell:?} -> {target:?} stopped at {tick}: {progress:?}");
                }
                repeated += 1;
            }
        }
    }
    assert_eq!((checked, repeated), (60, 60));
    println!("60 initial and 60 repeated interactive orders; 72000 complete scheduler ticks");
}
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_palette_panel_transitions_freeze_world_and_use_stock_pixels() {
    use crate::{
        mission::{
            BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode,
            StructureSpawn,
        },
        presentation::{
            live::{self, Camera},
            palette::{FadeDirection, RasterFade, MISSION_FADE_DELAY},
        },
        world::control::{Control, Input, InputResult},
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
    mission
        .setup
        .retain(|s| !matches!(s, Setup::Structure(b) if b.kind.id() == 11));
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: House::Atreides,
        kind: BuildingKind::from_id(11).unwrap(),
        cell: Cell { x: 20, y: 20 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 72,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.starport_stock[9] = Some(2);
    for kind in [8, 11] {
        let (id, cell) = world
            .buildings()
            .iter()
            .find(|b| b.owner == House::Atreides && b.kind.id() == kind)
            .map(|b| (b.id, b.origin))
            .unwrap();
        let mut world = world.clone();
        world.map.at_mut(cell).overlay = 0;
        let camera = Camera::new(&world);
        let mut sim = MissionSimulation::new(world, GameRandom::new([147, 91, 130]), 0, u64::MAX);
        sim.enable_sound(Preferences::default());
        let mut control = Control::default();
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(cell), camera.viewport()),
            Ok(InputResult::Changed)
        );
        let mission_frame = live::render::render_battlefield(
            &assets,
            sim.world(),
            camera,
            &control,
            camera.initial_cursor(sim.world()),
            sim.credit().displayed,
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(cell), camera.viewport()),
            Ok(InputResult::Panel)
        );
        let (panel_frame, panel_palette) = live::production_panel_frame_observed(
            &assets,
            sim.world(),
            id,
            0,
            sim.credit().displayed,
            None,
            None,
            None,
        )
        .unwrap();
        let mission_palette = assets.battlefield.atlas.palette;
        let mut observed = 0u32;
        let before_random = sim.random();
        let before_credit = sim.credit();
        let before_phase = sim.phase();
        let before_music = sim.audio.as_ref().unwrap().music_deadline;
        let before_display = sim.display_tick();
        let before_health = sim.world().building(id).unwrap().health;
        for (frame, palette, direction) in [
            (&mission_frame, mission_palette, FadeDirection::Black),
            (&panel_frame, panel_palette, FadeDirection::Black),
            (&mission_frame, mission_palette, FadeDirection::Reveal),
        ] {
            let max = palette
                .iter()
                .flat_map(|&c| [c >> 1 & 7, c >> 5 & 7, c >> 9 & 7])
                .max()
                .unwrap();
            let passes = if direction == FadeDirection::Black {
                max + 1
            } else {
                1
            };
            let waits = u32::from(passes * MISSION_FADE_DELAY);
            let mut fade = RasterFade::new(frame.clone(), palette, direction);
            for i in 1..=waits {
                sim.panel_transition_tick();
                observed += 1;
                assert_eq!(fade.observe(), i == waits);
            }
            let result = fade.raster().unwrap();
            match direction {
                FadeDirection::Black => {
                    assert!(
                        result.fade == 7
                            || result
                                .picture
                                .as_ref()
                                .unwrap()
                                .colors
                                .iter()
                                .all(|&c| c == 0)
                    )
                }
                FadeDirection::Reveal => assert_eq!(&result, frame),
            }
        }
        assert_eq!(sim.tick(), 0);
        assert_eq!(sim.phase(), before_phase);
        assert_eq!(sim.random(), before_random);
        assert_eq!(sim.credit(), before_credit);
        assert_eq!(sim.world().building(id).unwrap().health, before_health);
        assert_eq!(sim.display_tick(), before_display.wrapping_add(observed));
        assert_eq!(
            sim.audio.as_ref().unwrap().music_deadline,
            before_music.wrapping_sub(observed as u16)
        );
        assert_eq!(control.panel, Some(id));
    }
}

#[test]
fn native_product_panel_integrates_rng_render_and_commands() {
    use crate::{
        presentation::live::{self, Camera},
        world::control::{product::ProductModal, Control, Input, InputResult},
    };
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let (id, cell) = world
        .buildings()
        .iter()
        .find(|b| b.owner == House::Atreides && b.kind.id() == 8)
        .map(|b| (b.id, b.origin))
        .unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0x6b, 0x93, 0xf1]), 0, u64::MAX);
    sim.enable_sound(Preferences::default());
    sim.world_mut().unwrap().buildings[id.0].health = assets.catalog.buildings[8].stats.max_health;
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Panel)
    );
    let grid = sim.world().ordinary_product_grid(&assets, id);
    assert_eq!(grid[..3], [-1, -4, -5]);
    let positions = assets.live.product_positions();
    let mut modal = ProductModal::new(sim.display_tick(), 0, positions[0]);
    let (initial, _) = live::production_panel_frame_observed(
        &assets,
        sim.world(),
        id,
        0,
        sim.credit().displayed,
        None,
        Some(&modal),
        None,
    )
    .unwrap();
    let before = sim.random();
    for i in 0..12 {
        assert_eq!(
            sim.advance_product_panel(
                &assets,
                &mut control,
                &mut modal,
                if i == 0 { 8 } else { 0 },
                None,
                viewport
            ),
            Ok(InputResult::Panel)
        );
    }
    assert_eq!(modal.selection, 1);
    assert!(!modal.moving());
    assert_eq!(sim.tick(), 0);
    assert_eq!(sim.display_tick(), 12);
    assert_ne!(sim.random(), before);
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 64, None, viewport),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, Some(id));
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 0, None, viewport),
        Ok(InputResult::Panel)
    );
    let slot = grid.iter().position(|&v| v == 9).unwrap();
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 0, Some(slot), viewport),
        Ok(InputResult::Panel)
    );
    assert_eq!(
        modal.power,
        assets
            .production
            .metadata(crate::catalog::Family::Building, 9)
            .unwrap()
            .power_shape
    );
    let (changed, _) = live::production_panel_frame_observed(
        &assets,
        sim.world(),
        id,
        slot,
        sim.credit().displayed,
        None,
        Some(&modal),
        None,
    )
    .unwrap();
    assert_ne!(initial, changed);
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 64, None, viewport),
        Ok(InputResult::Changed)
    );
    assert!(control.panel.is_none());
    assert_eq!(sim.world().building(id).unwrap().construction.choice, 9);
    let order = sim.world().building(id).unwrap().construction.production;
    assert!(order.is_some());
    // Re-selecting an active yard product must preserve the paid order.
    control.panel = Some(id);
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::Product(9), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        sim.world().building(id).unwrap().construction.production,
        order
    );
    assert_eq!(sim.tick(), 0);
    assert_eq!(sim.display_tick(), 16);
}

#[test]
fn native_interactive_production_commands() {
    use crate::mission::{BuildingKind, Cell};
    use crate::presentation::live::Camera;
    use crate::world::control::{Control, Input, InputResult, Selection};
    let assets = crate::test_fixtures::assets();
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        let world = World::from_assets(&assets, house, 1).unwrap();
        let (id, c) = world
            .buildings()
            .iter()
            .find(|b| b.owner == house && b.kind.id() == 8)
            .map(|b| (b.id, b.origin))
            .expect("stock construction yard");
        let viewport = Camera::new(&world).viewport();
        let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
        let mut control = Control::default();
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(c), viewport),
            Ok(InputResult::Changed)
        );
        assert_eq!(control.selection, Some(Selection::Building(id)));
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(c), viewport),
            Ok(InputResult::Panel)
        );
        let grid = assets.live.product_grid(&assets, sim.world(), id);
        let (product, place) = grid
            .iter()
            .copied()
            .filter(|&v| (0..19).contains(&v))
            .find_map(|v| {
                let kind = BuildingKind::from_id(v as u16).unwrap();
                (0..4096u16)
                    .map(|p| Cell::new((p & 63) as u8, (p >> 6) as u8).unwrap())
                    .find(|&p| sim.world().placement(&assets, house, kind, p).valid)
                    .map(|p| (v, p))
            })
            .expect("a buildable stock product");
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::Product(product), viewport),
            Ok(InputResult::Changed)
        );
        assert!(control.panel.is_none());
        let mut placed = false;
        for tick in 1..=2400 {
            let progress = sim.advance(&assets, tick, viewport);
            assert!(
                matches!(progress, Progress::Completed(_)),
                "{house:?} construction {product} tick {tick}: {progress:?}" // coverage-exclude: This diagnostic runs only when the test fails.
            );
            if !placed && control.ready_placement(sim.world()).is_some() {
                assert_eq!(
                    sim.apply_input(&assets, &mut control, Input::A(place), viewport),
                    Ok(InputResult::Changed)
                );
                placed = true;
                assert!(control.ready_placement(sim.world()).is_none());
                assert_eq!(
                    sim.apply_input(&assets, &mut control, Input::A(c), viewport),
                    Ok(InputResult::Panel)
                );
                assert_eq!(
                    sim.apply_input(&assets, &mut control, Input::B, viewport),
                    Ok(InputResult::Changed)
                );
            }
        }
        assert!(placed, "{house:?} product did not complete");
    }
}
