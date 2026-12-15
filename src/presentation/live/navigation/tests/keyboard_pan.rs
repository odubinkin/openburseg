use super::*;

#[test]
fn keyboard_pans_the_absolute_camera_in_each_supported_direction() {
    let origin = Camera { x: 700, y: 700 };
    for (mask, delta) in [
        (1, (0, -7)),
        (2, (0, 7)),
        (4, (-7, 0)),
        (5, (-7, -7)),
        (6, (-7, 7)),
        (8, (7, 0)),
        (9, (7, -7)),
        (10, (7, 7)),
        (3, (0, 0)),
        (12, (0, 0)),
    ] {
        let mut camera = origin;
        let mut navigation = Navigation::new((160, 112));
        navigation.mouse(Some((160, 112)), false);
        let observation =
            navigation.step(&mut camera, Region::Full, CursorMode::Ordinary, 0, mask, 0);
        assert!(!navigation.relative());
        assert_eq!(navigation.point(), (160, 112));
        assert_eq!(observation.scroll, delta);
        assert_eq!(
            camera,
            Camera {
                x: origin.x + delta.0,
                y: origin.y + delta.1
            }
        );
    }
}
