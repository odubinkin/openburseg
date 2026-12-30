//! Carrier and facility transfers against a generated battlefield.

use super::*;
use crate::{audio::dispatch::Cue, test_fixtures};

const HOUSE: House = House::Atreides;
const LANDING: Cell = Cell { x: 34, y: 39 };

fn aircraft(world: &mut World, assets: &GameAssets) -> UnitId {
    world
        .create_transport_actor(
            assets,
            HOUSE,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::center(LANDING)),
            Heading::from_byte(71),
            &mut GameRandom::new([161, 17, 29]),
        )
        .unwrap()
        .unwrap()
}

fn load_payload(world: &mut World, assets: &GameAssets, carrier: UnitId, kind: u16) -> UnitId {
    let id = world
        .create_transport_actor(
            assets,
            HOUSE,
            FieldKind::from_id(kind).unwrap(),
            UnitLocation::InCarrier(carrier),
            Heading::from_byte(52),
            &mut GameRandom::new([113, 77, 34]),
        )
        .unwrap()
        .unwrap();
    world.unit_mut(carrier).unwrap().transport.cargo.push(id);
    id
}

#[test]
fn releasing_a_loaded_carrier_keeps_its_payloads_and_their_last_landing_probes() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let head = load_payload(&mut world, &assets, carrier, 16);
    let tail = load_payload(&mut world, &assets, carrier, 9);
    let unlinked = world
        .create_transport_actor(
            &assets,
            HOUSE,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::InCarrier(carrier),
            Heading::from_byte(8),
            &mut GameRandom::new([152, 33, 86]),
        )
        .unwrap()
        .unwrap();
    let destination = Position::center(LANDING);
    assert_eq!(
        world.cargo_destination_rejected(&assets, carrier, Some(Target::Cell(LANDING))),
        Ok(false)
    );
    assert_eq!(
        world.unit(head).unwrap().transport.drop_candidate,
        Some(destination)
    );

    world.release_unit(&assets, carrier).unwrap();

    assert!(world.unit(carrier).is_none());
    assert_eq!(world.unit(head).unwrap().location, UnitLocation::Reserve);
    assert_eq!(world.unit(tail).unwrap().location, UnitLocation::Reserve);
    assert_eq!(
        world.unit(unlinked).unwrap().location,
        UnitLocation::Reserve
    );
    assert_eq!(
        world.unit(unlinked).unwrap().transport.orphan_successor,
        None
    );
    assert_eq!(
        world.unit(head).unwrap().transport.drop_candidate,
        Some(destination)
    );
    assert_eq!(world.field_chain_operand(Target::Unit(head)), Some(tail));
    assert!(world.map.at(LANDING).unit.is_none());

    world.release_unit(&assets, tail).unwrap();
    assert!(world.unit(head).is_some());
    assert_eq!(world.unit(head).unwrap().transport.orphan_successor, None);
}

#[test]
fn route_rescue_creates_one_carryall_and_cleans_up_a_stale_pickup_pair() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let mut random = GameRandom::new([89, 137, 219]);
    let initial = random;
    assert_eq!(world.request_pickup(&assets, actor, 0), Ok(None));
    let count = world.units().len();

    world
        .request_route_transport(&assets, actor, &mut random)
        .unwrap();
    let Some(Target::Unit(carrier)) = world.linked_target(actor) else {
        panic!("a route rescue must reserve its new carryall"); // coverage-exclude: This diagnostic runs only when the transport test fails.
    };
    let target = Some(Target::Unit(actor));
    assert_eq!(world.units().len(), count + 1);
    assert_eq!(world.linked_target(carrier), target);
    assert_eq!(world.unit(carrier).unwrap().movement_target, target);
    assert!(world.unit(carrier).unwrap().scenario_linked);
    assert_eq!(
        world.request_pickup(&assets, actor, 0),
        Ok(Some(Target::Unit(carrier)))
    );
    world
        .request_route_transport(&assets, actor, &mut random)
        .unwrap();
    assert_eq!(world.units().len(), count + 1);
    assert_eq!(world.linked_target(actor), Some(Target::Unit(carrier)));
    assert_eq!(random, initial);
    assert_eq!(world.validate_transport_link(&assets, carrier), Ok(true));

    world.unit_mut(actor).unwrap().transport.link = None;
    world.unit_mut(actor).unwrap().movement_target = Some(Target::Cell(Cell { x: 29, y: 27 }));
    assert_eq!(world.validate_transport_link(&assets, carrier), Ok(false));
    assert_eq!(world.unit(actor).unwrap().movement_target, None);
    assert_eq!(world.linked_target(carrier), None);
    world.unit_mut(carrier).unwrap().movement_target = None;

    assert_eq!(
        world.request_pickup(&assets, actor, 0),
        Ok(Some(Target::Unit(carrier)))
    );
    world.cancel_pickup(&assets, actor).unwrap();
    assert_eq!(world.unit(carrier).unwrap().movement_target, None);
    assert_eq!(world.linked_target(actor), None);
    assert_eq!(world.linked_target(carrier), None);
    world.unit_mut(actor).unwrap().control_timer = 8;
    assert_eq!(world.request_pickup(&assets, actor, 0), Ok(None));
}

#[test]
fn unit_pickup_leaves_a_disabled_actor_and_an_idle_carrier_in_place() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let carrier_location = world.unit(carrier).unwrap().location;
    let cell = Cell { x: 23, y: 26 };
    let target = world.map.at(cell).unit.unwrap();
    let position = world.unit(target).unwrap().position().unwrap();
    assert_eq!(world.load_carrier(&assets, carrier), Ok(false));
    world.unit_mut(carrier).unwrap().movement_target = Some(Target::Unit(target));
    world.unit_mut(target).unwrap().combat.target_disabled = true;

    assert_eq!(world.load_carrier(&assets, carrier), Ok(false));
    let aircraft = world.unit(carrier).unwrap();
    assert_eq!(aircraft.location, carrier_location);
    assert!(aircraft.transport.cargo.is_empty());
    assert_eq!(world.unit(target).unwrap().position(), Some(position));
    assert_eq!(world.map.at(cell).unit, Some(target));
}

#[test]
fn cargo_placement_distinguishes_hostile_infantry_from_other_occupants() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let vehicle = load_payload(&mut world, &assets, carrier, 16);
    let foot_soldier = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let cell = world.unit(foot_soldier).unwrap().cell().unwrap();
    let kind = world.unit(foot_soldier).unwrap().kind;
    assets.catalog.fields[kind.id()].movement_class = 0;
    assets.catalog.fields[16].movement_class = 1;
    let terrain = usize::try_from(world.map.spice_class(&assets, cell)).unwrap();
    assets.world_rules.terrain[terrain].speed[1] = 64;

    assert_eq!(world.cargo_placement(&assets, vehicle, cell), Ok(false));
    world.unit_mut(foot_soldier).unwrap().owner = House::Harkonnen;
    assert_eq!(world.cargo_placement(&assets, vehicle, cell), Ok(true));
    let yard = Cell { x: 27, y: 24 };
    let terrain = usize::try_from(world.map.spice_class(&assets, yard)).unwrap();
    assets.world_rules.terrain[terrain].speed[1] = 64;
    assert!(world.map.at(yard).has_building_object());
    assert_eq!(world.cargo_placement(&assets, vehicle, yard), Ok(false));
    let invalid = Cell { x: 64, y: 39 };
    assert_eq!(world.cargo_placement(&assets, vehicle, invalid), Ok(false));
    assert_eq!(
        world.deploy_payload(&assets, vehicle, invalid, Heading::from_byte(15)),
        Ok(false)
    );
    assert_eq!(
        world.unit(vehicle).unwrap().location,
        UnitLocation::InCarrier(carrier)
    );
    assert_eq!(
        world.deploy_payload(&assets, foot_soldier, LANDING, Heading::from_byte(15)),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        world.unload_carrier_for_unit(&assets, foot_soldier, None),
        Err(LiveError::Pending(PendingEffect::Transport))
    );
    world.unit_mut(carrier).unwrap().transport.cargo.clear();
    assert_eq!(
        world.unload_carrier_for_unit(&assets, carrier, None),
        Ok(false)
    );
}

#[test]
fn suspending_an_actor_without_a_script_creates_an_inactive_context() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let site = Cell { x: 23, y: 26 };
    let actor = world.map.at(site).unit.unwrap();
    world.scripts.units.remove(&actor).unwrap();
    world
        .suspend_payload(&assets, actor, UnitLocation::Reserve)
        .unwrap();
    assert_eq!(world.unit(actor).unwrap().location, UnitLocation::Reserve);
    assert!(world.map.at(site).unit.is_none());
    let state = &world.scripts.units[&actor];
    assert_eq!(state.delay, 0);
    assert_eq!(state.vm.pc(), None);
}

#[test]
fn carrier_probes_a_landing_cell_and_keeps_cargo_until_the_terrain_allows_unloading() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 4).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let harvester = load_payload(&mut world, &assets, carrier, 16);
    let target = Some(Target::Cell(LANDING));
    assert!(!world.load_carrier(&assets, carrier).unwrap());

    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    assert!(!world
        .cargo_destination_rejected(&assets, carrier, Some(Target::Building(yard)))
        .unwrap());
    assert!(world
        .cargo_destination_rejected(
            &assets,
            carrier,
            Some(Target::Building(BuildingId(usize::MAX / 2)))
        )
        .unwrap());

    world.map.at_mut(LANDING).ground = 100;
    assert!(world
        .cargo_destination_rejected(&assets, carrier, target)
        .unwrap());
    assert!(!world
        .unload_carrier_for_unit(&assets, carrier, None)
        .unwrap());
    let unit = world.unit(harvester).unwrap();
    assert_eq!(unit.location, UnitLocation::InCarrier(carrier));
    assert_eq!(
        unit.transport.drop_candidate,
        Some(Position::center(LANDING))
    );

    assets.world_rules.terrain[6].speed[1] = 80;
    assert!(!world
        .cargo_destination_rejected(&assets, carrier, target)
        .unwrap());
    world.unit_mut(carrier).unwrap().movement_target = Some(Target::Unit(harvester));
    assert!(!world
        .unload_carrier_for_unit(&assets, carrier, None)
        .unwrap());
    assert_eq!(world.unit(carrier).unwrap().movement_target, None);

    assert!(world
        .unload_carrier_for_unit(&assets, carrier, None)
        .unwrap());
    assert_eq!(world.map.at(LANDING).unit, Some(harvester));
    assert_eq!(world.unit(harvester).unwrap().cell(), Some(LANDING));
    assert!(world.unit(carrier).unwrap().transport.cargo.is_empty());
    assert!(world.sound_cues.contains(&Cue::Effect(24)));
}

#[test]
fn hostile_carrier_delivery_waits_for_the_shared_rng_and_preserves_cargo_when_blocked() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let destination = world.map.at(Cell { x: 45, y: 43 }).building.unwrap();
    let target = Some(Target::Building(destination));
    assert_eq!(
        world.cargo_destination_rejected(&assets, carrier, target),
        Ok(true)
    );
    let tank = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    assert_eq!(
        world.load_carrier(&assets, tank),
        Err(LiveError::Pending(PendingEffect::Transport))
    );
    let payload = load_payload(&mut world, &assets, carrier, 9);
    world.unit_mut(carrier).unwrap().movement_target = target;
    world.buildings[destination.0].cargo_status = CargoStatus::Reserved;
    let before = world.building(destination).unwrap().health;

    assert_eq!(
        world.unload_carrier_for_unit(&assets, carrier, None),
        Ok(false)
    );
    assert_eq!(world.unit(carrier).unwrap().movement_target, None);
    assert_eq!(world.unit(carrier).unwrap().transport.cargo, [payload]);

    world.unit_mut(carrier).unwrap().movement_target = target;
    world.buildings[destination.0].cargo_status = CargoStatus::Empty;
    assert!(!world
        .cargo_destination_rejected(&assets, carrier, target)
        .unwrap());
    assert_eq!(
        world.unload_carrier_for_unit(&assets, carrier, None),
        Err(LiveError::Pending(PendingEffect::BuildingEntry)),
    );
    assert_eq!(
        world.unit(payload).unwrap().location,
        UnitLocation::InCarrier(carrier)
    );
    assert_eq!(world.unit(carrier).unwrap().movement_target, target);
    assert_eq!(world.building(destination).unwrap().health, before);

    let mut random = GameRandom::new([57, 92, 173]);
    assert_eq!(
        world.unload_carrier_for_unit(&assets, carrier, Some(&mut random)),
        Ok(true)
    );
    assert!(world.unit(payload).is_none());
    assert!(world.unit(carrier).unwrap().transport.cargo.is_empty());
    assert_eq!(world.unit(carrier).unwrap().movement_target, None);
    assert_eq!(
        world.building(destination).unwrap().health,
        before - before / 2
    );
}

#[test]
fn disabled_carrier_payload_retires_without_occupying_the_destination_facility() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let payload = load_payload(&mut world, &assets, carrier, 16);
    let destination = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    world.unit_mut(carrier).unwrap().movement_target = Some(Target::Building(destination));
    world.unit_mut(payload).unwrap().combat.target_disabled = true;
    assert_eq!(
        world.unload_carrier_for_unit(&assets, carrier, None),
        Ok(true)
    );
    assert!(world.unit(payload).is_none());
    assert!(world.issued_unit(payload).is_some());
    assert!(world.unit(carrier).unwrap().transport.cargo.is_empty());
    let facility = world.building(destination).unwrap();
    assert_eq!(facility.access.occupant, None);
    assert_eq!(facility.cargo_status, CargoStatus::Empty);
}

#[test]
fn carrier_reserves_the_payloads_home_facility_before_falling_back_to_another() {
    use crate::mission::{
        BuildingKind, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn,
    };

    let assets = test_fixtures::assets();
    let home_cell = Cell { x: 42, y: 33 };
    let mut mission = MissionDefinition::from_assets(&assets, HOUSE, 5).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: HOUSE,
        kind: BuildingKind::from_id(12).unwrap(),
        cell: home_cell,
        mode: StructureMode::FindOrCreate {
            scenario_id: 49,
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
    let carrier = aircraft(&mut world, &assets);
    let first = load_payload(&mut world, &assets, carrier, 16);
    let next = load_payload(&mut world, &assets, carrier, 7);
    assert_eq!(
        world.field_chain_operand(Target::Unit(carrier)),
        Some(first)
    );
    assert_eq!(world.field_chain_operand(Target::Unit(first)), Some(next));
    assert_eq!(world.field_chain_operand(Target::Unit(next)), None);
    let fallback = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let home = world.map.at(home_cell).building.unwrap();
    world.unit_mut(first).unwrap().home = Some(Target::Building(home));
    assert_eq!(
        world.reserve_cargo_facility(&assets, carrier, 12),
        Ok(Some(home))
    );
    assert_eq!(
        world.unit(carrier).unwrap().movement_target,
        Some(Target::Building(home))
    );
    assert_eq!(world.validate_transport_link(&assets, carrier), Ok(true));

    world.buildings[home.0].access.reserved_for = None;
    assert_eq!(world.validate_transport_link(&assets, carrier), Ok(false));
    world.buildings[home.0].cargo_status = CargoStatus::Ready;
    assert_eq!(
        world.reserve_cargo_facility(&assets, carrier, 12),
        Ok(Some(fallback))
    );
    assert_eq!(
        world.unit(carrier).unwrap().movement_target,
        Some(Target::Building(fallback))
    );
    assert_eq!(
        world.building(fallback).unwrap().access.reserved_for,
        Some(carrier)
    );
}

#[test]
fn empty_refinery_rejects_pickup_and_ready_refinery_passes_its_head_to_the_carrier() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let target = Some(Target::Building(refinery));
    world.buildings[refinery.0].cargo_status = CargoStatus::Empty;
    world.unit_mut(carrier).unwrap().movement_target = target;
    assert!(!world.load_carrier(&assets, carrier).unwrap());
    assert_eq!(world.unit(carrier).unwrap().movement_target, None);
    world.buildings[refinery.0].cargo_status = CargoStatus::Ready;
    world.unit_mut(carrier).unwrap().movement_target = target;
    assert!(matches!(
        world.load_carrier(&assets, carrier),
        Err(LiveError::Pending(PendingEffect::Transport))
    ));

    let payload = world
        .create_transport_actor(
            &assets,
            HOUSE,
            FieldKind::from_id(16).unwrap(),
            UnitLocation::InBuilding(refinery),
            Heading::from_byte(19),
            &mut GameRandom::new([144, 73, 27]),
        )
        .unwrap()
        .unwrap();
    let return_cell = Cell { x: 32, y: 37 };
    world.unit_mut(payload).unwrap().motion.history[0] = Some(Position::center(return_cell));
    world.buildings[refinery.0].access.occupant = Some(payload);
    world.buildings[refinery.0].construction.repair_total = 17;

    let mut retained = world.clone();
    let marker = Cell { x: 39, y: 38 };
    retained.map.at_mut(marker).unit = Some(payload);
    retained.release_registered_field(&assets, marker).unwrap();
    assert!(retained.unit(payload).is_none());
    assert_eq!(
        retained.building(refinery).unwrap().access.occupant,
        Some(payload)
    );
    assert!(retained.load_carrier(&assets, carrier).unwrap());
    assert!(retained.unit(payload).is_none());
    assert_eq!(retained.unit(carrier).unwrap().transport.cargo, [payload]);
    assert_eq!(retained.building(refinery).unwrap().access.occupant, None);
    retained.unit_mut(carrier).unwrap().movement_target = target;
    let kind = FieldKind::from_id(16).unwrap();
    let tally = retained.owned_field_count(HOUSE, kind) as u8;
    assert_eq!(
        retained.unload_carrier_for_unit(&assets, carrier, None),
        Ok(true)
    );
    assert!(retained.unit(carrier).unwrap().transport.cargo.is_empty());
    assert!(retained.unit(payload).is_none());
    assert_eq!(
        retained.building(refinery).unwrap().cargo_status,
        CargoStatus::Empty
    );
    assert_eq!(
        retained.owned_field_count(HOUSE, kind),
        usize::from(tally.wrapping_sub(1))
    );

    assert!(world.load_carrier(&assets, carrier).unwrap());
    assert_eq!(world.unit(carrier).unwrap().transport.cargo, [payload]);
    assert_eq!(
        world.unit(carrier).unwrap().movement_target,
        Some(Target::Cell(return_cell))
    );
    assert_eq!(
        world.unit(payload).unwrap().location,
        UnitLocation::InCarrier(carrier)
    );
    let refinery = world.building(refinery).unwrap();
    assert_eq!(refinery.cargo_status, CargoStatus::Empty);
    assert_eq!(refinery.access.occupant, None);
    assert_eq!(refinery.construction.repair_total, 0);
}

#[test]
fn ai_refinery_pickup_searches_for_spice_when_the_payload_has_no_saved_destination() {
    use crate::mission::{BuildingKind, HealthRatio, Setup, StructureMode, StructureSpawn};

    let mut assets = test_fixtures::assets();
    let owner = House::Ordos;
    let refinery_cell = Cell { x: 40, y: 33 };
    let mission = test_fixtures::mission(
        HOUSE,
        5,
        vec![Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(12).unwrap(),
            cell: refinery_cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: 64,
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
    let refinery = world.map.at(refinery_cell).building.unwrap();
    let mut random = GameRandom::new([71, 167, 219]);
    let carrier = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::center(LANDING)),
            Heading::from_byte(45),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let payload = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(16).unwrap(),
            UnitLocation::InBuilding(refinery),
            Heading::from_byte(21),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(payload).unwrap().motion.history = [None; 2];
    world.buildings[refinery.0].access.occupant = Some(payload);
    world.set_building_cargo_status(refinery, CargoStatus::Ready);
    world.unit_mut(carrier).unwrap().movement_target = Some(Target::Building(refinery));

    let ground = (0..512)
        .find(|&ground| assets.battlefield.terrain_class(ground, 0) == Some(9))
        .unwrap();
    for class in &mut assets.battlefield.classes {
        if matches!(*class, 8 | 9) {
            *class = 0;
        }
    }
    let mut empty = world.clone();
    assert_eq!(empty.load_carrier(&assets, carrier), Ok(true));
    let aircraft = empty.unit(carrier).unwrap();
    assert!(aircraft.spice.search_failed);
    assert_eq!(aircraft.movement_target, None);
    assert_eq!(aircraft.transport.cargo, [payload]);

    assets.battlefield.classes[usize::from(ground)] = 9;
    world.map.at_mut(LANDING).ground = ground;
    world.map.at_mut(LANDING).overlay = 0;
    assert_eq!(world.load_carrier(&assets, carrier), Ok(true));
    let aircraft = world.unit(carrier).unwrap();
    assert_eq!(aircraft.movement_target, Some(Target::Cell(LANDING)));
    assert!(!aircraft.spice.search_failed);
    assert_eq!(
        world.unit(payload).unwrap().location,
        UnitLocation::InCarrier(carrier)
    );
}

#[test]
fn vacant_delivery_records_the_exit_and_debits_the_market_without_registering_a_unit() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
    let carrier = aircraft(&mut world, &assets);
    let payload = load_payload(&mut world, &assets, carrier, 9);
    world.release_unit(&assets, payload).unwrap();
    // The old field admission can still be reached by the scripted cargo operand.
    world.units[payload.0].transport.ordered = true;
    world.starport.outstanding = 1;
    world.unit_mut(carrier).unwrap().transport.cargo = vec![payload];
    let boundary = Cell { x: 0, y: 39 };
    world.unit_mut(carrier).unwrap().location = UnitLocation::Deployed(Position::center(boundary));
    world.unit_mut(carrier).unwrap().movement_target = Some(Target::Cell(LANDING));
    assert_eq!(
        world.cargo_destination_rejected(&assets, carrier, Some(Target::Cell(boundary))),
        Ok(true)
    );
    assert_eq!(
        world.unload_carrier_for_unit(&assets, carrier, None),
        Ok(false)
    );
    assert_eq!(world.unit(carrier).unwrap().movement_target, None);
    assert_eq!(world.unit(carrier).unwrap().transport.cargo, [payload]);
    assert_eq!(world.starport.outstanding, 1);

    world.unit_mut(carrier).unwrap().location = UnitLocation::Deployed(Position::center(LANDING));
    assert_eq!(
        world.cargo_destination_rejected(&assets, carrier, Some(Target::Cell(LANDING))),
        Ok(false)
    );
    assert_eq!(
        world.issued_unit(payload).unwrap().location,
        UnitLocation::Released(Position::center(LANDING))
    );
    assert!(world
        .unload_carrier_for_unit(&assets, carrier, None)
        .unwrap());
    let retained = world.issued_unit(payload).unwrap();
    assert_eq!(
        retained.transport.drop_candidate,
        Some(Position::center(LANDING))
    );
    assert!(!retained.transport.ordered);
    assert_eq!(world.starport.outstanding, 0);
    assert!(world.map.at(LANDING).unit.is_none());
    assert!(world.unit(carrier).unwrap().transport.cargo.is_empty());
}
