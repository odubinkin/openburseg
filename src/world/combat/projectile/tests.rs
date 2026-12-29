//! Sandworm bite regression tests.
use super::*;
use crate::{
    mission::{Cell, HealthRatio, MissionDefinition, Order, Setup, UnitSpawn},
    test_fixtures,
};

#[test]
fn sandworm_bite_spends_its_last_meal_without_allocating_a_projectile() {
    let mut assets = test_fixtures::assets();
    let kind = FieldKind::from_id(25).unwrap();
    assets.catalog.fields[kind.id()].projectile = Some(25);
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    let attacker = Cell { x: 22, y: 26 };
    let defender = Cell { x: 23, y: 26 };
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: House::Ordos,
        kind,
        cell: attacker,
        health: HealthRatio::from_raw(256),
        heading: Heading::from_byte(0),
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
    let worm = world
        .units()
        .iter()
        .find(|unit| unit.kind == kind)
        .unwrap()
        .id;
    let victim = world.map.at(defender).unit.unwrap();
    let initial_count = world.units().len();
    let mut random = GameRandom::new([19, 141, 58]);
    let before = random;
    world.unit_mut(worm).unwrap().attack_target = Some(Target::Unit(worm));
    assert_eq!(
        world.fire_unit(&assets, worm, &mut random),
        Err(LiveError::Pending(PendingEffect::Projectile))
    );
    assert_eq!(random, before);
    assert_eq!(world.unit(worm).unwrap().combat.worm_meals_remaining, 3);

    let mut miss = world.clone();
    miss.unit_mut(worm).unwrap().attack_target = Some(Target::Cell(attacker));
    let fire = miss.fire_unit(&assets, worm, &mut random).unwrap().unwrap();
    assert_eq!(fire.action, FireAction::WormBite { victim: None });
    assert_eq!(fire.script_delay(), Some(12));
    assert_eq!(miss.unit(worm).unwrap().combat.worm_meals_remaining, 2);

    let unit = world.unit_mut(worm).unwrap();
    unit.attack_target = Some(Target::Unit(victim));
    unit.combat.worm_meals_remaining = 1;
    world.command_unit = Some(victim);
    let fire = world
        .fire_unit(&assets, worm, &mut random)
        .unwrap()
        .unwrap();
    assert_eq!(
        fire.action,
        FireAction::WormBite {
            victim: Some(victim)
        }
    );
    assert_eq!(fire.projectile(), None);
    assert_eq!(world.units().len(), initial_count);
    assert!(world.unit(victim).is_none());
    assert_eq!(world.command_unit, None);
    assert_eq!(world.unit(worm).unwrap().combat.worm_meals_remaining, 0);
    assert_eq!(world.unit(worm).unwrap().order, Order::Hunt);
    assert_eq!(world.unit(worm).unwrap().cell(), Some(attacker));
}
