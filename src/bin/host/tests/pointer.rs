use super::*;
use live::cursor::CursorImage;
use openburseg::world::control::Selection;

fn mission_with_transparent_square() -> Host {
    let mut host = direct_mission();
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
fn fractional_fit_and_pointer_mapping_share_the_same_picture_bounds() {
    let fit = FrameView::from_window(1000.0, 720.0, 999.9, 709.9);
    assert_eq!((fit.left, fit.top, fit.scale), (0.0, 10.0, 3.125));
    assert_eq!(fit.mouse, Some((319, 223)));
    assert_eq!(FrameView::from_window(1000.0, 720.0, 500.0, 710.0).mouse, None);
    assert_eq!(FrameView::from_window(1000.0, 720.0, 500.0, 9.9).mouse, None);
    assert_eq!(FrameView::from_window(1.0, 1.0, 0.5, 0.5).mouse, Some((160, 112)));
    assert_eq!(FrameView::from_window(0.0, 0.0, 0.0, 0.0).mouse, None);
}
