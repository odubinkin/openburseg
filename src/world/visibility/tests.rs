//! Observation history through live and retained map registrations.

use super::*;

#[test]
fn an_unissued_field_registration_is_observed_without_creating_a_unit() {
    let assets = crate::test_fixtures::assets();
    let observer = House::Atreides;
    let mut world = World::from_assets(&assets, observer, 5).unwrap();
    let marker = FieldMarker::Unissued(0);
    let initial = world.contact_counts(observer);
    let units = world.units().len();
    let automation = world.house_automation;
    assert_eq!(world.observe_marker(&assets, marker, observer), Ok(false));
    assert!(world.visibility.marker(marker).contains(observer));
    assert_eq!(world.contact_counts(observer).hostile, initial.hostile + 1);
    assert_eq!(world.contact_counts(observer).related, initial.related);
    assert_eq!(world.units().len(), units);
    assert_eq!(world.house_automation, automation);
}

#[test]
fn demolished_building_observers_cannot_be_read_by_its_retired_identity() {
    let assets = crate::test_fixtures::assets();
    let observer = House::Atreides;
    let mut world = World::from_assets(&assets, observer, 5).unwrap();
    let id = world.map.building_at(Cell { x: 27, y: 24 }).unwrap();
    assert!(world.building_observers(id).contains(observer));
    world.demolish_building(&assets, id).unwrap();
    assert_eq!(world.building_observers(id), Observers::default());
}

#[test]
fn mode_one_keeps_the_current_registration_for_an_off_map_prospective_position() {
    let assets = crate::test_fixtures::assets();
    let observer = House::Atreides;
    let mut world = World::from_assets(&assets, observer, 5).unwrap();
    let origin = Cell { x: 23, y: 26 };
    let id = world.map.at(origin).unit.unwrap();
    let before = world.map.clone();
    let actual = world.unit(id).unwrap().position();
    world
        .register_field_at(&assets, id, Position::OFF_MAP)
        .unwrap();
    assert_eq!(world.unit(id).unwrap().position(), actual);
    assert_eq!(world.map, before);
}

#[test]
fn a_selected_house_worm_reveals_its_saved_tail_cells_on_registration() {
    use crate::mission::{
        FieldKind, Heading, HealthRatio, MissionDefinition, Order, Setup, UnitSpawn,
    };

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let head = Cell { x: 33, y: 36 };
    let tail = [Cell { x: 41, y: 39 }, Cell { x: 42, y: 39 }];
    let mut mission = MissionDefinition::from_assets(&assets, owner, 5).unwrap();
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner,
        kind: FieldKind::from_id(25).unwrap(),
        cell: head,
        health: HealthRatio::from_raw(256),
        heading: Heading::from_byte(91),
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
    let worm = world.map.at(head).unit.unwrap();
    for site in tail {
        assert!(!world.map.at(site).revealed);
    }
    world.unit_mut(worm).unwrap().motion.history = tail.map(|c| Some(Position::center(c)));
    world
        .register_field_at(&assets, worm, Position::center(head))
        .unwrap();
    for site in tail {
        assert!(world.map.at(site).revealed);
        assert!(world.map.at(site).unit.is_none());
    }
    assert_eq!(world.map.at(head).unit, Some(worm));
}

#[test]
fn an_off_map_building_sight_center_does_not_reveal_the_wrapped_area() {
    let mut assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let kind = BuildingKind::from_id(9).unwrap();
    let shape = usize::from(assets.catalog.buildings[kind.id()].footprint_id);
    let site = Cell { x: 59, y: 58 };
    let before = world.map.clone();
    let footprint = &mut assets.battlefield.animations.footprints[shape];
    footprint.center_x = 8 * 256;
    footprint.center_y = 0;
    world
        .reveal_building_sight(&assets, owner, kind, site, Some(2))
        .unwrap();
    assert_eq!(world.map, before);
    assets.battlefield.animations.footprints[shape].center_x = 0;
    world
        .reveal_building_sight(&assets, owner, kind, site, Some(2))
        .unwrap();
    assert!(world.map.at(site).revealed);
}

#[test]
fn detached_cargo_needs_an_explicit_observation_and_a_released_operand_stays_unobserved() {
    use crate::{
        mission::{FieldKind, Heading},
        world::{geometry::Position, scripts::GameRandom, UnitLocation},
    };

    let assets = crate::test_fixtures::assets();
    let observer = House::Atreides;
    let mut world = World::from_assets(&assets, observer, 5).unwrap();
    let cargo = world
        .create_transport_actor(
            &assets,
            House::Ordos,
            FieldKind::from_id(9).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(68),
            &mut GameRandom::new([95, 172, 19]),
        )
        .unwrap()
        .unwrap();
    let cell = Cell { x: 39, y: 38 };
    let initial = world.contact_counts(observer).hostile;

    world
        .register_field_at(&assets, cargo, Position::center(cell))
        .unwrap();
    assert_eq!(
        world.observe_ground_contact(&assets, cargo, observer),
        Ok(false)
    );
    assert!(world.map.at(cell).unit.is_none());
    assert!(!world.field_observers(cargo).contains(observer));
    assert_eq!(world.contact_counts(observer).hostile, initial);

    world
        .observe_allocated_contact(&assets, cargo, observer)
        .unwrap();
    assert!(world.field_observers(cargo).contains(observer));
    assert_eq!(world.contact_counts(observer).hostile, initial + 1);
    assert_eq!(world.unit(cargo).unwrap().location, UnitLocation::Reserve);

    world.release_unit(&assets, cargo).unwrap();
    assert_eq!(
        world.observe_allocated_contact(&assets, cargo, observer),
        Ok(false)
    );
    world.refresh_field_visibility(&assets, cargo).unwrap();
    assert!(!world.field_observers(cargo).contains(observer));
    assert_eq!(world.contact_counts(observer).hostile, initial);
}

#[test]
fn reveal_observes_a_retained_building_registration_without_recreating_the_target() {
    let assets = crate::test_fixtures::assets();
    let selected = House::Atreides;
    let mut world = World::from_assets(&assets, selected, 5).unwrap();
    let site = Cell { x: 45, y: 43 };
    let id = world.map.at(site).building.unwrap();
    let owner = world.building(id).unwrap().owner;
    let rank = world.building(id).unwrap().admission.unwrap();
    let field_site = Cell { x: 23, y: 26 };
    let field = world.map.at(field_site).unit.unwrap();
    assert!(world.field_marker_observers(field_site).contains(selected));
    assert!(world.building_marker_observers(site).contains(owner));
    assert!(!world.field_marker_observers(site).contains(selected));

    world.retire_building_marker_visibility(rank, id);
    world
        .map
        .restore_registration_target(site, rank, field, None);
    let tile = world.map.at_mut(site);
    tile.revealed = false;
    tile.overlay = assets.world_rules.fog[15];
    assert_eq!(tile.building, None);
    assert_eq!(tile.shared_admission(), Some(rank));
    assert!(world.building_marker_observers(site).contains(owner));
    assert!(!world.building_marker_observers(site).contains(selected));

    world.reveal_radius(&assets, site, 1).unwrap();
    let observations = world.building_marker_observers(site);
    assert!(observations.contains(owner));
    assert!(observations.contains(selected));
    assert!(observations.contains(House::Fremen));
    assert_eq!(world.map.at(site).building, None);
}
