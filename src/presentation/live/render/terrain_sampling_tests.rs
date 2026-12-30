use super::*;

#[test]
fn partial_viewport_keeps_edge_tiles_and_current_animation_banks() {
    let assets = crate::test_fixtures::mission_return_assets();
    let mut world = World::from_assets(&assets, crate::mission::House::Atreides, 1).unwrap();
    let origin = Camera::new(&world);
    let camera = Camera {
        x: (origin.x & !7) + 3,
        y: (origin.y & !7) + 5,
    };
    for elapsed in [1, 7, 12] {
        world.advance_visual_animations(&assets, elapsed);
        let terrain = TerrainSnapshot::capture(&assets, &world, camera);
        let picture = terrain.raster(&assets).unwrap().picture.unwrap();
        assert!(picture.covered.contains(&(-3, -5)));
        assert!(picture.covered.contains(&(317, 219)));
        for stamp in &picture.planes {
            assert_eq!(
                stamp.pixels,
                *terrain
                    .tile(&assets.battlefield.atlas, stamp.tile.id())
                    .unwrap()
            );
        }
    }
}
