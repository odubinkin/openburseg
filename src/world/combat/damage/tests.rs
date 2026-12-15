use super::*;
use crate::{
    mission::{
        BuildingKind, Cell, Heading, MissionDefinition, Setup, StructureMode, StructureSpawn,
        UnitSpawn,
    },
    world::{geometry::Direction, route::Route},
};

#[test]
fn native_combat_wall_clear_retains_cached_route_and_suspended_target() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    assets.battlefield.maps[usize::from(mission.map_id) - 1]
        .cells
        .fill(127);
    let wall = Cell { x: 32, y: 32 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(14).unwrap(),
        cell: wall,
        mode: StructureMode::Direct,
    }));
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind: FieldKind::from_id(7).unwrap(),
        cell: Cell { x: 36, y: 32 },
        health: HealthRatio::from_raw(256),
        heading: Heading::from_byte(0),
        order: Order::Guard,
    }));
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let id = w.units()[0].id;
    let mut rng = GameRandom::new([147, 91, 130]);
    let reserve = w
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let target = Some(Target::Cell(wall));
    let path = Route {
        steps: vec![Direction::West, Direction::North],
        cost: 1,
        terminated: true,
    };
    for q in [id, reserve] {
        let u = w.unit_mut(q).unwrap();
        u.attack_target = target;
        u.movement_target = target;
        u.motion.route.install(&path);
    }
    w.impact_inner(
        &assets,
        1,
        Position::center(wall),
        assets.catalog.buildings[14].stats.max_health,
        None,
        &mut rng,
    )
    .unwrap();
    assert_eq!(w.unit(id).unwrap().attack_target, None);
    assert_eq!(w.unit(id).unwrap().movement_target, None);
    assert_eq!(w.unit(reserve).unwrap().attack_target, target);
    assert_eq!(w.unit(reserve).unwrap().movement_target, target);
    for q in [id, reserve] {
        assert_eq!(
            w.unit(q)
                .unwrap()
                .motion
                .route
                .directions()
                .collect::<Vec<_>>(),
            path.steps
        );
    }
}
