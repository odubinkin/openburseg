use super::*;
use crate::{
    mission::{
        BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn,
    },
    presentation::live::production_panel_frame_observed,
    world::{
        control::{Control, Input, InputResult},
        scheduler::{MissionSimulation, Progress},
    },
};

fn fixture(a: GameAssets) -> (GameAssets, World, BuildingId, Viewport) {
    let mut m = MissionDefinition::from_assets(&a, House::Atreides, 5).unwrap();
    m.setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    m.conditions.ending_flags = 0;
    let origin = Cell { x: 20, y: 20 };
    m.setup.push(Setup::Structure(StructureSpawn {
        owner: House::Atreides,
        kind: BuildingKind::from_id(11).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 11,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    m.setup.push(Setup::Structure(StructureSpawn {
        owner: House::Ordos,
        kind: BuildingKind::from_id(8).unwrap(),
        cell: Cell { x: 39, y: 39 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 8,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut w =
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap();
    let id = w.buildings()[0].id;
    w.houses[House::Atreides.id()].credits = 10000;
    w.houses[House::Atreides.id()].active = true;
    w.starport_stock.fill(None);
    w.starport_stock[9] = Some(2);
    w.starport_stock[13] = Some(3);
    w.starport_stock[7] = Some(0);
    (a, w, id, Viewport { origin })
}

#[test]
fn native_modal_starport_scheduler_and_raster_replay() {
    use crate::{
        presentation::live::{self, projection::SpriteTimeline, ModalProjection},
        world::control::product::ProductModal,
    };
    let (a, mut w, id, viewport) = fixture(crate::test_fixtures::assets());
    let cell = w.building(id).unwrap().origin;
    w.map.at_mut(cell).overlay = 0;
    let mut sim = MissionSimulation::new(w, GameRandom::new([147, 91, 130]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&a, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        sim.apply_input(&a, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Panel)
    );
    let grid = sim.world().starport_grid(&a, id);
    let positions = a.live.modal_positions(true);
    let mut modal = ProductModal::new(sim.display_tick(), 0, positions[0]);
    let mut projection =
        ModalProjection::new(&a, sim.world(), id, &SpriteTimeline::default()).unwrap();
    for i in 0..12 {
        assert_eq!(
            sim.advance_starport_panel(
                &a,
                &mut control,
                &mut modal,
                if i == 0 { 8 } else { 0 },
                None,
                viewport
            ),
            Ok(InputResult::Panel)
        );
        let tick = sim.display_tick();
        let credits = sim.credit().displayed;
        projection
            .observe(&a, sim.world(), modal.selection, credits, &modal, tick)
            .unwrap();
        let saved = projection.clone();
        let (first, _) = live::production_panel_frame_observed(
            &a,
            sim.world(),
            id,
            modal.selection,
            credits,
            None,
            Some(&modal),
            Some((&mut projection, tick)),
        )
        .unwrap();
        let (replay, _) = live::production_panel_frame_observed(
            &a,
            sim.world(),
            id,
            modal.selection,
            credits,
            None,
            Some(&modal),
            Some((&mut projection, tick)),
        )
        .unwrap();
        assert_eq!(first.rgba, replay.rgba);
        assert_eq!(projection, saved);
    }
    assert_eq!(modal.selection, 1);
    assert!(!modal.moving());
    assert!(modal.damage_visible);
    assert_eq!(sim.tick(), 0);
    assert_eq!(sim.display_tick(), 12);
    let sold_out = grid.iter().position(|&v| v == 7).unwrap();
    assert_eq!(
        sim.advance_starport_panel(&a, &mut control, &mut modal, 64, Some(sold_out), viewport),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, Some(id));
    let available = grid.iter().position(|&v| v == 9).unwrap();
    assert_eq!(
        sim.advance_starport_panel(&a, &mut control, &mut modal, 0, Some(available), viewport),
        Ok(InputResult::Panel)
    );
    assert_eq!(
        sim.advance_starport_panel(&a, &mut control, &mut modal, 64, None, viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.panel, None);
    assert_eq!(sim.world().starport.pending[House::Atreides.id()].len(), 1);
    assert_eq!(sim.tick(), 0);
    assert_eq!(sim.display_tick(), 15);
}

#[test]
fn native_starport_market_and_chain_lifecycle() {
    let (a, mut w, id, viewport) = fixture(crate::test_fixtures::assets());
    let h = House::Atreides;
    let mut rng = GameRandom::new([147, 91, 130]);
    let mut control = Control::default();
    let origin = w.building(id).unwrap().origin;
    w.map.at_mut(origin).overlay = 0;
    assert_eq!(
        control
            .apply_with_panel_entry(&a, &mut w, &mut rng, Input::A(origin), viewport, true)
            .unwrap(),
        InputResult::Changed
    );
    assert_eq!(
        control
            .apply_with_panel_entry(&a, &mut w, &mut rng, Input::A(origin), viewport, true)
            .unwrap(),
        InputResult::Panel
    );
    assert_eq!(w.starport_grid(&a, id), [28, 31, 32, 7, 9, 13]);
    let rows = w.starport.rows.clone();
    for i in 0..6 {
        let (image, _) =
            production_panel_frame_observed(&a, &w, id, i, 10000, None, None, None).unwrap();
        assert_eq!(image.rgba.len(), 320 * 224 * 4);
    }
    for _ in 0..220 {
        w.starport.animation.idle(&mut rng);
        production_panel_frame_observed(&a, &w, id, 5, 10000, None, None, None).unwrap();
    }
    let before = rng.state();
    assert_eq!(
        control
            .apply_with_panel_entry(&a, &mut w, &mut rng, Input::Product(7), viewport, true)
            .unwrap(),
        InputResult::Rejected
    );
    assert_eq!(rng.state(), before);
    assert_eq!(
        control
            .apply_with_panel_entry(&a, &mut w, &mut rng, Input::Product(9), viewport, true)
            .unwrap(),
        InputResult::Changed
    );
    assert!(control.panel.is_none());
    let first = w.starport.pending[h.id()][0];
    let before = rng.state();
    w.open_starport(&a, id, &mut rng).unwrap();
    assert_eq!(rng.state(), before);
    assert_eq!(w.starport.row(9).unwrap().price, rows[1].price);
    assert!(w
        .starport_purchase(&a, id, FieldKind::from_id(13).unwrap(), &mut rng)
        .unwrap());
    let second = w.starport.pending[h.id()][0];
    assert_eq!(w.starport.pending[h.id()], [second, first]);
    assert_eq!(
        w.houses[h.id()].credits,
        10000 - i32::from(rows[1].price) - i32::from(rows[2].price)
    );
    assert_eq!(w.starport_stock[9], Some(1));
    assert_eq!(w.starport_stock[13], Some(2));
    let delay = w.starport.delivery_timer[h.id()];
    for i in 0..delay {
        assert_eq!(
            w.starport_house_tick(&a, h, viewport, &mut rng).unwrap(),
            i + 1 == delay
        );
    }
    let ship = w.starport.frigate.unwrap();
    assert_eq!(w.unit(ship).unwrap().transport.cargo, [second, first]);
    assert_eq!(
        w.unit(second).unwrap().location,
        UnitLocation::InCarrier(ship)
    );
    assert!(w.unload_carrier_for_unit(&a, ship, None).unwrap());
    assert_eq!(w.building(id).unwrap().access.occupant, Some(second));
    assert_eq!(w.building(id).unwrap().construction.cargo_tail, [first]);
    assert!(w.unit(ship).unwrap().transport.frigate_waiting);
    assert!(matches!(
        w.unit(ship).unwrap().sprite.image,
        crate::battlefield::sprites::FieldImage::Frigate { variant: 3, .. }
    ));
    // All perimeter candidates occupied: no cargo is popped and the
    // waiting frigate cannot depart. Restore the actual map and retry.
    let mut blocked = w.clone();
    for y in 0..64 {
        for x in 0..64 {
            blocked.map.at_mut(Cell { x, y }).building = Some(id);
        }
    }
    let mut blocked_rng = rng;
    let before = blocked_rng.state();
    assert!(blocked
        .deliver_produced(&a, id, &mut blocked_rng)
        .unwrap()
        .is_none());
    assert_ne!(blocked_rng.state(), before);
    assert_eq!(blocked.building(id).unwrap().access.occupant, Some(second));
    assert_eq!(
        blocked.building(id).unwrap().construction.cargo_tail,
        [first]
    );
    assert_eq!(blocked.starport.outstanding, 2);
    assert!(blocked.unit(ship).unwrap().transport.frigate_waiting);
    for (n, q) in [second, first].into_iter().enumerate() {
        let mut released = None;
        for _ in 0..32 {
            released = w.deliver_produced(&a, id, &mut rng).unwrap();
            if released.is_some() {
                break;
            }
        }
        assert_eq!(released, Some(q));
        assert_eq!(w.starport.outstanding, 1 - n as u16);
        assert!(!w.unit(q).unwrap().transport.ordered);
    }
    assert_eq!(w.building(id).unwrap().cargo_status, CargoStatus::Empty);
}

#[test]
fn native_starport_capacity_refund_retry_and_demolition() {
    let (a, mut w, id, viewport) = fixture(crate::test_fixtures::assets());
    let h = House::Atreides;
    let mut rng = GameRandom::new([147, 91, 130]);
    let tank = FieldKind::from_id(9).unwrap();
    let frigate = FieldKind::from_id(26).unwrap();
    w.open_starport(&a, id, &mut rng).unwrap();
    let mut full = w.clone();
    let mut rand = rng;
    while full.category_space(tank) {
        full.create_transport_actor(
            &a,
            h,
            tank,
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rand,
        )
        .unwrap()
        .unwrap();
    }
    let credits = full.houses[h.id()].credits;
    let before = rand.state();
    assert!(full.starport_purchase(&a, id, tank, &mut rand).unwrap());
    assert_eq!(full.houses[h.id()].credits, credits);
    assert_eq!(full.starport.outstanding, 0);
    assert_eq!(full.starport_stock[tank.id()], Some(2));
    assert_eq!(full.starport.row(tank.id()).unwrap().stock, 1);
    assert_eq!(full.starport.row(tank.id()).unwrap().ordered, 1);
    assert_eq!(rand.state(), before);
    full.open_starport(&a, id, &mut rand).unwrap();
    assert_eq!(full.starport.row(tank.id()).unwrap().stock, 2);
    assert_eq!(full.starport.row(tank.id()).unwrap().ordered, 0);
    for k in [9, 13] {
        assert!(w
            .starport_purchase(&a, id, FieldKind::from_id(k).unwrap(), &mut rng)
            .unwrap());
    }
    let chain = w.starport.pending[h.id()].clone();
    let busy = w
        .spawn_transport(&a, h, frigate, None, viewport, &mut rng)
        .unwrap()
        .unwrap();
    w.starport.delivery_timer[h.id()] = 1;
    assert!(!w.starport_house_tick(&a, h, viewport, &mut rng).unwrap());
    assert_eq!(w.starport.pending[h.id()], chain);
    assert_eq!(w.starport.delivery_timer[h.id()], 1);
    w.release_unit(&a, busy).unwrap();
    assert!(w.starport.frigate.is_none());
    assert!(w.starport_house_tick(&a, h, viewport, &mut rng).unwrap());
    let ship = w.starport.frigate.unwrap();
    assert!(!w.starport_purchase(&a, id, tank, &mut rng).unwrap());
    assert!(w.unload_carrier_for_unit(&a, ship, None).unwrap());
    w.demolish_building(&a, id).unwrap();
    assert!(chain.iter().all(|&q| w.unit(q).is_none()));
    assert_eq!(w.starport.outstanding, 0);
    assert!(w.starport.frigate.is_none());
    assert!(w.unit(ship).is_none());
}

#[test]
fn native_starport_lethal_damage_releases_chain_and_waiting_frigate() {
    let (a, mut w, id, viewport) = fixture(crate::test_fixtures::assets());
    let h = House::Atreides;
    let mut mission = w.mission.clone();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: h,
        kind: BuildingKind::from_id(11).unwrap(),
        cell: Cell { x: 27, y: 20 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 12,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut two_ports = World::initialize(
        mission,
        &a.catalog,
        &a.battlefield,
        &a.world_rules,
        &a.programs,
    )
    .unwrap();
    two_ports.houses[h.id()].credits = w.houses[h.id()].credits;
    two_ports.starport_stock = w.starport_stock;
    w = two_ports;
    let next_port = w
        .buildings()
        .iter()
        .find(|building| building.id != id && building.kind.id() == 11)
        .unwrap()
        .id;
    let mut rng = GameRandom::new([147, 91, 130]);
    w.open_starport(&a, id, &mut rng).unwrap();
    for k in [9, 13] {
        assert!(w
            .starport_purchase(&a, id, FieldKind::from_id(k).unwrap(), &mut rng)
            .unwrap());
    }
    let chain = w.starport.pending[h.id()].clone();
    w.starport.delivery_timer[h.id()] = 1;
    assert!(w.starport_house_tick(&a, h, viewport, &mut rng).unwrap());
    let ship = w.starport.frigate.unwrap();
    assert!(w.unload_carrier_for_unit(&a, ship, None).unwrap());
    let hp = w.building(id).unwrap().health;
    assert!(w.damage_building(&a, id, hp).unwrap());
    assert!(w.building(id).unwrap().destroying);
    assert!(chain.iter().all(|&q| w.unit(q).is_none()));
    assert!(w.building(id).unwrap().access.occupant.is_none());
    assert!(w.building(id).unwrap().construction.cargo_tail.is_empty());
    assert!(w.unit(ship).is_some());
    assert!(w.sound_cues.ends_with(&[
        crate::audio::dispatch::Cue::Effect(44),
        crate::audio::dispatch::Cue::Voice(23)
    ]));
    w.destruction_effects(&a, id, &mut rng).unwrap();
    assert!(w.unit(ship).is_none());
    assert!(w.starport.frigate.is_none());

    // HOUSE may dock another delivery before BUILD runs the final
    // demolition callback. Its waiting frigate belongs to the next port.
    let tank = FieldKind::from_id(9).unwrap();
    assert_eq!(
        w.starport_order_batch(&a, next_port, &[(tank, 1, 0)], &mut rng)
            .unwrap(),
        1
    );
    let next_payload = w.starport.pending[h.id()][0];
    w.starport.delivery_timer[h.id()] = 1;
    assert!(w.starport_house_tick(&a, h, viewport, &mut rng).unwrap());
    let next_ship = w.starport.frigate.unwrap();
    assert!(w.unload_carrier_for_unit(&a, next_ship, None).unwrap());
    w.finish_demolition(&a, id, &mut rng).unwrap();
    assert!(w.building(id).is_none());
    assert_eq!(w.starport.frigate, Some(next_ship));
    assert!(w.unit(next_ship).unwrap().transport.frigate_waiting);
    assert_eq!(
        w.building(next_port).unwrap().access.occupant,
        Some(next_payload)
    );
    eprintln!("The final demolition leaves a later delivery at the second Starport intact");
}

#[test]
#[ignore = "requires extracted stock assets"]
fn native_starport_stock_emc_delivery() {
    let (a, mut w, id, viewport) = fixture(crate::assets::GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap());
    let h = House::Atreides;
    let mut rng = GameRandom::new([147, 91, 130]);
    w.open_starport(&a, id, &mut rng).unwrap();
    for k in [9, 13] {
        assert!(w
            .starport_purchase(&a, id, FieldKind::from_id(k).unwrap(), &mut rng)
            .unwrap());
    }
    let chain = w.starport.pending[h.id()].clone();
    let mut sim = MissionSimulation::new(w, rng, 0, 100000);
    let mut saw_ship = false;
    for tick in 1..=4000 {
        let p = sim.advance(&a, tick, viewport);
        assert!(matches!(p, Progress::Completed(_)), "tick {tick}: {p:?}");
        let w = sim.world();
        saw_ship |= w.starport.frigate.is_some();
        if saw_ship && w.starport.outstanding == 0 && w.starport.frigate.is_none() {
            assert!(chain
                .iter()
                .all(|&q| w.unit(q).is_some_and(|u| u.position().is_some())));
            eprintln!("Starport order delivered and frigate departed at tick {tick}");
            return;
        }
    }
    let w = sim.world();
    panic!(
        "delivery timeout: {:?}, ship {:?}, port {:?}",
        w.starport,
        w.starport.frigate.and_then(|q| w.unit(q)),
        w.building(id)
    );
}
#[test]
fn native_starport_shared_transport_null_allocation_and_harvester_retry() {
    use crate::world::geometry::Position;
    let (a, mut w, _port, viewport) = fixture(crate::test_fixtures::assets());
    let h = House::Atreides;
    let tank = FieldKind::from_id(9).unwrap();
    let harvester = FieldKind::from_id(16).unwrap();
    let carryall = FieldKind::from_id(0).unwrap();
    let mut rng = GameRandom::new([147, 91, 130]);
    let reused = w
        .create_transport_actor(
            &a,
            h,
            carryall,
            UnitLocation::Deployed(Position::center(Cell { x: 40, y: 40 })),
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let mut fillers = vec![];
    while w.category_space(tank) {
        fillers.push(
            w.create_transport_actor(
                &a,
                h,
                tank,
                UnitLocation::Reserve,
                Heading::from_byte(0),
                &mut rng,
            )
            .unwrap()
            .unwrap(),
        );
    }
    let before = rng.state();
    assert!(w
        .spawn_transport(&a, h, harvester, None, viewport, &mut rng)
        .unwrap()
        .is_none());
    assert_ne!(
        rng.state(),
        before,
        "source edge search precedes allocation"
    );
    assert!(
        w.unit(reused).is_none(),
        "source releases reused carrier on payload null"
    );
    assert_eq!(w.houses[h.id()].harvester_retry, 1);
    let count = w.units().iter().filter(|u| u.allocated()).count();
    w.retry_harvester(&a, h, viewport, &mut rng).unwrap();
    assert_eq!(
        w.houses[h.id()].harvester_retry,
        1,
        "failed retry must not duplicate request"
    );
    assert_eq!(
        w.units().iter().filter(|u| u.allocated()).count(),
        count,
        "failed new carrier released"
    );
    w.release_unit(&a, fillers[0]).unwrap();
    w.retry_harvester(&a, h, viewport, &mut rng).unwrap();
    assert_eq!(w.houses[h.id()].harvester_retry, 0);
    let u = w
        .units()
        .iter()
        .find(|u| u.kind == harvester && u.allocated())
        .unwrap();
    let UnitLocation::InCarrier(carrier) = u.location else {
        panic!("retry cargo not suspended")
    };
    assert_eq!(w.cargo_head(carrier), Some(u.id));
    assert_eq!(u.spice.load, 1);
}
