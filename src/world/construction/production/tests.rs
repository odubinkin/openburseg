use super::*;
use crate::{
    mission::{Cell, MissionDefinition, Setup, StructureMode, StructureSpawn},
    test_fixtures,
};

#[test]
fn paused_production_preserves_the_reservation_and_does_not_charge_credits() {
    let assets = test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world
        .buildings()
        .iter()
        .find(|b| b.owner == owner && b.kind.id() == 8)
        .unwrap()
        .id;
    let product = Product::Structure(BuildingKind::from_id(9).unwrap());
    let mut random = GameRandom::new([19, 141, 58]);

    assert_eq!(
        world.set_production_paused(yard, true),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        world.request_production(&assets, yard, product, &mut random),
        Ok(true)
    );
    let initial = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    let balance = world.houses[owner.id()].credits;
    world.set_production_paused(yard, true).unwrap();
    for _ in 0..4 {
        assert_eq!(
            world.building_economy_tick(&assets, yard, &mut random),
            Ok(EconomyTick::Idle)
        );
    }
    assert_eq!(world.houses[owner.id()].credits, balance);
    let paused = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert_eq!(paused.remaining, initial.remaining);
    assert_eq!(paused.structure, initial.structure);

    world.set_production_paused(yard, false).unwrap();
    assert!(matches!(
        world.building_economy_tick(&assets, yard, &mut random),
        Ok(EconomyTick::Production {
            complete: false,
            ..
        })
    ));
    let active = world
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert!(active.remaining < paused.remaining);
    assert_eq!(world.cancel_production(&assets, yard), Ok(active.paid));
    assert_eq!(world.houses[owner.id()].credits, balance);
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_none());
}

#[test]
fn completed_factory_upgrade_converts_the_facility_after_all_payments() {
    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    assets.world_rules.buildings[3].upgrade_levels = [1, 2, 0];
    let mut mission = MissionDefinition::from_assets(&assets, owner, 5).unwrap();
    let kind = BuildingKind::from_id(3).unwrap();
    let origin = Cell { x: 32, y: 32 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner,
        kind,
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 3,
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
    let id = world.map.at(origin).building.unwrap();
    assert_eq!(world.building(id).unwrap().kind, kind);
    assert_eq!(world.building(id).unwrap().construction.upgrade_level, 0);
    let mut random = GameRandom::new([19, 141, 58]);
    let price = assets.catalog.buildings[3].stats.cost / 20;
    world.houses[owner.id()].credits = 0;
    assert_eq!(world.start_upgrade(&assets, id), Ok(true));
    assert_eq!(world.start_upgrade(&assets, id), Ok(false));
    assert_eq!(
        world.building_economy_tick(&assets, id, &mut random),
        Ok(EconomyTick::Blocked)
    );
    assert_eq!(
        world
            .building(id)
            .unwrap()
            .construction
            .upgrade
            .unwrap()
            .remaining,
        100
    );

    let funds = i32::from(20 * price);
    world.houses[owner.id()].credits = funds;
    for tick in 1..=20 {
        if tick == 11 {
            assert_eq!(world.building(id).unwrap().construction.upgrade_level, 1);
            assert_eq!(world.start_upgrade(&assets, id), Ok(true));
        }
        assert_eq!(
            world.building_economy_tick(&assets, id, &mut random),
            Ok(EconomyTick::Upgrade {
                cost: price,
                complete: tick % 10 == 0
            })
        );
        assert_eq!(
            world.houses[owner.id()].credits,
            funds - tick * i32::from(price)
        );
    }
    let factory = world.building(id).unwrap();
    assert_eq!(factory.kind.id(), 4);
    assert_eq!(factory.construction.upgrade_level, 0);
    assert_eq!(factory.health, assets.catalog.buildings[4].stats.max_health);
    assert_eq!(factory.construction.choice, 13);
    assert_eq!(world.houses[owner.id()].technology & (1 << 4), 1 << 4);
    assert_eq!(world.map.at(origin).building, Some(id));
}

#[test]
fn canceling_an_upgrade_refunds_only_the_payments_already_made() {
    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    assets.world_rules.buildings[8].upgrade_levels = [1, 2, 0];
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let yard = world
        .buildings()
        .iter()
        .find(|b| b.owner == owner && b.kind.id() == 8)
        .unwrap()
        .id;
    let mut random = GameRandom::new([19, 141, 58]);
    let balance = world.houses[owner.id()].credits;
    assert_eq!(world.start_upgrade_for_product(&assets, yard, 16), Ok(true));
    for _ in 0..3 {
        assert!(matches!(
            world.building_economy_tick(&assets, yard, &mut random),
            Ok(EconomyTick::Upgrade {
                complete: false,
                ..
            })
        ));
    }
    let paid = world
        .building(yard)
        .unwrap()
        .construction
        .upgrade
        .unwrap()
        .paid;
    assert!(paid > 0);
    assert_eq!(world.houses[owner.id()].credits, balance - i32::from(paid));
    assert_eq!(world.cancel_production(&assets, yard), Ok(paid));
    let yard = world.building(yard).unwrap();
    assert!(yard.construction.upgrade.is_none());
    assert_eq!(yard.construction.choice, 1);
    assert_eq!(world.houses[owner.id()].credits, balance);
}

#[test]
fn ai_yard_publishes_a_rebuilt_structure_or_refunds_when_no_site_remains() {
    use crate::world::construction::RebuildOrder;

    let assets = test_fixtures::assets();
    let selected = House::Atreides;
    let owner = House::Ordos;
    let mut mission = MissionDefinition::from_assets(&assets, selected, 5).unwrap();
    mission
        .setup
        .retain(|record| !matches!(record, Setup::Structure(b) if b.owner == owner));
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner,
        kind: BuildingKind::from_id(8).unwrap(),
        cell: Cell { x: 36, y: 38 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 17,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let original = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let yard = original
        .buildings()
        .iter()
        .find(|b| b.owner == owner && b.kind.id() == 8)
        .unwrap()
        .id;
    let kind = BuildingKind::from_id(9).unwrap();
    let site = (36..47)
        .flat_map(|y| (36..47).map(move |x| Cell { x, y }))
        .find(|&cell| {
            original.map.at(cell).building.is_none()
                && original.placement(&assets, owner, kind, cell).valid
        })
        .unwrap();
    for place in [false, true] {
        let mut world = original.clone();
        let before = 1100;
        world.houses[owner.id()].credits = before;
        let mut random = GameRandom::new([19, 141, 58]);
        if place {
            world.rebuild_orders[owner.id()][0] = Some(RebuildOrder { kind, cell: site });
            assert_eq!(
                world.ai_product(&assets, yard, &mut random),
                Some(kind.id() as u16)
            );
        }
        assert_eq!(
            world.request_production(&assets, yard, Product::Structure(kind), &mut random),
            Ok(true)
        );
        let reserved = world
            .building(yard)
            .unwrap()
            .construction
            .production
            .and_then(|order| order.structure)
            .and_then(|structure| structure.identity)
            .unwrap();
        let mut spent = 0;
        let mut completed = false;
        for _ in 0..90 {
            let tick = world
                .building_economy_tick(&assets, yard, &mut random)
                .unwrap();
            let EconomyTick::Production { cost, complete } = tick else {
                panic!("each funded yard visit must make progress"); // coverage-exclude: This diagnostic runs only when the test fails.
            };
            spent += i32::from(cost);
            if complete {
                completed = true;
                break;
            }
        }
        assert!(completed);
        assert!(world
            .building(yard)
            .unwrap()
            .construction
            .production
            .is_none());
        assert!(world.rebuild_orders[owner.id()][0].is_none());
        if place {
            assert_eq!(world.map.at(site).building, Some(reserved));
            assert_eq!(world.building(reserved).unwrap().owner, owner);
            assert_eq!(world.houses[owner.id()].credits, before - spent);
        } else {
            assert!(world.building(reserved).is_none());
            assert_eq!(
                world.houses[owner.id()].credits,
                before - spent + i32::from(assets.catalog.buildings[kind.id()].stats.cost)
            );
        }
    }
}
