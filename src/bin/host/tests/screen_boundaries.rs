//! Native screen transitions with pending sound and malformed campaign data.

use super::*;

#[test]
fn menu_arrow_expires_three_seconds_after_motion_even_with_two_polls_per_frame() {
    let show = |mouse, elapsed, gamepad| {
        let input = graphics::Frame {
            mouse,
            elapsed,
            gamepad,
            ..Default::default()
        };
        let mut frame = pin!(async {
            FrameView::sample();
            FrameView::sample().finish_frame(false).await;
        });
        assert!(graphics::step(frame.as_mut(), input).0.is_pending());
        graphics::white_pointer_tip()
    };
    let first = (120., 100.);
    let second = (121., 100.);
    assert_eq!(show(first, 1., 0), None);
    assert_eq!(show(first, 1., 0), None);
    assert_eq!(show(second, 2., 0), Some(second));
    assert_eq!(show(first, 2.75, 0), Some(first));
    assert_eq!(show(first, 0.25, 0), Some(first));
    assert_eq!(show(first, 0., 0), None);
    assert_eq!(show(second, 0., 0), Some(second));
    assert_eq!(show(second, 0., 1 << 16), None);
    assert_eq!(show(second, 0., 0), None);
    assert_eq!(show(first, 0., 0), Some(first));
}

#[test]
fn host_routes_menu_hover_without_overriding_keyboard_when_the_pointer_stops() {
    use openburseg::pause::{Confirmation, Screen};

    let mut host = authored_mission();
    let menu = PauseMenu::open(&host.assets, &mut host.simulation, 0).unwrap();
    host.pause_menu = Some(menu);
    let frame = graphics::Frame {
        window: (400.0, 224.0),
        ..Default::default()
    };
    let restart = graphics::Frame {
        mouse: (120.0, 100.0),
        ..frame
    };
    // The first menu frame keeps the physical mouse position from mission entry.
    observe(
        &mut host,
        graphics::Frame {
            elapsed: 0.,
            mouse: (917., 29.),
            ..Default::default()
        },
    );
    assert_eq!(graphics::white_pointer_tip(), None);
    observe(
        &mut host,
        graphics::Frame {
            elapsed: 0.0,
            ..restart
        },
    );
    assert_eq!(host.pause_menu.as_ref().unwrap().option, 1);
    observe(&mut host, restart);
    assert_eq!(graphics::white_pointer_tip(), Some(restart.mouse));
    assert_eq!(host.pause_menu.as_ref().unwrap().option, 4);
    observe(
        &mut host,
        graphics::Frame {
            gamepad: 1 << 16,
            ..restart
        },
    );
    assert_eq!(graphics::white_pointer_tip(), None);
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Down],
            ..restart
        },
    );
    for _ in 0..8 {
        observe(&mut host, restart);
    }
    assert_eq!(host.pause_menu.as_ref().unwrap().option, 5);
    observe(
        &mut host,
        graphics::Frame {
            mouse: (20.0, 100.0),
            ..frame
        },
    );
    assert_eq!(host.pause_menu.as_ref().unwrap().option, 5);
    observe(&mut host, restart);
    assert_eq!(graphics::white_pointer_tip(), Some(restart.mouse));
    assert_eq!(host.pause_menu.as_ref().unwrap().option, 4);
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Enter],
            ..restart
        },
    );
    observe(&mut host, restart);
    assert_eq!(
        host.pause_menu.as_ref().unwrap().screen,
        Screen::Confirmation(Confirmation::Restart)
    );
    assert_eq!(graphics::white_pointer_tip(), Some(restart.mouse));
    let decline = graphics::Frame {
        mouse: (230.0, 135.0),
        ..frame
    };
    observe(&mut host, decline);
    assert_eq!(host.pause_menu.as_ref().unwrap().confirmation_x, 180);
    observe(
        &mut host,
        graphics::Frame {
            buttons: &[MouseButton::Left],
            ..decline
        },
    );
    observe(&mut host, frame);
    assert_eq!(host.pause_menu.as_ref().unwrap().screen, Screen::Options);
}

#[test]
fn host_hover_moves_directly_between_houses_before_confirming() {
    let mut host = authored_mission();
    host.house_chooser = Some(HouseChooser::new(0));
    let frame = graphics::Frame {
        window: (320.0, 224.0),
        ..Default::default()
    };
    observe(
        &mut host,
        graphics::Frame {
            mouse: (245.0, 104.0),
            ..frame
        },
    );
    assert_eq!(
        host.house_chooser.as_ref().unwrap().x,
        HouseChooser::FIRST_X
    );
    observe(
        &mut host,
        graphics::Frame {
            mouse: (246.0, 104.0),
            ..frame
        },
    );
    assert_eq!(host.house_chooser.as_ref().unwrap().x, 208);
    assert!(host.briefing_flow.is_none());
    let ordos = graphics::Frame {
        mouse: (160.0, 104.0),
        ..frame
    };
    observe(&mut host, ordos);
    assert_eq!(host.house_chooser.as_ref().unwrap().x, 120);
    observe(
        &mut host,
        graphics::Frame {
            buttons: &[MouseButton::Left],
            ..ordos
        },
    );
    assert!(host.house_chooser.is_none());
    assert_eq!(host.briefing_flow.as_ref().unwrap().house, House::Ordos);
}

#[test]
#[ignore = "requires locally extracted settings and battlefield graphics and a native audio device"]
fn settings_fade_drains_the_deferred_sound_on_its_display_interrupt() {
    use openburseg::audio::{dispatch::Cue, Delivery};

    let mut host = direct_mission();
    let idle = graphics::Frame::default();
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::P],
            ..idle
        },
    );
    for _ in 0..8 {
        if host.settings_fade.is_some() {
            break;
        }
        observe(&mut host, idle);
    }
    assert!(host.settings_fade.is_some());
    let maps = &host.assets.audio.maps;
    let (effect, sequence) = (0..=u16::MAX)
        .find_map(|effect| {
            maps.event(effect)
                .filter(|&id| {
                    (20..=60).contains(&id) && maps.delivery(id) == Some(Delivery::Deferred)
                })
                .map(|sequence| (effect, sequence))
        })
        .unwrap();
    host.simulation
        .world_mut()
        .unwrap()
        .sound_cues
        .push(Cue::Effect(effect));
    host.simulation
        .apply_input(
            &host.assets,
            &mut host.control,
            Input::B,
            host.camera.viewport(),
        )
        .unwrap();
    assert_eq!(host.simulation.sound().unwrap().pending(), Some(sequence));
    let tick = host.simulation.tick();
    let display_tick = host.simulation.display_tick();

    observe(&mut host, idle);

    assert!(host.settings_fade.is_some());
    assert!(host.simulation.display_tick() > display_tick);
    assert_eq!(host.simulation.tick(), tick);
    assert_eq!(host.simulation.sound().unwrap().pending(), None);
    assert!(host.simulation.take_sound_commands().is_empty());
    for _ in 0..7 {
        observe(&mut host, idle);
        assert_eq!(host.simulation.tick(), tick);
    }
    assert!(host
        .settings_fade
        .as_ref()
        .is_none_or(|(fade, _, _)| fade.finished()));
}

#[test]
#[ignore = "requires locally extracted briefing graphics and a native audio device"]
fn briefing_aborts_if_the_territory_destination_cannot_be_loaded() {
    use openburseg::campaign::briefing::Phase;

    let mut host = direct_mission();
    let mut flow =
        BriefingFlow::begin_campaign(&host.assets, &mut host.simulation, House::Ordos, 2).unwrap();
    flow.phase = Phase::DeploymentWait {
        remaining: 1,
        second: true,
    };
    flow.stage = 0;
    host.briefing_flow = Some(flow);
    let tick = host.simulation.tick();
    {
        let mut task = pin!(host.step_frame());
        let (result, draw) = graphics::step(task.as_mut(), graphics::Frame::default());
        assert!(matches!(result, Poll::Ready(FrameFlow::Abort)));
        assert!(draw.is_none());
    }
    assert!(host.mission_entry.is_none());
    assert_eq!(host.simulation.tick(), tick);
    assert_eq!(host.simulation.world().mission.house, House::Atreides);
}

#[test]
fn gameplay_restart_discards_the_old_texture_before_starting_a_new_frame() {
    use openburseg::world::geometry::Position;

    let mut host = authored_mission();
    assert_eq!(host.gameplay_texture, GameplayTexture::Battlefield);
    let world = host.simulation.world_mut().unwrap();
    let owner = world.mission.house.id();
    world.houses[owner].technology |= 1 << 18;
    world.houses[owner].power_produced = world.houses[owner].power_used;
    assert!(world.update_radar());
    for _ in 0..3 {
        assert!(!world.advance_radar(&host.assets.radar, 20));
    }
    world
        .impact(
            &host.assets,
            1,
            Position {
                x: 53 * 256 + 128,
                y: 65 * 256 + 128,
            },
            host.assets.catalog.buildings[14].stats.max_health,
            None,
            &mut GameRandom::new([61, 89, 177]),
        )
        .unwrap();
    let tick = host.simulation.tick();
    let uploads = host.texture.upload_count();
    let idle = graphics::Frame {
        elapsed: 0.080,
        ..Default::default()
    };
    {
        let mut frame = pin!(host.step_frame());
        let (flow, draw) = graphics::step(frame.as_mut(), idle);
        assert!(matches!(flow, Poll::Ready(FrameFlow::Next)));
        assert!(draw.is_none());
    }
    assert!(host.simulation.restart_requested());
    assert_eq!(host.gameplay_texture, GameplayTexture::Unavailable);
    assert_eq!(host.simulation.tick(), tick);
    assert_eq!(host.texture.upload_count(), uploads);
}

#[test]
fn one_second_stall_keeps_the_native_camera_and_display_clock_replayable() {
    fn replay() -> (Vec<(u64, u32, i32, i32)>, openburseg::presentation::Raster) {
        let mut host = authored_mission();
        let start_tick = host.simulation.tick();
        let start_display = host.simulation.display_tick();
        let start_camera = host.camera;
        host.clock.clear();
        let mut observations = Vec::new();
        for elapsed in [1.0, 0.0, 0.0, 0.0] {
            observe(
                &mut host,
                graphics::Frame {
                    elapsed,
                    keys: &[KeyCode::Right],
                    ..Default::default()
                },
            );
            observations.push((
                host.simulation.tick() - start_tick,
                host.simulation.display_tick() - start_display,
                host.camera.x,
                host.camera.y,
            ));
        }
        assert_ne!(host.camera, start_camera);
        assert_eq!(
            observations
                .iter()
                .map(|&(tick, display, _, _)| (tick, display))
                .collect::<Vec<_>>(),
            [(5, 5), (10, 10), (12, 12), (12, 12)],
        );
        (observations, host.last_live)
    }
    assert_eq!(replay(), replay());
}

#[test]
fn password_accepts_text_events_and_reserves_escape_for_back() {
    use openburseg::pause::Screen;

    let mut host = authored_mission();
    let mut menu = PauseMenu::open(&host.assets, &mut host.simulation, 0).unwrap();
    menu.screen = Screen::Password;
    host.pause_menu = Some(menu);
    let idle = graphics::Frame::default();
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::P],
            text: "pAx",
            ..idle
        },
    );
    let menu = host.pause_menu.as_ref().unwrap();
    assert_eq!(menu.screen, Screen::Password);
    assert_eq!(&menu.password.buffer[..3], b"PAX");
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Backspace],
            ..idle
        },
    );
    assert_eq!(
        &host.pause_menu.as_ref().unwrap().password.buffer[..3],
        b"PA\0"
    );
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Enter],
            ..idle
        },
    );
    let editor = &host.pause_menu.as_ref().unwrap().password;
    assert!(editor.submit_selected());
    assert_eq!(&editor.buffer[..3], b"PA\0");
}
