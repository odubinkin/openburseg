use super::*;
use crate::world::allocation::FieldPresence;

#[test]
fn inline_harvester_route_reads_the_retained_field_order_at_the_yard_admission() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let goal = Cell { x: 27, y: 24 };
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let tile = world.map.at(goal);
    let yard = tile.building.unwrap();
    assert_eq!(tile.shared_admission(), None);
    let rank = world.building(yard).unwrap().admission.unwrap();
    let mut rng = GameRandom::new([36, 139, 210]);
    let heading = Heading::from_byte(0);
    let retained = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            heading,
            &mut rng,
        )
        .unwrap()
        .unwrap();
    assert_eq!(world.allocation_rank(retained), Some(rank));
    world.unit_mut(retained).unwrap().order = Order::Return;
    world.release_unit(&assets, retained).unwrap();
    assert!(world.unit(retained).is_none());
    let harvester = world
        .create_positioned_ground(
            &assets,
            house,
            FieldKind::from_id(16).unwrap(),
            Cell { x: 25, y: 24 },
            heading,
            FieldPresence::Allocated,
            &mut rng,
        )
        .unwrap()
        .unwrap();

    let argument = Target::Cell(goal);
    world.unit_mut(harvester).unwrap().movement_target = Some(argument);
    let outcome = world
        .route_unit(&assets, harvester, Some(argument), &mut rng)
        .unwrap();
    assert!(outcome.clear_argument);
    assert_eq!(world.unit(harvester).unwrap().movement_target, None);
    assert_eq!(world.map.at(goal).building, Some(yard));
}
