//! Rescue requests and operand lifetimes at the transport boundary.

use super::*;

#[test]
fn a_retired_carryall_suppresses_rescue_until_the_suspended_actor_cancels() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let mut random = GameRandom::new([165, 99, 49]);
    let kind = FieldKind::from_id(0).unwrap();
    let retired = world
        .create_transport_actor(
            &assets,
            owner,
            kind,
            UnitLocation::Deployed(Position::center(Cell { x: 40, y: 38 })),
            Heading::from_byte(64),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let actor = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(9).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(96),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(actor).unwrap().transport.link = Some(Target::Unit(retired));
    world.release_unit(&assets, retired).unwrap();
    assert!(world.unit(retired).is_none());
    assert_eq!(world.linked_target(actor), Some(Target::Unit(retired)));

    let before = random;
    let count = world.units().len();
    world
        .request_route_transport(&assets, actor, &mut random)
        .unwrap();
    assert_eq!(world.units().len(), count);
    assert_eq!(world.linked_target(actor), Some(Target::Unit(retired)));
    assert_eq!(random, before);

    world.cancel_pickup(&assets, actor).unwrap();
    assert_eq!(world.linked_target(actor), None);
    world
        .request_route_transport(&assets, actor, &mut random)
        .unwrap();
    let fresh = world.units().last().unwrap();
    assert_eq!(world.units().len(), count + 1);
    assert_eq!(fresh.kind, kind);
    assert_eq!(fresh.position(), Some(Position::default()));
    assert!(fresh.scenario_linked);
    assert_eq!(fresh.movement_target, Some(Target::Unit(actor)));
    assert_eq!(world.linked_target(actor), Some(Target::Unit(fresh.id)));
    assert_eq!(random, before);
}

#[test]
fn rescue_keeps_an_inline_destination_when_the_carryall_pool_is_exhausted() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let mut random = GameRandom::new([45, 189, 71]);
    let carryall = FieldKind::from_id(0).unwrap();
    while world.field_capacity_available(carryall) {
        world
            .create_transport_actor(
                &assets,
                owner,
                carryall,
                UnitLocation::Reserve,
                Heading::from_byte(64),
                &mut random,
            )
            .unwrap()
            .unwrap();
    }
    let actor = world
        .deployed_fields()
        .find(|unit| unit.owner == owner)
        .unwrap()
        .id;
    let target = Target::Cell(Cell { x: 25, y: 29 });
    let unit = world.unit_mut(actor).unwrap();
    unit.transport.link = Some(target);
    unit.movement_target = Some(target);
    let before = random;
    let count = world.units().len();

    assert_eq!(world.count_deployed(owner, u16::MAX), 3);
    assert_eq!(world.count_deployed(owner, 500), 0);
    assert_eq!(world.field_chain_link(target), None);
    world.cancel_pickup(&assets, actor).unwrap();
    assert_eq!(world.linked_target(actor), Some(target));
    world
        .request_route_transport(&assets, actor, &mut random)
        .unwrap();

    assert_eq!(world.unit(actor).unwrap().movement_target, Some(target));
    assert_eq!(world.linked_target(actor), None);
    assert_eq!(world.units().len(), count);
    assert_eq!(random, before);
}

#[test]
fn a_noncarrier_link_survives_cancel_but_a_rescue_request_replaces_it() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut world = World::from_assets(&assets, owner, 5).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let other = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let mut random = GameRandom::new([37, 109, 231]);

    world.unit_mut(actor).unwrap().transport.link = Some(Target::Unit(other));
    world.cancel_pickup(&assets, actor).unwrap();
    assert_eq!(world.linked_target(actor), Some(Target::Unit(other)));
    assert_eq!(world.reserve_cargo_facility(&assets, actor, 93), Ok(None));
    assert_eq!(world.linked_target(actor), Some(Target::Unit(other)));

    world.unit_mut(actor).unwrap().combat.target_disabled = true;
    world.link_facility(&assets, actor, refinery).unwrap();
    assert_eq!(world.facility_link(refinery), None);
    assert_eq!(world.linked_target(actor), Some(Target::Unit(other)));
    world.unit_mut(actor).unwrap().combat.target_disabled = false;

    world
        .request_route_transport(&assets, actor, &mut random)
        .unwrap();
    let carrier = world.units().last().unwrap();
    assert_eq!(carrier.kind.id(), 0);
    assert_eq!(world.linked_target(actor), Some(Target::Unit(carrier.id)));
    assert_eq!(world.linked_target(carrier.id), Some(Target::Unit(actor)));
}
