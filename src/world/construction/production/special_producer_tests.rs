use super::*;
use crate::{
    mission::{Cell, Setup, StructureMode, StructureSpawn},
    test_fixtures,
};

#[test]
fn factory_spending_preserves_word_reduction_and_fraction_carry() {
    let player = House::Atreides;
    let site = Cell { x: 29, y: 30 };
    let factory_kind = BuildingKind::from_id(4).unwrap();
    let field_kind = FieldKind::from_id(9).unwrap();
    let product = Product::Field(field_kind);
    for (owner, health, speed) in [
        (player, 513, 256),
        (player, 333, 165),
        (House::Ordos, 513, 175),
        (House::Ordos, 333, 165),
    ] {
        let mut assets = test_fixtures::assets();
        assets.catalog.buildings[factory_kind.id()].stats.max_health = 513;
        let mission = test_fixtures::mission(
            player,
            5,
            vec![Setup::Structure(StructureSpawn {
                owner,
                cell: site,
                kind: factory_kind,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 245,
                    declared_health: HealthRatio::from_raw(256),
                },
            })],
        );
        let mut world = World::initialize(
            mission, &assets.catalog, &assets.battlefield, &assets.world_rules, &assets.programs,
        ).unwrap();
        let factory = world.map.building_at(site).unwrap();
        world.buildings[factory.0].health = health;
        world.houses[owner.id()].unit_limit = u16::MAX;
        let mut random = GameRandom::new([39, 187, 63]);
        for bit in 8..16 {
            let boundary = 1u16 << bit;
            for cost in [boundary - 1, boundary, boundary + 1] {
                let duration = 17 + (bit % 3) * 2;
                let stats = &mut assets.catalog.fields[field_kind.id()].stats;
                stats.cost = cost;
                stats.build_duration = duration;
                let mut numerator = u32::from(cost) * 256;
                let mut divisor = u32::from(duration);
                while numerator > 65535 {
                    numerator = (numerator + 1) / 2;
                    divisor = (divisor + 1) / 2;
                }
                let rate = (numerator / divisor * u32::from(speed) + 80) / 256;
                let opening_balance = 1_000_000;
                world.houses[owner.id()].credits = opening_balance;
                assert_eq!(world.request_production(&assets, factory, product, &mut random), Ok(true));
                let state = world.building(factory).unwrap().construction.production.unwrap();
                let mut fraction = u32::from(state.fraction);
                let mut paid = 0;
                let mut work = duration * 256;
                let mut verify_visit = |world: &mut World, random: &mut GameRandom| {
                    let charge = (rate + fraction) & u32::from(u16::MAX);
                    let cost = (charge / 256) as u16;
                    work = work.saturating_sub(speed);
                    fraction = if work == 0 { 0 } else { charge % 256 };
                    paid += cost;
                    assert_eq!(
                        world.building_economy_tick(&assets, factory, random),
                        Ok(EconomyTick::Production { cost, complete: work == 0 }),
                    );
                    let state = world.building(factory).unwrap().construction.production.unwrap();
                    assert_eq!((state.fraction, state.paid, state.remaining), (fraction as u8, paid, work));
                    assert_eq!(world.houses[owner.id()].credits, opening_balance - i32::from(paid));
                    (work, paid, fraction as u8)
                };
                let (_, paid, fraction) = verify_visit(&mut world, &mut random);
                if bit.is_multiple_of(2) {
                    assert_eq!(world.cancel_production(&assets, factory), Ok(paid));
                    assert_eq!(world.houses[owner.id()].credits, opening_balance);
                    assert_eq!(world.request_production(&assets, factory, product, &mut random), Ok(true));
                    let state = world.building(factory).unwrap().construction.production.unwrap();
                    assert_eq!((state.fraction, state.paid, state.remaining), (fraction, 0, duration * 256));
                    world.cancel_production(&assets, factory).unwrap();
                } else {
                    let mut work = duration * 256 - speed;
                    let mut paid = paid;
                    while work != 0 {
                        (work, paid, _) = verify_visit(&mut world, &mut random);
                    }
                    assert_eq!(world.cancel_production(&assets, factory), Ok(paid));
                }
            }
        }
    }
}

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
