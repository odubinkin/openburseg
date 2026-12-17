use super::*;

#[test]
fn retained_radar_depends_on_camera_and_survives_every_fade_step() {
    use crate::presentation::{palette::blacken, retained};
    let assets = crate::test_fixtures::mission_return_assets();
    for region in [
        crate::mission::Region::Full,
        crate::mission::Region::Centered,
    ] {
        let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        world.map.region = region;
        world.set_radar_enabled(true);
        let camera = Camera { x: 700, y: 720 };
        let seed = |world: &World, cam, point| {
            let mut frames = MissionFrames::default();
            frames.seed_battlefield(
                &assets,
                world,
                cam,
                &Control::default(),
                &Navigation::new(point),
                550,
                1,
            );
            frames
        };
        let a = seed(&world, camera, (53, 99));
        let b = seed(&world, camera, (278, 166));
        let panned = seed(
            &world,
            Camera {
                x: camera.x + 32,
                y: camera.y + 32,
            },
            (53, 99),
        );
        let a_frame = a.published().unwrap();
        assert!(a_frame.radar_visible());
        assert_eq!(
            a_frame.radar_outline(),
            b.published().unwrap().radar_outline()
        );
        assert_ne!(
            a_frame.radar_outline(),
            panned.published().unwrap().radar_outline()
        );

        let cpu = b.raster(&assets).unwrap();
        let old = retained::select(true);
        let picture = b.scene(0).unwrap().picture(&assets).unwrap();
        retained::select(old);
        assert!(picture.picture.as_ref().unwrap().radar.is_some());
        for step in 0..=7 {
            let recovered = blacken(picture.clone(), step).recover();
            let expected = blacken(cpu.clone(), step);
            assert!(
                recovered.rgba == expected.rgba,
                "radar recovery at fade {step}"
            );
        }
        world.set_radar_enabled(false);
        assert!(seed(&world, camera, (53, 99))
            .published()
            .unwrap()
            .radar_outline()
            .is_none());
    }
}
