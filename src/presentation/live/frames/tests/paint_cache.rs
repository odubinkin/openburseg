use super::*;

#[test]
fn paints_once_per_publication_and_recovers_an_overwritten_texture() {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let control = Control::default();
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 1000, 0);

    let mut paint = BattlefieldPaint::default();
    let original = frames.raster(&assets).unwrap();
    assert!(paint.update(&assets, &frames, false).unwrap().as_ref() == Some(&original));
    for _ in 0..9 {
        assert!(paint.update(&assets, &frames, true).unwrap().is_none());
    }

    let shifted = Camera {
        x: camera.x + 32,
        y: camera.y,
    };
    frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, shifted, &control, &nav, 1234, 1);
    let updated = frames.raster(&assets).unwrap();
    assert!(updated != original, "moving the camera changes the raster");
    assert!(paint.update(&assets, &frames, true).unwrap().as_ref() == Some(&updated));
    assert!(paint.update(&assets, &frames, true).unwrap().is_none());
    assert!(paint.update(&assets, &frames, false).unwrap().as_ref() == Some(&updated));
}
