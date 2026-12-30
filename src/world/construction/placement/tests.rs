//! Placement checks using authored terrain classes and units.

use super::*;
use crate::{
    mission::{FieldKind, Heading},
    world::{allocation::FieldPresence, geometry::Position, scripts::GameRandom, UnitId},
};

const SITE: Cell = Cell { x: 25, y: 32 };
const HOUSE: House = House::Atreides;
const RIVAL: House = House::Harkonnen;

#[test]
fn scenario_placement_ignores_gameplay_rules_but_still_validates_map_cells() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 1).unwrap();
    let yard = BuildingKind::from_id(8).unwrap();
    let slab = BuildingKind::from_id(0).unwrap();
    assert_eq!(
        world
            .placement(&assets, HOUSE, slab, Cell { x: 64, y: 30 })
            .score,
        15
    );
    assert!(
        !world
            .placement(&assets, HOUSE, yard, Cell { x: 63, y: 63 })
            .valid
    );
    assets.catalog.buildings[0].stats.flags |= 8;
    assets.world_rules.terrain[0].slab_allowed = false;
    assets.world_rules.terrain[0].building_allowed = false;
    world.map.at_mut(SITE).ground = 5;
    for kind in [yard, slab] {
        assert!(!world.placement(&assets, RIVAL, kind, SITE).valid);
        assert!(
            world
                .placement_with_context(&assets, RIVAL, kind, SITE, PlacementContext::Scenario,)
                .valid
        );
    }
    world.map.at_mut(SITE).overlay = 129;
    assert!(
        !world
            .placement_with_context(&assets, RIVAL, yard, SITE, PlacementContext::Scenario,)
            .valid
    );
}

#[test]
fn selected_slab_pattern_accepts_owned_contact_or_eligible_neighbors() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 1).unwrap();
    let slab = BuildingKind::from_id(1).unwrap();
    let contact = Cell { x: 27, y: 32 };
    let second = Cell { x: 26, y: 32 };
    assets.battlefield.classes[31] = 10;
    assets.battlefield.classes[43] = 4;
    world.map.at_mut(SITE).ground = 43;
    world.map.at_mut(contact).ground = 31;
    world.map.at_mut(contact).owner = Some(HOUSE);
    assert_eq!(world.placement(&assets, HOUSE, slab, SITE).score, 15);
    assets.world_rules.placement_neighbors[1] = 1;
    let placement = world.placement(&assets, HOUSE, slab, SITE);
    assert!(placement.valid);
    assert_eq!(placement.missing_foundation, 3);
    assert_eq!(placement.score, 9);

    world.map.at_mut(contact).owner = Some(RIVAL);
    world.map.at_mut(second).ground = 31;
    world.map.at_mut(second).owner = Some(HOUSE);
    assert!(world.placement(&assets, HOUSE, slab, SITE).valid);
    assets.world_rules.placement_weights[3] = 15;
    assert_eq!(world.placement(&assets, HOUSE, slab, SITE).score, 15);
}

#[test]
fn owned_foundation_must_match_the_builder_and_enables_isolated_placement() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 1).unwrap();
    let kind = BuildingKind::from_id(2).unwrap();
    let shape = usize::from(assets.catalog.buildings[kind.id()].footprint_id);
    assets.geometry.exit_offsets[shape] = [0; 16];
    assets.battlefield.classes[31] = 10;
    world.map.at_mut(SITE).ground = 31;
    world.map.at_mut(SITE).owner = Some(RIVAL);
    let rejected = world.placement(&assets, HOUSE, kind, SITE);
    assert!(!rejected.valid);
    assert_eq!(rejected.source_word(), 0);
    world.map.at_mut(SITE).owner = Some(HOUSE);
    assert!(world.placement(&assets, HOUSE, kind, SITE).valid);
    let result = world.construct(&assets, HOUSE, kind, SITE).unwrap();
    assert!(matches!(result, PlacementResult::Building(_)));
    assert_eq!(
        world.palace.launch_origin[HOUSE.id()],
        Position {
            x: i32::from(SITE.x) * 256,
            y: i32::from(SITE.y) * 256
        }
    );
}

fn add_mcv(world: &mut World, assets: &GameAssets) -> UnitId {
    world
        .create_positioned_ground(
            assets,
            HOUSE,
            FieldKind::from_id(17).unwrap(),
            SITE,
            Heading::from_byte(0),
            FieldPresence::Deployed,
            &mut GameRandom::new([17, 79, 148]),
        )
        .unwrap()
        .unwrap()
}

#[test]
fn mcv_query_clears_only_the_origin_view_and_never_copies_the_world() {
    use crate::world::{UnitLocation, WORLD_CLONES};

    let mut assets = crate::test_fixtures::assets();
    for rule in &mut assets.world_rules.terrain {
        rule.building_allowed = true;
    }
    let base = World::from_assets(&assets, HOUSE, 7).unwrap();
    let kind = BuildingKind::from_id(8).unwrap();
    for case in 0..4 {
        let mut world = base.clone();
        let id = add_mcv(&mut world, &assets);
        let origin = if case == 3 {
            Cell { x: 63, y: 63 }
        } else {
            SITE
        };
        world.unit_mut(id).unwrap().location = UnitLocation::Deployed(Position::center(origin));
        if case == 1 {
            let building = world.buildings().iter().find(|b| b.placed()).unwrap().id;
            world.map.at_mut(origin).building = Some(building);
            world
                .map
                .restore_registration_target(origin, building.0, id, Some(building));
        }
        if case == 2 {
            world
                .map
                .at_mut(Cell {
                    x: SITE.x + 1,
                    y: SITE.y,
                })
                .unit = Some(id);
        }
        let mut reference = world.clone();
        reference.map.clear_registration_target(origin);
        let expected = reference.placement(&assets, HOUSE, kind, origin).valid;
        assert_eq!(expected, case < 2);
        let clones = WORLD_CLONES.with(|count| count.get());
        assert_eq!(world.can_deploy_mcv(&assets, id), expected);
        assert_eq!(WORLD_CLONES.with(|count| count.get()) - clones, 0);
    }
}

#[test]
fn mcv_deployment_restores_its_marker_on_rejection_and_upgrades_a_late_yard() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 7).unwrap();
    let id = add_mcv(&mut world, &assets);
    let unknown = UnitId(usize::MAX);
    let guard = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    assert!(!world.can_deploy_mcv(&assets, unknown));
    assert!(!world.can_deploy_mcv(&assets, guard));
    let location = world.unit(id).unwrap().location;
    world.unit_mut(id).unwrap().location = crate::world::UnitLocation::Reserve;
    assert!(!world.can_deploy_mcv(&assets, id));
    world.unit_mut(id).unwrap().location = location;
    assert!(matches!(
        world.deploy_mcv(&assets, guard),
        Err(LiveError::InvalidPosition)
    ));
    assert!(matches!(
        world.restore_field_registration(id, Cell { x: 64, y: 0 }),
        Err(LiveError::InvalidPosition)
    ));

    for rule in &mut assets.world_rules.terrain {
        rule.building_allowed = false;
    }
    assert!(!world.can_deploy_mcv(&assets, id));
    assert_eq!(world.deploy_mcv(&assets, id).unwrap(), None);
    assert_eq!(world.map.at(SITE).unit, Some(id));

    for rule in &mut assets.world_rules.terrain {
        rule.building_allowed = true;
    }
    assert!(world.can_deploy_mcv(&assets, id));
    let yard = world.deploy_mcv(&assets, id).unwrap().unwrap();
    let yard = world.building(yard).unwrap();
    assert_eq!(yard.origin, SITE);
    assert_eq!(yard.health, assets.catalog.buildings[8].stats.max_health);
    assert_eq!(yard.construction.upgrade_level, 1);
    assert!(world.unit(id).is_none());
}

#[test]
fn yard_callback_retries_neighbor_origins_and_restores_the_unit_after_failure() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 1).unwrap();
    let id = add_mcv(&mut world, &assets);
    let blocked = Cell { x: 26, y: 32 };
    let offsets = assets.geometry.yard_callback_offsets;
    assets.world_rules.terrain[6].building_allowed = false;
    for (x, y) in [(26, 32), (24, 32), (25, 31), (24, 31)] {
        world.map.at_mut(Cell { x, y }).ground = 100;
    }
    assets.geometry.yard_callback_offsets[0] = i16::MIN;
    assert!(!world.deploy_yard_callback(&assets, id).unwrap());
    assert_eq!(world.map.at(SITE).unit, Some(id));

    assets.geometry.yard_callback_offsets = offsets;
    world.map.at_mut(Cell { x: 24, y: 32 }).ground = 5;
    assert!(world.deploy_yard_callback(&assets, id).unwrap());
    assert!(world.unit(id).is_none());
    assert!(world.map.at(blocked).building.is_none());
    assert!(world.map.at(Cell { x: 24, y: 32 }).building.is_some());
}

#[test]
fn selected_slab_counts_occupied_cells_and_caps_its_score() {
    let mut assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, HOUSE, 1).unwrap();
    let slab = BuildingKind::from_id(1).unwrap();
    let occupied = Cell { x: 23, y: 26 };
    assert!(world.map.at(occupied).has_registered_object());
    for (weights, expected) in [([1, 0, 0, 0], 1), ([20, 0, 0, 0], 15)] {
        assets.world_rules.placement_weights = weights;
        let placement = world.placement_with_context(
            &assets,
            HOUSE,
            slab,
            occupied,
            PlacementContext::Scenario,
        );
        assert_eq!(placement.valid, expected < 15);
        assert_eq!(placement.score, expected);
    }
}

#[test]
fn placement_rejects_a_stale_reserved_building_identity() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 1).unwrap();
    let yard = BuildingKind::from_id(8).unwrap();
    let mut snapshot = world.deferred_structure(&assets, HOUSE, yard);
    snapshot.identity = Some(crate::world::BuildingId(usize::MAX));
    assert!(world.placement(&assets, HOUSE, yard, SITE).valid);
    assert_eq!(
        world.construct_with_defaults(&assets, HOUSE, yard, SITE, None, Some(snapshot)),
        Err(LiveError::InvalidPosition)
    );
    assert!(world.map.building_at(SITE).is_none());
}

#[test]
fn placement_source_word_distinguishes_full_and_partial_foundations() {
    let mut full = Placement {
        valid: true,
        missing_foundation: 0,
        score: 0,
    };
    assert_eq!(full.source_word(), 1);
    assert_eq!(full.foundation_health(237, 4), 237);
    full.missing_foundation = 2;
    assert_eq!(full.source_word(), -2);
    assert_eq!(full.foundation_health(237, 4), 178);
}

#[test]
fn terrain_construction_can_reject_a_valid_shape_before_committing_paint() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 2).unwrap();
    let square = BuildingKind::from_id(1).unwrap();
    let wall = BuildingKind::from_id(14).unwrap();
    let neighbor = Cell {
        x: SITE.x + 1,
        y: SITE.y,
    };
    assets.catalog.buildings[14].stats.flags |= 8;
    assets.battlefield.classes[31] = 10;

    let initial = *world.map.at(SITE);
    assert!(world.placement(&assets, RIVAL, square, SITE).valid);
    assert_eq!(
        world.construct(&assets, RIVAL, square, SITE).unwrap(),
        PlacementResult::Rejected
    );
    assert_eq!(*world.map.at(SITE), initial);

    world.map.at_mut(neighbor).ground = 31;
    world.map.at_mut(neighbor).owner = Some(HOUSE);
    world.map.at_mut(SITE).ground = 31;
    world.map.at_mut(SITE).owner = Some(RIVAL);
    assert!(world.placement(&assets, HOUSE, wall, SITE).valid);
    assert_eq!(
        world.construct(&assets, HOUSE, wall, SITE).unwrap(),
        PlacementResult::Rejected
    );
    assert_eq!(world.map.at(SITE).owner, Some(RIVAL));

    world.map.at_mut(SITE).ground = 5;
    assert_eq!(
        world.construct(&assets, HOUSE, wall, SITE).unwrap(),
        PlacementResult::Terrain
    );
    assert_eq!(world.map.at(SITE).owner, Some(HOUSE));
    assert_eq!(world.map.spice_class(&assets, SITE), 11);
}

#[test]
fn converted_factory_checks_the_requested_product_first_and_uses_converted_defaults() {
    use crate::world::construction::PlacedDefaults;

    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 6).unwrap();
    let light = BuildingKind::from_id(3).unwrap();
    let heavy = BuildingKind::from_id(4).unwrap();
    let defaults = Some(PlacedDefaults {
        kind: heavy,
        upgrade: 2,
        choose_factory_default: true,
    });
    let declared_shape = usize::from(assets.catalog.buildings[light.id()].footprint_id);
    assets.geometry.exit_offsets[declared_shape] = [0; 16];
    assets.battlefield.classes[31] = 10;
    assert_eq!(
        world
            .construct_with_defaults(&assets, HOUSE, light, SITE, defaults, None)
            .unwrap(),
        PlacementResult::Rejected
    );
    world.map.at_mut(SITE).ground = 31;
    world.map.at_mut(SITE).owner = Some(HOUSE);
    let result = world
        .construct_with_defaults(&assets, HOUSE, light, SITE, defaults, None)
        .unwrap();
    let PlacementResult::Building(id) = result else {
        panic!("factory placement rejected") // coverage-exclude: This diagnostic runs only when the test fails.
    };
    let placed = world.building(id).unwrap();
    assert_eq!(placed.kind, heavy);
    assert_eq!(placed.construction.upgrade_level, 2);
}

#[test]
fn expired_mcv_effect_uses_the_released_record_without_bringing_back_the_unit() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, HOUSE, 2).unwrap();
    let id = add_mcv(&mut world, &assets);
    let kind = world.unit(id).unwrap().kind;
    world.release_unit(&assets, id).unwrap();
    let before = world.field_allocations.type_tally_adjustments[HOUSE.id()][kind.id()];
    let yard = world.deploy_mcv_at(&assets, id, SITE).unwrap().unwrap();
    assert_eq!(world.map.at(SITE).building, Some(yard));
    assert!(world.unit(id).is_none());
    assert_eq!(
        world.field_allocations.type_tally_adjustments[HOUSE.id()][kind.id()],
        before.wrapping_sub(1)
    );
}
