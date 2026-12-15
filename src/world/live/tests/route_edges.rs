use super::*;
use crate::{mission::BuildingKind, world::scripts::Viewport};

#[test]
fn sandworm_with_no_route_gets_the_long_retry_delay() {
    let mut assets = crate::test_fixtures::assets();
    let site = Cell { x: 20, y: 20 };
    let goal = Target::Cell(Cell { x: 27, y: 20 });
    let mut world = fixture(&assets, &[(House::Atreides, 25, site, Order::Move)]);
    let id = world.units()[0].id;
    for terrain in &mut assets.world_rules.terrain {
        terrain.speed.fill(0);
    }
    let mut random = GameRandom::new([58, 124, 162]);
    let route = world
        .route_unit(&assets, id, Some(goal), &mut random)
        .unwrap();
    assert_eq!(route.progress, RouteProgress::NoPath);
    assert_eq!(route.delay, Some(720));
    assert_eq!(world.unit(id).unwrap().movement_target, None);
}

#[test]
fn harvester_keeps_the_route_argument_for_a_moving_field_marker() {
    let assets = crate::test_fixtures::assets();
    let site = Cell { x: 20, y: 20 };
    let mut world = fixture(&assets, &[(House::Atreides, 16, site, Order::Move)]);
    let actor = world.units()[0].id;
    let target = Target::Cell(site);
    world.unit_mut(actor).unwrap().movement_target = Some(target);
    let mut random = GameRandom::new([74, 157, 115]);
    let route = world
        .route_unit(&assets, actor, Some(target), &mut random)
        .unwrap();
    assert_eq!(route.progress, RouteProgress::Arrived);
    assert!(!route.clear_argument);
}

#[test]
fn field_pass_turns_the_secondary_axis_after_motion_retires_the_actor() {
    let mut assets = crate::test_fixtures::assets();
    assets.catalog.fields[7].stats.flags |= 0x40;
    let house = House::Atreides;
    let site = Cell { x: 20, y: 20 };
    let destination = Cell { x: 21, y: 20 };
    let mut world = fixture(&assets, &[(house, 7, site, Order::Move)]);
    let id = world.units()[0].id;
    let rank = world.first_free_admission().unwrap();
    world.initialize_unplaced_admission(rank, house, BuildingKind::from_id(13).unwrap(), 0);
    world.map.at_mut(destination).building = Some(crate::world::BuildingId(0));
    world
        .map
        .restore_registration_target(destination, rank, id, None);

    motion(&mut world, id, destination);
    let state = &mut world.unit_mut(id).unwrap().motion;
    state.speed = Speed {
        throttle: 128,
        cadence: 240,
        phase: 32,
        stride: 2,
    };
    state.secondary.request(Heading::from_byte(128), false, 4);
    let mut expected_axis = state.secondary;
    let expected_turn = expected_axis.advance();
    assert!(expected_turn.changed);

    let mut random = GameRandom::new([53, 122, 178]);
    let due = FieldDue {
        motion: true,
        turning: true,
        aim: false,
        scripts: false,
        animation: false,
        control: false,
    };
    let report = world
        .field_unit_pass_elapsed(&assets, id, due, Viewport { origin: site }, &mut random, 0)
        .unwrap();
    assert!(matches!(report.motion, Some(MotionTick::Moved(movement)) if movement.arrived));
    assert!(world.unit(id).is_none());
    assert_eq!(report.turns.unwrap()[1], expected_turn);
    assert_eq!(
        world.issued_unit(id).unwrap().motion.secondary,
        expected_axis
    );
}
