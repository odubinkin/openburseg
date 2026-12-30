use super::*;

#[test]
fn gamepad_selects_and_cancels_then_moves_like_wasd() {
    let mut host = authored_mission();
    let unit = host
        .simulation
        .world()
        .units()
        .iter()
        .find(|u| u.owner == House::Atreides && u.kind.id() != 6 && u.position().is_some())
        .unwrap();
    let id = unit.id;
    let pos = unit.position().unwrap();
    let (x, y) = host.camera.screen(pos);
    host.camera
        .pan(host.simulation.world().map.region, x - 160, y - 112);
    let (x, y) = host.camera.screen(pos);
    let frame = graphics::Frame {
        mouse: (x as f32, y as f32),
        window: (320., 224.),
        ..Default::default()
    };
    for _ in 0..5 {
        observe(&mut host, frame);
    }
    observe(
        &mut host,
        graphics::Frame {
            gamepad: 64,
            ..frame
        },
    );
    observe(&mut host, frame);
    assert_eq!(host.control.selection, Some(Selection::Unit(id)));
    observe(
        &mut host,
        graphics::Frame {
            gamepad: 16,
            ..frame
        },
    );
    assert!(host.control.selection.is_none());
    for _ in 0..8 {
        observe(
            &mut host,
            graphics::Frame {
                gamepad: 8,
                ..frame
            },
        );
    }
    assert!(host.navigation.relative());
    assert!(host.navigation.point().0 > x);
}

#[test]
fn gamepad_drag_releases_a_group_and_b_aborts_the_next_rectangle() {
    let mut host = authored_mission();
    host.camera = Camera { x: 624, y: 752 };
    let idle = graphics::Frame {
        window: (320., 224.),
        mouse: (80., 64.),
        ..Default::default()
    };
    for _ in 0..4 {
        observe(&mut host, idle);
    }
    let held = graphics::Frame {
        gamepad: 64,
        ..idle
    };
    observe(&mut host, held);
    for _ in 0..46 {
        observe(
            &mut host,
            graphics::Frame {
                gamepad: 64 | 8 | 2,
                ..idle
            },
        );
    }
    assert!(host.mouse.group.members().is_empty());
    {
        let mut task = pin!(host.step_frame());
        assert!(graphics::step(task.as_mut(), held).0.is_pending());
        assert!(!graphics::outline().is_empty());
        let tip = graphics::white_pointer_tip().unwrap();
        assert_ne!(tip, idle.mouse);
        assert!(matches!(
            graphics::step(task.as_mut(), held).0,
            Poll::Ready(FrameFlow::Next)
        ));
    }
    let displayed = host.renderer.presented.as_ref().unwrap().sprites();
    let (x, y) = displayed.relative_cursor.unwrap();
    assert_eq!(
        graphics::white_pointer_tip(),
        Some((
            (x - displayed.camera.x) as f32,
            (y - displayed.camera.y) as f32
        ))
    );
    assert!(!crate::host::pointer::snapshot_cursor_visible(
        &host.assets,
        displayed
    ));
    observe(&mut host, idle);
    assert_eq!(graphics::white_pointer_tip(), None);
    let members = host.mouse.group.members().to_vec();
    assert!(members.len() >= 2);
    observe(&mut host, held);
    for _ in 0..6 {
        observe(
            &mut host,
            graphics::Frame {
                gamepad: 64 | 4,
                ..idle
            },
        );
    }
    observe(
        &mut host,
        graphics::Frame {
            gamepad: 64 | 16,
            ..idle
        },
    );
    observe(&mut host, idle);
    assert_eq!(host.mouse.group.members(), members);
}

#[test]
fn right_stick_pans_and_start_opens_the_pause_menu() {
    let mut host = authored_mission();
    let camera = host.camera;
    let cursor = host.navigation.point();
    let pan = graphics::Frame {
        gamepad: 8 << 10,
        ..Default::default()
    };
    for _ in 0..5 {
        observe(&mut host, pan);
    }
    assert!(host.camera.x > camera.x);
    assert_eq!(host.navigation.point(), cursor);
    observe(
        &mut host,
        graphics::Frame {
            gamepad: 512,
            ..Default::default()
        },
    );
    for _ in 0..100 {
        if host.pause_menu.is_some() {
            break;
        }
        observe(&mut host, graphics::Frame::default());
    }
    assert!(host.pause_menu.is_some());
}

fn selected_squad_at_tile_edge() -> (Host, graphics::Frame) {
    let mut host = authored_mission();
    host.camera = Camera { x: 624, y: 752 };
    let frame = graphics::Frame {
        window: (320., 224.),
        mouse: (173., 124.),
        ..Default::default()
    };
    for _ in 0..4 {
        observe(&mut host, frame);
    }
    host.mouse.group.rectangle(
        host.simulation.world(),
        &mut host.control,
        (660, 810),
        (810, 910),
    );
    assert!(host.mouse.group.members().len() >= 2);
    (host, frame)
}

#[test]
fn x_and_r_recall_selection_at_a_gameplay_tick_in_both_mouse_modes() {
    for modern in [true, false] {
        let (mut host, idle) = selected_squad_at_tile_edge();
        host.settings = settings::Settings::with_mouse(modern, false);
        let members = host.mouse.group.members().to_vec();
        let selected = Some(Selection::Unit(members[0]));
        observe(&mut host, idle);
        for (gamepad, keys) in [(1 << 16, &[][..]), (0, &[KeyCode::R][..])] {
            observe(
                &mut host,
                graphics::Frame {
                    buttons: &[MouseButton::Right],
                    ..idle
                },
            );
            observe(&mut host, idle);
            assert_eq!(host.control.selection, None);
            observe(
                &mut host,
                graphics::Frame {
                    gamepad,
                    keys,
                    elapsed: 0.,
                    ..idle
                },
            );
            assert_eq!(host.control.selection, None);
            observe(&mut host, idle);
            assert_eq!(host.control.selection, selected);
            assert_eq!(host.mouse.group.members(), members);
        }
    }
}

#[test]
fn moving_gamepad_orders_use_the_press_tile_even_if_a_outlasts_stick_drift() {
    for extra_frames in [0, 10] {
        let (mut host, frame) = selected_squad_at_tile_edge();
        let members = host.mouse.group.members().to_vec();
        let target = host.camera.cell(173, 124).unwrap();
        let moving = graphics::Frame {
            gamepad: 64 | 8 | 2,
            ..frame
        };
        for _ in 0..6 {
            observe(&mut host, moving);
        }
        let (x, y) = host.navigation.point();
        assert_ne!(host.camera.cell(x, y), Some(target));
        for _ in 0..extra_frames {
            observe(
                &mut host,
                graphics::Frame {
                    gamepad: 64,
                    ..frame
                },
            );
        }
        observe(&mut host, frame);
        assert_eq!(host.simulation.world().clicked_cell(), target);
        assert_eq!(host.control.selection, Some(Selection::Unit(members[0])));
        assert_eq!(host.mouse.group.members(), members);
    }
}

#[test]
fn continued_stick_motion_arms_a_box_after_the_order_grace_period() {
    let (mut host, frame) = selected_squad_at_tile_edge();
    let moving = graphics::Frame {
        gamepad: 64 | 8 | 2,
        ..frame
    };
    let members = host.mouse.group.members().to_vec();
    for tick in 0..17 {
        let mut task = pin!(host.step_frame());
        assert!(graphics::step(task.as_mut(), moving).0.is_pending());
        if tick <= 7 {
            assert!(graphics::outline().is_empty());
        }
        if tick == 16 {
            assert!(!graphics::outline().is_empty());
        }
        assert!(matches!(
            graphics::step(task.as_mut(), moving).0,
            Poll::Ready(FrameFlow::Next)
        ));
    }
    observe(
        &mut host,
        graphics::Frame {
            gamepad: 64 | 16,
            ..frame
        },
    );
    observe(&mut host, frame);
    assert_eq!(host.mouse.group.members(), members);
    for _ in 0..17 {
        observe(&mut host, moving);
    }
    observe(&mut host, frame);
    assert!(host.mouse.group.members().is_empty());
}

#[test]
fn slight_mouse_drift_across_a_tile_boundary_preserves_the_squad_order() {
    let (mut host, frame) = selected_squad_at_tile_edge();
    let members = host.mouse.group.members().to_vec();
    let target = host.camera.cell(173, 124).unwrap();
    let pressed = graphics::Frame {
        buttons: &[MouseButton::Left],
        ..frame
    };
    observe(&mut host, pressed);
    let drift = graphics::Frame {
        mouse: (180., 126.),
        ..frame
    };
    assert_ne!(host.camera.cell(180, 126), Some(target));
    observe(&mut host, drift);
    assert_eq!(host.simulation.world().clicked_cell(), target);
    assert_eq!(host.mouse.group.members(), members);
    assert_eq!(host.control.selection, Some(Selection::Unit(members[0])));
    observe(&mut host, pressed);
    observe(
        &mut host,
        graphics::Frame {
            mouse: (190., 124.),
            ..frame
        },
    );
    assert_eq!(host.mouse.group.members(), members);
    observe(&mut host, pressed);
    observe(
        &mut host,
        graphics::Frame {
            mouse: (181., 127.),
            ..frame
        },
    );
    assert!(host.mouse.group.members().is_empty());
}

#[test]
fn modern_mouse_switches_to_arrow_only_for_a_visible_box_on_render_only_frames() {
    use live::view::{Mode, View};

    let mut host = authored_mission();
    let idle = graphics::Frame {
        mouse: (128., 96.),
        window: (320., 224.),
        ..Default::default()
    };
    for _ in 0..5 {
        observe(&mut host, idle);
    }
    let tick = host.simulation.tick();
    let project = View::new(
        (320., 224.),
        1.,
        host.camera,
        host.simulation.world().map.region,
        Mode::Extended(0.75),
        false,
        1.,
    )
    .unwrap();
    let start = graphics::Frame {
        buttons: &[MouseButton::Left],
        elapsed: 0.,
        ..idle
    };
    let small = graphics::Frame {
        mouse: (130., 97.),
        ..start
    };
    let drag = graphics::Frame {
        mouse: (174., 136.),
        ..start
    };
    let release = graphics::Frame {
        buttons: &[],
        ..drag
    };
    let cancel = graphics::Frame {
        buttons: &[MouseButton::Right],
        ..drag
    };
    let check = |host: &mut Host, input: graphics::Frame, arrow: bool| {
        observe(host, input);
        let (x, y) = input.mouse;
        let frame = FrameView::from_window(320., 224., x, y);
        assert_eq!(
            host.extended_cursor(frame, project),
            (!arrow).then_some(vec2(x, y))
        );
        assert_eq!(graphics::white_pointer_tip(), arrow.then_some(input.mouse));
        let displayed = host.renderer.presented.as_ref().unwrap().sprites();
        assert_eq!(
            crate::host::pointer::snapshot_cursor_visible(&host.assets, displayed),
            !arrow
        );
        assert!(crate::host::pointer::snapshot_cursor_visible(
            &host.assets,
            host.sprite_frames.published().unwrap()
        ));
        assert_eq!(host.simulation.tick(), tick);
    };
    check(&mut host, start, false);
    check(&mut host, small, false);
    check(&mut host, drag, true);
    check(&mut host, cancel, false);
    check(&mut host, release, false);
    check(&mut host, start, false);
    check(&mut host, drag, true);
    check(&mut host, release, false);
}

#[test]
fn bumpers_wrap_friendly_buildings_once_per_press_and_pan_in_both_modes() {
    for modern in [true, false] {
        let mut host = authored_mission();
        host.settings = settings::Settings::with_mouse(modern, false);
        let world = host.simulation.world();
        let buildings: Vec<_> = world
            .buildings()
            .iter()
            .filter(|b| {
                b.owner == world.mission.house && b.placed() && b.health > 0 && !b.destroying
            })
            .map(|b| Some(Selection::Building(b.id)))
            .collect();
        assert!(!buildings.is_empty());
        host.camera.pan(world.map.region, 512, 512);
        let start = host.camera;
        let rb = graphics::Frame {
            gamepad: 1 << 15,
            ..Default::default()
        };
        let lb = graphics::Frame {
            gamepad: 1 << 14,
            ..Default::default()
        };
        observe(&mut host, graphics::Frame { elapsed: 0., ..rb });
        assert_eq!(host.control.selection, None);
        observe(&mut host, rb);
        assert_eq!(host.control.selection, buildings[0]);
        assert!(host.camera_mouse.base_pan.is_some());
        for _ in 0..16 {
            observe(&mut host, rb);
        }
        assert_ne!(host.camera, start);
        assert!(host.camera_mouse.base_pan.is_none());
        assert_eq!(host.control.selection, buildings[0]);
        observe(&mut host, lb);
        assert_eq!(host.control.selection, *buildings.last().unwrap());
        observe(&mut host, rb);
        assert_eq!(host.control.selection, buildings[0]);
        assert!(host.control.panel.is_none());
    }
}

#[test]
fn bumpers_replace_a_group_with_one_unit_and_cycle_only_friendly_units() {
    let (mut host, frame) = selected_squad_at_tile_edge();
    let world = host.simulation.world();
    let units: Vec<_> = world
        .units()
        .iter()
        .filter(|u| {
            u.owner == world.mission.house
                && u.position().is_some()
                && u.health > 0
                && u.kind.id() != 6
        })
        .map(|u| u.id)
        .collect();
    let first = units
        .iter()
        .position(|&id| id == host.mouse.group.members()[0])
        .unwrap();
    let rb = graphics::Frame {
        gamepad: 1 << 15,
        ..frame
    };
    let lb = graphics::Frame {
        gamepad: 1 << 14,
        ..frame
    };
    for offset in 1..=units.len() {
        let expected = units[(first + offset) % units.len()];
        observe(&mut host, rb);
        observe(&mut host, rb);
        assert_eq!(host.control.selection, Some(Selection::Unit(expected)));
        assert_eq!(host.mouse.group.members(), &[expected]);
        observe(&mut host, frame);
    }
    observe(&mut host, lb);
    assert_eq!(
        host.mouse.group.members(),
        &[units[(first + units.len() - 1) % units.len()]]
    );
}

#[test]
fn own_base_click_selects_instead_of_ordering_single_units_and_groups_when_blocked() {
    for modern in [true, false] {
        for grouped in [true, false] {
            for allow in [true, false] {
                let (mut host, idle) = selected_squad_at_tile_edge();
                host.settings = settings::Settings::with_mouse(modern, false);
                if !allow {
                    let mut menu = PauseMenu::open(&host.assets, &mut host.simulation, 0).unwrap();
                    let before = settings::Preferences::capture(&menu, &host.simulation);
                    menu.attack_own_base = false;
                    host.settings.record(
                        before,
                        settings::Preferences::capture(&menu, &host.simulation),
                    );
                }
                if !grouped {
                    host.mouse.group = Default::default();
                }
                let world = host.simulation.world();
                let building = world
                    .buildings()
                    .iter()
                    .find(|b| b.owner == world.mission.house && b.placed())
                    .unwrap();
                let id = building.id;
                let cell = building.footprint[0];
                let x = i32::from(cell.x) * 32 + 16;
                let y = i32::from(cell.y) * 32 + 16;
                host.camera.pan(
                    world.map.region,
                    x - host.camera.x - 160,
                    y - host.camera.y - 112,
                );
                let frame = graphics::Frame {
                    mouse: ((x - host.camera.x) as f32, (y - host.camera.y) as f32),
                    ..idle
                };
                observe(&mut host, frame);
                assert!(matches!(host.control.selection, Some(Selection::Unit(_))));
                observe(
                    &mut host,
                    graphics::Frame {
                        buttons: &[MouseButton::Left],
                        ..frame
                    },
                );
                observe(&mut host, frame);
                assert_eq!(host.simulation.world().clicked_cell(), cell);
                assert_eq!(
                    host.control.selection == Some(Selection::Building(id)),
                    !allow,
                    "modern={modern} grouped={grouped} allow={allow}"
                );
                if !allow {
                    assert!(host.mouse.group.members().is_empty());
                }
            }
        }
    }
}
