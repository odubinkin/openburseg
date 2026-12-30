use super::*;

#[test]
fn pinned_publications_keep_identity_until_replacement() {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let control = Control::default();
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 1000, 0);

    let original = frames.scene(1).unwrap();
    assert!(original.same(&frames.scene(1).unwrap()));
    assert!(!original.same(&frames.scene(2).unwrap()));
    let picture = original.picture(&assets).unwrap();

    let shifted = Camera {
        x: camera.x + 32,
        y: camera.y,
    };
    frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, shifted, &control, &nav, 1234, 1);
    assert!(!original.same(&frames.scene(1).unwrap()));
    assert!(picture != frames.raster(&assets).unwrap());
    assert!(picture == original.picture(&assets).unwrap());
}
