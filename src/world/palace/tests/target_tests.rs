//! Palace readiness and independently authored command targets.

use super::*;
use crate::{
    audio::dispatch::Cue,
    test_fixtures,
    world::{construction::status::Restriction, live::PendingEffect},
};

#[test]
fn a_hostile_palace_fires_on_recharge_only_after_its_owner_is_automated() {
    use crate::mission::{HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn};

    let assets = test_fixtures::assets();
    let player = House::Atreides;
    let enemy = House::Harkonnen;
    let origin = Cell { x: 40, y: 31 };
    let mut mission = MissionDefinition::from_assets(&assets, player, 5).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: enemy,
        kind: BuildingKind::from_id(2).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 59,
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
    let palace = world.map.at(origin).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([143, 91, 61]);
    let seed = random;
    let production = &mut world.buildings[palace.0].construction.palace;
    production.cooldown = 1;
    production.delay = 0;
    world.house_automation[enemy.id()] = false;
    let admissions = world.units().len();
    assert_eq!(
        world.palace_tick(&assets, palace, viewport, &mut random),
        Ok(())
    );
    assert_eq!(world.units().len(), admissions);
    assert_eq!(random, seed);
    assert!(world.building(palace).unwrap().construction.palace.ready);

    world.house_automation[enemy.id()] = true;
    assert_eq!(
        world.palace_tick(&assets, palace, viewport, &mut random),
        Ok(())
    );
    let missile = world
        .units()
        .iter()
        .find(|unit| unit.owner == enemy && unit.kind.id() == 18 && unit.position().is_some())
        .unwrap();
    assert_eq!(
        missile.position(),
        Some(world.palace.launch_origin[enemy.id()])
    );
    assert_eq!(missile.health, 500);
    assert!(world.sound_cues.contains(&Cue::Effect(27)));
    assert_eq!(world.palace.missile, None);
    assert_eq!(world.palace.missile_countdown, 0);
    assert!(world.building(palace).unwrap().construction.palace.cooldown > 0);
}

#[test]
fn a_full_saboteur_pool_preserves_the_charge_until_an_admission_is_released() {
    let assets = test_fixtures::assets();
    let house = House::Ordos;
    let (mut world, palace) = fixture(&assets, house);
    let view = Camera::new(&world).viewport();
    let kind = FieldKind::from_id(6).unwrap();
    let mut random = GameRandom::new([133, 39, 217]);
    let mut last = None;
    while world.field_capacity_available(kind) {
        last = world
            .create_transport_actor(
                &assets,
                house,
                kind,
                UnitLocation::Reserve,
                Heading::from_byte(56),
                &mut random,
            )
            .unwrap();
        assert!(last.is_some());
    }
    let saved = world.building(palace).unwrap().construction.palace;
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut random),
        Ok(false)
    );
    let palace_state = world.building(palace).unwrap();
    assert_eq!(palace_state.construction.palace, saved);
    assert_eq!(palace_state.access.occupant, None);

    world.release_unit(&assets, last.unwrap()).unwrap();
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut random),
        Ok(true)
    );
    let actor = world.units().last().unwrap();
    assert_eq!(actor.kind, kind);
    assert!(actor.position().is_some());
    assert!(world.building(palace).unwrap().construction.palace.cooldown > 0);
}

#[test]
fn palace_recharge_releases_a_saboteur_even_when_the_explosion_leaves_it_alive() {
    let assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Ordos);
    let view = Camera::new(&world).viewport();
    let mut random = GameRandom::new([143, 27, 193]);
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut random),
        Ok(true)
    );
    let actor = world.units().last().unwrap().id;
    let position = world.unit(actor).unwrap().position().unwrap();
    world.unit_mut(actor).unwrap().health = 2048;
    let charge = &mut world.buildings[palace.0].construction.palace;
    charge.delay = 0;
    charge.cooldown = 1;
    let mut blast_only = world.clone();
    blast_only
        .impact(&assets, 4, position, 500, None, &mut random.clone())
        .unwrap();
    assert!(blast_only.unit(actor).unwrap().health > 0);
    world
        .palace_tick(&assets, palace, view, &mut random)
        .unwrap();
    assert!(world
        .impact_cues
        .iter()
        .any(|cue| cue.effect == 4 && cue.position == position));
    assert!(world.unit(actor).is_none());
    assert!(world.palace_ready(palace));
}

#[test]
fn palace_recharge_accepts_a_saboteur_already_released_by_a_spice_bloom() {
    let assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Ordos);
    let view = Camera::new(&world).viewport();
    let mut random = GameRandom::new([153, 62, 141]);
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut random),
        Ok(true)
    );
    let actor = world.units().last().unwrap().id;
    let cell = world.unit(actor).unwrap().cell().unwrap();
    world.unit_mut(actor).unwrap().health = 1;
    // Lethal ground damage passes the packed cell as a subcell X
    // coordinate. That top-row read can reach a shared FIELD marker.
    let aftermath = Cell {
        x: (cell.index() / 256) as u8,
        y: 0,
    };
    let tile = world.map.at_mut(aftermath);
    tile.ground = 143;
    tile.overlay = 0;
    tile.revealed = true;
    tile.unit = Some(actor);
    assert_eq!(world.map.spice_class(&assets, aftermath), 14);
    let charge = &mut world.buildings[palace.0].construction.palace;
    charge.delay = 0;
    charge.cooldown = 1;

    assert_eq!(
        world.palace_tick(&assets, palace, view, &mut random),
        Ok(())
    );

    assert!(world.unit(actor).is_none());
    assert_eq!(world.map.at(cell).unit, None);
    assert!(world
        .impact_cues
        .iter()
        .any(|cue| cue.effect == 19 && cue.position == Position::center(aftermath)));
    assert!(world.palace_ready(palace));
}

#[test]
fn fremen_dispatches_against_field_building_and_empty_cell_targets() {
    let mut assets = test_fixtures::assets();
    assets.world_rules.fremen_counts[0] = 1;
    let (mut world, palace) = fixture(&assets, House::Atreides);
    let view = Camera::new(&world).viewport();
    let unit = Cell { x: 23, y: 26 };
    let unit_id = world.map.at(unit).unit.unwrap();
    let building = Cell { x: 45, y: 43 };
    let building_id = world.map.at(building).building.unwrap();
    let empty = Cell { x: 33, y: 33 };
    assert!(!world.map.at(empty).has_registration_target());
    let building_alias = Cell { x: 34, y: 33 };
    let vacant_alias = Cell { x: 35, y: 33 };
    let occupied = world.building(building_id).unwrap().admission.unwrap();
    let vacant = (0..crate::world::allocation::BUILD_ADMISSION_COUNT)
        .find(|index| world.structure_at_admission(*index).is_none())
        .unwrap();
    for (cell, rank) in [(building_alias, occupied), (vacant_alias, vacant)] {
        let tile = world.map.at(cell);
        assert!(!tile.has_field_registration() && !tile.has_building_registration());
        world
            .map
            .restore_registration_target(cell, rank, unit_id, None);
        assert!(world.map.at(cell).has_registration_target());
    }

    let mut failed = world.clone();
    let mut random = GameRandom::new([147, 91, 130]);
    let seed = random;
    let charge = world.building(palace).unwrap().construction.palace;
    let unit_module = crate::emc::Module::Unit;
    let program = assets.programs.remove(&unit_module).unwrap();
    assert_eq!(
        failed.palace_action(&assets, palace, Some(building_alias), view, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(failed.units(), world.units());
    assert_eq!(failed.building(palace).unwrap().construction.palace, charge);
    assert_eq!(random, seed);
    assets.programs.insert(unit_module, program);

    for (cell, attack, movement) in [
        (
            unit,
            Some(Target::Unit(unit_id)),
            Some(Target::Unit(unit_id)),
        ),
        (
            building,
            Some(Target::Building(building_id)),
            Some(Target::Building(building_id)),
        ),
        (
            building_alias,
            Some(Target::Building(building_id)),
            Some(Target::Building(building_id)),
        ),
        (vacant_alias, None, None),
        (empty, None, Some(Target::Cell(Cell { x: 63, y: 63 }))),
    ] {
        let mut mission = world.clone();
        let mut random = GameRandom::new([147, 91, 130]);
        assert_eq!(
            mission.palace_action(&assets, palace, Some(cell), view, &mut random),
            Ok(true)
        );
        let soldier = &mission.units()[world.units().len()];
        assert_eq!(soldier.owner, House::Fremen);
        assert_eq!(soldier.attack_target, attack);
        assert_eq!(soldier.movement_target, movement);
        assert_eq!(
            soldier.health,
            assets.catalog.fields[soldier.kind.id()].stats.max_health * 2
        );
    }
}

#[test]
fn fremen_consume_the_charge_when_the_troop_pool_is_full() {
    let mut assets = test_fixtures::assets();
    let kind = FieldKind::from_id(3).unwrap();
    assets.world_rules.fremen_types.fill(kind.id() as u16);
    assets.world_rules.fremen_counts[0] = 1;
    let house = House::Atreides;
    let (mut world, palace) = fixture(&assets, house);
    let view = Camera::new(&world).viewport();
    let mut rng = GameRandom::new([147, 91, 130]);
    while world.field_capacity_available(kind) {
        assert!(world
            .create_transport_actor(
                &assets,
                house,
                kind,
                UnitLocation::Reserve,
                Heading::from_byte(0),
                &mut rng,
            )
            .unwrap()
            .is_some());
    }
    world.buildings[palace.0].construction.palace.ready = true;
    world.buildings[palace.0].construction.palace.cooldown = 0;
    assert!(world.palace_ready(palace));
    let admissions = world.units().len();
    let mut rng = GameRandom::new([147, 91, 130]);
    let seed = rng;
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut rng),
        Ok(true)
    );
    assert_eq!(world.units().len(), admissions);
    assert!(!world.palace_ready(palace));
    assert_eq!(
        world.building(palace).unwrap().construction.palace.delay,
        Weapon::Fremen.delay()
    );
    assert_ne!(rng, seed);
}

#[test]
fn palace_aim_requires_the_current_charge_and_funding_restrictions_block_recharge() {
    let assets = test_fixtures::assets();
    let (mut world, id) = fixture(&assets, House::Harkonnen);
    let view = Camera::new(&world).viewport();
    let mut random = GameRandom::new([72, 51, 17]);
    world.buildings[id.0].construction.palace.cooldown = 0;
    world.buildings[id.0].construction.palace.ready = true;
    assert!(!world.palace_aim_cursor(id));
    world.palace.targeting = Some(id);
    assert!(world.palace_aim_cursor(id));
    assert!(world.palace_ready(id));
    world.buildings[id.0].construction.restriction = Some(Restriction::Structures);
    world.buildings[id.0].construction.palace.cooldown = 1;
    assert!(!world.palace_aim_cursor(id));
    assert!(!world.palace_ready(id));
    world.palace_tick(&assets, id, view, &mut random).unwrap();
    assert_eq!(world.building(id).unwrap().construction.palace.cooldown, 1);
    world.buildings[id.0].construction.restriction = None;
    world.palace_tick(&assets, id, view, &mut random).unwrap();
    assert!(world.palace_ready(id));
    assert_eq!(
        world.palace_launch(&assets, Cell { x: 20, y: 20 }, &mut random),
        Ok(None)
    );
}

#[test]
fn fremen_nested_probes_fall_back_after_the_last_visible_origin() {
    let assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Atreides);
    world.map.region = crate::mission::Region::Full;
    let obstruction = Cell { x: 1, y: 1 };
    world.map.at_mut(obstruction).building = Some(palace);
    let view = Viewport {
        origin: obstruction,
    };
    // Each cell probe rejects 31 pairs before it selects the visible
    // second cell. Every outer attempt therefore spends both budgets.
    let mut random = GameRandom::controlled_period(0, 62, 1, 2);
    let origin = world
        .fremen_spawn_origin(view, &mut random)
        .unwrap()
        .cell()
        .unwrap();
    assert!(!view.contains(origin));
    assert!(!world.map.at(origin).has_registered_object());
    assert_eq!(random.controlled_draws(), 32 * 2 * 32 * 2);
}

#[test]
fn fremen_random_origin_combines_axes_without_another_occupancy_test() {
    let assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Atreides);
    world.map.region = crate::mission::Region::Full;
    let crossed = Cell { x: 1, y: 2 };
    world.map.at_mut(crossed).building = Some(palace);
    let view = Viewport {
        origin: Cell { x: 24, y: 24 },
    };
    let mut random = GameRandom::controlled(0, 2, 1);
    assert_eq!(
        world.fremen_spawn_origin(view, &mut random),
        Ok(Position::center(crossed))
    );
    assert_eq!(random.controlled_draws(), 4);
}

#[test]
fn fremen_failures_preserve_rng_and_charge_in_visible_or_empty_domains() {
    let assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Atreides);
    world.map.region = crate::mission::Region::Full;
    let view = Viewport {
        origin: Cell { x: 1, y: 1 },
    };
    let mut random = GameRandom::controlled(0, 0, 0);
    let seed = random;
    let charge = world.building(palace).unwrap().construction.palace;
    let records = world.units().len();
    for y in 1..=62 {
        for x in 1..=62 {
            let cell = Cell { x, y };
            world.map.at_mut(cell).unit = Some(crate::world::UnitId(0));
        }
    }
    for (free, reason) in [
        (None, PendingEffect::Transport),
        (Some(view.origin), PendingEffect::Palace),
    ] {
        if let Some(cell) = free {
            world.map.at_mut(cell).unit = None;
        }
        assert_eq!(
            world.palace_action(&assets, palace, None, view, &mut random),
            Err(LiveError::Pending(reason))
        );
        assert_eq!(world.building(palace).unwrap().construction.palace, charge);
        assert_eq!(world.units().len(), records);
        assert_eq!(random, seed);
    }

    let free = Cell { x: 57, y: 55 };
    world.map.at_mut(free).unit = None;
    assert_eq!(
        world.fremen_spawn_origin(view, &mut random),
        Ok(Position::center(free))
    );
    assert_eq!(random.controlled_draws(), 32 * 2 * 2);
}

#[test]
fn palace_dispatch_checks_structure_type_and_preserves_an_invalid_reservation() {
    let assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Harkonnen);
    let target = Cell { x: 23, y: 26 };
    let view = Camera::new(&world).viewport();
    let seed = GameRandom::new([97, 21, 153]);
    let mut random = seed;
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    assert_eq!(
        world.palace_action(&assets, yard, Some(target), view, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.palace_tick(&assets, yard, view, &mut random), Ok(()));
    assert_eq!(world.palace_house_tick(&assets, view, &mut random), Ok(()));
    assert_eq!(random, seed);

    world.buildings[palace.0].destroying = true;
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut random),
        Err(LiveError::InvalidPosition)
    );
    world.buildings[palace.0].destroying = false;
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut random),
        Ok(true)
    );
    let reservation = world.palace.missile.unwrap();
    world.unit_mut(reservation).unwrap().location =
        UnitLocation::Deployed(Position::center(target));
    let before = random;
    let countdown = world.palace.missile_countdown;
    assert_eq!(
        world.palace_launch(&assets, target, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.palace.missile, Some(reservation));
    assert_eq!(world.palace.missile_countdown, countdown);
    assert_eq!(random, before);
}

#[test]
fn ai_palace_fires_only_when_the_roster_contains_a_hostile_structure() {
    let assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Harkonnen);
    let house = House::Harkonnen;
    let view = Camera::new(&world).viewport();
    let mut random = GameRandom::new([147, 91, 130]);
    world.houses[house.id()].human = false;
    let mut allied = world.clone();
    let opponents = allied
        .buildings()
        .iter()
        .filter_map(|building| (building.owner != house).then_some(building.id))
        .collect::<Vec<_>>();
    for id in opponents {
        allied.demolish_building(&assets, id).unwrap();
    }
    assert_eq!(
        allied.palace_action(&assets, palace, None, view, &mut random),
        Ok(true)
    );
    assert!(allied.palace.missile.is_none());
    assert!(allied
        .units()
        .iter()
        .all(|unit| unit.kind.id() != 18 || unit.position().is_none()));

    let mut random = GameRandom::new([147, 91, 130]);
    assert_eq!(
        world.palace_action(&assets, palace, None, view, &mut random),
        Ok(true)
    );
    let missile = world
        .units()
        .iter()
        .find(|unit| unit.kind.id() == 18 && unit.position().is_some())
        .unwrap();
    assert!(missile.position().is_some());
    assert!(world.sound_cues.contains(&Cue::Voice(-2)));
    assert!(world.palace.missile.is_none());
    assert_eq!(world.palace.missile_countdown, 0);
}

#[test]
fn a_full_projectile_pool_leaves_the_palace_charge_available_for_retry() {
    let assets = test_fixtures::assets();
    let house = House::Harkonnen;
    let (mut world, palace) = fixture(&assets, house);
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([43, 103, 191]);
    let before = world.building(palace).unwrap().construction.palace;
    world.houses[house.id()].active = false;
    let initial = random;
    assert_eq!(
        world.palace_action(&assets, palace, None, viewport, &mut random),
        Ok(false)
    );
    assert_eq!(world.building(palace).unwrap().construction.palace, before);
    assert_eq!(random, initial);
    world.houses[house.id()].active = true;

    let missile = FieldKind::from_id(18).unwrap();
    let decoy = Shot {
        origin: Position::center(Cell { x: 28, y: 36 }),
        kind: FieldKind::from_id(19).unwrap(),
        owner: house,
        strength: 29,
        target: Target::Cell(Cell { x: 40, y: 38 }),
        source: None,
        heavy_bullet: false,
    };
    let reservations = (0..crate::world::Category::for_kind(missile).capacity())
        .filter_map(|_| world.spawn_projectile(&assets, decoy, &mut random).unwrap())
        .collect::<Vec<_>>();
    assert!(!reservations.is_empty());
    assert!(!world.category_space(missile));
    let mut expected = random;
    expected.next_byte();
    assert_eq!(
        world.palace_action(&assets, palace, None, viewport, &mut random),
        Ok(false)
    );
    assert!(world.palace.missile.is_none());
    assert_eq!(world.palace.missile_countdown, 0);
    assert_eq!(world.building(palace).unwrap().construction.palace, before);
    assert_eq!(random, expected);

    world.release_unit_slot(&assets, reservations[0]).unwrap();
    assert_eq!(
        world.palace_action(&assets, palace, None, viewport, &mut random),
        Ok(true)
    );
    let weapon = world.unit(world.palace.missile.unwrap()).unwrap();
    assert_eq!(weapon.kind, missile);
    assert_eq!(weapon.location, UnitLocation::Reserve);
    assert_eq!(world.palace.missile_countdown, 7);
}

#[test]
fn pending_palace_missile_waits_for_an_active_cell_then_exits_targeting_mode() {
    use crate::world::control::{ControlMode, Input, InputResult};

    let mut assets = test_fixtures::assets();
    let (mut world, palace) = fixture(&assets, House::Harkonnen);
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([61, 97, 211]);
    assert_eq!(
        world.palace_action(&assets, palace, None, viewport, &mut random),
        Ok(true)
    );
    let missile = world.palace.missile.unwrap();
    assert_eq!(world.unit(missile).unwrap().location, UnitLocation::Reserve);
    assert_eq!(world.control_mode, ControlMode::CommandTarget);

    let mut simulation = MissionSimulation::new(world, random, 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        simulation.apply_input(
            &assets,
            &mut control,
            Input::A(Cell { x: 0, y: 0 }),
            viewport
        ),
        Ok(InputResult::Rejected)
    );
    assert_eq!(simulation.world().palace.missile, Some(missile));
    assert_eq!(simulation.world().control_mode, ControlMode::CommandTarget);
    let launch = Input::A(Cell { x: 39, y: 39 });
    let seed = simulation.random();
    let sound = simulation.world().sound_cues.clone();
    let unit_module = crate::emc::Module::Unit;
    let program = assets.programs.remove(&unit_module).unwrap();
    assert_eq!(
        simulation.apply_input(&assets, &mut control, launch, viewport),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(simulation.random(), seed);
    assert_eq!(simulation.world().sound_cues, sound);
    assert_eq!(simulation.world().palace.missile, Some(missile));
    assert_eq!(simulation.world().palace.missile_countdown, 7);
    assert_eq!(
        simulation.world().unit(missile).unwrap().location,
        UnitLocation::Reserve
    );
    assert_eq!(simulation.world().control_mode, ControlMode::CommandTarget);

    assets.programs.insert(unit_module, program);
    assert_eq!(
        simulation.apply_input(&assets, &mut control, launch, viewport),
        Ok(InputResult::Changed)
    );
    let world = simulation.world();
    assert_eq!(world.control_mode, ControlMode::Normal);
    assert_eq!(world.palace.missile, None);
    assert_eq!(world.palace.missile_countdown, 0);
    assert!(world.unit(missile).is_none());
    assert!(world.units().iter().any(|unit| {
        unit.owner == House::Harkonnen && unit.kind.id() == 18 && unit.position().is_some()
    }));
}
