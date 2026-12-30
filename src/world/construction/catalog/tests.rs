//! Production catalog and upgrade tests.
use super::*;
use crate::test_fixtures;

#[test]
fn converted_factories_apply_the_faction_upgrade_and_choose_the_matching_default() {
    for (house, tech, kind, level, choice) in [
        (House::Atreides, 3, 3, 1, 16),
        (House::Atreides, 4, 4, 0, 17),
        (House::Atreides, 5, 4, 1, 7),
        (House::Atreides, 6, 4, 2, 10),
        (House::Atreides, 7, 4, 3, 17),
        (House::Harkonnen, 7, 4, 2, 10),
        (House::Ordos, 6, 4, 1, 10),
        (House::Ordos, 8, 4, 1, 10),
    ] {
        let defaults = placed_defaults(BuildingKind::from_id(3).unwrap(), house, tech, 0);
        assert!(defaults.choose_factory_default);
        assert_eq!((defaults.kind.id(), defaults.upgrade), (kind, level));
        assert_eq!(factory_default(kind, house, house, level, 1 << 18), choice);
    }
    assert_eq!(
        factory_default(3, House::Atreides, House::Atreides, 0, 0),
        15
    );
    assert_eq!(factory_default(4, House::Ordos, House::Harkonnen, 1, 0), 16);
    assert_eq!(
        factory_default(5, House::Harkonnen, House::Harkonnen, 0, 0),
        0
    );
    assert_eq!(factory_default(5, House::Ordos, House::Ordos, 0, 0), 1);
    assert_eq!(
        factory_default(7, House::Harkonnen, House::Harkonnen, 0, 0),
        3
    );
    assert_eq!(factory_default(10, House::Ordos, House::Ordos, 1, 0), 5);
    assert_eq!(
        factory_default(10, House::Atreides, House::Atreides, 1, 0),
        2
    );
    assert_eq!(
        factory_default(9, House::Atreides, House::Atreides, 0, 0),
        0
    );

    let refinery = BuildingKind::from_id(5).unwrap();
    let defaults = placed_defaults(refinery, House::Ordos, 7, 1);
    assert_eq!(
        (
            defaults.kind,
            defaults.upgrade,
            defaults.choose_factory_default
        ),
        (refinery, 2, true)
    );
    let untouched = placed_defaults(refinery, House::Harkonnen, 8, 2);
    assert_eq!(untouched.upgrade, 2);
    assert!(untouched.choose_factory_default);
    let yard = BuildingKind::from_id(8).unwrap();
    assert_eq!(placed_defaults(yard, House::Atreides, 6, 1).upgrade, 0);
    let factory = BuildingKind::from_id(3).unwrap();
    let defaults = placed_defaults(factory, House::Atreides, 2, 0);
    assert_eq!((defaults.kind, defaults.upgrade), (factory, 0));
}

#[test]
fn factory_upgrade_eligibility_distinguishes_retained_factions_and_technology() {
    let mut assets = test_fixtures::assets();
    assets.world_rules.buildings[4].upgrade_levels = [3, 4, 7];
    assets.world_rules.buildings[5].upgrade_levels = [1, 2, 3];
    for (kind, faction, level, tech, eligible) in [
        (4, House::Ordos, 0, 5, true),
        (4, House::Ordos, 1, 4, false),
        (4, House::Ordos, 1, 6, false),
        (4, House::Atreides, 1, 4, true),
        (5, House::Harkonnen, 0, 8, false),
        (5, House::Atreides, 0, 8, true),
        (7, House::Harkonnen, 0, 2, false),
        (7, House::Harkonnen, 0, 3, true),
    ] {
        assert_eq!(
            upgrade_eligible(
                &assets.catalog,
                &assets.world_rules,
                BuildingKind::from_id(kind).unwrap(),
                faction,
                level,
                tech,
                0,
            ),
            eligible
        );
    }
}

#[test]
fn barracks_catalog_uses_retained_prerequisites_and_the_ordos_overrides() {
    let mut assets = test_fixtures::assets();
    assets.catalog.buildings[7].products[0..3].copy_from_slice(&[Some(2), Some(3), Some(13)]);
    assets.catalog.buildings[7].products[3..].fill(None);
    assets.catalog.buildings[10].products[0..2].copy_from_slice(&[Some(5), Some(13)]);
    assets.catalog.buildings[10].products[2..].fill(None);
    assets.catalog.fields[2].stats.required_upgrade = 7;
    assets.catalog.fields[3].stats.prerequisites = 1 << 18;
    assets.catalog.fields[14].stats.prerequisites = 1 << 9;
    let mut query = CatalogAvailability {
        kind: BuildingKind::from_id(7).unwrap(),
        owner: House::Ordos,
        faction: House::Ordos,
        selected: House::Ordos,
        technology: 7,
        owned: 0,
        counts: [0; 19],
        upgrade: 0,
        limited: false,
    };
    assert_eq!(availability_mask(&assets.catalog, query), 1 << 2);
    query.owned = (1 << 9) | (1 << 18);
    assert_eq!(
        availability_mask(&assets.catalog, query),
        (1 << 2) | (1 << 3) | (1 << 14)
    );
    query.kind = BuildingKind::from_id(10).unwrap();
    assert_eq!(availability_mask(&assets.catalog, query), 1 << 14);
    query.upgrade = 9;
    assert_eq!(
        availability_mask(&assets.catalog, query),
        (1 << 5) | (1 << 14)
    );
}

#[test]
fn captured_factory_catalog_keeps_its_faction_but_uses_the_selected_house_for_sardaukar() {
    let assets = test_fixtures::assets();
    let mut query = CatalogAvailability {
        kind: BuildingKind::from_id(4).unwrap(),
        owner: House::Atreides,
        faction: House::Atreides,
        selected: House::Atreides,
        technology: 7,
        owned: (1 << 5) | (1 << 18),
        counts: [0; 19],
        upgrade: 3,
        limited: false,
    };
    let mask = |kinds: &[u32]| kinds.iter().fold(0, |set, id| set | (1 << id));
    let normal_products = mask(&[9, 10, 15, 16, 17]);
    for (faction, selected, extra) in [
        (House::Atreides, House::Atreides, &[7, 12, 13][..]),
        (House::Harkonnen, House::Harkonnen, &[7, 11][..]),
        (House::Ordos, House::Harkonnen, &[8, 14][..]),
        (House::Sardaukar, House::Atreides, &[7, 11, 13][..]),
        (House::Sardaukar, House::Harkonnen, &[7, 12, 13][..]),
        (House::Sardaukar, House::Ordos, &[7, 11, 12, 13][..]),
        (House::Sardaukar, House::Fremen, &[7, 13][..]),
        (House::Mercenary, House::Atreides, &[7][..]),
    ] {
        query.faction = faction;
        query.selected = selected;
        assert_eq!(
            availability_mask(&assets.catalog, query),
            normal_products | mask(extra)
        );
    }
    query.technology = 9;
    assert_eq!(availability_mask(&assets.catalog, query), 1 << 15);
    query.kind = BuildingKind::from_id(5).unwrap();
    query.technology = 3;
    assert_eq!(availability_mask(&assets.catalog, query), 0);
    query.technology = 6;
    assert_eq!(availability_mask(&assets.catalog, query), mask(&[0, 1]));
}

#[test]
fn yard_catalog_respects_active_special_building_counts_and_recent_capacity_restriction() {
    let mut assets = test_fixtures::assets();
    assets.catalog.buildings[7].stats.prerequisites = 1 << 10;
    let mut query = CatalogAvailability {
        kind: BuildingKind::from_id(8).unwrap(),
        owner: House::Harkonnen,
        faction: House::Harkonnen,
        selected: House::Harkonnen,
        technology: 5,
        owned: 0,
        counts: [0; 19],
        upgrade: 0,
        limited: false,
    };
    let base = availability_mask(&assets.catalog, query);
    let special = (1 << 2) | (1 << 11);
    assert_eq!(base & special, special);
    assert_ne!(base & (1 << 7), 0);
    query.counts[2] = 1;
    query.counts[11] = 1;
    assert_eq!(availability_mask(&assets.catalog, query), base & !special);
    query.limited = true;
    assert_eq!(
        availability_mask(&assets.catalog, query),
        (1 << 1) | (1 << 14)
    );
    assert_eq!(placed_defaults(query.kind, query.owner, 8, 0).upgrade, 1);
}

#[test]
fn an_aircraft_upgrade_exposes_the_next_product_and_ai_avoids_duplicate_carryalls() {
    use crate::{
        mission::{
            Cell, FieldKind, Heading, HealthRatio, MissionDefinition, Setup, StructureMode,
            StructureSpawn,
        },
        world::UnitLocation,
    };

    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    assets.world_rules.buildings[5].upgrade_levels = [3, 0, 0];
    assets.world_rules.buildings[8].upgrade_levels = [3, 0, 0];
    assets.catalog.buildings[16].stats.prerequisites = 0;
    let origin = Cell { x: 36, y: 35 };
    let mut mission = MissionDefinition::from_assets(&assets, owner, 7).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner,
        kind: BuildingKind::from_id(5).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 31,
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
    let factory = world.map.at(origin).building.unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    world.houses[owner.id()].technology |= 1 << 18;
    world.buildings[factory.0].construction.upgrade_level = 0;
    world.buildings[yard.0].construction.upgrade_level = 0;
    assert_eq!(world.panel_upgrade_product(&assets, yard), Some(16));
    assert_eq!(world.panel_upgrade_product(&assets, factory), Some(1));
    let seed = GameRandom::new([0x55; 3]);
    let mut random = seed;
    assert_eq!(world.ai_product(&assets, factory, &mut random), Some(0));
    assert_ne!(random, seed);

    world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(crate::world::geometry::Position::center(origin)),
            Heading::from_byte(35),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let current = random;
    assert_eq!(world.ai_product(&assets, factory, &mut random), None);
    assert_eq!(random, current);
    world.buildings[factory.0].construction.upgrade_level = 1;
    assert_eq!(world.panel_upgrade_product(&assets, factory), None);
    assert_eq!(world.ai_product(&assets, factory, &mut random), Some(1));
}
