//! Product panel admission and invalidation.

use super::*;
use crate::{
    mission::{Heading, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn},
    world::{construction::status::Restriction, UnitLocation},
};

#[test]
fn aircraft_panel_rejects_a_product_until_an_aircraft_slot_is_released() {
    let assets = crate::test_fixtures::assets();
    let site = Cell { x: 34, y: 37 };
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: OWNER,
        kind: BuildingKind::from_id(5).unwrap(),
        cell: site,
        mode: StructureMode::FindOrCreate {
            scenario_id: 141,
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
    let factory = world.map.at(site).building.unwrap();
    let carryall = FieldKind::from_id(0).unwrap();
    let mut random = GameRandom::new([57, 131, 89]);
    let mut control = Control {
        panel: Some(factory),
        selection: Some(Selection::Building(factory)),
        ..Control::default()
    };
    assert!(world.product_accepts(&assets, factory, 0));
    let mut admitted = Vec::new();
    while world.field_capacity_available(carryall) {
        let actor = world
            .create_transport_actor(
                &assets,
                OWNER,
                carryall,
                UnitLocation::Reserve,
                Heading::from_byte(0),
                &mut random,
            )
            .unwrap()
            .unwrap();
        admitted.push(actor);
    }
    let viewport = Viewport { origin: site };
    assert!(world.ordinary_product_grid(&assets, factory).contains(&0));
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::Product(0),
            viewport,
            true,
        ),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, Some(factory));
    assert!(world
        .building(factory)
        .unwrap()
        .construction
        .production
        .is_none());

    world
        .release_unit(&assets, admitted.pop().unwrap())
        .unwrap();
    assert!(world.product_accepts(&assets, factory, 0));
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::Product(0),
            viewport,
            true,
        ),
        Ok(InputResult::Changed)
    );
    let order = world
        .building(factory)
        .unwrap()
        .construction
        .production
        .unwrap();
    world
        .release_unit(&assets, admitted.pop().unwrap())
        .unwrap();
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::A(site),
            viewport,
            true,
        ),
        Ok(InputResult::Panel)
    );
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::Product(0),
            viewport,
            true,
        ),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, None);
    assert_eq!(
        world.building(factory).unwrap().construction.production,
        Some(order)
    );
}

#[test]
fn a_panel_closes_when_its_producer_starts_destruction() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let mut random = GameRandom::new([57, 131, 89]);
    let mut control = Control::default();
    let viewport = Viewport { origin: YARD };
    for reply in [InputResult::Changed, InputResult::Panel] {
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut random,
                Input::A(YARD),
                viewport,
                true,
            ),
            Ok(reply)
        );
    }
    assert_eq!(control.panel, Some(yard));
    let health = world.building(yard).unwrap().health;
    assert_eq!(world.damage_building(&assets, yard, health), Ok(true));
    assert!(world.building(yard).unwrap().destroying);
    control.reconcile(&world);
    assert_eq!(control.panel, None);
}

#[test]
fn an_upgrade_with_a_retained_restriction_preserves_the_quick_production_gate() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.buildings[8].upgrade_levels[0] = 1;
    assets.catalog.buildings[16].stats.prerequisites = 0;
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    assert_eq!(world.start_upgrade_for_product(&assets, yard, 16), Ok(true));
    world.buildings[yard.0].construction.restriction = Some(Restriction::Structures);
    let mut control = Control {
        selection: Some(Selection::Building(yard)),
        ..Control::default()
    };
    for (previous, expected) in [(None, false), (Some(false), false), (Some(true), true)] {
        control.production_gate = previous;
        control.refresh_production_gate(&assets, &world);
        assert_eq!(control.production_gate, Some(expected));
    }
}
