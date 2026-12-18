use super::*;
use crate::{
    graphics,
    tests::{stock_graphics_with_silent_audio, won_mission},
};
use openburseg::{audio::dispatch::Preferences, mission::House, world::scripts::GameRandom};
use std::{pin::pin, task::Poll};

mod frame_recovery;
mod autosave;
mod camera_pass;
mod panel_returns;
mod pointer;
mod screen_boundaries;
mod settings_persistence;

fn direct_mission() -> Host {
    let (assets, audio) = stock_graphics_with_silent_audio();
    let simulation =
        MissionSimulation::load_scenario(&assets, House::Atreides, 1, GameRandom::cold_start())
            .unwrap();
    enter_directly(assets, simulation, audio)
}

/// Start the host with authored graphics and a queue backed only by the test.
fn authored_mission() -> Host {
    let assets = openburseg::authored_host_assets();
    let audio = HostAudio::without_device(&assets.audio.game, &assets.audio.tuning);
    let mut simulation =
        MissionSimulation::load_scenario(&assets, House::Atreides, 1, GameRandom::cold_start())
            .unwrap();
    simulation.world_mut().unwrap().mission.conditions.ending_flags = 0;
    enter_directly(assets, simulation, audio)
}

fn enter_directly(assets: GameAssets, mut simulation: MissionSimulation, audio: HostAudio) -> Host {
    simulation.enable_sound(Preferences::default());
    let mut startup = pin!(start(assets, simulation, audio, true, settings::Settings::default()));
    let Poll::Ready(host) = graphics::step(startup.as_mut(), graphics::Frame::default()).0 else {
        panic!("direct entry must initialize without waiting for the title"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    let mut host = host.unwrap();
    for _ in 0..12 {
        observe(&mut host, graphics::Frame { mouse: (917., 29.), ..Default::default() });
    }
    assert_eq!(host.navigation.point(), (160, 112));
    assert!(host.navigation.relative());
    assert!(host.mission_entry.is_none());
    assert!(host.simulation.tick() > 0);
    host
}

fn observe(host: &mut Host, input: graphics::Frame) {
    let mut task = pin!(host.step_frame());
    assert!(graphics::step(task.as_mut(), input).0.is_pending());
    assert!(matches!(
        graphics::step(task.as_mut(), input).0,
        Poll::Ready(FrameFlow::Next)
    ));
}

fn assert_prompt_visible_return(host: &mut Host, frozen: u64) {
    let mut blank = 0;
    let frame = graphics::Frame::default();
    for _ in 0..12 {
        if host.simulation.tick() > frozen {
            break;
        }
        let mut task = pin!(host.step_frame());
        let (result, draw) = graphics::step(task.as_mut(), frame);
        assert!(result.is_pending());
        if draw.is_none_or(|picture| !picture.pixels.chunks_exact(4).any(|px| px[..3] != [0; 3])) {
            blank += 1;
        }
        assert!(matches!(graphics::step(task.as_mut(), frame).0, Poll::Ready(FrameFlow::Next)));
    }
    assert!(host.simulation.tick() > frozen, "menu return took longer than 12 frames");
    assert!(blank <= 2, "menu return presented {blank} black frames");
}

#[test]
#[ignore = "requires locally extracted settings and battlefield graphics and a native audio device"]
fn gameplay_settings_pause_the_actor_pass_and_resume_after_loading() {
    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    let pause = graphics::Frame {
        keys: &[KeyCode::P],
        ..idle
    };
    observe(&mut host, pause);
    for _ in 0..70 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.pause_menu.is_some());
    let frozen = host.simulation.tick();
    assert!(host.simulation.sound_preferences().music);
    // The first row is Save. Enter Sound before toggling Music.
    let sound = graphics::Frame { mouse: (144., 456.), keys: &[KeyCode::Enter], ..idle };
    observe(&mut host, sound);
    observe(&mut host, idle);
    assert!(host.pause_menu.as_ref().unwrap().sound_menu);
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Enter],
            ..idle
        },
    );
    assert!(!host.simulation.sound_preferences().music);
    observe(&mut host, idle);
    assert_eq!(host.simulation.tick(), frozen);

    observe(&mut host, pause);
    observe(&mut host, idle);
    assert!(!host.pause_menu.as_ref().unwrap().sound_menu);
    observe(&mut host, pause);
    assert_prompt_visible_return(&mut host, frozen);
    assert!(host.pause_menu.is_none());
    assert!(host.simulation.tick() > frozen);
    assert!(!host.simulation.sound_preferences().music);
}

#[test]
#[ignore = "requires locally extracted production and battlefield graphics and a native audio device"]
fn mouse_opens_the_yard_and_the_exit_card_returns_through_the_mission_reveal() {
    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    let frozen = open_panel(&mut host, id, origin);
    let modal = host.ordinary_panel.as_ref().unwrap();
    assert_eq!(
        host.simulation
            .world()
            .ordinary_product_grid(&host.assets, id)[modal.selection],
        -1
    );
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Enter],
            ..idle
        },
    );
    assert!(host.control.panel.is_none());
    assert_eq!(host.simulation.tick(), frozen);

    assert_prompt_visible_return(&mut host, frozen);
    assert!(host.simulation.tick() > frozen);
    assert!(host.shown_panel.is_none());
    assert!(host.modal_projection.is_none());
}

fn begin_panel_opening(host: &mut Host, id: BuildingId, origin: openburseg::mission::Cell) -> u64 {
    let idle = graphics::Frame::default();
    for _ in 0..2 {
        if host.control.panel.is_some() {
            break;
        }
        let x = i32::from(origin.x) * 32 + 16 - host.camera.x;
        let y = i32::from(origin.y) * 32 + 16 - host.camera.y;
        assert_eq!(host.camera.cell(x, y), Some(origin));
        let hover = graphics::Frame {
            mouse: (3.0 * x as f32, 3.0 * y as f32),
            ..idle
        };
        observe(host, hover);
        observe(
            host,
            graphics::Frame {
                buttons: &[MouseButton::Left],
                ..hover
            },
        );
        for _ in 0..4 {
            observe(host, hover);
        }
    }
    assert_eq!(host.control.panel, Some(id));
    host.simulation.tick()
}

fn open_panel(host: &mut Host, id: BuildingId, origin: openburseg::mission::Cell) -> u64 {
    let frozen = begin_panel_opening(host, id, origin);
    let idle = graphics::Frame::default();
    for _ in 0..100 {
        if host.ordinary_panel.is_some() && host.panel_fade.is_none() && !host.panel_palette_pending
        {
            break;
        }
        observe(host, idle);
        assert_eq!(host.simulation.tick(), frozen);
    }
    assert!(host.ordinary_panel.is_some());
    assert_eq!(host.shown_panel, Some(id));
    frozen
}

#[test]
#[ignore = "requires locally extracted market and battlefield graphics and a native audio device"]
fn mouse_market_purchase_closes_starport_and_keeps_the_debit_after_the_reveal() {
    check_market_return(false);
}

fn check_market_return(escape: bool) {
    use openburseg::{
        mission::{
            BuildingKind, Cell, FieldKind, HealthRatio, MissionDefinition, Setup, StructureMode,
            StructureSpawn,
        },
        world::World,
    };

    let (assets, audio) = stock_graphics_with_silent_audio();
    let house = House::Atreides;
    let origin = Cell { x: 26, y: 26 };
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|entry| matches!(entry, Setup::Map(_) | Setup::House(_)));
    mission.initial_cells = [origin; 2];
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(11).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 11,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: House::Ordos,
        kind: BuildingKind::from_id(9).unwrap(),
        cell: Cell { x: 41, y: 40 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 9,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    mission.setup.push(Setup::StarportStock {
        kind: FieldKind::from_id(9).unwrap(),
        quantity: Some(3),
    });
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let id = world.map.at(origin).building.unwrap();
    world.houses[house.id()].credits = 2100;
    let simulation = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
    let mut host = enter_directly(assets, simulation, audio);
    let frozen = open_panel(&mut host, id, origin);
    let before = host.simulation.world().houses[house.id()].credits;
    if escape {
        panel_returns::escape_market(&mut host, frozen, before);
        return;
    }
    let price = i32::from(host.simulation.world().starport.row(9).unwrap().price);
    let grid = host.simulation.world().starport_grid(&host.assets, id);
    let slot = grid.iter().position(|&product| product == 9).unwrap();
    let (x, y) = (0..HEIGHT as i32)
        .flat_map(|y| (0..WIDTH as i32).map(move |x| (x, y)))
        .find(|&(x, y)| host.assets.live.panel_hit_kind(x, y, grid.len(), true) == Some(slot))
        .unwrap();
    observe(
        &mut host,
        graphics::Frame {
            mouse: (3.0 * x as f32, 3.0 * y as f32),
            buttons: &[MouseButton::Left],
            ..Default::default()
        },
    );
    assert!(host.control.panel.is_none());
    assert_eq!(
        host.simulation.world().houses[house.id()].credits,
        before - price
    );
    assert_eq!(host.simulation.world().starport_stock[9], Some(2));
    assert_eq!(host.simulation.tick(), frozen);

    assert_prompt_visible_return(&mut host, frozen);
    assert!(host.simulation.tick() > frozen);
    assert!(host.shown_panel.is_none());
    assert_eq!(
        host.simulation.world().houses[house.id()].credits,
        before - price
    );
}

#[test]
#[ignore = "requires locally extracted campaign, settings, and mission artwork and a native audio device"]
fn choosing_another_house_defers_mission_load_until_after_the_briefing() {
    use openburseg::pause::{Confirmation, Screen};

    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    let accept = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::P],
            ..idle
        },
    );
    for _ in 0..70 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.pause_menu.is_some());
    let frozen = host.simulation.tick();
    for _ in 0..4 {
        observe(&mut host, graphics::Frame { keys: &[KeyCode::Down], ..idle });
        for _ in 0..8 {
            observe(&mut host, idle);
        }
    }
    assert_eq!(host.pause_menu.as_ref().unwrap().option, 5);
    observe(&mut host, accept);
    observe(&mut host, idle);
    assert_eq!(
        host.pause_menu.as_ref().unwrap().screen,
        Screen::Confirmation(Confirmation::AnotherHouse)
    );
    observe(&mut host, idle);
    observe(&mut host, accept);
    for _ in 0..80 {
        observe(&mut host, idle);
        if host
            .house_chooser
            .as_ref()
            .is_some_and(|chooser| chooser.tick > 0)
        {
            break;
        }
    }
    let chooser = host.house_chooser.as_ref().unwrap();
    assert_eq!(chooser.x, HouseChooser::FIRST_X);
    assert_eq!(host.simulation.tick(), frozen);
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Right],
            ..idle
        },
    );
    for _ in 0..22 {
        observe(&mut host, idle);
    }
    assert_eq!(host.house_chooser.as_ref().unwrap().x, 120);
    observe(&mut host, accept);
    assert!(host.house_chooser.is_none());
    assert_eq!(host.briefing_flow.as_ref().unwrap().house, House::Ordos);
    assert_eq!(host.simulation.world().mission.house, House::Atreides);

    for tick in 0..1000 {
        observe(
            &mut host,
            graphics::Frame {
                elapsed: 0.080,
                ..if tick % 2 == 0 { idle } else { accept }
            },
        );
        if host.briefing_flow.is_none() {
            break;
        }
        assert_eq!(host.simulation.tick(), frozen);
    }
    assert!(host.briefing_flow.is_none());
    assert_eq!(host.simulation.world().mission.house, House::Ordos);
    assert_eq!(host.simulation.world().mission.stage, 1);
    assert_eq!(host.simulation.tick(), 0);
    assert!(host.mission_entry.as_ref().unwrap().loading());
    for _ in 0..80 {
        if host.simulation.tick() > 0 {
            break;
        }
        observe(
            &mut host,
            graphics::Frame {
                elapsed: 0.080,
                ..idle
            },
        );
    }
    assert!(host.mission_entry.is_none());
    assert!(host.simulation.tick() > 0);
}

#[test]
#[ignore = "requires locally extracted campaign results and finale graphics and a native audio device"]
fn campaign_results_route_a_regular_victory_to_briefing_and_the_final_victory_to_credits() {
    for stage in [2, 9] {
        let (assets, simulation, audio) = won_mission(stage);
        let idle = graphics::Frame {
            elapsed: 0.080,
            ..Default::default()
        };
        let acknowledge = graphics::Frame {
            keys: &[KeyCode::Backspace, KeyCode::C],
            ..idle
        };
        let mut startup = pin!(start(assets, simulation, audio, true, settings::Settings::default()));
        let Poll::Ready(host) = graphics::step(startup.as_mut(), idle).0 else {
            panic!("victory did not initialize the battlefield"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        let mut host = host.unwrap();
        let (mut saw_banner, mut saw_message, mut saw_statistics) = (false, false, false);
        for tick in 0..2000 {
            if host.briefing_flow.is_some() || host.finale.is_some() {
                break;
            }
            if let Some(ending) = &host.ending {
                assert_eq!(ending.report.house, House::Atreides);
                saw_banner |= matches!(ending.phase, ResultPhase::Banner(_));
                saw_message |= matches!(ending.phase, ResultPhase::Message(_));
                saw_statistics |= matches!(ending.phase, ResultPhase::Statistics(_));
            }
            observe(&mut host, if tick % 2 == 0 { idle } else { acknowledge });
        }
        assert!(saw_banner && saw_message);
        assert!(host.ending.is_none());
        if stage < 9 {
            assert!(saw_statistics);
            assert_eq!(host.briefing_flow.as_ref().unwrap().stage, 3);
            assert_eq!(host.simulation.world().mission.stage, 2);
        } else {
            assert!(host.briefing_flow.is_none());
            assert_eq!(host.finale.as_ref().unwrap().origin, Origin::Victory);
            for _ in 0..1500 {
                if host.finale.as_ref().unwrap().phase == FinalePhase::Credits {
                    break;
                }
                observe(&mut host, idle);
            }
            assert_eq!(host.finale.as_ref().unwrap().phase, FinalePhase::Credits);
            assert_eq!(host.simulation.world().mission.stage, 9);
        }
    }
}

#[test]
#[ignore = "requires the local campaign passwords, password and briefing graphics, and a native audio device"]
fn password_cancel_returns_to_settings_and_an_accepted_password_opens_its_briefing() {
    use openburseg::pause::Screen;

    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    let start = graphics::Frame {
        keys: &[KeyCode::P],
        ..idle
    };
    let accept = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    let down = graphics::Frame {
        keys: &[KeyCode::Down],
        ..idle
    };
    observe(&mut host, start);
    for _ in 0..70 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    let frozen = host.simulation.tick();
    let open_password = |host: &mut Host| {
        assert_eq!(host.pause_menu.as_ref().unwrap().option, 1);
        for option in 2..=3 {
            observe(host, down);
            observe(host, idle);
            for _ in 0..32 {
                if !host.pause_menu.as_ref().unwrap().moving() {
                    break;
                }
                observe(host, idle);
            }
            assert_eq!(host.pause_menu.as_ref().unwrap().option, option);
        }
        observe(host, accept);
        for _ in 0..100 {
            let menu = host.pause_menu.as_ref().unwrap();
            if menu.screen == Screen::Password && !menu.moving() {
                return;
            }
            observe(host, idle);
        }
        panic!("password screen never finished opening"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    open_password(&mut host);
    observe(&mut host, graphics::Frame { keys: &[KeyCode::Escape], ..idle });
    for _ in 0..120 {
        let menu = host.pause_menu.as_ref().unwrap();
        if menu.screen == Screen::Options && !menu.moving() {
            break;
        }
        observe(&mut host, idle);
    }
    assert_eq!(host.pause_menu.as_ref().unwrap().screen, Screen::Options);
    assert_eq!(host.simulation.tick(), frozen);
    assert!(host.briefing_flow.is_none());

    open_password(&mut host);
    let code = host.assets.campaign.password(House::Ordos, 2).unwrap();
    let editor = &mut host.pause_menu.as_mut().unwrap().password;
    assert!(code.into_iter().all(|letter| editor.edit(letter)));
    observe(&mut host, accept);
    assert_eq!(host.pause_menu.as_ref().unwrap().password.accepted_wait, 50);
    for _ in 0..50 {
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), frozen);
        assert!(host.briefing_flow.is_none());
    }
    for _ in 0..32 {
        if host.briefing_flow.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    let briefing = host.briefing_flow.as_ref().unwrap();
    assert_eq!((briefing.house, briefing.stage), (House::Ordos, 2));
    assert!(briefing.retains_gameplay_callback());
    let published = host.simulation.display_tick();
    observe(&mut host, idle);
    assert!(host.simulation.display_tick() > published);
    assert_eq!(host.simulation.tick(), frozen);
    assert_eq!(host.simulation.world().mission.house, House::Atreides);
}

#[test]
#[ignore = "requires locally extracted credits, title, and house selection graphics and a native audio device"]
fn exiting_the_credits_cold_restarts_the_host_and_returns_to_house_selection() {
    let mut host = direct_mission();
    let idle = graphics::Frame {
        elapsed: 0.100,
        ..Default::default()
    };
    let accept = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    host.finale = Some(Finale::begin(House::Atreides, Origin::Password, 0).unwrap());
    let frozen = host.simulation.tick();
    for _ in 0..4000 {
        let finale = host.finale.as_ref().unwrap();
        if finale
            .credits
            .as_ref()
            .is_some_and(|credits| credits.can_exit)
        {
            break;
        }
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), frozen);
    }
    assert!(
        host.finale
            .as_ref()
            .unwrap()
            .credits
            .as_ref()
            .unwrap()
            .can_exit
    );
    observe(&mut host, accept);
    for _ in 0..50 {
        if host.finale.as_ref().unwrap().phase == FinalePhase::ResetRequested {
            break;
        }
        observe(&mut host, idle);
    }
    assert_eq!(
        host.finale.as_ref().unwrap().phase,
        FinalePhase::ResetRequested
    );

    {
        let mut restart = pin!(host.step_frame());
        let flow = (0..1600)
            .find_map(|tick| {
                let input = if tick % 4 == 0 { accept } else { idle };
                match graphics::step(restart.as_mut(), input).0 {
                    Poll::Ready(flow) => Some(flow),
                    Poll::Pending => None,
                }
            })
            .unwrap();
        assert!(matches!(flow, FrameFlow::Next));
    }
    assert!(host.finale.is_none());
    assert!(host.cold_entry);
    assert!(host.house_chooser.is_some());
    assert_eq!(host.simulation.tick(), 0);
}

#[test]
#[ignore = "requires locally extracted mission graphics and a native audio device"]
fn battlefield_shake_consumes_observations_and_restores_the_camera() {
    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    let camera = (host.camera.x, host.camera.y);
    let tick = host.simulation.tick();
    host.simulation
        .world_mut()
        .unwrap()
        .camera_effects
        .request_shake(5);
    let mut displaced = false;
    for _ in 0..12 {
        observe(&mut host, idle);
        displaced |= (host.camera.x, host.camera.y) != camera;
        if host.simulation.world().camera_effects.remaining().is_none() {
            break;
        }
    }
    assert!(displaced);
    assert_eq!(host.simulation.world().camera_effects.remaining(), None);
    assert_eq!((host.camera.x, host.camera.y), camera);
    assert!(host.simulation.tick() > tick);
}

#[test]
#[ignore = "requires locally extracted mission and production graphics and a native audio device"]
fn escape_closes_a_suspended_product_panel_and_stops_halted_gameplay() {
    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    let frozen = open_panel(&mut host, id, origin);
    let escape = graphics::Frame {
        keys: &[KeyCode::Escape],
        ..Default::default()
    };
    assert!(!host.ordinary_panel.as_ref().unwrap().moving());
    observe(&mut host, escape);
    assert!(host.control.panel.is_none());
    assert_eq!(host.simulation.tick(), frozen);
    for _ in 0..100 {
        observe(&mut host, graphics::Frame::default());
        if host.simulation.tick() > frozen {
            break;
        }
    }
    assert!(host.simulation.tick() > frozen);
    host.halted = true;
    let mut task = pin!(host.step_frame());
    assert!(matches!(
        graphics::step(task.as_mut(), escape).0,
        Poll::Ready(FrameFlow::Stop)
    ));
}

#[test]
#[ignore = "requires locally extracted settings and battlefield graphics and a native audio device"]
fn invalid_settings_glyphs_stop_both_the_opening_and_active_screen() {
    let mut host = direct_mission();
    let frozen = host.simulation.tick();
    host.assets.screens.menu.settings_font.clear();
    host.settings_opening = Some(PauseOpening::new(&host.assets, 0, false));
    {
        let mut task = pin!(host.step_frame());
        let (result, draw) = graphics::step(task.as_mut(), graphics::Frame::default());
        assert!(matches!(result, Poll::Ready(FrameFlow::Stop)));
        assert!(draw.is_none());
    }
    assert_eq!(host.simulation.tick(), frozen);
    assert!(host.pause_menu.is_none());

    host.settings_opening = None;
    host.pause_menu = PauseMenu::open(&host.assets, &mut host.simulation, 0);
    assert!(host.pause_menu.is_some());
    let mut task = pin!(host.step_frame());
    assert!(matches!(
        graphics::step(task.as_mut(), graphics::Frame::default()).0,
        Poll::Ready(FrameFlow::Stop)
    ));
}

#[test]
#[ignore = "requires locally extracted briefing and territory artwork and a native audio device"]
fn briefing_keeps_the_current_mission_when_the_requested_scenario_is_missing() {
    use openburseg::campaign::briefing::{DeploymentPhase, Phase};

    let mut host = direct_mission();
    let mut briefing =
        BriefingFlow::begin_campaign(&host.assets, &mut host.simulation, House::Ordos, 2).unwrap();
    briefing.phase = Phase::DeploymentWait {
        remaining: 1,
        second: true,
    };
    host.briefing_flow = Some(briefing);
    observe(&mut host, graphics::Frame::default());

    let deployment = host
        .briefing_flow
        .as_mut()
        .unwrap()
        .deployment
        .as_mut()
        .unwrap();
    deployment.phase = DeploymentPhase::Returned;
    let name = openburseg::assets::scenario_name('O', 2).unwrap();
    assert!(host.assets.scenarios.remove(&name).is_some());
    {
        let mut task = pin!(host.step_frame());
        assert!(matches!(
            graphics::step(task.as_mut(), graphics::Frame::default()).0,
            Poll::Ready(FrameFlow::Stop)
        ));
    }
    assert_eq!(host.simulation.world().mission.house, House::Atreides);
    assert_eq!(host.simulation.world().mission.stage, 1);
}

#[test]
#[ignore = "requires locally extracted production and mission graphics and a native audio device"]
fn product_panel_rebuilds_a_missing_projection_and_stops_if_its_card_art_is_gone() {
    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    let tick = open_panel(&mut host, id, origin);
    let render_only = graphics::Frame {
        elapsed: 0.0,
        ..Default::default()
    };
    host.ordinary_panel = None;
    host.modal_projection = None;
    observe(&mut host, render_only);
    assert_eq!(host.control.panel, Some(id));
    assert!(host.ordinary_panel.is_some());
    assert_eq!(host.modal_projection.as_ref().unwrap().producer(), id);
    assert_eq!(host.simulation.tick(), tick);

    host.modal_projection = None;
    host.assets.battlefield.atlas.terrain.bytes.clear();
    host.assets.battlefield.atlas.common.clear();
    host.assets.battlefield.atlas.periodic.clear();
    let mut task = pin!(host.step_frame());
    assert!(matches!(
        graphics::step(task.as_mut(), render_only).0,
        Poll::Ready(FrameFlow::Stop)
    ));
}

#[test]
#[ignore = "requires locally extracted product and battlefield graphics and a native audio device"]
fn stale_modal_selection_halts_without_consuming_the_suspended_actor_pass() {
    let mut host = direct_mission();
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    let frozen = open_panel(&mut host, id, origin);
    let modal = host.ordinary_panel.as_mut().unwrap();
    modal.selection = usize::MAX;
    let input = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    {
        let mut task = pin!(host.step_frame());
        let result = graphics::step(task.as_mut(), input).0;
        assert!(matches!(result, Poll::Pending | Poll::Ready(FrameFlow::Stop)));
    }
    assert!(host.halted);
    assert_eq!(host.control.panel, Some(id));
    assert_eq!(host.simulation.tick(), frozen);
}

#[test]
#[ignore = "requires locally extracted house and briefing graphics and a native audio device"]
fn declining_a_house_introduction_returns_to_the_retained_chooser_position() {
    use openburseg::campaign::briefing::Phase;

    let mut host = direct_mission();
    let frozen = host.simulation.tick();
    let idle = graphics::Frame {
        elapsed: 0.08,
        ..Default::default()
    };
    let choose = graphics::Frame {
        keys: &[KeyCode::Enter],
        ..idle
    };
    let right = graphics::Frame {
        keys: &[KeyCode::Right],
        ..idle
    };
    host.house_chooser = Some(HouseChooser::begin_from_mission(0));
    for _ in 0..60 {
        if host.house_chooser.as_ref().unwrap().tick > 0 {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.house_chooser.as_ref().unwrap().tick > 0);
    observe(&mut host, right);
    for _ in 0..24 {
        observe(&mut host, idle);
    }
    let x = host.house_chooser.as_ref().unwrap().x;
    assert_ne!(x, HouseChooser::FIRST_X);
    observe(&mut host, choose);
    assert!(host.house_chooser.is_none());
    assert!(host.briefing_flow.is_some());
    for tick in 0..480 {
        if matches!(host.briefing_flow.as_ref().unwrap().phase, Phase::Choice(_)) {
            break;
        }
        observe(&mut host, if tick % 2 == 0 { idle } else { choose });
    }
    assert!(matches!(host.briefing_flow.as_ref().unwrap().phase, Phase::Choice(_)));
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Down],
            ..idle
        },
    );
    for _ in 0..16 {
        observe(&mut host, idle);
    }
    assert!(matches!(
        host.briefing_flow.as_ref().unwrap().phase,
        Phase::Choice(choice) if choice.option == 1 && choice.motion_left == 0
    ));
    observe(&mut host, choose);
    for _ in 0..64 {
        if host.house_chooser.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    assert_eq!(host.house_chooser.as_ref().unwrap().x, x);
    assert!(host.briefing_flow.is_none());
    assert_eq!(host.simulation.tick(), frozen);
    assert_eq!(host.simulation.world().mission.house, House::Atreides);
}

#[test]
#[ignore = "requires locally extracted mission graphics and a native audio device"]
fn bad_battlefield_patterns_stop_rendering_and_abort_a_settings_fade() {
    let mut host = direct_mission();
    host.assets.battlefield.metatiles.clear();
    // The injected asset change needs a fresh raster to reach validation.
    host.gameplay_texture = GameplayTexture::Unavailable;
    {
        let render_only = graphics::Frame {
            elapsed: 0.0,
            ..Default::default()
        };
        let mut task = pin!(host.step_frame());
        assert!(matches!(
            graphics::step(task.as_mut(), render_only).0,
            Poll::Ready(FrameFlow::Stop)
        ));
    }
    assert!(host.settings_fade.is_none());

    let requested = graphics::Frame {
        elapsed: 0.06,
        keys: &[KeyCode::P],
        ..Default::default()
    };
    {
        let mut task = pin!(host.step_frame());
        assert!(matches!(
            graphics::step(task.as_mut(), requested).0,
            Poll::Ready(FrameFlow::Abort)
        ));
    }

    let mut host = direct_mission();
    observe(&mut host, requested);
    assert!(host.settings_fade.is_some());
    let frozen = host.simulation.tick();
    host.assets.battlefield.metatiles.clear();
    {
        let mut task = pin!(host.step_frame());
        let (result, draw) = graphics::step(
            task.as_mut(),
            graphics::Frame {
                keys: &[],
                ..requested
            },
        );
        assert!(matches!(result, Poll::Ready(FrameFlow::Abort)));
        assert!(draw.is_none());
    }
    assert_eq!(host.simulation.tick(), frozen);
    assert!(host.pause_menu.is_none());
}

#[test]
#[ignore = "requires locally extracted startup and battlefield graphics and a native audio device"]
fn graphical_host_routes_the_title_selection_and_rejects_a_broken_startup_image() {
    let (assets, audio) = stock_graphics_with_silent_audio();
    let sim = openburseg::startup::new_session(&assets, House::Atreides, 1).unwrap();
    let host = {
        let mut task = pin!(start(assets, sim, audio, false, settings::Settings::default()));
        (0..1600).find_map(|tick| {
            let input = graphics::Frame {
                elapsed: 0.08,
                keys: if tick % 4 == 0 { &[KeyCode::Enter] } else { &[] },
                ..Default::default()
            };
            match graphics::step(task.as_mut(), input).0 {
                Poll::Ready(host) => Some(host),
                Poll::Pending => None,
            }
        })
        .flatten()
        .expect("the title must route its Start Game selection")
    };
    assert!(host.house_chooser.is_some());
    assert_eq!(host.simulation.tick(), 0);

    let (mut assets, audio) = stock_graphics_with_silent_audio();
    let sim = openburseg::startup::new_session(&assets, House::Atreides, 1).unwrap();
    assets.screens.logo.tiles.bytes.clear();
    let mut task = pin!(start(assets, sim, audio, false, settings::Settings::default()));
    assert!(matches!(
        graphics::step(task.as_mut(), graphics::Frame::default()).0,
        Poll::Ready(None)
    ));
}

#[test]
fn save_and_restore_a_running_battlefield() {
    let mut host = authored_mission();
    let mission = &host.simulation.world().mission;
    let definition = openburseg::mission::MissionDefinition::from_assets(&host.assets, mission.house, mission.stage).unwrap();
    host.simulation.world_mut().unwrap().mission = definition;
    host.simulation.world_mut().unwrap().spice_income[0] = 777;
    let before = host.tick;
    host.pause_menu = PauseMenu::open(&host.assets, &mut host.simulation, 0);
    assert!(saves::entries().is_empty());
    host.save_game();
    let entry = saves::entries()[0];
    assert_eq!(entry.house, House::Atreides);
    assert_eq!(entry.stage, 1);
    host.simulation.world_mut().unwrap().spice_income[0] = 0;
    let saved = saves::load(&host.assets, entry.millis).unwrap();
    assert_eq!(saved.tick, before);
    assert!(host.restore(saved));
    assert!(host.pause_menu.is_none());
    assert_eq!(host.simulation.world().spice_income[0], 777);
    assert!(!host.halted);
    observe(&mut host, graphics::Frame::default());
    assert!(host.tick > before);
}

#[test]
fn pause_exit_stops_the_frame_loop() {
    let mut host = authored_mission();
    host.pause_menu = PauseMenu::open(&host.assets, &mut host.simulation, 0);
    observe(&mut host, graphics::Frame::default());
    let mut task = pin!(host.step_frame());
    let input = graphics::Frame {
        keys: &[KeyCode::Enter],
        mouse: (90.0, 184.0),
        window: (320.0, 224.0),
        ..Default::default()
    };
    assert!(matches!(graphics::step(task.as_mut(), input).0, Poll::Ready(FrameFlow::Stop)));
}
