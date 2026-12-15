use super::*;
use crate::{
    emc::Module,
    mission::{
        BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn,
    },
};

#[test]
fn a_completed_mission_rejects_input_and_both_production_windows() {
    let assets = test_fixtures::assets();
    let house = House::Atreides;
    let origin = Cell { x: 27, y: 24 };
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    world.mission.conditions.ending_flags = 4;
    world.mission.conditions.victory_flags = 4;
    world.houses[house.id()].credit_goal = 0;
    let yard = world.map.at(origin).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([46, 117, 193]), 0, u64::MAX);
    let mut tick = 0;
    while tick < 650 && sim.outcome() == MissionOutcome::Running {
        tick += 1;
        assert!(matches!(
            sim.advance(&assets, tick, viewport),
            Progress::Completed(_)
        ));
    }
    assert_eq!(sim.outcome(), MissionOutcome::Victory);
    assert_eq!(sim.camera_displacement((0, 0), true), None);
    let tick = sim.tick();
    let display = sim.display_tick();
    let random = sim.random();
    let mut control = Control {
        panel: Some(yard),
        ..Control::default()
    };
    let mut modal = ProductModal::new(
        sim.session_display_tick(),
        0,
        assets.live.product_positions()[0],
    );
    let before = modal.clone();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::B, viewport),
        Ok(InputResult::Unavailable)
    );
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 64, None, viewport),
        Ok(InputResult::Unavailable)
    );
    assert_eq!(
        sim.advance_starport_panel(&assets, &mut control, &mut modal, 64, None, viewport),
        Ok(InputResult::Unavailable)
    );
    assert_eq!(control.panel, Some(yard));
    assert_eq!(modal, before);
    assert_eq!(sim.tick(), tick);
    assert_eq!(sim.display_tick(), display);
    assert_eq!(sim.random(), random);
}

#[test]
fn failed_factory_restore_keeps_the_confirmation_until_the_unit_program_returns() {
    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let origin = Cell { x: 30, y: 31 };
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(3).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 48,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let factory = world.map.at(origin).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([47, 131, 193]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
        Ok(InputResult::Changed)
    );
    assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
    assert_eq!(
        sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(origin), viewport, true),
        Ok(InputResult::Panel)
    );
    let grid = sim.world().ordinary_product_grid(&assets, factory);
    let (slot, &choice) = grid
        .iter()
        .enumerate()
        .find(|(_, choice)| (0..=26).contains(*choice))
        .unwrap();
    let positions = assets.live.product_positions();
    let mut menu = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut menu, 64, Some(slot), viewport),
        Ok(InputResult::Changed)
    );
    assert!(control.panel.is_none());

    let mut stale = sim.clone();
    let mut stale_control = control;
    stale_control.panel = Some(factory);
    let mut stale_menu = ProductModal::new(stale.session_display_tick(), 0, positions[0]);
    assert_eq!(
        stale.advance_product_panel(
            &assets,
            &mut stale_control,
            &mut stale_menu,
            64,
            Some(slot),
            viewport
        ),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        stale.suspended_panel.unwrap().continuation,
        PanelContinuation::Product(choice)
    );
    assert!(
        stale
            .world()
            .building(factory)
            .unwrap()
            .construction
            .production
            .is_none()
    );

    let unit_program = assets.programs.remove(&Module::Unit).unwrap();
    let random = sim.random();
    let admissions = sim.world().units().len();
    assert_eq!(
        sim.restore_panel_input(&assets, &mut control),
        Err(LiveError::InvalidPosition)
    );
    assert!(control.panel.is_none());
    assert_eq!(sim.random(), random);
    assert_eq!(sim.world().units().len(), admissions);
    assert_eq!(
        sim.suspended_panel.unwrap().continuation,
        PanelContinuation::Product(choice)
    );
    assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);

    assets.programs.insert(Module::Unit, unit_program);
    assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(true));
    assert_eq!(sim.world().units().len(), admissions + 1);
    let project = sim
        .world()
        .building(factory)
        .unwrap()
        .construction
        .production
        .as_ref()
        .unwrap();
    assert_eq!(project.product.kind(), choice as usize);
    assert!(matches!(
        sim.resume_panel_pass(&assets),
        Progress::Completed(_)
    ));
    assert_eq!(sim.tick(), 1);
}

pub(super) fn reject_stale_starport_producer(
    assets: &GameAssets,
    sim: &MissionSimulation,
    control: &Control,
    viewport: Viewport,
) {
    let mut stale = sim.clone();
    stale.suspended_panel.as_mut().unwrap().producer = BuildingId(usize::MAX);
    let mut pending = *control;
    let mut exit = ProductModal::new(stale.session_display_tick(), 0, assets.live.modal_positions(true)[0]);
    assert_eq!(
        stale.advance_starport_panel(assets, &mut pending, &mut exit, 64, Some(0), viewport),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(pending.panel, control.panel);
    assert_eq!(stale.random(), sim.random());
}
