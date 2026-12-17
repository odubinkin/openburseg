use super::*;
use crate::{mission::House, presentation::sample};

fn pixel_reference(assets: &GameAssets, terrain: &TerrainSnapshot) -> (Raster, Vec<bool>) {
    let camera = terrain.camera;
    let mut raster = Raster::new(WIDTH as u16, HEIGHT as u16);
    let mut priority = vec![false; WIDTH * HEIGHT];
    let b = &assets.battlefield;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (wx, wy) = (camera.x as usize + x, camera.y as usize + y);
            let cell = Cell {
                x: (wx / 32) as u8,
                y: (wy / 32) as u8,
            };
            let i = (wy % 32 / 8) * 4 + wx % 32 / 8;
            let pattern = terrain.pattern(cell).unwrap();
            if !pattern.tile_is_painted(i) {
                continue;
            }
            let (ground, overlay) = (pattern.ground, pattern.overlay);
            let (ground, over) = b.cell_patterns(ground, overlay).unwrap();
            let animated_sample = |tile: TileRef| {
                let bytes = terrain
                    .tile(&b.atlas, tile.id())
                    .ok_or_else(|| bad("missing animated battlefield tile"))?;
                sample(bytes, TileRef(tile.0 & !0x7ff), wx % 8, wy % 8)
            };
            let overlay = pattern.overlay_tile(assets, i, over[i]);
            let a = match overlay.id() {
                // The Mercenary's direct marker reads the last radar
                // tile and the first tile of the periodic terrain bank.
                terrain::OWNER_MARKER_RADAR_TILE => {
                    let bytes = terrain.marker_radar().unwrap();
                    sample(bytes, TileRef(overlay.0 & !0x7ff), wx % 8, wy % 8).unwrap()
                }
                1785 if terrain.dust_image_absent() => None,
                _ => animated_sample(overlay).unwrap(),
            };
            let g = animated_sample(ground[i]).unwrap();
            raster.put(x, y, color_rgb(b.atlas.palette[top(a, g)]));
            priority[y * WIDTH + x] =
                a.is_some_and(|(high, _)| high) || g.is_some_and(|(high, _)| high);
        }
    }
    (raster, priority)
}

#[test]
fn tiled_sampling_matches_the_pixel_reference_at_partial_viewport_boundaries() {
    let assets = crate::test_fixtures::mission_return_assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let origin = Camera::new(&world);
    let camera = Camera {
        x: origin.x + 3,
        y: origin.y + 5,
    };
    for elapsed in [1, 7, 12] {
        world.advance_visual_animations(&assets, elapsed);
        let terrain = TerrainSnapshot::capture(&assets, &world, camera);
        let (raster, priority) = pixel_reference(&assets, &terrain);
        let actual = terrain_snapshot_projection(&assets, &terrain).unwrap();
        assert!(actual.raster == raster, "tile scan changed raster pixels");
        assert!(
            actual.priority == priority,
            "tile scan changed sprite priority"
        );
    }
}
