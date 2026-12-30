use super::*;
use crate::{
    mission::House,
    presentation::live::Camera,
    test_fixtures,
    world::control::{product::ProductModal, Control, Input, InputResult},
};

mod boundaries;

#[test]
fn product_panel_rejects_disabled_cards_and_requires_confirmation_before_restoring_input() {
    let assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let site = crate::mission::Cell { x: 27, y: 24 };
    let yard = world.map.at(site).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([71, 111, 191]), 0, u64::MAX);
    sim.enable_sound(crate::audio::dispatch::Preferences::default());
    let mut control = Control::default();
    let positions = assets.live.product_positions();
    let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 0, None, viewport),
        Ok(InputResult::Unavailable)
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
    assert_eq!(
        sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(site), viewport, true),
        Ok(InputResult::Panel)
    );
    let saved = sim.suspended_panel.unwrap();
    let original_modal = modal.clone();
    assert_eq!(
        sim.suspend_panel_pass(&control, 1, viewport),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut modal, 0, None, viewport),
        Ok(InputResult::Unavailable)
    );
    let after = sim.suspended_panel.unwrap();
    assert_eq!(
        (after.producer, after.tick, after.continuation),
        (saved.producer, saved.tick, saved.continuation)
    );
    assert_eq!(modal, original_modal);
    assert!(!sim.prepare_loaded_panel_reveal(&assets, &mut control));
    let grid = sim.world.ordinary_product_grid(&assets, yard);
    let disabled = grid.iter().position(|&choice| choice == -4).unwrap();
    assert_eq!(
        sim.advance_product_panel(
            &assets,
            &mut control,
            &mut modal,
            64,
            Some(disabled),
            viewport
        ),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, Some(yard));
    assert!(sim
        .world
        .building(yard)
        .unwrap()
        .construction
        .production
        .is_none());
    assert_eq!(sim.tick(), 0);

    let mut returned_early = control;
    returned_early.panel = None;
    assert_eq!(
        sim.restore_panel_input(&assets, &mut returned_early),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
    assert_eq!(
        sim.suspended_panel.unwrap().continuation,
        PanelContinuation::Selecting
    );
}

#[test]
fn unfunded_starport_confirmation_keeps_the_panel_open_until_the_exit_card() {
    use crate::audio::{dispatch::Command, Delivery};
    use crate::battlefield::sprites::FieldImage;
    use crate::mission::{
        BuildingKind, Cell, FieldKind, HealthRatio, Setup, StructureMode, StructureSpawn,
    };

    let mut assets = test_fixtures::mission_return_assets();
    let debit_sound = 57;
    assets.audio.maps.events[53] = Some(debit_sound);
    assets.audio.maps.delivery[usize::from(debit_sound)] = Delivery::Direct;
    let house = House::Atreides;
    let site = Cell { x: 29, y: 30 };
    let kind = FieldKind::from_id(9).unwrap();
    let mission = test_fixtures::mission(
        house,
        5,
        vec![
            Setup::Map(1),
            Setup::Structure(StructureSpawn {
                owner: house,
                kind: BuildingKind::from_id(11).unwrap(),
                cell: site,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 47,
                    declared_health: HealthRatio::from_raw(256),
                },
            }),
            Setup::StarportStock {
                kind,
                quantity: Some(4),
            },
        ],
    );
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let port = world.map.at(site).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut random = GameRandom::new([71, 112, 191]);
    let ship = world
        .spawn_transport(
            &assets,
            house,
            FieldKind::from_id(26).unwrap(),
            Some(crate::world::traversal::Target::Building(port)),
            viewport,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let FieldImage::Frigate { variant, .. } = world.unit(ship).unwrap().sprite.image else {
        panic!("expected an active frigate graphic"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    assert_ne!(variant, 3);
    let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
    sim.world.houses[house.id()].credits = 0;
    sim.enable_sound(crate::audio::dispatch::Preferences::default());
    let mut control = Control::default();
    let positions = assets.live.modal_positions(true);
    let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut modal, 0, None, viewport),
        Ok(InputResult::Unavailable)
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
    assert_eq!(
        sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(site), viewport, true),
        Ok(InputResult::Panel)
    );
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut modal, 0, None, viewport),
        Ok(InputResult::Unavailable)
    );
    sim.prepare_panel_entry(&assets).unwrap();
    let mut expected_animation = sim.world.starport.animation;
    let mut expected_random = sim.random();
    expected_animation.idle(&mut expected_random);
    sim.idle_starport(&control);
    assert_eq!(sim.world.starport.animation, expected_animation);
    assert_eq!(sim.random(), expected_random);
    let stock = sim.world.starport.row(kind.id()).unwrap().stock;
    let grid = sim.world.starport_grid(&assets, port);
    let slot = grid
        .iter()
        .position(|&item| item == kind.id() as i16)
        .unwrap();
    let mut out_of_range = modal.clone();
    out_of_range.selection = grid.len();
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut out_of_range, 0, None, viewport,),
        Ok(InputResult::Unavailable)
    );
    sim.credit = CreditCounter::new(96);
    sim.take_sound_commands();
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut modal, 64, Some(slot), viewport),
        Ok(InputResult::Rejected)
    );
    assert_eq!(control.panel, Some(port));
    assert_eq!(sim.world.starport.row(kind.id()).unwrap().stock, stock);
    assert_eq!(sim.world.houses[house.id()].credits, 0);
    assert_eq!(sim.credit().displayed, 93);
    assert!(sim
        .take_sound_commands()
        .contains(&Command::Start(debit_sound)));
    assert_eq!(sim.tick(), 0);

    let mut funded = sim.clone();
    funded.world.houses[house.id()].credits = 2400;
    funded.random = GameRandom::controlled(0, 0, 0);
    let audio = funded.audio.as_mut().unwrap();
    assert!(audio.music(&assets.audio.maps, 8, &mut funded.random));
    audio.music_deadline = u16::MAX;
    let before = funded.random();
    let display = funded.display_tick();
    let mut purchase = ProductModal::new(funded.session_display_tick(), 0, positions[0]);
    let mut market = control;
    assert_eq!(
        funded.advance_starport_panel(
            &assets,
            &mut market,
            &mut purchase,
            64,
            Some(slot),
            viewport
        ),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(market.panel, Some(port));
    assert_eq!(purchase.selection, 0);
    assert_eq!(funded.world.starport.row(kind.id()).unwrap().stock, stock);
    assert_eq!(funded.world.houses[house.id()].credits, 2400);
    assert_eq!(funded.display_tick(), display);
    assert_eq!(funded.random(), before);

    boundaries::reject_stale_starport_producer(&assets, &sim, &control, viewport);

    let mut exit = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut exit, 64, Some(0), viewport),
        Ok(InputResult::Changed)
    );
    assert!(control.panel.is_none());
    sim.world.map.restore_common_frigate_graphics();
    assert_eq!(sim.world.map.frigate_variant(), Some(3));
    assert!(!sim.return_loading().settings());
    assert!(!sim.prepare_panel_reveal(&assets, &mut control));
    assert_eq!(sim.world.map.frigate_variant(), Some(variant));
    assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(true));
    assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(false));
    assert!(matches!(
        sim.resume_panel_pass(&assets),
        Progress::Completed(_)
    ));
    assert_eq!(sim.tick(), 1);
}

#[test]
fn observed_yard_panel_commits_the_product_only_after_the_reveal() {
    let mut assets = test_fixtures::mission_return_assets();
    let house = House::Atreides;
    let world = World::from_assets(&assets, house, 5).unwrap();
    let yard = world
        .buildings()
        .iter()
        .find(|b| b.owner == house && b.kind.id() == 8)
        .unwrap();
    let (id, cell) = (yard.id, yard.origin);
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(false));
    assert_eq!(
        sim.suspend_panel_pass(&control, 1, viewport),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Changed)
    );
    assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
    assert_eq!(
        sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(cell), viewport, true),
        Ok(InputResult::Panel)
    );
    assert_eq!(
        sim.restore_panel_input(&assets, &mut control),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::B, viewport),
        Ok(InputResult::Unavailable)
    );
    assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);

    let grid = sim.world().ordinary_product_grid(&assets, id);
    let slot = grid.iter().position(|&choice| choice == 0).unwrap();
    let positions = assets.live.product_positions();
    let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 64, Some(slot), viewport),
        Ok(InputResult::Changed)
    );
    assert!(control.panel.is_none());
    assert!(sim
        .world()
        .building(id)
        .unwrap()
        .construction
        .production
        .is_none());
    assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
    assert!(sim.prepare_panel_reveal(&assets, &mut control));
    assert_eq!(control.production_gate, Some(false));
    let houses = assets.catalog.buildings[0].stats.house_mask;
    assets.catalog.buildings[0].stats.house_mask = 0;
    let before = sim.random();
    assert_eq!(
        sim.restore_panel_input(&assets, &mut control),
        Err(LiveError::InvalidPosition)
    );
    assert!(control.panel.is_none());
    assert_eq!(sim.random(), before);
    assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
    assets.catalog.buildings[0].stats.house_mask = houses;
    assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(true));
    assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(false));
    assert!(sim
        .world()
        .building(id)
        .unwrap()
        .construction
        .production
        .is_some());
    assert_eq!(sim.tick(), 0);
    assert!(matches!(
        sim.resume_panel_pass(&assets),
        Progress::Completed(_)
    ));
    assert_eq!(sim.tick(), 1);
    assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
}

#[test]
fn yard_menu_can_start_and_cancel_repair_and_preserve_an_active_upgrade() {
    use crate::mission::{
        BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn,
    };

    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    assets.world_rules.buildings[8].upgrade_levels = [1, 2, 0];
    for building in &mut assets.catalog.buildings {
        if !matches!(building.stats.id, 0 | 8 | 9 | 18) {
            building.stats.minimum_technology = 20;
        }
    }
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(18).unwrap(),
        cell: Cell { x: 35, y: 35 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 18,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let yard = world
        .buildings()
        .iter()
        .find(|b| b.owner == house && b.kind.id() == 8)
        .unwrap();
    let (id, cell) = (yard.id, yard.origin);
    assert_ne!(world.houses[house.id()].technology & (1 << 18), 0);
    world.buildings[id.0].health = assets.catalog.buildings[8].stats.max_health - 13;
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
        Ok(InputResult::Changed)
    );
    for (choice, repairing, upgrading) in [
        (-2, true, false),
        (-3, false, false),
        (19, false, true),
        (19, false, true),
        (-3, false, false),
    ] {
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
            Ok(InputResult::Panel)
        );
        if choice == 19 {
            let grid = sim.world().ordinary_product_grid(&assets, id);
            let slot = grid.iter().position(|&item| item == choice).unwrap();
            let positions = assets.live.product_positions();
            let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
            modal.power = Some(5);
            assert_eq!(
                sim.advance_product_panel(
                    &assets,
                    &mut control,
                    &mut modal,
                    64,
                    Some(slot),
                    viewport
                ),
                Ok(InputResult::Changed)
            );
            assert_eq!(modal.power, Some(5));
        } else {
            assert_eq!(
                sim.apply_input(&assets, &mut control, Input::Product(choice), viewport),
                Ok(InputResult::Changed),
                "yard menu choice {choice}" // coverage-exclude: This diagnostic runs only when the test fails.
            );
        }
        assert!(control.panel.is_none());
        let state = &sim.world().building(id).unwrap().construction;
        assert_eq!(state.repairing, repairing);
        assert_eq!(
            state
                .upgrade
                .map(|order| (order.prior_choice, order.remaining)),
            upgrading.then_some((16, 100))
        );
    }
    assert_eq!(sim.tick(), 0);
}
