//! Retained cargo and flight animation at Starport boundaries.

use super::*;

#[test]
fn a_vacant_order_slot_survives_flight_and_unloading_until_demolition() {
    use crate::world::geometry::Position;

    let (mut assets, mut world, port, viewport) = fixture(crate::test_fixtures::assets());
    let owner = House::Atreides;
    let mut rng = GameRandom::new([91, 147, 203]);
    let tank = FieldKind::from_id(9).unwrap();
    assert_eq!(
        world.starport_order_batch(&assets, port, &[(tank, 2, 0)], &mut rng),
        Ok(2)
    );
    let chain = world.starport.pending[owner.id()].clone();
    let (vacant, active) = (chain[0], chain[1]);
    let shared_marker = Cell { x: 24, y: 25 };
    world.unit_mut(vacant).unwrap().transport.drop_candidate =
        Some(Position::center(shared_marker));
    world.map.at_mut(shared_marker).unit = Some(vacant);
    world
        .release_registered_field(&assets, shared_marker)
        .unwrap();
    assert!(world.unit(vacant).is_none());
    assert_eq!(world.starport.pending[owner.id()], chain);

    world.starport.delivery_timer[owner.id()] = 1;
    let program = assets.programs.remove(&crate::emc::Module::Unit).unwrap();
    let before = rng;
    assert_eq!(
        world.starport_house_tick(&assets, owner, viewport, &mut rng),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(rng, before);
    assert_eq!(world.starport.delivery_timer[owner.id()], 1);
    assert_eq!(world.starport.frigate, None);
    assert_eq!(world.starport.pending[owner.id()], chain);
    assets.programs.insert(crate::emc::Module::Unit, program);
    assert_eq!(
        world.starport_house_tick(&assets, owner, viewport, &mut rng),
        Ok(true)
    );
    let ship = world.starport.frigate.unwrap();
    assert_eq!(world.unit(ship).unwrap().transport.cargo, chain);
    assert!(world.unit(vacant).is_none());
    assert_eq!(
        world.unit(active).unwrap().location,
        UnitLocation::InCarrier(ship)
    );

    assert_eq!(world.unload_starport_chain(&assets, ship, port), Ok(true));
    assert_eq!(world.building(port).unwrap().access.occupant, Some(vacant));
    assert_eq!(
        world.building(port).unwrap().construction.cargo_tail,
        [active]
    );
    assert_eq!(
        world.unit(active).unwrap().location,
        UnitLocation::InBuilding(port)
    );
    assert!(world.unit(vacant).is_none());
    assert!(world.unit(ship).unwrap().transport.frigate_waiting);

    let building = world.building(port).unwrap();
    let (kind, origin) = (building.kind, building.origin);
    world
        .building_destruction_waves(&assets, kind, origin, Some(port), &mut rng)
        .unwrap();
    assert!(world.unit(active).is_none());
    assert!(world.unit(vacant).is_none());
    assert!(world.unit(ship).is_none());
    assert_eq!(world.starport.outstanding, 0);
    assert_eq!(world.starport.frigate, None);
}

#[test]
fn a_carryall_can_deliver_to_a_starport_without_a_market_frigate() {
    use crate::world::geometry::Position;

    let (assets, mut world, port, _) = fixture(crate::test_fixtures::assets());
    let owner = House::Atreides;
    let mut rng = GameRandom::new([79, 183, 53]);
    let carrier = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::center(Cell { x: 25, y: 20 })),
            Heading::from_byte(64),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let cargo = world
        .create_transport_actor(
            &assets,
            owner,
            FieldKind::from_id(9).unwrap(),
            UnitLocation::InCarrier(carrier),
            Heading::from_byte(32),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(carrier).unwrap().transport.cargo.push(cargo);
    world
        .request_unit_destination(&assets, carrier, Some(Target::Building(port)))
        .unwrap();

    assert_eq!(
        world.unload_carrier_for_unit(&assets, carrier, None),
        Ok(true)
    );
    assert_eq!(world.building(port).unwrap().access.occupant, Some(cargo));
    assert_eq!(
        world.unit(cargo).unwrap().location,
        UnitLocation::InBuilding(port)
    );
    assert!(world.unit(carrier).unwrap().transport.cargo.is_empty());
    assert_eq!(world.starport.frigate, None);
    world.destroy_starport_cargo(&assets, port).unwrap();
    assert!(world.unit(carrier).is_some());
    assert!(world.unit(cargo).is_none());
}

#[test]
fn market_flight_restarts_at_the_edge_selected_by_its_direction_draw() {
    for (seed, back) in [([129, 33, 66], false), ([193, 33, 66], true)] {
        let mut animation = MarketAnimation {
            flight: 179,
            crane_timer: 2,
            map_timers: [2, 2],
            ..MarketAnimation::default()
        };
        let mut rng = GameRandom::new(seed);
        let mut expected = rng;
        let flip = expected.range(0, 3);
        assert_eq!(expected.next_byte() & 1 != 0, back);

        animation.idle_at(71, &mut rng);
        assert_eq!(rng, expected);
        assert_eq!(animation.flight_flip, flip);
        assert_eq!(animation.flight_back, back);
        assert_eq!(animation.flight, if back { 179 } else { 0 });

        animation.idle_at(72, &mut rng);
        assert_eq!(rng, expected);
        assert_eq!(animation.flight, if back { 178 } else { 1 });
    }
}
