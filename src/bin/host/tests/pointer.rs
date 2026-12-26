use super::*;
use live::cursor::CursorImage;
use openburseg::world::control::Selection;

fn mission_with_transparent_square() -> Host {
    let mut host = direct_mission();
    host.settings = settings::Settings::with_mouse(false, false);
    host.assets.battlefield.sprites.slots[0]
        .graphic
        .as_mut()
        .unwrap()
        .bytes
        .fill(0);
    host
}

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn the_stock_square_cursor_replaces_the_white_arrow() {
    let mut host = direct_mission();
    host.settings = settings::Settings::with_mouse(false, false);
    observe(
        &mut host,
        graphics::Frame {
            mouse: (420.0, 330.0),
            ..Default::default()
        },
    );
    let frame = host.sprite_frames.published().unwrap();
    assert_eq!(frame.cursor_banks().unwrap().0[0], CursorImage::Slot(0));
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), None);
}

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn pointer_leave_retains_hover_and_edge_scroll_until_reentry() {
    let mut host = mission_with_transparent_square();
    let frame = graphics::Frame {
        window: (1000.0, 672.0),
        mouse: (970.0, 276.0),
        ..Default::default()
    };
    let starting_x = host.camera.x;
    observe(&mut host, frame);
    let edge = host.navigation.point();
    assert_eq!(edge, (316, 92));
    assert!(host.camera.x > starting_x);
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), Some(frame.mouse));

    for (x, outside_window) in [(990.0, false), (1010.0, true)] {
        let before = host.camera.x;
        observe(
            &mut host,
            graphics::Frame {
                mouse: (x, 276.0),
                ..frame
            },
        );
        assert_eq!(host.navigation.point(), edge);
        assert!(host.camera.x > before);
        assert_eq!(graphics::mouse_visible(), outside_window);
        assert_eq!(
            graphics::white_pointer_tip(),
            (!outside_window).then_some((x, 276.0))
        );
    }

    let before = host.camera.x;
    observe(
        &mut host,
        graphics::Frame {
            mouse: (500.0, 276.0),
            ..frame
        },
    );
    assert_eq!(host.navigation.point(), (160, 92));
    assert_eq!(host.camera.x, before);
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), Some((500.0, 276.0)));
}

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn white_pointer_gives_way_to_the_target_cursor_inside_the_window() {
    let mut host = mission_with_transparent_square();
    let unit = host
        .simulation
        .world()
        .units()
        .iter()
        .find(|unit| {
            unit.owner == House::Atreides && unit.kind.id() != 6 && unit.position().is_some()
        })
        .unwrap()
        .id;
    let inside = graphics::Frame {
        mouse: (420.0, 330.0),
        ..Default::default()
    };
    observe(&mut host, inside);
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), Some(inside.mouse));

    host.control.selection = Some(Selection::Unit(unit));
    for _ in 0..12 {
        observe(&mut host, inside);
    }
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), None);

    observe(
        &mut host,
        graphics::Frame {
            mouse: (-1.0, 330.0),
            ..inside
        },
    );
    assert!(graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), None);
    assert_eq!(host.navigation.point(), (140, 110));
    observe(&mut host, inside);
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), None);

    host.control.selection = None;
    for _ in 0..12 {
        observe(&mut host, inside);
    }
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), Some(inside.mouse));
}

#[test]
fn white_arrow_takes_over_only_inside_the_visible_radar() {
    use live::{
        projection::UiRole,
        view::{Mode, View},
    };

    let mut host = authored_mission();
    let window = (960.0, 672.0);
    let project = View::new(
        window,
        1.0,
        host.camera,
        host.simulation.world().map.region,
        Mode::Extended(2.0),
        false,
        3.0,
    )
    .unwrap();
    let (x, y) = project.hud().place(UiRole::Radar, (240, 144));
    let inside = ((x + 32.0 * project.ui) as f32, (y + 32.0 * project.ui) as f32);
    let outside = ((x + 64.0 * project.ui) as f32, inside.1);
    let sample = |(x, y)| FrameView::from_window(window.0 as f32, window.1 as f32, x, y);
    let mouse_frame = graphics::Frame {
        mouse: outside,
        ..Default::default()
    };

    host.simulation.set_radar_preference(true);
    observe(&mut host, mouse_frame);
    let frame = host.sprite_frames.published().unwrap();
    assert!(sample(inside).radar_target(project, frame).is_some());
    let classic = FrameView::from_window(960., 672., 725., 435.);
    let resized = FrameView::from_window(744., 600., 725., 435.);
    assert!(classic.classic_radar_target(frame).is_some());
    assert!(resized.classic_radar_target(frame).is_none());
    assert_eq!(
        resized.with_displayed_fit(classic).classic_radar_target(frame),
        classic.classic_radar_target(frame)
    );
    let game_cursor = host.extended_cursor(sample(inside), project);
    assert_eq!(game_cursor, None);

    let mut frame = pin!(sample(inside).finish_with_arrow(sample(inside).window_mouse));
    assert!(graphics::step(frame.as_mut(), mouse_frame).0.is_pending());
    assert_eq!(graphics::white_pointer_tip(), Some(inside));
    // The mouse moved before the published cursor switched to absolute mode.
    observe(&mut host, mouse_frame);
    assert_eq!(
        host.extended_cursor(sample(outside), project),
        Some(vec2(outside.0, outside.1))
    );

    host.simulation.set_radar_preference(false);
    observe(&mut host, mouse_frame);
    observe(&mut host, mouse_frame);
    assert_eq!(
        host.extended_cursor(sample(inside), project),
        Some(vec2(inside.0, inside.1))
    );
}

#[test]
fn production_keeps_the_game_pointer_through_transitions_and_cached_frames() {
    let mut host = authored_mission();
    host.settings = settings::Settings::with_mouse(false, false);
    let yard = host
        .simulation
        .world()
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let (id, origin) = (yard.id, yard.origin);
    let frozen = begin_panel_opening(&mut host, id, origin);
    let fade = &host.panel_fade.as_ref().unwrap().fade;
    assert!(fade.raster().is_none());
    let pinned = host.renderer.presented.as_ref().unwrap();
    let fade = live::BattlefieldPaint::default()
        .paint_faded(&host.assets, pinned, false, fade.blackening_steps())
        .unwrap()
        .unwrap();
    let while_fading = graphics::Frame {
        elapsed: 0.0,
        window: (480.0, 400.0),
        mouse: (170.0, 100.0),
        buttons: &[MouseButton::Left],
        ..Default::default()
    };
    {
        let mut frame = pin!(host.step_frame());
        let (status, draw) = graphics::step(frame.as_mut(), while_fading);
        assert!(status.is_pending());
        let draw = draw.unwrap();
        assert_eq!(draw.pixels, fade.rgba);
        assert_eq!(draw.size, (480.0, 336.0));
        assert_eq!(draw.position, (0.0, 32.0));
        assert!(!graphics::mouse_visible());
        assert!(matches!(graphics::step(frame.as_mut(), while_fading).0, Poll::Ready(FrameFlow::Next)));
    }
    assert_eq!(host.gameplay_texture, GameplayTexture::Unavailable);
    assert_eq!(host.ordinary_edges, 0);
    assert!(host.ordinary_pointer.is_none());
    assert_eq!(host.simulation.tick(), frozen);
    let margin = graphics::Frame {
        window: (1000.0, 672.0),
        mouse: (990.0, 100.0),
        ..Default::default()
    };
    for _ in 0..100 {
        observe(&mut host, margin);
        assert!(!graphics::mouse_visible());
        assert_eq!(host.simulation.tick(), frozen);
        if host.shown_panel == Some(id) {
            assert_eq!(graphics::white_pointer_tip(), Some(margin.mouse));
        }
        if host.gameplay_texture == GameplayTexture::Panel {
            break;
        }
    }
    assert_eq!(host.shown_panel, Some(id));
    assert_eq!(host.selection, 0);
    assert_eq!(host.gameplay_texture, GameplayTexture::Panel);

    let count = host
        .simulation
        .world()
        .ordinary_product_grid(&host.assets, id)
        .len();
    let point = |slot| {
        let (x, y) = (0..HEIGHT as i32)
            .flat_map(|y| (0..WIDTH as i32).map(move |x| (x, y)))
            .find(|&(x, y)| host.assets.live.panel_hit(x, y, count) == Some(slot))
            .unwrap();
        (3.0 * x as f32, 3.0 * y as f32)
    };
    let (exit, card) = (point(0), point(1));
    let tick = host.simulation.display_tick();
    let uploads = host.texture.upload_count();
    let pixels = host.last_live.rgba.clone();
    let hover = graphics::Frame {
        mouse: card,
        elapsed: 0.005,
        ..Default::default()
    };
    {
        let mut frame = pin!(host.step_frame());
        let (status, draw) = graphics::step(frame.as_mut(), hover);
        assert!(status.is_pending());
        assert_eq!(draw.unwrap().pixels, pixels);
        assert!(!graphics::mouse_visible());
        assert_eq!(graphics::white_pointer_tip(), Some(card));
        assert!(matches!(
            graphics::step(frame.as_mut(), hover).0,
            Poll::Ready(FrameFlow::Next)
        ));
    }
    assert_eq!(host.simulation.display_tick(), tick);
    assert_eq!(host.texture.upload_count(), uploads);
    assert_eq!(host.selection, 0);

    observe(
        &mut host,
        graphics::Frame {
            elapsed: 0.015,
            ..hover
        },
    );
    assert_eq!(host.simulation.display_tick(), tick + 1);
    assert_eq!(host.texture.upload_count(), uploads + 1);
    assert_eq!(host.selection, 1);
    assert_ne!(host.last_live.rgba, pixels);
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), Some(card));

    observe(
        &mut host,
        graphics::Frame {
            mouse: exit,
            buttons: &[MouseButton::Left],
            ..Default::default()
        },
    );
    assert!(host.control.panel.is_none());
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), Some(exit));
    observe(&mut host, graphics::Frame { elapsed: 0.0, ..hover });
    assert!(!graphics::mouse_visible());
    assert_eq!(graphics::white_pointer_tip(), Some(card));
    assert_prompt_visible_return(&mut host, frozen);
    observe(
        &mut host,
        graphics::Frame {
            mouse: card,
            ..Default::default()
        },
    );
    assert!(!graphics::mouse_visible());
}

#[test]
fn fractional_fit_and_pointer_mapping_share_the_same_picture_bounds() {
    let fit = FrameView::from_window(1000.0, 720.0, 999.9, 709.9);
    assert_eq!((fit.left, fit.top, fit.scale), (0.0, 10.0, 3.125));
    assert_eq!(fit.mouse, Some((319, 223)));
    assert_eq!(FrameView::from_window(1000.0, 720.0, 500.0, 710.0).mouse, None);
    assert_eq!(FrameView::from_window(1000.0, 720.0, 500.0, 9.9).mouse, None);
    assert_eq!(FrameView::from_window(1.0, 1.0, 0.5, 0.5).mouse, Some((160, 112)));
    assert_eq!(FrameView::from_window(0.0, 0.0, 0.0, 0.0).mouse, None);
}

#[test]
fn only_a_right_click_inside_the_picture_queues_selection_restore() {
    use openburseg::world::control::Selection;

    let mut host = authored_mission();
    host.settings = settings::Settings::with_mouse(false, false);
    let world = host.simulation.world();
    let unit = world
        .units()
        .iter()
        .find(|unit| unit.owner == House::Atreides && unit.position().is_some())
        .unwrap();
    let yard = world
        .buildings()
        .iter()
        .find(|building| building.owner == House::Atreides && building.kind.id() == 8)
        .unwrap();
    let selected = Some(Selection::Unit(unit.id));
    let restored = Some(Selection::Building(yard.id));
    host.control.selection = selected;
    host.control.retained_building = Some(yard.id);
    host.control.previous_building = Some(yard.id);
    host.clock.clear();
    let tick = host.simulation.tick();
    let inside = graphics::Frame {
        elapsed: 0.0,
        mouse: (450.0, 275.0),
        ..Default::default()
    };
    let outside = graphics::Frame { mouse: (-30.0, 19.0), ..inside };
    for buttons in [&[MouseButton::Left][..], &[MouseButton::Right][..]] {
        observe(&mut host, inside);
        observe(&mut host, graphics::Frame { buttons, ..outside });
        assert!(host.pending_mouse.is_none());
    }
    observe(&mut host, inside);
    observe(
        &mut host,
        graphics::Frame {
            buttons: &[MouseButton::Right],
            ..inside
        },
    );
    assert_eq!(host.pending_mouse, Some(Input::B));
    assert_eq!(host.control.selection, selected);
    assert_eq!(host.simulation.tick(), tick);

    let idle = graphics::Frame {
        elapsed: 0.080,
        ..outside
    };
    let mut frames = 0;
    while frames < 4 && host.control.selection != restored {
        observe(&mut host, idle);
        frames += 1;
    }
    assert_eq!(host.control.selection, restored);
    assert!(host.pending_mouse.is_none());
    assert_eq!(host.simulation.tick(), tick + 4);
    let after = host.control.selection;
    observe(&mut host, idle);
    assert_eq!(host.control.selection, after);
    assert!(host.pending_mouse.is_none());
}

#[test]
fn modern_mouse_selects_orders_and_cancels_in_both_hands() {
    for left in [false, true] {
        let mut host = authored_mission();
        if left {
            host.settings = settings::Settings::with_mouse(true, true);
        }
        let primary: &'static [_] = if left { &[MouseButton::Right] } else { &[MouseButton::Left] };
        let secondary: &'static [_] = if left { &[MouseButton::Left] } else { &[MouseButton::Right] };
        let unit = host.simulation.world().units().iter()
            .find(|u| u.owner == House::Atreides && u.kind.id() != 6 && u.position().is_some())
            .unwrap();
        let id = unit.id;
        let pos = unit.position().unwrap();
        let (x, y) = host.camera.screen(pos);
        host.camera.pan(host.simulation.world().map.region, x - 160, y - 112);
        let (x, y) = host.camera.screen(pos);
        let center = graphics::Frame {
            mouse: (x as f32, y as f32),
            window: (320., 224.),
            ..Default::default()
        };
        for _ in 0..5 { observe(&mut host, center); }
        assert_eq!(graphics::white_pointer_tip(), None);
        observe(&mut host, graphics::Frame { buttons: primary, ..center });
        observe(&mut host, center);
        assert_eq!(host.control.selection, Some(Selection::Unit(id)));
        for _ in 0..8 { observe(&mut host, center); }
        assert_eq!(host.sprite_frames.cursor_state().keys()[0], Some(live::cursor::CursorShape::Slot(0)));
        assert_eq!(graphics::white_pointer_tip(), None);
        let start = graphics::Frame { mouse: ((x+10) as f32, (y+10) as f32), buttons: primary, ..center };
        let end = graphics::Frame { mouse: ((x-10) as f32, (y-10) as f32), ..start };
        observe(&mut host, start);
        {
            let mut task = pin!(host.step_frame());
            assert!(graphics::step(task.as_mut(), end).0.is_pending());
            let (x, y) = end.mouse;
            assert_eq!(graphics::outline(), [
                ([x, y, 20., 1.], WHITE),
                ([x, y + 19., 20., 1.], WHITE),
                ([x, y + 1., 1., 18.], WHITE),
                ([x + 19., y + 1., 1., 18.], WHITE),
            ]);
            assert!(matches!(graphics::step(task.as_mut(), end).0, Poll::Ready(FrameFlow::Next)));
        }
        observe(&mut host, graphics::Frame { buttons: &[], ..end });
        assert_eq!(host.control.selection, Some(Selection::Unit(id)));
        for dy in [-32, 32] {
            let (target_x, cell) = [0, 32, -32, 64, -64]
                .into_iter()
                .find_map(|dx| {
                    let cell = host.camera.cell(x + dx, y + dy)?;
                    let map = &host.simulation.world().map;
                    (map.active(cell) && map.at(cell).unit.is_none()
                        && map.at(cell).building.is_none())
                        .then_some((x + dx, cell))
                })
                .unwrap();
            let target = graphics::Frame { mouse: (target_x as f32, (y + dy) as f32), ..center };
            observe(&mut host, graphics::Frame { buttons: primary, ..target });
            observe(&mut host, target);
            assert_eq!(host.control.selection, Some(Selection::Unit(id)));
            assert_eq!(host.simulation.world().clicked_cell(), cell);
        }
        let last_order = host.simulation.world().clicked_cell();
        observe(&mut host, start);
        observe(&mut host, graphics::Frame { buttons: secondary, ..end });
        observe(&mut host, graphics::Frame { buttons: &[], ..end });
        assert_eq!(host.control.selection, Some(Selection::Unit(id)));
        assert_eq!(host.simulation.world().clicked_cell(), last_order);

        observe(&mut host, graphics::Frame { buttons: secondary, ..center });
        assert_eq!(host.control.selection, None);
        assert!(host.mouse.group.members().is_empty());
        assert_eq!(host.simulation.world().clicked_cell(), last_order);
    }
}

#[test]
fn classic_left_hand_maps_left_to_cancel_and_right_to_confirm() {
    let mut host = authored_mission();
    host.settings = settings::Settings::with_mouse(false, true);
    host.clock.clear();
    let idle = graphics::Frame { elapsed: 0., mouse: (450., 275.), ..Default::default() };
    observe(&mut host, idle);
    observe(&mut host, graphics::Frame { buttons: &[MouseButton::Left], ..idle });
    assert_eq!(host.pending_mouse.take(), Some(Input::B));
    observe(&mut host, idle);
    observe(&mut host, graphics::Frame { buttons: &[MouseButton::Right], ..idle });
    assert!(matches!(host.pending_mouse, Some(Input::A(_))));
}

#[test]
fn modern_orders_follow_the_displayed_extended_view_after_zoom() {
    use live::view::{Mode, View};
    let mut host = authored_mission();
    let unit = host.simulation.world().units().iter()
        .find(|u| u.owner == House::Atreides && u.kind.id() != 6 && u.position().is_some())
        .unwrap();
    let id = unit.id;
    host.control.selection = Some(Selection::Unit(id));
    let idle = graphics::Frame { mouse: (350., 300.), ..Default::default() };
    for zoom in [2., 1.5] {
        let view = View::new((960.,672.), 1., host.camera, host.simulation.world().map.region,
            Mode::Extended(zoom), false, 3.).unwrap();
        host.renderer.view = Some(view);
        observe(&mut host, graphics::Frame { buttons: &[MouseButton::Left], ..idle });
        observe(&mut host, idle);
        assert_eq!(host.simulation.world().clicked_cell(), view.cell((350.,300.)).unwrap());
        assert_eq!(host.control.selection, Some(Selection::Unit(id)));
    }
}

#[test]
fn a_battlefield_box_selects_multiple_units_when_released_over_the_radar() {
    use live::view::{Mode, View};

    for extended in [false, true] {
        let mut host = authored_mission();
        let primary = if extended { MouseButton::Right } else { MouseButton::Left };
        host.settings = settings::Settings::with_mouse(true, extended);
        host.camera = Camera { x: 624, y: 752 };
        host.simulation.set_radar_preference(true);
        let start = graphics::Frame { window: (320., 224.), mouse: (48., 70.), ..Default::default() };
        let end = graphics::Frame { mouse: (275., 188.), ..start };
        for _ in 0..4 {
            observe(&mut host, start);
        }
        let frame = host.sprite_frames.published().unwrap();
        let project = View::new((320., 224.), 1., host.camera, frame.region, Mode::Extended(0.75), false, 1.).unwrap();
        assert!(project.radar_world((275., 188.), frame.radar_visible()).is_some());
        if extended {
            host.renderer.view = Some(project);
        }
        let buttons = if primary == MouseButton::Right { &[MouseButton::Right] } else { &[MouseButton::Left] };
        let camera = host.camera;
        observe(&mut host, graphics::Frame { buttons, ..start });
        observe(&mut host, graphics::Frame { buttons, ..end });
        observe(&mut host, end);
        assert!(host.mouse.group.members().len() >= 2);
        assert_eq!(host.camera, camera);
    }
}

#[test]
fn the_radar_drags_its_viewport_and_keeps_click_navigation() {
    use live::view::View;

    let mut host = authored_mission();
    host.camera = Camera { x: 720, y: 800 };
    host.simulation.set_radar_preference(true);
    let idle = graphics::Frame { window: (320., 224.), mouse: (150., 110.), ..Default::default() };
    for _ in 0..4 {
        observe(&mut host, idle);
    }
    let frame = host.sprite_frames.published().unwrap();
    assert!(frame.radar_visible());
    let region = frame.region;
    let radar = View::logical(host.camera, region);
    let ((x, y), (w, h)) = radar.radar_rect();
    let grab = (x + w / 4., y + h / 4.);
    let buttons = &[MouseButton::Left];
    let drag = graphics::Frame { buttons, mouse: (grab.0 as f32, grab.1 as f32), ..idle };
    let initial = host.camera;
    observe(&mut host, drag);
    assert_eq!(host.camera, initial);

    let step = 32 * region.side() as i32 / 64;
    for motion in [(6, -4), (18, 2)] {
        let mut expected = initial;
        expected.pan(region, motion.0 * step, motion.1 * step);
        observe(&mut host, graphics::Frame {
            mouse: (drag.mouse.0 + motion.0 as f32, drag.mouse.1 + motion.1 as f32),
            ..drag
        });
        assert_eq!(host.camera, expected);
    }
    let release = graphics::Frame { mouse: (310., drag.mouse.1), ..idle };
    let mut expected = initial;
    expected.pan(region, ((310. - grab.0) * f64::from(step)).round() as i32, 0);
    observe(&mut host, release);
    assert_eq!(host.camera, expected);
    observe(&mut host, idle);
    assert_eq!(host.camera, expected);

    let click = graphics::Frame { mouse: (245., 151.), ..idle };
    let target = radar.radar_world((245., 151.), true).unwrap();
    expected.pan(region, target.0 - expected.x - 160, target.1 - expected.y - 112);
    observe(&mut host, graphics::Frame { buttons, ..click });
    observe(&mut host, click);
    assert_eq!(host.camera, expected);
    assert!(host.mouse.group.members().is_empty());
}

#[test]
fn gamepad_selects_and_cancels_then_moves_like_wasd() {
    let mut host = authored_mission();
    let unit = host.simulation.world().units().iter()
        .find(|u| u.owner == House::Atreides && u.kind.id() != 6 && u.position().is_some())
        .unwrap();
    let id = unit.id;
    let pos = unit.position().unwrap();
    let (x, y) = host.camera.screen(pos);
    host.camera.pan(host.simulation.world().map.region, x - 160, y - 112);
    let (x, y) = host.camera.screen(pos);
    let frame = graphics::Frame {
        mouse: (x as f32, y as f32),
        window: (320., 224.),
        ..Default::default()
    };
    for _ in 0..5 { observe(&mut host, frame); }
    observe(&mut host, graphics::Frame { gamepad: 64, ..frame });
    observe(&mut host, frame);
    assert_eq!(host.control.selection, Some(Selection::Unit(id)));
    observe(&mut host, graphics::Frame { gamepad: 16, ..frame });
    assert!(host.control.selection.is_none());
    for _ in 0..8 {
        observe(&mut host, graphics::Frame { gamepad: 8, ..frame });
    }
    assert!(host.navigation.relative());
    assert!(host.navigation.point().0 > x);
}

#[test]
fn gamepad_drag_releases_a_group_and_b_aborts_the_next_rectangle() {
    let mut host = authored_mission();
    host.camera = Camera { x: 624, y: 752 };
    let idle = graphics::Frame {
        window: (320., 224.), mouse: (80., 64.), ..Default::default()
    };
    for _ in 0..4 { observe(&mut host, idle); }
    let held = graphics::Frame { gamepad: 64, ..idle };
    observe(&mut host, held);
    for _ in 0..46 {
        observe(&mut host, graphics::Frame { gamepad: 64 | 8 | 2, ..idle });
    }
    assert!(host.mouse.group.members().is_empty());
    {
        let mut task = pin!(host.step_frame());
        assert!(graphics::step(task.as_mut(), held).0.is_pending());
        assert!(!graphics::outline().is_empty());
        let tip = graphics::white_pointer_tip().unwrap();
        assert_ne!(tip, idle.mouse);
        assert!(matches!(graphics::step(task.as_mut(), held).0, Poll::Ready(FrameFlow::Next)));
    }
    let displayed = host.renderer.presented.as_ref().unwrap().sprites();
    let (x, y) = displayed.relative_cursor.unwrap();
    assert_eq!(graphics::white_pointer_tip(), Some(((x - displayed.camera.x) as f32, (y - displayed.camera.y) as f32)));
    assert!(!crate::host::pointer::snapshot_cursor_visible(&host.assets, displayed));
    observe(&mut host, idle);
    assert_eq!(graphics::white_pointer_tip(), None);
    let members = host.mouse.group.members().to_vec();
    assert!(members.len() >= 2);
    observe(&mut host, held);
    for _ in 0..6 { observe(&mut host, graphics::Frame { gamepad: 64 | 4, ..idle }); }
    observe(&mut host, graphics::Frame { gamepad: 64 | 16, ..idle });
    observe(&mut host, idle);
    assert_eq!(host.mouse.group.members(), members);
}

#[test]
fn right_stick_pans_and_start_opens_the_pause_menu() {
    let mut host = authored_mission();
    let camera = host.camera;
    let cursor = host.navigation.point();
    let pan = graphics::Frame { gamepad: 8 << 10, ..Default::default() };
    for _ in 0..5 { observe(&mut host, pan); }
    assert!(host.camera.x > camera.x);
    assert_eq!(host.navigation.point(), cursor);
    observe(&mut host, graphics::Frame { gamepad: 512, ..Default::default() });
    for _ in 0..100 {
        if host.pause_menu.is_some() { break; }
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
    for _ in 0..4 { observe(&mut host, frame); }
    host.mouse.group.rectangle(host.simulation.world(), &mut host.control, (660, 810), (810, 910));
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
            observe(&mut host, graphics::Frame { buttons: &[MouseButton::Right], ..idle });
            observe(&mut host, idle);
            assert_eq!(host.control.selection, None);
            observe(&mut host, graphics::Frame { gamepad, keys, elapsed: 0., ..idle });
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
        let moving = graphics::Frame { gamepad: 64 | 8 | 2, ..frame };
        for _ in 0..6 { observe(&mut host, moving); }
        let (x, y) = host.navigation.point();
        assert_ne!(host.camera.cell(x, y), Some(target));
        for _ in 0..extra_frames {
            observe(&mut host, graphics::Frame { gamepad: 64, ..frame });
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
    let moving = graphics::Frame { gamepad: 64 | 8 | 2, ..frame };
    let members = host.mouse.group.members().to_vec();
    for tick in 0..17 {
        let mut task = pin!(host.step_frame());
        assert!(graphics::step(task.as_mut(), moving).0.is_pending());
        if tick <= 7 { assert!(graphics::outline().is_empty()); }
        if tick == 16 { assert!(!graphics::outline().is_empty()); }
        assert!(matches!(graphics::step(task.as_mut(), moving).0, Poll::Ready(FrameFlow::Next)));
    }
    observe(&mut host, graphics::Frame { gamepad: 64 | 16, ..frame });
    observe(&mut host, frame);
    assert_eq!(host.mouse.group.members(), members);
    for _ in 0..17 { observe(&mut host, moving); }
    observe(&mut host, frame);
    assert!(host.mouse.group.members().is_empty());
}

#[test]
fn slight_mouse_drift_across_a_tile_boundary_preserves_the_squad_order() {
    let (mut host, frame) = selected_squad_at_tile_edge();
    let members = host.mouse.group.members().to_vec();
    let target = host.camera.cell(173, 124).unwrap();
    let pressed = graphics::Frame { buttons: &[MouseButton::Left], ..frame };
    observe(&mut host, pressed);
    let drift = graphics::Frame { mouse: (180., 126.), ..frame };
    assert_ne!(host.camera.cell(180, 126), Some(target));
    observe(&mut host, drift);
    assert_eq!(host.simulation.world().clicked_cell(), target);
    assert_eq!(host.mouse.group.members(), members);
    assert_eq!(host.control.selection, Some(Selection::Unit(members[0])));
    observe(&mut host, pressed);
    observe(&mut host, graphics::Frame { mouse: (190., 124.), ..frame });
    assert_eq!(host.mouse.group.members(), members);
    observe(&mut host, pressed);
    observe(&mut host, graphics::Frame { mouse: (181., 127.), ..frame });
    assert!(host.mouse.group.members().is_empty());
}

#[test]
fn modern_mouse_switches_to_arrow_only_for_a_visible_box_on_render_only_frames() {
    use live::view::{Mode, View};

    let mut host = authored_mission();
    let idle = graphics::Frame {
        mouse: (128., 96.), window: (320., 224.), ..Default::default()
    };
    for _ in 0..5 { observe(&mut host, idle); }
    let tick = host.simulation.tick();
    let project = View::new((320., 224.), 1., host.camera, host.simulation.world().map.region,
        Mode::Extended(0.75), false, 1.).unwrap();
    let start = graphics::Frame { buttons: &[MouseButton::Left], elapsed: 0., ..idle };
    let small = graphics::Frame { mouse: (130., 97.), ..start };
    let drag = graphics::Frame { mouse: (174., 136.), ..start };
    let release = graphics::Frame { buttons: &[], ..drag };
    let cancel = graphics::Frame { buttons: &[MouseButton::Right], ..drag };
    let check = |host: &mut Host, input: graphics::Frame, arrow: bool| {
        observe(host, input);
        let (x, y) = input.mouse;
        let frame = FrameView::from_window(320., 224., x, y);
        assert_eq!(host.extended_cursor(frame, project), (!arrow).then_some(vec2(x, y)));
        assert_eq!(graphics::white_pointer_tip(), arrow.then_some(input.mouse));
        let displayed = host.renderer.presented.as_ref().unwrap().sprites();
        assert_eq!(crate::host::pointer::snapshot_cursor_visible(&host.assets, displayed), !arrow);
        assert!(crate::host::pointer::snapshot_cursor_visible(&host.assets, host.sprite_frames.published().unwrap()));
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
        let buildings: Vec<_> = world.buildings().iter()
            .filter(|b| b.owner == world.mission.house && b.placed() && b.health > 0 && !b.destroying)
            .map(|b| Some(Selection::Building(b.id))).collect();
        assert!(!buildings.is_empty());
        host.camera.pan(world.map.region, 512, 512);
        let start = host.camera;
        let rb = graphics::Frame { gamepad: 1 << 15, ..Default::default() };
        let lb = graphics::Frame { gamepad: 1 << 14, ..Default::default() };
        observe(&mut host, graphics::Frame { elapsed: 0., ..rb });
        assert_eq!(host.control.selection, None);
        observe(&mut host, rb);
        assert_eq!(host.control.selection, buildings[0]);
        assert!(host.camera_mouse.base_pan.is_some());
        for _ in 0..16 { observe(&mut host, rb); }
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
    let units: Vec<_> = world.units().iter()
        .filter(|u| u.owner == world.mission.house && u.position().is_some() && u.health > 0 && u.kind.id() != 6)
        .map(|u| u.id).collect();
    let first = units.iter().position(|&id| id == host.mouse.group.members()[0]).unwrap();
    let rb = graphics::Frame { gamepad: 1 << 15, ..frame };
    let lb = graphics::Frame { gamepad: 1 << 14, ..frame };
    for offset in 1..=units.len() {
        let expected = units[(first + offset) % units.len()];
        observe(&mut host, rb);
        observe(&mut host, rb);
        assert_eq!(host.control.selection, Some(Selection::Unit(expected)));
        assert_eq!(host.mouse.group.members(), &[expected]);
        observe(&mut host, frame);
    }
    observe(&mut host, lb);
    assert_eq!(host.mouse.group.members(), &[units[(first + units.len() - 1) % units.len()]]);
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
                    host.settings.record(before, settings::Preferences::capture(&menu, &host.simulation));
                }
                if !grouped {
                    host.mouse.group = Default::default();
                }
                let world = host.simulation.world();
                let building = world.buildings().iter()
                    .find(|b| b.owner == world.mission.house && b.placed()).unwrap();
                let id = building.id;
                let cell = building.footprint[0];
                let x = i32::from(cell.x) * 32 + 16;
                let y = i32::from(cell.y) * 32 + 16;
                host.camera.pan(world.map.region, x - host.camera.x - 160, y - host.camera.y - 112);
                let frame = graphics::Frame {
                    mouse: ((x - host.camera.x) as f32, (y - host.camera.y) as f32),
                    ..idle
                };
                observe(&mut host, frame);
                assert!(matches!(host.control.selection, Some(Selection::Unit(_))));
                observe(&mut host, graphics::Frame { buttons: &[MouseButton::Left], ..frame });
                observe(&mut host, frame);
                assert_eq!(host.simulation.world().clicked_cell(), cell);
                assert_eq!(host.control.selection == Some(Selection::Building(id)), !allow,
                    "modern={modern} grouped={grouped} allow={allow}");
                if !allow {
                    assert!(host.mouse.group.members().is_empty());
                }
            }
        }
    }
}

#[test]
fn hud_portraits_dispatch_the_focused_action_in_both_layouts() {
    use live::{projection::{DescriptorId, UiRole}, view::{Mode, View}};
    for extended in [false, true] {
        for role in [UiRole::Primary, UiRole::Secondary] {
            let mut host = authored_mission();
            host.settings = settings::Settings::with_mouse(extended, extended);
            let world = host.simulation.world();
            let yard = world.buildings().iter().find(|b| b.owner == House::Atreides && b.kind.id() == 8).unwrap().id;
            host.control.selection = Some(Selection::Building(yard));
            host.control.retained_building = Some(yard);
            if extended {
                host.renderer.view = View::new((960., 672.), 1., host.camera, world.map.region,
                    Mode::Extended(1.5), false, 2.5);
            }
            let idle = graphics::Frame::default();
            for _ in 0..8 { observe(&mut host, idle); }
            let frame = host.sprite_frames.published().unwrap();
            let icon = frame.pieces().iter().find(|item| item.id == DescriptorId::Ui(role)).unwrap();
            let mouse = if let Some(view) = host.renderer.view {
                let (x, y) = view.hud().place(role, icon.position);
                (x as f32 + 3., y as f32 + 3.)
            } else {
                (icon.position.0 as f32 * 3. + 3., icon.position.1 as f32 * 3. + 3.)
            };
            let hover = graphics::Frame { mouse, ..idle };
            let buttons: &'static [_] = if extended { &[MouseButton::Right] } else { &[MouseButton::Left] };
            observe(&mut host, hover);
            assert_eq!(graphics::white_pointer_tip(), Some(mouse));
            observe(&mut host, graphics::Frame { buttons, ..hover });
            if role == UiRole::Primary {
                assert_eq!(host.control.panel, Some(yard));
            } else {
                assert_eq!(host.control.panel, None);
                let order = host.simulation.world().building(yard).unwrap().construction.production.unwrap();
                observe(&mut host, hover);
                observe(&mut host, graphics::Frame { buttons, ..hover });
                let current = host.simulation.world().building(yard).unwrap().construction.production.unwrap();
                assert_eq!(order.product, current.product);
                assert!(current.remaining <= order.remaining);
            }
        }
    }
}

#[test]
fn unit_portrait_targets_the_unit_and_cursor_can_revert_to_stock() {
    use live::{cursor::PointerArt, projection::{DescriptorId, UiRole}};
    let mut assets = openburseg::authored_host_assets();
    let cell = openburseg::mission::Cell { x: 25, y: 32 };
    for scenario in assets.scenarios.values_mut() {
        let vehicle = scenario.records.iter_mut().find(|r| r.key == 0x0801).unwrap();
        vehicle.values[1] = 17;
        vehicle.values[3] = 32 * 64 + 25;
    }
    for terrain in &mut assets.world_rules.terrain {
        terrain.building_allowed = true;
    }
    let audio = HostAudio::without_device(&assets.audio.game, &assets.audio.tuning);
    let simulation = MissionSimulation::load_scenario(&assets, House::Atreides, 1, GameRandom::cold_start()).unwrap();
    let mut host = enter_directly(assets, simulation, audio);
    let unit = host.simulation.world().map.at(cell).unit.unwrap();
    host.control.selection = Some(Selection::Unit(unit));
    host.camera = Camera { x: 624, y: 752 };
    let idle = graphics::Frame { window: (320., 224.), mouse: (196., 160.), ..Default::default() };
    for _ in 0..8 { observe(&mut host, idle); }
    let frame = host.sprite_frames.published().unwrap();
    assert_eq!(frame.cursor_banks().unwrap().0[0], CursorImage::Art(PointerArt::Move));
    let icon = frame.pieces().iter().find(|item| item.id == DescriptorId::Ui(UiRole::Primary)).unwrap();
    let mouse = (icon.position.0 as f32 + 2., icon.position.1 as f32 + 2.);
    let mut menu = PauseMenu::open(&host.assets, &mut host.simulation, 0).unwrap();
    let before = settings::Preferences::capture(&menu, &host.simulation);
    menu.adaptive_cursor = false;
    host.settings.record(before, settings::Preferences::capture(&menu, &host.simulation));
    for _ in 0..8 { observe(&mut host, idle); }
    assert_eq!(host.sprite_frames.published().unwrap().cursor_banks().unwrap().0[0], CursorImage::Slot(5));
    observe(&mut host, graphics::Frame { mouse, buttons: &[MouseButton::Left], ..idle });
    assert_eq!(host.simulation.world().clicked_cell(), cell);
    assert!(host.simulation.world().unit(unit).unwrap().combat.effect.armed());
}
