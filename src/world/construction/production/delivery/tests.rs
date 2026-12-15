//! Delivery of ready vehicles through the facility exit.

use super::*;
use crate::{
    mission::{Cell, Setup, StructureMode, StructureSpawn},
    test_fixtures,
    world::traversal::Target,
};

const HOUSE: House = House::Atreides;
const SITE: Cell = Cell { x: 31, y: 33 };

fn ready_factory(
    assets: &GameAssets,
    product: FieldKind,
    random: &mut GameRandom,
) -> (World, BuildingId, UnitId) {
    let factory_kind = if product.id() == 0 { 5 } else { 4 };
    let mission = test_fixtures::mission(
        HOUSE,
        5,
        vec![Setup::Structure(StructureSpawn {
            owner: HOUSE,
            kind: BuildingKind::from_id(factory_kind).unwrap(),
            cell: SITE,
            mode: StructureMode::FindOrCreate {
                scenario_id: 173,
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
    let factory = world.map.building_at(SITE).unwrap();
    let product = Product::Field(product);
    assert_eq!(
        world.request_production(assets, factory, product, random),
        Ok(true)
    );
    let state = &mut world.buildings[factory.0].construction;
    let production = state.production.as_mut().unwrap();
    production.remaining = 0;
    let vehicle = production.unit.unwrap();
    world.set_building_cargo_status(factory, CargoStatus::Ready);
    (world, factory, vehicle)
}

#[test]
fn delivery_retries_when_the_exit_allows_a_route_but_not_cargo_placement() {
    let assets = test_fixtures::assets();
    let mut random = GameRandom::new([39, 89, 163]);
    let (mut world, factory, vehicle) =
        ready_factory(&assets, FieldKind::from_id(9).unwrap(), &mut random);
    let class =
        usize::from(assets.catalog.fields[world.unit(vehicle).unwrap().kind.id()].movement_class);
    let tank = world.unit(vehicle).unwrap();
    let before = tank.location;

    let mut blocked = test_fixtures::assets();
    for terrain in &mut blocked.world_rules.terrain {
        terrain.speed[class] = 0;
    }
    let mut probe = world.clone();
    let mut expected_random = random;
    let exit = probe
        .facility_exit_cell(&blocked, factory, false, &mut expected_random)
        .unwrap()
        .unwrap();
    assert_eq!(
        world.deliver_produced(&blocked, factory, &mut random),
        Ok(None)
    );
    assert_eq!(random, expected_random);
    let tank = world.unit(vehicle).unwrap();
    assert_eq!(tank.location, before);
    assert_eq!(tank.transport.drop_candidate, Some(Position::center(exit)));
    assert_eq!(
        world.building(factory).unwrap().cargo_status,
        CargoStatus::Ready
    );
    assert_eq!(
        world.building(factory).unwrap().access.occupant,
        Some(vehicle)
    );

    assert_eq!(
        world.deliver_produced(&assets, factory, &mut random),
        Ok(Some(vehicle))
    );
    assert!(world.unit(vehicle).unwrap().position().is_some());
    assert_eq!(
        world.building(factory).unwrap().cargo_status,
        CargoStatus::Empty
    );
}

#[test]
fn delivery_consumes_vacant_cargo_and_unlinks_the_waiting_carryall() {
    let assets = test_fixtures::assets();
    let mut random = GameRandom::new([39, 89, 163]);
    let (mut world, factory, vehicle) =
        ready_factory(&assets, FieldKind::from_id(9).unwrap(), &mut random);
    let carrier_cell = Cell { x: 26, y: 36 };
    let carryall = world
        .create_transport_actor(
            &assets,
            HOUSE,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::center(carrier_cell)),
            Heading::from_byte(80),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.link_facility(&assets, carryall, factory).unwrap();
    assert_eq!(
        world.building(factory).unwrap().access.reserved_for,
        Some(carryall)
    );

    // A registration can refer to the FIELD record after the unit entered
    // the facility. Removing that marker retires the unit but keeps the order.
    let stale = Cell { x: 35, y: 37 };
    world.map.place_field_marker(stale, vehicle, None);
    assert_eq!(world.map.at(stale).unit, Some(vehicle));
    world.release_registered_field(&assets, stale).unwrap();
    assert!(world.unit(vehicle).is_none());
    assert_eq!(
        world.building(factory).unwrap().access.occupant,
        Some(vehicle)
    );
    assert_eq!(
        world.unit(carryall).unwrap().transport.link,
        Some(Target::Building(factory))
    );

    assert_eq!(
        world.deliver_produced(&assets, factory, &mut random),
        Ok(Some(vehicle))
    );
    assert!(world.unit(vehicle).is_none());
    let former = world.field_operand_record(vehicle).unwrap();
    let exit = former.transport.drop_candidate.unwrap().cell().unwrap();
    assert!(world.map.at(exit).unit.is_none());
    let building = world.building(factory).unwrap();
    assert_eq!(building.cargo_status, CargoStatus::Empty);
    assert!(building.access.occupant.is_none());
    assert!(building.access.reserved_for.is_none());
    assert!(world.unit(carryall).unwrap().transport.link.is_none());
}

#[test]
fn repair_entry_rejects_a_factory_without_moving_the_cargo() {
    let assets = test_fixtures::assets();
    let mut random = GameRandom::new([39, 89, 163]);
    let (mut world, factory, vehicle) =
        ready_factory(&assets, FieldKind::from_id(9).unwrap(), &mut random);
    let before = world.unit(vehicle).unwrap().clone();
    assert_eq!(
        world.enter_repair_bay(&assets, vehicle, factory),
        Err(LiveError::Pending(PendingEffect::BuildingEntry))
    );
    assert_eq!(world.unit(vehicle), Some(&before));
    assert_eq!(
        world.building(factory).unwrap().access.occupant,
        Some(vehicle)
    );
}

#[test]
fn delivery_consumes_vacant_air_cargo_at_the_center_without_searching_ground_exits() {
    let assets = test_fixtures::assets();
    let mut random = GameRandom::new([39, 89, 163]);
    let (mut world, factory, aircraft) =
        ready_factory(&assets, FieldKind::from_id(0).unwrap(), &mut random);
    let stale = Cell { x: 35, y: 37 };
    world.map.place_field_marker(stale, aircraft, None);
    world.release_registered_field(&assets, stale).unwrap();
    assert!(world.unit(aircraft).is_none());
    assert_eq!(
        world.building(factory).unwrap().access.occupant,
        Some(aircraft)
    );

    let before = random;
    assert_eq!(
        world.deliver_produced(&assets, factory, &mut random),
        Ok(Some(aircraft))
    );
    assert_eq!(random, before);
    assert!(world.unit(aircraft).is_none());
    let former = world.field_operand_record(aircraft).unwrap();
    assert_eq!(
        former.location,
        UnitLocation::Released(Position::center(SITE))
    );
    assert_eq!(
        world.building(factory).unwrap().cargo_status,
        CargoStatus::Empty
    );
}
