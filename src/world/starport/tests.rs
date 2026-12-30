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

mod delivery_boundaries;

#[test]
fn starport_catalog_does_not_offer_an_ai_production_order() {
    let (assets, world, market, _) = fixture(crate::test_fixtures::assets());
    let mut random = GameRandom::new([79, 31, 165]);
    let seed = random;
    assert_eq!(world.ai_product(&assets, market, &mut random), None);
    assert_eq!(random, seed);
}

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
fn delivery_retries_until_a_fallback_port_is_free() {
    let (assets, mut world, port, viewport) = fixture(crate::test_fixtures::assets());
    let house = House::Atreides;
    let mut rng = GameRandom::new([54, 182, 39]);
    let kind = FieldKind::from_id(9).unwrap();
    assert_eq!(
        world.starport_order_batch(&assets, port, &[(kind, 1, 0)], &mut rng),
        Ok(1)
    );
    let cargo = world.starport.pending[house.id()][0];
    world.starport.preferred = world
        .buildings()
        .iter()
        .find(|building| building.owner == House::Ordos)
        .map(|building| building.id);
    assert!(world.starport.preferred.is_some());
    world.buildings[port.0].access.occupant = Some(cargo);
    world.starport.delivery_timer[house.id()] = 1;
    assert_eq!(
        world.starport_house_tick(&assets, house, viewport, &mut rng),
        Ok(false)
    );
    assert_eq!(world.starport.delivery_timer[house.id()], 1);
    assert_eq!(world.starport.pending[house.id()], [cargo]);
    assert_eq!(world.starport.frigate, None);

    world.buildings[port.0].access.occupant = None;
    assert_eq!(
        world.starport_house_tick(&assets, house, viewport, &mut rng),
        Ok(true)
    );
    let ship = world.starport.frigate.unwrap();
    assert_eq!(
        world.unit(cargo).unwrap().location,
        UnitLocation::InCarrier(ship)
    );
    assert_eq!(
        world.unit(ship).unwrap().movement_target,
        Some(Target::Building(port))
    );
    assert!(world.starport.pending[house.id()].is_empty());
}

#[test]
fn unloading_replaces_the_port_chain_only_after_validating_all_cargo() {
    use crate::world::live::FieldDue;

    let (assets, mut world, port, viewport) = fixture(crate::test_fixtures::assets());
    let house = House::Atreides;
    let mut rng = GameRandom::new([46, 175, 93]);
    let tank = FieldKind::from_id(9).unwrap();
    let launcher = FieldKind::from_id(13).unwrap();
    let old_chain: Vec<_> = [tank, launcher]
        .into_iter()
        .map(|kind| {
            world
                .create_transport_actor(
                    &assets,
                    house,
                    kind,
                    UnitLocation::InBuilding(port),
                    Heading::from_byte(0),
                    &mut rng,
                )
                .unwrap()
                .unwrap()
        })
        .collect();
    assert_eq!(
        world.starport_order_batch(&assets, port, &[(tank, 2, 0), (launcher, 1, 0)], &mut rng),
        Ok(3)
    );
    let [head, middle, tail] = world.starport.pending[house.id()].as_slice() else {
        panic!("three ordered vehicles must form a chain"); // coverage-exclude: Diagnostic for a failed order fixture.
    };
    let (head, middle, tail) = (*head, *middle, *tail);
    assert_eq!(world.field_chain_link(Target::Unit(head)), Some(middle));
    assert_eq!(world.field_chain_link(Target::Unit(middle)), Some(tail));
    world.starport.delivery_timer[house.id()] = 1;
    assert_eq!(
        world.starport_house_tick(&assets, house, viewport, &mut rng),
        Ok(true)
    );
    let ship = world.starport.frigate.unwrap();
    assert_eq!(world.field_chain_link(Target::Unit(ship)), Some(head));
    assert_eq!(world.field_chain_link(Target::Unit(head)), Some(middle));
    assert_eq!(world.field_chain_link(Target::Unit(middle)), Some(tail));
    world.buildings[port.0].access.occupant = Some(old_chain[0]);
    world.buildings[port.0].construction.cargo_tail = vec![old_chain[1]];

    world.unit_mut(tail).unwrap().location = UnitLocation::Reserve;
    assert_eq!(
        world.unload_starport_chain(&assets, ship, port),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        world.unit(ship).unwrap().transport.cargo,
        [head, middle, tail]
    );
    assert_eq!(
        world.unit(head).unwrap().location,
        UnitLocation::InCarrier(ship)
    );
    assert_eq!(
        world.unit(middle).unwrap().location,
        UnitLocation::InCarrier(ship)
    );
    assert_eq!(
        world.building(port).unwrap().access.occupant,
        Some(old_chain[0])
    );
    for &unit in &old_chain {
        assert_eq!(
            world.unit(unit).unwrap().location,
            UnitLocation::InBuilding(port)
        );
    }

    world.unit_mut(tail).unwrap().location = UnitLocation::InCarrier(ship);
    assert_eq!(world.unload_starport_chain(&assets, ship, port), Ok(true));
    assert_eq!(world.unload_starport_chain(&assets, ship, port), Ok(false));
    let building = world.building(port).unwrap();
    assert_eq!(building.access.occupant, Some(head));
    assert_eq!(building.cargo_status, CargoStatus::Ready);
    assert_eq!(building.construction.cargo_tail, [middle, tail]);
    for unit in [head, middle, tail] {
        assert_eq!(
            world.unit(unit).unwrap().location,
            UnitLocation::InBuilding(port)
        );
    }
    assert_eq!(world.field_chain_link(Target::Building(port)), Some(head));
    assert_eq!(world.field_chain_link(Target::Unit(head)), Some(middle));
    assert_eq!(world.field_chain_link(Target::Unit(middle)), Some(tail));
    assert_eq!(world.field_chain_link(Target::Unit(tail)), None);
    for (index, &unit) in old_chain.iter().enumerate() {
        let unit = world.unit(unit).unwrap();
        assert_eq!(unit.location, UnitLocation::Reserve);
        assert_eq!(
            unit.transport.orphan_successor,
            old_chain.get(index + 1).copied()
        );
        assert_eq!(
            world.field_chain_link(Target::Unit(unit.id)),
            unit.transport.orphan_successor
        );
    }

    let due = FieldDue {
        motion: false,
        turning: false,
        aim: false,
        scripts: true,
        animation: false,
        control: false,
    };
    let position = world.unit(ship).unwrap().position();
    let seed = rng;
    let waiting = world
        .field_unit_pass_elapsed(&assets, ship, due, viewport, &mut rng, 5)
        .unwrap();
    assert!(waiting.script.is_none());
    assert!(world.unit(ship).unwrap().transport.frigate_waiting);
    assert_eq!(world.unit(ship).unwrap().position(), position);
    assert_eq!(rng, seed);
    for id in [head, middle, tail] {
        assert_eq!(
            world.deliver_produced(&assets, port, &mut rng),
            Ok(Some(id))
        );
        assert!(world.unit(id).unwrap().position().is_some());
        world.release_unit(&assets, id).unwrap();
    }
    assert_eq!(world.starport.outstanding, 0);
    let departing = world
        .field_unit_pass_elapsed(&assets, ship, due, viewport, &mut rng, 5)
        .unwrap();
    assert!(departing.script.is_some());
    assert!(!world.unit(ship).unwrap().transport.frigate_waiting);
}

#[test]
fn observed_starport_defers_pricing_until_entry_and_debits_before_returning() {
    use crate::world::control::product::ProductModal;

    let (assets, mut world, producer, viewport) =
        fixture(crate::test_fixtures::mission_return_assets());
    let house = world.mission.house;
    let cell = world.building(producer).unwrap().origin;
    world.map.at_mut(cell).overlay = 0;
    let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Changed)
    );
    assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
    let before_open = sim.random();
    assert_eq!(
        sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(cell), viewport, true),
        Ok(InputResult::Panel)
    );
    assert_eq!(sim.random(), before_open);
    let positions = assets.live.modal_positions(true);
    let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut modal, 0, None, viewport),
        Ok(InputResult::Unavailable)
    );
    sim.prepare_panel_entry(&assets).unwrap();
    assert_ne!(sim.random(), before_open);
    let before_repeat = sim.random();
    sim.prepare_panel_entry(&assets).unwrap();
    assert_eq!(sim.random(), before_repeat);

    let grid = sim.world().starport_grid(&assets, producer);
    let slot = grid.iter().position(|&product| product == 9).unwrap();
    let price = i32::from(sim.world().starport.row(9).unwrap().price);
    let before_credits = sim.world().houses[house.id()].credits;
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut modal, 64, Some(slot), viewport),
        Ok(InputResult::Changed)
    );
    assert!(modal.market_purchase_returned());
    assert!(control.panel.is_none());
    assert_eq!(sim.world().starport_stock[9], Some(1));
    assert_eq!(
        sim.world().houses[house.id()].credits,
        before_credits - price
    );
    assert_eq!(sim.tick(), 0);
    assert!(!sim.prepare_panel_reveal(&assets, &mut control));
    assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(true));
    assert!(control.clear_secondary_hud);
    assert_eq!(
        sim.world().houses[house.id()].credits,
        before_credits - price
    );
    assert!(matches!(
        sim.resume_panel_pass(&assets),
        Progress::Completed(_)
    ));
    assert_eq!(sim.tick(), 1);
    assert!(control.panel.is_none());
}

#[test]
fn starport_repair_commands_close_the_menu_but_disabled_choices_do_not() {
    let (assets, mut world, producer, viewport) = fixture(crate::test_fixtures::assets());
    let cell = world.building(producer).unwrap().origin;
    world.map.at_mut(cell).overlay = 0;
    world.buildings[producer.0].health = assets.catalog.buildings[11].stats.max_health - 8;
    let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Changed)
    );
    for (choice, repairing) in [(29, true), (30, false)] {
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
            Ok(InputResult::Panel)
        );
        for input in [Input::Product(31), Input::Product(32), Input::A(cell)] {
            assert_eq!(
                sim.apply_input(&assets, &mut control, input, viewport),
                Ok(InputResult::Rejected)
            );
            assert_eq!(control.panel, Some(producer));
        }
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::Product(choice), viewport),
            Ok(InputResult::Changed)
        );
        assert!(control.panel.is_none());
        assert_eq!(
            sim.world()
                .building(producer)
                .unwrap()
                .construction
                .repairing,
            repairing
        );
    }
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
        assert_eq!(first, replay);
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
        assert!(!image.picture.unwrap().planes.is_empty());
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
        let released = (0..32).find_map(|_| w.deliver_produced(&a, id, &mut rng).unwrap());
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
    let rival = House::Ordos;
    full.buildings[id.0].owner = rival;
    let credits = full.houses[rival.id()].credits;
    let before = rand;
    assert_eq!(
        full.open_starport(&a, id, &mut rand),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        full.starport_purchase(&a, id, tank, &mut rand),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        full.starport_order_batch(&a, id, &[(tank, 2, 17)], &mut rand),
        Ok(0)
    );
    assert_eq!(
        full.houses[rival.id()].credits,
        credits + i32::from(a.catalog.fields[tank.id()].stats.cost)
    );
    assert!(full.starport.pending[rival.id()].is_empty());
    assert_eq!(rand, before);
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
    let mut mission = (*w.mission).clone();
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
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_starport_stock_emc_delivery() {
    let (a, mut w, id, viewport) = fixture(
        crate::assets::GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap(),
    );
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
    // coverage-exclude-start: The successful delivery returns before the timeout diagnostics.
    let w = sim.world();
    panic!(
        "delivery timeout: {:?}, ship {:?}, port {:?}",
        w.starport,
        w.starport.frigate.and_then(|q| w.unit(q)),
        w.building(id) // coverage-exclude-end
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
        "source edge search precedes allocation" // coverage-exclude: Evaluated only if the transport assertion fails.
    );
    assert!(
        w.unit(reused).is_none(),
        "source releases reused carrier on payload null" // coverage-exclude: Evaluated only if the transport assertion fails.
    );
    assert_eq!(w.houses[h.id()].harvester_retry, 1);
    let count = w.units().iter().filter(|u| u.allocated()).count();
    w.retry_harvester(&a, h, viewport, &mut rng).unwrap();
    assert_eq!(
        w.houses[h.id()].harvester_retry,
        1,
        "failed retry must not duplicate request" // coverage-exclude: Evaluated only if the transport assertion fails.
    );
    assert_eq!(
        w.units().iter().filter(|u| u.allocated()).count(),
        count,
        "failed new carrier released" // coverage-exclude: Evaluated only if the transport assertion fails.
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
        panic!("retry cargo not suspended") // coverage-exclude: Diagnostic for a failed harvester retry.
    };
    assert_eq!(w.cargo_head(carrier), Some(u.id));
    assert_eq!(u.spice.load, 1);
}

#[test]
fn market_rows_exclude_negative_stock_and_refuse_restricted_or_unfunded_sales() {
    use crate::world::construction::status::Restriction;

    let (assets, mut world, producer, _) = fixture(crate::test_fixtures::assets());
    let owner = world.mission.house;
    let mut random = GameRandom::new([88, 214, 35]);
    let available = FieldKind::from_id(9).unwrap();
    let missing = FieldKind::from_id(0).unwrap();
    let yard = world.map.at(Cell { x: 39, y: 39 }).building.unwrap();
    assert!(world.starport_grid(&assets, yard).is_empty());
    assert!(world
        .starport_grid(&assets, BuildingId(usize::MAX))
        .is_empty());
    let seed = random;
    assert_eq!(
        world.starport_order_batch(&assets, yard, &[(available, 1, 10)], &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(random, seed);
    world.starport_stock[0] = Some(u16::MAX);
    for slot in 1..=18 {
        world.starport_stock[slot] = Some(slot as u16 + 1);
    }
    world.open_starport(&assets, producer, &mut random).unwrap();
    assert_eq!(world.starport.rows.len(), 10);
    assert_eq!(world.starport_grid(&assets, producer).len(), 12);
    assert!(world.starport.row(missing.id()).is_none());
    let saved = random;
    assert_eq!(
        world.starport_purchase(&assets, producer, missing, &mut random),
        Ok(false)
    );
    assert_eq!(
        world.starport_purchase(&assets, BuildingId(usize::MAX), available, &mut random),
        Err(LiveError::InvalidPosition)
    );

    let price = world.starport.row(available.id()).unwrap().price;
    let stock = world.starport.row(available.id()).unwrap().stock;
    world.houses[owner.id()].credits = i32::from(price) - 1;
    assert_eq!(
        world.starport_purchase(&assets, producer, available, &mut random),
        Ok(false)
    );
    assert_eq!(
        world.sound_cues.last(),
        Some(&crate::audio::dispatch::Cue::Effect(47))
    );
    assert_eq!(world.houses[owner.id()].credits, i32::from(price) - 1);
    world.houses[owner.id()].credits = i32::from(price) * 2;
    world.buildings[producer.0].construction.restriction = Some(Restriction::OwnerQuota);
    assert_eq!(
        world.starport_purchase(&assets, producer, available, &mut random),
        Ok(false)
    );
    assert_eq!(world.houses[owner.id()].credits, i32::from(price) * 2);
    assert_eq!(world.starport.row(available.id()).unwrap().stock, stock);
    assert_eq!(world.starport.outstanding, 0);
    assert_eq!(random, saved);
}

#[test]
fn market_cursor_keeps_the_leftward_equality_wait_and_respects_grid_edges() {
    assert_eq!(Direction::from_mask(0b1010_0101), Some(Direction::Up));
    assert_eq!(Direction::from_mask(0b0000_0110), Some(Direction::Down));
    assert_eq!(Direction::from_mask(0b0100_0100), Some(Direction::Left));
    assert_eq!(Direction::from_mask(0b1000_1100), None);
    for (direction, from, next, boundary) in [
        (Direction::Left, 4, 3, 3),
        (Direction::Right, 4, 5, 5),
        (Direction::Up, 4, 1, 1),
        (Direction::Down, 4, 7, 7),
    ] {
        assert_eq!(direction.candidate(from, 3), Some(next));
        assert_eq!(direction.candidate(boundary, 3), None);
    }

    let origin = (29, 31);
    for (direction, target, middle, wait_on_equality) in [
        (Direction::Left, (21, 31), (25, 31), true),
        (Direction::Right, (37, 31), (33, 31), false),
        (Direction::Up, (29, 25), (29, 28), false),
        (Direction::Down, (29, 37), (29, 34), false),
    ] {
        let mut pos = origin;
        assert!(direction.cursor_step(&mut pos, target));
        assert_eq!(pos, middle);
        assert_eq!(direction.cursor_step(&mut pos, target), wait_on_equality);
        assert_eq!(pos, target);
        if wait_on_equality {
            assert!(!direction.cursor_step(&mut pos, target));
            assert_eq!(pos, target);
        }
    }
}

#[test]
fn purchase_checks_build_then_row_then_active_flight() {
    use crate::{audio::dispatch::Cue, world::construction::status::Restriction};
    let (assets, mut base, port, _) = fixture(crate::test_fixtures::assets());
    let mut seed = GameRandom::new([88, 214, 35]);
    base.open_starport(&assets, port, &mut seed).unwrap();
    let kind = FieldKind::from_id(9).unwrap();
    let price = i32::from(base.starport.row(9).unwrap().price);
    for mask in 0..8 {
        let (restricted, present, flight) = (mask & 4 != 0, mask & 2 != 0, mask & 1 != 0);
        let mut world = base.clone();
        let mut rng = seed;
        world.buildings[port.0].construction.restriction =
            restricted.then_some(Restriction::OwnerQuota);
        world.starport.frigate = flight.then_some(UnitId(0));
        if !present {
            world.starport.rows.retain(|row| row.kind != kind);
        }
        world.sound_cues.clear();
        let before = world.clone();
        let owner = House::Atreides.id();
        let accepted = world
            .starport_purchase(&assets, port, kind, &mut rng)
            .unwrap();
        assert_eq!(accepted, mask == 2);
        assert_eq!(
            world.sound_cues,
            if restricted || (present && flight) {
                vec![Cue::Effect(47)]
            } else {
                vec![]
            },
            "case {mask}"
        );
        if accepted {
            assert_eq!(
                world.houses[owner].credits,
                before.houses[owner].credits - price
            );
            assert_eq!(world.starport.pending[owner].len(), 1);
        } else {
            assert_eq!(world.starport, before.starport);
            assert_eq!(world.starport_stock, before.starport_stock);
            assert_eq!(world.houses, before.houses);
            assert_eq!(rng, seed);
        }
    }
}
