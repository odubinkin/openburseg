//! Hostile entry and capture tests.
use super::*;
use crate::{
    mission::{MissionDefinition, Setup, StructureMode, StructureSpawn},
    test_fixtures,
};

fn opposing_facility(assets: &GameAssets, kind: u16) -> (World, BuildingId, UnitId, Cell) {
    let origin = Cell { x: 38, y: 35 };
    let mut mission = MissionDefinition::from_assets(assets, House::Atreides, 5).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: House::Ordos,
        kind: BuildingKind::from_id(kind).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 23,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let facility = world.map.at(origin).building.unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    (world, facility, actor, origin)
}

#[test]
fn hostile_entry_damages_a_funded_factory_and_only_captures_it_below_threshold() {
    let assets = test_fixtures::assets();
    let (world, facility, actor, origin) = opposing_facility(&assets, 4);
    let health = world.building(facility).unwrap().health;
    let mut random = GameRandom::new([19, 141, 58]);

    let mut strong = world.clone();
    let adjacent = Position::center(Cell { x: 37, y: 35 });
    assert_eq!(
        strong.enter_building_at(&assets, actor, facility, adjacent, &mut random),
        Err(LiveError::InvalidPosition)
    );
    let arrival = Position::center(origin);
    assert_eq!(
        strong.enter_building_at(&assets, actor, facility, arrival, &mut random),
        Ok(arrival)
    );
    assert!(strong.unit(actor).is_none());
    assert_eq!(strong.building(facility).unwrap().owner, House::Ordos);
    assert_eq!(
        strong.building(facility).unwrap().health,
        health - health / 2
    );

    let mut damaged = world;
    damaged.buildings[facility.0].health = health / 4 - 1;
    assert_eq!(
        damaged.enter_building_at(&assets, actor, facility, arrival, &mut random),
        Ok(arrival)
    );
    assert!(damaged.unit(actor).is_none());
    let captured = damaged.building(facility).unwrap();
    assert_eq!(captured.owner, House::Atreides);
    assert_eq!(captured.construction.faction, House::Ordos);
    assert_eq!(captured.construction.choice, 14);
    assert_eq!(damaged.map.at(origin).owner, Some(House::Atreides));
    assert_eq!(
        damaged.houses[House::Atreides.id()].technology & (1 << 4),
        1 << 4
    );
    assert_eq!(damaged.houses[House::Ordos.id()].technology & (1 << 4), 0);
}

#[test]
fn factory_capture_chooses_the_default_product_for_the_retained_catalog() {
    let assets = test_fixtures::assets();
    for (kind, catalog, expected) in [
        (3, House::Harkonnen, 9),
        (4, House::Atreides, 13),
        (4, House::Ordos, 14),
        (4, House::Harkonnen, 15),
        (5, House::Ordos, 0),
    ] {
        let (mut world, facility, actor, origin) = opposing_facility(&assets, kind);
        let factory = &mut world.buildings[facility.0];
        factory.health = 1;
        factory.construction.faction = catalog;
        factory.construction.choice = 9;
        let arrival = Position::center(origin);
        let mut random = GameRandom::new([57, 138, 249]);
        assert_eq!(
            world.enter_building_at(&assets, actor, facility, arrival, &mut random),
            Ok(arrival)
        );
        let captured = world.building(facility).unwrap();
        assert_eq!(captured.owner, House::Atreides);
        assert_eq!(captured.construction.faction, catalog);
        assert_eq!(captured.construction.choice, expected);
        assert!(world.unit(actor).is_none());
    }
}

#[test]
fn capture_relinks_repair_cargo_but_releases_a_factorys_reserved_product() {
    let assets = test_fixtures::assets();
    for kind in [4, 13] {
        let (mut world, facility, actor, origin) = opposing_facility(&assets, kind);
        let mut random = GameRandom::new([19, 141, 58]);
        let cargo = world
            .create_transport_actor(
                &assets,
                House::Ordos,
                FieldKind::from_id(9).unwrap(),
                UnitLocation::InBuilding(facility),
                Heading::from_byte(0),
                &mut random,
            )
            .unwrap()
            .unwrap();
        world.buildings[facility.0].prepend_cargo(cargo);
        world.set_building_cargo_status(facility, CargoStatus::Ready);
        world.buildings[facility.0].health = 1;
        let arrival = Position::center(origin);
        assert_eq!(
            world.enter_building_at(&assets, actor, facility, arrival, &mut random),
            Ok(arrival)
        );
        let captured = world.building(facility).unwrap();
        assert_eq!(captured.owner, House::Atreides);
        if kind == 13 {
            assert_eq!(captured.access.occupant, Some(cargo));
            assert_eq!(captured.cargo_status, CargoStatus::Ready);
            assert_eq!(world.unit(cargo).unwrap().owner, House::Atreides);
            assert_eq!(
                world.unit(cargo).unwrap().location,
                UnitLocation::InBuilding(facility)
            );
        } else {
            assert!(captured.access.occupant.is_none());
            assert_eq!(captured.cargo_status, CargoStatus::Empty);
            assert!(world.unit(cargo).is_none());
        }
    }
}

#[test]
fn capturing_a_starport_releases_its_head_and_leaves_the_remaining_cargo_linked() {
    let assets = test_fixtures::assets();
    let (mut world, facility, actor, origin) = opposing_facility(&assets, 11);
    let mut random = GameRandom::new([127, 61, 219]);
    let cargo: Vec<_> = [7, 9, 10]
        .into_iter()
        .map(|kind| {
            world
                .create_transport_actor(
                    &assets,
                    House::Ordos,
                    FieldKind::from_id(kind).unwrap(),
                    UnitLocation::InBuilding(facility),
                    Heading::from_byte(33),
                    &mut random,
                )
                .unwrap()
                .unwrap()
        })
        .collect();
    for &id in cargo.iter().rev() {
        world.buildings[facility.0].prepend_cargo(id);
    }
    world.set_building_cargo_status(facility, CargoStatus::Ready);
    world.buildings[facility.0].health = 1;

    let arrival = Position::center(origin);
    assert_eq!(
        world.enter_building_at(&assets, actor, facility, arrival, &mut random),
        Ok(arrival)
    );
    let captured = world.building(facility).unwrap();
    assert_eq!(captured.owner, House::Atreides);
    assert_eq!(captured.construction.faction, House::Atreides);
    assert_eq!(captured.access.occupant, None);
    assert!(captured.construction.cargo_tail.is_empty());
    assert_eq!(captured.cargo_status, CargoStatus::Empty);
    assert!(world.unit(actor).is_none());
    assert!(world.unit(cargo[0]).is_none());
    for (index, &id) in cargo.iter().enumerate().skip(1) {
        let unit = world.unit(id).unwrap();
        assert_eq!(unit.owner, House::Ordos);
        assert_eq!(unit.location, UnitLocation::Reserve);
        assert_eq!(
            unit.transport.orphan_successor,
            cargo.get(index + 1).copied()
        );
    }
}

#[test]
fn capturing_a_yard_retires_its_unplaced_structure_and_resets_its_choice() {
    use crate::world::construction::Product;

    let assets = test_fixtures::assets();
    let (mut world, yard, actor, origin) = opposing_facility(&assets, 8);
    let mut random = GameRandom::new([29, 73, 241]);
    let product = Product::Structure(BuildingKind::from_id(9).unwrap());
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    let child = world.structure_child(yard).unwrap();
    assert!(world.allocated_building(child).is_some());
    assert!(world.building(child).is_none());
    world.buildings[yard.0].health = 1;

    let arrival = Position::center(origin);
    assert_eq!(
        world.enter_building_at(&assets, actor, yard, arrival, &mut random),
        Ok(arrival)
    );
    let captured = world.building(yard).unwrap();
    assert_eq!(captured.owner, House::Atreides);
    assert_eq!(captured.construction.choice, 1);
    assert!(captured.construction.production.is_none());
    assert!(world.allocated_building(child).is_none());
}
