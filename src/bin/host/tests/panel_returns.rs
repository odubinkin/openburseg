use super::*;

fn open_yard(host: &mut Host) -> (BuildingId, u64) {
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let id = yard.id;
    let tick = open_panel(host, id, yard.origin);
    (id, tick)
}

#[test]
#[ignore = "requires locally extracted mission and production graphics and a native audio device"]
fn a_blanked_panel_opening_drains_outgoing_image_writes_before_loading() {
    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    let gameplay_tick = begin_panel_opening(&mut host, id, origin);
    let frame = graphics::Frame {
        elapsed: 0.020,
        ..Default::default()
    };
    for _ in 0..150 {
        if host
            .panel_fade
            .as_ref()
            .is_some_and(|panel| panel.fade.finished())
        {
            break;
        }
        observe(&mut host, frame);
    }
    assert!(host.panel_fade.as_ref().unwrap().fade.finished());
    let assets = &host.assets;
    let frames = &mut host.sprite_frames;
    host.simulation.project_mission_reveal(|world, credits, _| {
        // Accumulate several animation publications before the last
        // visible callback. That callback has a bounded transfer budget.
        for _ in 0..12 {
            world.advance_visual_animations(assets, 10);
        }
        frames.observe_battlefield(assets, world, credits);
    });
    let phase = host.panel_fade.as_ref().unwrap().phase;
    assert!(matches!(
        phase,
        panel_transition::PanelFadePhase::Opening { waits: 1.. }
    ));
    let before = host.simulation.display_tick();
    host.fade_clock.clear();
    observe(&mut host, frame);
    assert_eq!(host.simulation.display_tick(), before + 1);
    assert!(host.panel_fade.as_ref().unwrap().phase == phase);
    assert!(host.panel_fade.as_ref().unwrap().fade.finished());
    assert_eq!(host.simulation.tick(), gameplay_tick);
    for _ in 0..100 {
        if host.panel_fade.is_none() {
            break;
        }
        observe(&mut host, frame);
    }
    assert!(host.panel_fade.is_none());
    assert_eq!(host.shown_panel, Some(id));
    assert_eq!(host.simulation.tick(), gameplay_tick);
}

#[test]
#[ignore = "requires locally extracted production and battlefield graphics and a native audio device"]
fn an_unrenderable_upgrade_indicator_halts_the_modal_observation() {
    use openburseg::{
        mission::{
            BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode,
            StructureSpawn,
        },
        world::World,
    };

    let house = House::Atreides;
    let (mut assets, audio) = stock_graphics_with_silent_audio();
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    let yard = mission
        .setup
        .iter()
        .find_map(|record| match record {
            Setup::Structure(spawn) if spawn.owner == house && spawn.kind.id() == 8 => {
                Some(spawn.cell)
            }
            _ => None,
        })
        .unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(18).unwrap(),
        cell: Cell {
            x: yard.x.saturating_add(5).min(60),
            y: yard.y,
        },
        mode: StructureMode::FindOrCreate {
            scenario_id: 173,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    assets.world_rules.buildings[8].upgrade_levels[0] = 1;
    assets.catalog.buildings[16].stats.prerequisites = 0;
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let mut host = enter_directly(assets, sim, audio);
    let (id, frozen) = open_yard(&mut host);
    let upgrade = host
        .simulation
        .world()
        .ordinary_product_grid(&host.assets, id)
        .iter()
        .position(|&entry| entry == 19)
        .unwrap();
    let modal = host.ordinary_panel.as_mut().unwrap();
    modal.selection = upgrade;
    // Upgrade cards retain the preceding power icon. Inject an invalid
    // publication selector after the panel has already published once.
    modal.power = Some(u8::MAX);
    host.ordinary_pointer = None;
    let input = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    {
        let mut task = pin!(host.step_frame());
        assert!(matches!(
            graphics::step(task.as_mut(), input).0,
            Poll::Ready(FrameFlow::Stop)
        ));
    }
    assert!(host.halted);
    assert_eq!(host.control.panel, Some(id));
    assert_eq!(host.simulation.tick(), frozen);
}

#[test]
#[ignore = "requires locally extracted production and battlefield graphics and a native audio device"]
fn invalid_outgoing_panel_art_preserves_the_last_picture_when_the_exit_is_confirmed() {
    let mut host = direct_mission();
    let (_, tick) = open_yard(&mut host);
    let before = host.last_live.clone();
    host.assets.production.product.window_map[0] = 0x07ff;
    host.assets.battlefield.atlas.terrain.bytes.clear();
    host.assets.battlefield.atlas.common.clear();
    host.assets.battlefield.atlas.periodic.clear();
    assert_eq!(host.selection, 0);
    assert!(host.simulation.world_mut().is_none());

    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Enter],
            elapsed: 0.080,
            ..Default::default()
        },
    );
    assert!(host.control.panel.is_none());
    assert!(host.halted);
    assert!(host.panel_fade.is_some());
    assert!(host.last_live == before);
    assert_eq!(host.simulation.tick(), tick);
    assert!(host.simulation.world_mut().is_none());
}

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn rejected_unit_command_preserves_the_selected_unit_and_its_previous_target() {
    use openburseg::{emc::Module, world::control::Selection};

    let mut host = direct_mission();
    let world = host.simulation.world();
    let id = world
        .units()
        .iter()
        .find(|unit| unit.owner == House::Atreides && matches!(unit.kind.id(), 7..=15))
        .unwrap()
        .id;
    let before = world.unit(id).unwrap().movement_target;
    let (x, y) = (16..176)
        .step_by(32)
        .flat_map(|y| (16..224).step_by(32).map(move |x| (x, y)))
        .find(|&(x, y)| {
            host.camera.cell(x, y).is_some_and(|cell| {
                world.map.active(cell) && !world.map.at(cell).has_building_object()
            })
        })
        .unwrap();
    host.control.selection = Some(Selection::Unit(id));

    observe(
        &mut host,
        graphics::Frame {
            mouse: (3.0 * x as f32, 3.0 * y as f32),
            buttons: &[MouseButton::Left],
            ..Default::default()
        },
    );
    host.assets.programs.remove(&Module::Unit).unwrap();
    observe(&mut host, graphics::Frame::default());

    assert_eq!(host.control.selection, Some(Selection::Unit(id)));
    assert_eq!(
        host.simulation.world().unit(id).unwrap().movement_target,
        before
    );
}

#[test]
#[ignore = "requires locally extracted construction and battlefield graphics and a native audio device"]
fn a_destroyed_producer_discards_the_retained_panel_projection() {
    use openburseg::world::control::{Input, InputResult};

    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    for expected in [InputResult::Changed, InputResult::Panel] {
        assert_eq!(
            host.simulation.apply_input(
                &host.assets,
                &mut host.control,
                Input::A(origin),
                host.camera.viewport(),
            ),
            Ok(expected)
        );
    }
    let tick = open_panel(&mut host, id, origin);
    assert!(host.modal_projection.is_some());
    let world = host.simulation.world_mut().unwrap();
    let health = world.building(id).unwrap().health;
    assert_eq!(world.damage_building(&host.assets, id, health), Ok(true));
    observe(
        &mut host,
        graphics::Frame {
            elapsed: 0.0,
            ..Default::default()
        },
    );
    assert!(host.control.panel.is_none());
    assert!(host.modal_projection.is_none());
    assert!(host.panel_fade.is_some());
    assert_eq!(host.simulation.tick(), tick);
}

#[test]
#[ignore = "requires locally extracted product and battlefield graphics and a native audio device"]
fn a_confirmed_concrete_order_clears_the_gate_if_the_shown_panel_was_lost() {
    let mut host = direct_mission();
    let (id, frozen) = open_yard(&mut host);
    let grid = host
        .simulation
        .world()
        .ordinary_product_grid(&host.assets, id);
    let slot = grid.iter().position(|&item| item == 1).unwrap();
    let (x, y) = (0..HEIGHT as i32)
        .flat_map(|y| (0..WIDTH as i32).map(move |x| (x, y)))
        .find(|&(x, y)| host.assets.live.panel_hit_kind(x, y, grid.len(), false) == Some(slot))
        .unwrap();
    host.shown_panel = None;
    host.control.set_production_gate(true);
    observe(
        &mut host,
        graphics::Frame {
            mouse: (x as f32 * 3.0, y as f32 * 3.0),
            buttons: &[MouseButton::Left],
            ..Default::default()
        },
    );
    assert!(host.control.panel.is_none());
    assert!(host.modal_projection.is_none());
    assert!(host.panel_fade.is_none());
    assert_eq!(host.control.production_gate, Some(false));
    assert!(host.simulation.world_mut().is_none());
    assert_eq!(host.simulation.tick(), frozen);
}

#[test]
#[ignore = "requires locally extracted product and battlefield graphics and a native audio device"]
fn yard_reveal_releases_the_restriction_when_committing_a_concrete_order() {
    let mut host = direct_mission();
    let (id, frozen) = open_yard(&mut host);
    let buildings = host.simulation.world().buildings().len();
    let grid = host
        .simulation
        .world()
        .ordinary_product_grid(&host.assets, id);
    let slot = grid.iter().position(|&item| item == 1).unwrap();
    let (x, y) = (0..HEIGHT as i32)
        .flat_map(|y| (0..WIDTH as i32).map(move |x| (x, y)))
        .find(|&(x, y)| host.assets.live.panel_hit_kind(x, y, grid.len(), false) == Some(slot))
        .unwrap();
    observe(
        &mut host,
        graphics::Frame {
            mouse: (x as f32 * 3.0, y as f32 * 3.0),
            buttons: &[MouseButton::Left],
            ..Default::default()
        },
    );
    assert!(host.control.panel.is_none());
    assert!(host
        .simulation
        .world()
        .building(id)
        .unwrap()
        .construction
        .production
        .is_none());
    assert_eq!(host.simulation.world().buildings().len(), buildings);
    assert_eq!(host.simulation.tick(), frozen);
    for _ in 0..112 {
        if host.simulation.tick() > frozen {
            break;
        }
        observe(&mut host, graphics::Frame::default());
    }
    assert!(host.simulation.tick() > frozen);
    assert!(host.shown_panel.is_none());
    let order = host
        .simulation
        .world()
        .building(id)
        .unwrap()
        .construction
        .production
        .unwrap();
    assert_eq!(
        order.product,
        openburseg::world::construction::Product::Structure(
            openburseg::mission::BuildingKind::from_id(1).unwrap(),
        )
    );
    assert!(host.panel_was_open);
    let resumed = host.simulation.tick();
    observe(
        &mut host,
        graphics::Frame {
            elapsed: 0.0,
            ..Default::default()
        },
    );
    assert!(!host.panel_was_open);
    assert_eq!(host.simulation.tick(), resumed);
}

#[test]
#[ignore = "requires local market graphics and native audio"]
fn escape_closes_starport_without_a_purchase() {
    check_market_return(true);
}

pub(super) fn escape_market(host: &mut Host, frozen: u64, before: i32) {
    observe(
        host,
        graphics::Frame {
            keys: &[KeyCode::Escape],
            ..Default::default()
        },
    );
    assert!(host.control.panel.is_none());
    assert_eq!(host.simulation.tick(), frozen);
    assert_eq!(
        host.simulation.world().houses[House::Atreides.id()].credits,
        before
    );
    assert_prompt_visible_return(host, frozen);
}

#[test]
fn escape_during_building_opening_reaches_the_exit_card() {
    let mut host = authored_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|b| b.owner == House::Atreides && b.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    let frozen = begin_panel_opening(&mut host, id, origin);
    assert!(host.panel_fade.is_some());
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Escape],
            ..Default::default()
        },
    );
    for _ in 0..140 {
        if host.simulation.tick() > frozen {
            break;
        }
        observe(&mut host, graphics::Frame::default());
    }
    assert!(host.control.panel.is_none());
    assert!(host.shown_panel.is_none());
    assert!(host.simulation.tick() > frozen);
    assert!(host.pause_menu.is_none());
}

#[test]
fn escape_waits_for_building_cursor_motion_and_does_not_confirm_the_hovered_card() {
    let mut host = authored_mission();
    let (_, frozen) = open_yard(&mut host);
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Right],
            ..Default::default()
        },
    );
    assert!(host.ordinary_panel.as_ref().unwrap().moving());
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Escape],
            ..Default::default()
        },
    );
    for _ in 0..40 {
        if host.control.panel.is_none() {
            break;
        }
        observe(&mut host, graphics::Frame::default());
    }
    assert!(host.control.panel.is_none());
    assert_eq!(host.selection, 0);
    assert_eq!(host.simulation.tick(), frozen);
}
