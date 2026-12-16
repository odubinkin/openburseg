use super::*;
use openburseg::world::control::Selection;

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn pointer_leave_retains_hover_and_edge_scroll_until_reentry() {
    let mut host = direct_mission();
    let frame = graphics::Frame {
        window: (1000.0, 720.0),
        mouse: (970.0, 300.0),
        ..Default::default()
    };
    let starting_x = host.camera.x;
    observe(&mut host, frame);
    let edge = host.navigation.point();
    assert_eq!(edge, (316, 92));
    assert!(host.camera.x > starting_x);
    assert!(graphics::mouse_visible());

    for x in [990.0, 1010.0] {
        let before = host.camera.x;
        observe(
            &mut host,
            graphics::Frame {
                mouse: (x, 300.0),
                ..frame
            },
        );
        assert_eq!(host.navigation.point(), edge);
        assert!(host.camera.x > before);
        assert!(graphics::mouse_visible());
    }

    let before = host.camera.x;
    observe(
        &mut host,
        graphics::Frame {
            mouse: (500.0, 300.0),
            ..frame
        },
    );
    assert_eq!(host.navigation.point(), (160, 92));
    assert_eq!(host.camera.x, before);
}

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn system_pointer_gives_way_to_the_target_cursor_inside_the_picture() {
    let mut host = direct_mission();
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
    assert!(graphics::mouse_visible());

    host.control.selection = Some(Selection::Unit(unit));
    for _ in 0..12 {
        observe(&mut host, inside);
    }
    assert!(!graphics::mouse_visible());

    observe(
        &mut host,
        graphics::Frame {
            mouse: (-1.0, 330.0),
            ..inside
        },
    );
    assert!(graphics::mouse_visible());
    assert_eq!(host.navigation.point(), (140, 110));
    observe(&mut host, inside);
    assert!(!graphics::mouse_visible());
}
