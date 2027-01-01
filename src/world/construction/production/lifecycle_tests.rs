//! Economy and destruction transitions for generated construction orders.

use super::*;
use crate::{audio::dispatch::Cue, test_fixtures};

#[test]
fn an_ai_yard_clears_its_rebuild_order_after_placing_a_wall() {
    use crate::{mission::Cell, world::construction::RebuildOrder};

    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let yard = world.map.building_at(Cell { x: 45, y: 43 }).unwrap();
    let owner = world.building(yard).unwrap().owner;
    let wall = BuildingKind::from_id(14).unwrap();
    let cell = (0..4096u16)
        .map(|index| Cell {
            x: (index % 64) as u8,
            y: (index / 64) as u8,
        })
        .find(|&cell| world.placement(&assets, owner, wall, cell).valid)
        .unwrap();
    world.rebuild_orders[owner.id()][0] = Some(RebuildOrder { kind: wall, cell });
    let mut random = GameRandom::new([94, 173, 31]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(wall), &mut random),
        Ok(true)
    );
    let child = world.structure_child(yard).unwrap();
    world.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 1;
    assert!(matches!(
        world.building_economy_tick(&assets, yard, &mut random),
        Ok(EconomyTick::Production { complete: true, .. })
    ));
    assert_eq!(world.rebuild_orders[owner.id()][0], None);
    assert!(world.allocated_building(child).is_none());
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_none());
    assert!(world.map.building_at(cell).is_none());
    let base = assets.world_rules.wall_base;
    assert!((base..base + 16).contains(&world.map.at(cell).ground));
}

#[test]
fn a_windtrap_rejects_an_upgrade_without_creating_a_payment_record() {
    use crate::mission::Cell;

    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let site = Cell { x: 30, y: 27 };
    let id = world.map.building_at(site).unwrap();
    let before = world.building(id).unwrap().construction.clone();
    assert_eq!(world.start_upgrade(&assets, id), Ok(false));
    assert_eq!(world.building(id).unwrap().construction, before);
}

#[test]
fn yard_placement_rejects_pending_work_and_preserves_a_ready_order_with_a_retired_child() {
    use crate::mission::Cell;

    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let site = Cell { x: 31, y: 28 };
    let product = Product::Structure(BuildingKind::from_id(9).unwrap());
    let mut random = GameRandom::new([178, 45, 32]);
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    let registered = world.map.building_at(site);
    let unfinished = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert!(unfinished.remaining > 0);
    assert_eq!(
        world.place_produced(&assets, yard, site),
        Ok(PlacementResult::Rejected)
    );
    assert_eq!(
        world.building(yard).unwrap().construction.production,
        Some(unfinished)
    );

    world.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 0;
    let ready = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    let child = world.structure_child(yard).unwrap();
    world.retire_structure_order(ready);
    assert!(world.allocated_building(child).is_none());
    assert_eq!(
        world.place_produced(&assets, yard, site),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        world.building(yard).unwrap().construction.production,
        Some(ready)
    );
    assert_eq!(world.map.building_at(site), registered);
}

#[test]
fn delivery_ignores_a_retained_ready_status_after_the_order_is_cancelled() {
    use crate::mission::{Cell, Setup, StructureMode, StructureSpawn};

    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let site = Cell { x: 29, y: 30 };
    let mission = test_fixtures::mission(
        owner,
        5,
        vec![Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(4).unwrap(),
            cell: site,
            mode: StructureMode::FindOrCreate {
                scenario_id: 245,
                declared_health: HealthRatio::from_raw(256),
            },
        })],
    );
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let factory = world.map.at(site).building.unwrap();
    let product = Product::Field(FieldKind::from_id(9).unwrap());
    let mut random = GameRandom::new([178, 45, 32]);
    assert_eq!(
        world.request_production(&assets, factory, product, &mut random),
        Ok(true)
    );
    let child = world.building(factory).unwrap().access.occupant.unwrap();
    world.buildings[factory.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 0;
    world.set_building_cargo_status(factory, CargoStatus::Ready);
    world.cancel_production(&assets, factory).unwrap();
    assert!(world.unit(child).is_none());
    assert_eq!(
        world.building(factory).unwrap().cargo_status,
        CargoStatus::Ready
    );
    let before = random;
    assert_eq!(
        world.deliver_produced(&assets, factory, &mut random),
        Ok(None)
    );
    assert!(world.building(factory).unwrap().access.occupant.is_none());
    assert_eq!(random, before);
}

#[test]
fn a_full_building_pool_rejects_a_yard_order_but_keeps_terrain_admissions_available() {
    use crate::mission::{Cell, Setup, StructureMode, StructureSpawn};

    let mut assets = test_fixtures::assets();
    assets.catalog.buildings[9].footprint_id = 0;
    let owner = House::Atreides;
    let yard_site = Cell { x: 22, y: 30 };
    let kind = BuildingKind::from_id(9).unwrap();
    let structure = |kind, cell, scenario_id| {
        Setup::Structure(StructureSpawn {
            owner,
            kind,
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id,
                declared_health: HealthRatio::from_raw(256),
            },
        })
    };
    let mut setup = vec![structure(BuildingKind::from_id(8).unwrap(), yard_site, 1)];
    setup.extend(
        (2..34)
            .flat_map(|y| (2..36).map(move |x| Cell { x, y }))
            .filter(|c| !(22..24).contains(&c.x) || !(30..32).contains(&c.y))
            .take(1023)
            .enumerate()
            .map(|(n, cell)| structure(kind, cell, n as u16 + 2)),
    );
    let mission = test_fixtures::mission(owner, 5, setup);
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    assert_eq!(world.building_counts(owner)[9], 1023);
    assert_eq!(world.first_free_admission(), None);
    let yard = world.map.at(yard_site).building.unwrap();
    let mut random = GameRandom::new([178, 45, 32]);
    let initial = random;
    let product = Product::Structure(kind);
    assert_eq!(world.map_allocation_budget(), 0);
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(false)
    );
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_none());
    assert_eq!(random, initial);

    let terrain = Product::Structure(BuildingKind::from_id(0).unwrap());
    assert_eq!(
        world.request_production(&assets, yard, terrain, &mut random),
        Ok(true)
    );
    assert_eq!(world.map_allocation_budget(), 0);
    world.cancel_production(&assets, yard).unwrap();

    let released = world.map.at(Cell { x: 2, y: 2 }).building.unwrap();
    world.demolish_building(&assets, released).unwrap();
    assert_eq!(world.map_allocation_budget(), 1);
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    assert_eq!(world.map_allocation_budget(), 0);
}

#[test]
fn an_ai_yard_keeps_rejected_rebuild_sites_and_commits_the_first_valid_one() {
    use crate::{mission::Cell, world::construction::RebuildOrder};

    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let yard = world.map.at(Cell { x: 45, y: 43 }).building.unwrap();
    let owner = world.building(yard).unwrap().owner;
    assert_ne!(owner, House::Atreides);
    let kind = BuildingKind::from_id(9).unwrap();
    let valid = Cell { x: 35, y: 38 };
    let impossible = Cell { x: 0, y: 0 };
    assert!(world.placement(&assets, owner, kind, valid).valid);
    assert!(!world.placement(&assets, owner, kind, impossible).valid);
    let wrong_kind = RebuildOrder {
        kind: BuildingKind::from_id(12).unwrap(),
        cell: valid,
    };
    let blocked = RebuildOrder {
        kind,
        cell: impossible,
    };
    world.rebuild_orders[owner.id()][1] = Some(blocked);
    world.rebuild_orders[owner.id()][2] = Some(RebuildOrder { kind, cell: valid });
    world.houses[owner.id()].credits = 5000;

    let mut random = GameRandom::new([94, 173, 31]);
    assert_eq!(
        world.ai_start_production(&assets, yard, &mut random),
        Ok(true)
    );
    world.rebuild_orders[owner.id()][0] = Some(wrong_kind);
    let child = world.structure_child(yard).unwrap();
    world.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 1;
    assert!(matches!(
        world.building_economy_tick(&assets, yard, &mut random),
        Ok(EconomyTick::Production { complete: true, .. })
    ));
    assert_eq!(world.map.at(valid).building, Some(child));
    let rebuilt = world.building(child).unwrap();
    assert_eq!(
        (rebuilt.kind, rebuilt.owner, rebuilt.origin),
        (kind, owner, valid)
    );
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_none());
    assert_eq!(world.rebuild_orders[owner.id()][0], Some(wrong_kind));
    assert_eq!(world.rebuild_orders[owner.id()][1], Some(blocked));
    assert_eq!(world.rebuild_orders[owner.id()][2], None);
}

#[test]
fn a_full_ground_pool_refuses_factory_production_until_a_seat_is_released() {
    use crate::mission::{Cell, Setup, StructureMode, StructureSpawn};

    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let cell = Cell { x: 32, y: 37 };
    let mission = test_fixtures::mission(
        owner,
        5,
        vec![Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(4).unwrap(),
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: 41,
                declared_health: HealthRatio::from_raw(256),
            },
        })],
    );
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let factory = world.map.at(cell).building.unwrap();
    let kind = FieldKind::from_id(9).unwrap();
    let mut random = GameRandom::new([31, 201, 65]);
    world.houses[owner.id()].unit_limit = u16::MAX;
    let mut reservations = Vec::new();
    while world.field_capacity_available(kind) {
        reservations.push(
            world
                .create_transport_actor(
                    &assets,
                    owner,
                    kind,
                    UnitLocation::Reserve,
                    Heading::from_byte(29),
                    &mut random,
                )
                .unwrap()
                .unwrap(),
        );
    }

    let seed = random;
    let product = Product::Field(kind);
    assert_eq!(
        world.request_production(&assets, factory, product, &mut random),
        Ok(false)
    );
    let idle = world.building(factory).unwrap();
    assert!(idle.construction.production.is_none());
    assert_eq!(idle.access.occupant, None);
    assert_eq!(world.units().len(), reservations.len());
    assert_eq!(random, seed);

    world
        .release_unit(&assets, reservations.pop().unwrap())
        .unwrap();
    assert_eq!(
        world.request_production(&assets, factory, product, &mut random),
        Ok(true)
    );
    let factory = world.building(factory).unwrap();
    let child = factory.access.occupant.unwrap();
    assert_eq!(factory.construction.production.unwrap().unit, Some(child));
    assert_eq!(
        world.unit(child).unwrap().location,
        UnitLocation::InBuilding(factory.id)
    );
}

#[test]
fn production_validates_the_facility_and_preserves_a_finished_vehicle() {
    use crate::mission::{Cell, MissionDefinition, Setup, StructureMode, StructureSpawn};

    let assets = test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    let locations = [(4, 30), (11, 35), (9, 40)];
    for (kind, x) in locations {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: house,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell { x, y: 37 },
            mode: StructureMode::FindOrCreate {
                scenario_id: 30 + kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let [factory, port, silo] =
        locations.map(|(_, x)| world.map.at(Cell { x, y: 37 }).building.unwrap());
    let mut rng = GameRandom::new([36, 109, 167]);
    let vehicle = Product::Field(FieldKind::from_id(9).unwrap());
    let next_vehicle = Product::Field(FieldKind::from_id(12).unwrap());
    let structure = Product::Structure(BuildingKind::from_id(1).unwrap());
    let site = Cell { x: 33, y: 32 };
    assert_eq!(
        world.place_produced(&assets, factory, site),
        Ok(PlacementResult::Rejected)
    );
    assert!(world.map.at(site).building.is_none());
    assert_eq!(
        world.request_production(&assets, silo, vehicle, &mut rng),
        Ok(false)
    );
    assert_eq!(
        world.request_production(&assets, port, vehicle, &mut rng),
        Err(LiveError::Pending(PendingEffect::Construction))
    );
    assert_eq!(
        world.request_production(&assets, factory, structure, &mut rng),
        Err(LiveError::InvalidPosition)
    );

    let original_limit = world.houses[house.id()].unit_limit;
    world.houses[house.id()].unit_limit = 0;
    assert_eq!(
        world.request_production(&assets, factory, vehicle, &mut rng),
        Ok(false)
    );
    assert!(world.building(factory).unwrap().access.occupant.is_none());
    world.houses[house.id()].unit_limit = original_limit;
    assert_eq!(
        world.request_production(&assets, factory, vehicle, &mut rng),
        Ok(true)
    );
    assert_eq!(
        world.request_production(&assets, factory, vehicle, &mut rng),
        Ok(false)
    );
    let first = world
        .building(factory)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert_eq!(
        world.place_produced(&assets, factory, site),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        world.building(factory).unwrap().construction.production,
        Some(first)
    );
    let seed = rng;
    world.set_building_cargo_status(factory, CargoStatus::Ready);
    assert_eq!(world.deliver_produced(&assets, factory, &mut rng), Ok(None));
    assert_eq!(
        world.building(factory).unwrap().construction.production,
        Some(first)
    );
    assert_eq!(rng, seed);
    world.set_building_cargo_status(factory, CargoStatus::Reserved);
    let unsupported = Product::Field(FieldKind::from_id(23).unwrap());
    assert_eq!(
        world.request_production(&assets, factory, unsupported, &mut rng),
        Err(LiveError::Pending(PendingEffect::Transport))
    );
    let retained = world.building(factory).unwrap();
    assert_eq!(retained.construction.production, Some(first));
    assert_eq!(retained.access.occupant, first.unit);
    assert_eq!(retained.cargo_status, CargoStatus::Reserved);
    assert!(world.unit(first.unit.unwrap()).is_some());
    assert_eq!(rng, seed);
    world
        .building_economy_tick(&assets, factory, &mut rng)
        .unwrap();
    assert_eq!(
        world.request_production(&assets, factory, next_vehicle, &mut rng),
        Ok(true)
    );
    let second = world
        .building(factory)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert_eq!(second.product, next_vehicle);
    assert_eq!(second.paid, 0);
    assert_ne!(first.unit, second.unit);
    assert!(world.unit(first.unit.unwrap()).is_none());
    for _ in 0..100 {
        if let EconomyTick::Production { complete: true, .. } = world
            .building_economy_tick(&assets, factory, &mut rng)
            .unwrap()
        {
            break;
        }
    }
    let finished = world
        .building(factory)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert_eq!(finished.remaining, 0);
    let control = crate::world::control::Control {
        selection: Some(crate::world::control::Selection::Building(factory)),
        ..Default::default()
    };
    let mut timeline = crate::presentation::live::projection::SpriteTimeline::default();
    timeline.refresh_hud(&assets, &world, &control);
    let bar = timeline.hud_history().unwrap().visible()[1].unwrap();
    let duration = assets.catalog.fields[finished.product.kind()]
        .stats
        .build_duration;
    assert_eq!((bar.current, bar.maximum), (duration, duration));
    assert_eq!(
        world.request_production(&assets, factory, vehicle, &mut rng),
        Ok(false)
    );
    assert_eq!(
        world.building(factory).unwrap().construction.production,
        Some(finished)
    );
}

#[test]
fn lethal_yard_damage_restarts_the_detached_child_without_a_second_loss() {
    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world
        .map
        .at(crate::mission::Cell { x: 27, y: 24 })
        .building
        .unwrap();
    let product = Product::Structure(BuildingKind::from_id(9).unwrap());
    let mut random = GameRandom::new([33, 182, 49]);
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    let child = world.structure_child(yard).unwrap();
    let child_health = world.allocated_building(child).unwrap().health;
    let yard_health = world.building(yard).unwrap().health;
    assert_eq!(world.damage_building(&assets, yard, 7), Ok(false));
    assert_eq!(world.building(yard).unwrap().health, yard_health - 7);
    assert!(!world.allocated_building(child).unwrap().destroying);

    assert_eq!(world.damage_building(&assets, yard, yard_health), Ok(true));
    let parent = world.building(yard).unwrap();
    assert!(parent.destroying);
    assert!(parent.construction.production.is_none());
    let child_record = world.allocated_building(child).unwrap();
    assert!(child_record.destroying && child_record.construction.deferred);
    assert_eq!(child_record.health, child_health);
    assert_eq!(world.scripts.buildings[&child].vm.registers[0], 1);
    assert_eq!(world.combat_statistics.building_losses, 1);
    assert_eq!(
        world
            .sound_cues
            .iter()
            .filter(|&&cue| cue == Cue::Effect(44))
            .count(),
        2
    );
    assert_eq!(world.sound_cues.last(), Some(&Cue::Voice(23)));
}

#[test]
fn yard_damage_with_a_vacant_terrain_child_restarts_the_retained_context() {
    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world
        .map
        .at(crate::mission::Cell { x: 27, y: 24 })
        .building
        .unwrap();
    let wall = BuildingKind::from_id(14).unwrap();
    let mut random = GameRandom::new([33, 182, 49]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(wall), &mut random),
        Ok(true)
    );
    let order = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    let child = order.structure.unwrap().identity.unwrap();
    let mut overwritten = world.clone();
    let rank = overwritten.begin_terrain_placement(owner, wall, 87);
    assert_eq!(overwritten.retained_terrain_health(wall).unwrap().0, 87);
    assert_eq!(Some(rank), order.structure.unwrap().admission);
    assert!(overwritten.allocated_building(child).is_none());
    assert!(!overwritten.scripts.buildings.contains_key(&child));
    world.retire_structure_order(order);
    assert!(world.allocated_building(child).is_none());
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_some());
    let health = world.building(yard).unwrap().health;
    assert_eq!(world.damage_building(&assets, yard, health), Ok(true));

    let terrain = world.terrain_admission_mut(wall);
    let script = terrain.script.as_ref().unwrap();
    assert_eq!(script.vm.registers[0], 1);
    assert_eq!(script.delay, 0);
    assert!(world.allocated_building(child).is_none());
    assert_eq!(world.combat_statistics.building_losses, 1);
}

#[test]
fn repair_stops_after_a_funding_failure_and_caps_health_on_completion() {
    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world
        .map
        .at(crate::mission::Cell { x: 27, y: 24 })
        .building
        .unwrap();
    assets.catalog.buildings[8].stats.cost = 600;
    let hp = assets.catalog.buildings[8].stats.max_health;
    world.buildings[yard.0].health = hp - 8;
    world.houses[owner.id()].credits = 0;
    world.set_building_repair(&assets, yard, true).unwrap();
    let mut random = GameRandom::new([33, 182, 49]);
    assert_eq!(
        world.building_economy_tick(&assets, yard, &mut random),
        Ok(EconomyTick::Blocked)
    );
    assert_eq!(world.building(yard).unwrap().health, hp - 8);
    assert!(!world.building(yard).unwrap().construction.repairing);

    world.set_building_repair(&assets, yard, true).unwrap();
    world.houses[owner.id()].credits = 300;
    let tick = world
        .building_economy_tick(&assets, yard, &mut random)
        .unwrap();
    assert!(matches!(tick, EconomyTick::Repair { cost } if cost > 0));
    assert_eq!(world.building(yard).unwrap().health, hp);
    assert!(!world.building(yard).unwrap().construction.repairing);
}

#[test]
fn repair_bay_resumes_funded_work_and_restores_a_harvesters_target() {
    use crate::mission::{Cell, Order, Setup, StructureMode, StructureSpawn, UnitSpawn};

    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let bay_cell = Cell { x: 36, y: 33 };
    let unit_cell = Cell { x: 37, y: 37 };
    let kind = FieldKind::from_id(16).unwrap();
    assets.catalog.fields[kind.id()].stats.cost = 640;
    let mission = test_fixtures::mission(
        house,
        5,
        vec![
            Setup::Structure(StructureSpawn {
                owner: house,
                kind: BuildingKind::from_id(13).unwrap(),
                cell: bay_cell,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 43,
                    declared_health: HealthRatio::from_raw(256),
                },
            }),
            Setup::Unit(UnitSpawn {
                owner: house,
                kind,
                cell: unit_cell,
                health: HealthRatio::from_raw(112),
                heading: Heading::from_byte(56),
                order: Order::Guard,
            }),
        ],
    );
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let bay = world.map.at(bay_cell).building.unwrap();
    let harvester = world.map.at(unit_cell).unit.unwrap();
    let maximum = assets.catalog.fields[kind.id()].stats.max_health;
    let target = Some(crate::world::traversal::Target::Cell(Cell { x: 31, y: 29 }));
    world.unit_mut(harvester).unwrap().attack_target = target;
    assert!(world.unit(harvester).unwrap().health < maximum);
    world.enter_repair_bay(&assets, harvester, bay).unwrap();
    assert_eq!(world.unit(harvester).unwrap().health, maximum);
    assert_eq!(
        world.building(bay).unwrap().cargo_status,
        CargoStatus::Reserved
    );
    let duration = world.building(bay).unwrap().construction.repair_remaining;
    assert!(duration > 0);
    world.unit_mut(harvester).unwrap().attack_target = None;

    let mut rng = GameRandom::new([109, 143, 67]);
    let initial_rng = rng;
    assets.catalog.buildings[13].stats.flags |= 2;
    assert_eq!(
        world.request_production(&assets, bay, Product::Field(kind), &mut rng),
        Ok(false)
    );
    assert_eq!(
        world.building(bay).unwrap().access.occupant,
        Some(harvester)
    );
    assert_eq!(rng, initial_rng);
    assert_eq!(world.deliver_produced(&assets, bay, &mut rng), Ok(None));
    world.set_building_cargo_status(bay, CargoStatus::Ready);
    assert_eq!(world.deliver_produced(&assets, bay, &mut rng), Ok(None));
    world.set_building_cargo_status(bay, CargoStatus::Reserved);
    world.houses[house.id()].credits = 0;
    assert_eq!(
        world.building_economy_tick(&assets, bay, &mut rng),
        Ok(EconomyTick::Blocked)
    );
    assert_eq!(
        world.building(bay).unwrap().construction.repair_remaining,
        duration
    );
    assert_eq!(world.unit(harvester).unwrap().attack_target, None);

    let budget = 100;
    world.houses[house.id()].credits = budget;
    world.buildings[bay.0].construction.credit_blocked = true;
    assert_eq!(
        world.building_economy_tick(&assets, bay, &mut rng),
        Ok(EconomyTick::Idle)
    );
    assert_eq!(
        world.building(bay).unwrap().construction.repair_remaining,
        duration
    );
    assert_eq!(world.houses[house.id()].credits, budget);
    world.buildings[bay.0].construction.credit_blocked = false;
    let mut spent = 0;
    for _ in 0..=duration {
        let EconomyTick::Production { cost, complete } =
            world.building_economy_tick(&assets, bay, &mut rng).unwrap()
        else {
            panic!("funded repair bay must make progress"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        spent += i32::from(cost);
        if complete {
            break;
        }
        assert_eq!(world.unit(harvester).unwrap().attack_target, None);
    }
    assert!(spent > 0);
    assert_eq!(world.houses[house.id()].credits, budget - spent);
    assert_eq!(
        world.building(bay).unwrap().cargo_status,
        CargoStatus::Ready
    );
    assert_eq!(world.unit(harvester).unwrap().attack_target, target);
    assert!(world
        .sound_cues
        .contains(&Cue::Voice(0x37 + house.id() as i16)));
    assert_eq!(rng, initial_rng);

    let repair_cues = world.sound_cues.clone();
    world.unit_mut(harvester).unwrap().attack_target = None;
    assert_eq!(
        world.deliver_produced(&assets, bay, &mut rng),
        Ok(Some(harvester))
    );
    let unit = world.unit(harvester).unwrap();
    assert!(matches!(unit.location, UnitLocation::Deployed(_)));
    assert_eq!(unit.attack_target, target);
    assert_eq!(
        world.building(bay).unwrap().cargo_status,
        CargoStatus::Empty
    );
    assert!(world.building(bay).unwrap().access.occupant.is_none());
    assert_eq!(world.sound_cues, repair_cues);
}

#[test]
fn a_funded_visit_clears_the_credit_block_before_resuming_production() {
    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world
        .map
        .at(crate::mission::Cell { x: 27, y: 24 })
        .building
        .unwrap();
    let kind = BuildingKind::from_id(9).unwrap();
    let product = Product::Structure(kind);
    assets.catalog.buildings[kind.id()].stats.cost = 510;
    assets.catalog.buildings[kind.id()].stats.build_duration = 12;
    let mut random = GameRandom::new([33, 182, 49]);
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    let remaining = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap()
        .remaining;
    world.houses[owner.id()].credits = 0;
    assert_eq!(
        world.building_economy_tick(&assets, yard, &mut random),
        Ok(EconomyTick::Blocked)
    );
    assert!(world.building(yard).unwrap().construction.credit_blocked);

    world.houses[owner.id()].credits = 1;
    assert_eq!(
        world.building_economy_tick(&assets, yard, &mut random),
        Ok(EconomyTick::Idle)
    );
    let state = &world.building(yard).unwrap().construction;
    assert!(!state.credit_blocked);
    assert_eq!(state.production.unwrap().remaining, remaining);
    assert_eq!(
        world.building_economy_tick(&assets, yard, &mut random),
        Ok(EconomyTick::Production {
            cost: 1,
            complete: false
        }),
    );
    assert_eq!(world.houses[owner.id()].credits, 0);
    let order = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert_eq!(order.paid, 1);
    assert_eq!(order.remaining, remaining - 256);
}

#[test]
fn upgrades_convert_ordos_infantry_and_restore_choices_from_owned_buildings() {
    use crate::mission::{Cell, Setup, StructureMode, StructureSpawn};

    let mut assets = test_fixtures::assets();
    for kind in [4, 8, 10] {
        assets.world_rules.buildings[kind].upgrade_levels = [1, 2, 3];
    }
    let cell = Cell { x: 35, y: 38 };
    for (owner, original, current_level, result, next_level, choice) in [
        (House::Ordos, 10, 1, 7, 0, 16),
        (House::Ordos, 4, 1, 4, 3, 14),
        (House::Harkonnen, 4, 0, 4, 1, 15),
        (House::Atreides, 8, 0, 8, 1, 1),
    ] {
        let kind = BuildingKind::from_id(original).unwrap();
        let mission = test_fixtures::mission(
            owner,
            5,
            vec![Setup::Structure(StructureSpawn {
                owner,
                kind,
                cell,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 29,
                    declared_health: HealthRatio::from_raw(180),
                },
            })],
        );
        let mut world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let id = world.map.at(cell).building.unwrap();
        world.buildings[id.0].construction.upgrade_level = current_level;
        world.houses[owner.id()].credits = 610;
        // A retained mask can still show the former research center.
        world.houses[owner.id()].technology |= (1 << 18) | (1 << 9);
        let retained_counts = world.building_counts(owner);
        assert_eq!(retained_counts[18], 0);
        assert_eq!(retained_counts[9], 0);
        let mut rng = GameRandom::new([25, 121, 173]);
        assert_eq!(world.start_upgrade_for_product(&assets, id, 16), Ok(true));
        let cost = assets.catalog.buildings[kind.id()].stats.cost / 20;
        for tick in 1..=10 {
            assert_eq!(
                world.building_economy_tick(&assets, id, &mut rng),
                Ok(EconomyTick::Upgrade {
                    cost,
                    complete: tick == 10
                })
            );
        }
        assert_eq!(world.houses[owner.id()].credits, 610 - i32::from(10 * cost));
        let building = world.building(id).unwrap();
        assert_eq!(building.kind.id(), result);
        assert_eq!(building.construction.upgrade_level, next_level);
        assert_eq!(building.construction.choice, choice);
        assert!(building.construction.upgrade.is_none());
        if original as usize != result {
            assert_eq!(world.building_counts(owner), retained_counts);
            assert_eq!(
                building.health,
                assets.catalog.buildings[result].stats.max_health
            );
            assert_eq!(world.map.at(cell).building, Some(id));
        }
    }
}

#[test]
fn damaged_ai_structures_repair_at_stage_rates_and_palace_repairs_are_free() {
    use crate::mission::{
        Cell, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn,
    };

    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let rival = House::Harkonnen;
    let site = Cell { x: 30, y: 36 };
    let palace_kind = BuildingKind::from_id(2).unwrap();
    for (stage, expected) in [(2, 6), (5, 8)] {
        let mut mission = MissionDefinition::from_assets(&assets, owner, stage).unwrap();
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: palace_kind,
            cell: site,
            mode: StructureMode::FindOrCreate {
                scenario_id: 51,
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
        let rival_yard = world.map.at(Cell { x: 45, y: 43 }).building.unwrap();
        let palace = world.map.at(site).building.unwrap();
        let health = world.building(rival_yard).unwrap().health - 20;
        world.buildings[rival_yard.0].health = health;
        world.houses[rival.id()].credits = 71;
        let mut rng = GameRandom::new([17, 94, 163]);
        world
            .set_building_repair(&assets, rival_yard, true)
            .unwrap();
        assert!(matches!(
            world.building_economy_tick(&assets, rival_yard, &mut rng),
            Ok(EconomyTick::Repair { .. })
        ));
        assert_eq!(
            world.building(rival_yard).unwrap().health,
            health + expected
        );

        let before = world.building(palace).unwrap().health - 25;
        world.buildings[palace.0].health = before;
        world.houses[owner.id()].credits = 0;
        world.set_building_repair(&assets, palace, true).unwrap();
        assert_eq!(
            world.building_economy_tick(&assets, palace, &mut rng),
            Ok(EconomyTick::Repair { cost: 0 })
        );
        assert_eq!(world.building(palace).unwrap().health, before + 14);
        assert_eq!(world.houses[owner.id()].credits, 0);
    }
}
