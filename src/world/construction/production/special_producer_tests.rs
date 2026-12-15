use super::*;
use crate::{
    mission::{Cell, Setup, StructureMode, StructureSpawn},
    test_fixtures,
};

#[test]
fn a_repair_bay_with_production_enabled_pays_the_reduced_rate() {
    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    let bay_kind = BuildingKind::from_id(13).unwrap();
    let field_kind = FieldKind::from_id(9).unwrap();
    assets.catalog.buildings[bay_kind.id()].stats.flags |= 2;
    let stats = &mut assets.catalog.fields[field_kind.id()].stats;
    stats.build_duration = 4;
    stats.cost = 16;
    let cell = Cell { x: 31, y: 33 };
    let mission = test_fixtures::mission(
        owner,
        5,
        vec![Setup::Structure(StructureSpawn {
            owner,
            kind: bay_kind,
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: 73,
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
    let bay = world.map.building_at(cell).unwrap();
    world.houses[owner.id()].credits = 120;
    let mut random = GameRandom::new([92, 182, 143]);
    assert_eq!(
        world.request_production(&assets, bay, Product::Field(field_kind), &mut random),
        Ok(true)
    );
    assert_eq!(
        world.building_economy_tick(&assets, bay, &mut random),
        Ok(EconomyTick::Production {
            cost: 1,
            complete: false
        })
    );
    let order = world
        .building(bay)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert_eq!(order.paid, 1);
    assert_eq!(order.remaining, 768);
    assert_eq!(world.houses[owner.id()].credits, 119);
}
