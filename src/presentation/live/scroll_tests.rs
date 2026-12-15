use super::{
    camera::{screen_cursor, Camera, ScrollPolicy},
    descriptors::radar::radar_descriptors,
    projection::{DescriptorOrder, SpritePass},
    render::Painter,
    *,
};

#[test]
fn absolute_mouse_reaches_every_pixel_and_rejects_letterbox() {
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            assert_eq!(screen_cursor(x, y), Some((x, y)));
        }
    }
    for (x, y) in [(-1, 112), (320, 112), (160, -1), (160, 224)] {
        assert_eq!(screen_cursor(x, y), None);
        assert_eq!(ScrollPolicy::delta(Some((x, y)), (0, 0)), (0, 0));
    }
    assert_eq!(ScrollPolicy::delta(None, (0, 0)), (0, 0));
}

#[test]
fn radar_cursor_tracks_full_and_half_cell_world_pixels() {
    let full = Camera { x: 32, y: 32 };
    assert_eq!(full.radar_cursor(Region::Full, (0, 0)), Some((240, 144)));
    assert_eq!(full.radar_cursor(Region::Full, (31, 31)), Some((240, 144)));
    assert_eq!(full.radar_cursor(Region::Full, (32, 32)), Some((241, 145)));
    let compact = Camera { x: 512, y: 512 };
    assert_eq!(
        compact.radar_cursor(Region::Centered, (15, 15)),
        Some((240, 144))
    );
    assert_eq!(
        compact.radar_cursor(Region::Centered, (16, 16)),
        Some((241, 145))
    );
    assert_eq!(
        compact.radar_cursor(Region::Centered, (32, 32)),
        Some((242, 146))
    );
    let scrolled = Camera { x: 513, y: 527 };
    assert_eq!(
        scrolled.radar_cursor(Region::Centered, (15, 1)),
        Some((241, 145))
    );
    assert_eq!(compact.radar_cursor(Region::Centered, (-1, 0)), None);
    assert_eq!(compact.radar_cursor(Region::Centered, (320, 0)), None);
}

#[test]
fn radar_cursor_raster_keeps_original_sprite_palette_and_visibility() {
    use crate::mission::House;
    let assets = crate::test_fixtures::assets();
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        for region in [Region::Full, Region::Centered] {
            world.map.region = region;
            let min = if region == Region::Full { 32 } else { 512 };
            let camera = Camera { x: min, y: min };
            let pointer = (176, 176);
            let draw = |w: &World, cursor: Point| {
                let mut p = Painter {
                    assets: &assets,
                    raster: Raster::new(WIDTH as u16, HEIGHT as u16),
                    priority: vec![false; WIDTH * HEIGHT],
                    phases: [None; 2],
                };
                let mut descriptors = Vec::new();
                radar_descriptors(&assets, w, camera, cursor, true, &mut descriptors);
                p.paint_descriptors(
                    &descriptors,
                    &mut DescriptorOrder::default(),
                    &mut SpritePass::default(),
                );
                p.raster
            };
            world.set_radar_enabled(true);
            let baseline = draw(&world, (-1, -1));
            let raster = draw(&world, pointer);
            let (cx, cy) = camera.radar_cursor(region, pointer).unwrap();
            let mut expected = baseline.clone();
            let source = &assets.live.radar_cursor;
            // 6A82C: fixed palette two, x/y offset -3, no flips.
            for y in 0..8 {
                for x in 0..8 {
                    let packed = source[y * 4 + x / 2];
                    let index = if x % 2 == 0 { packed >> 4 } else { packed & 15 };
                    if index != 0 {
                        expected.put(
                            (cx - 3 + x as i32) as usize,
                            (cy - 3 + y as i32) as usize,
                            color_rgb(assets.battlefield.atlas.palette[32 + usize::from(index)]),
                        );
                    }
                }
            }
            assert_eq!(raster, expected);
            assert_ne!(raster, baseline);
            world.set_radar_enabled(false);
            assert_eq!(
                draw(&world, pointer),
                Raster::new(WIDTH as u16, HEIGHT as u16)
            );
        }
    }
}

#[test]
fn mouse_scroll_has_symmetric_progressive_edges_and_diagonals() {
    let scroll = |x, y| ScrollPolicy::delta(screen_cursor(x, y), (0, 0));
    assert_eq!(scroll(24, 24), (0, 0));
    assert_eq!(scroll(295, 199), (0, 0));
    assert_eq!(scroll(23, 112), (-1, 0));
    assert_eq!(scroll(296, 112), (1, 0));
    assert_eq!(scroll(160, 23), (0, -1));
    assert_eq!(scroll(160, 200), (0, 1));
    assert_eq!(scroll(0, 0), (-7, -7));
    assert_eq!(scroll(319, 0), (7, -7));
    assert_eq!(scroll(0, 223), (-7, 7));
    assert_eq!(scroll(319, 223), (7, 7));
    let mut previous = 0;
    for depth in 1..=24 {
        let x = 24 - depth;
        let speed = -scroll(x, 112).0;
        assert!(speed >= previous && speed <= 7);
        assert_eq!(scroll(319 - x, 112).0, speed);
        assert_eq!(scroll(160, x).1, -speed);
        assert_eq!(scroll(160, 223 - x).1, speed);
        previous = speed;
    }
    assert_eq!(previous, 7);
}

#[test]
fn keyboard_precedes_mouse_on_each_axis_without_stacking_speed() {
    assert_eq!(ScrollPolicy::delta(Some((0, 223)), (7, 0)), (7, 7));
    assert_eq!(ScrollPolicy::delta(Some((319, 0)), (0, 7)), (7, 7));
    assert_eq!(ScrollPolicy::delta(Some((319, 223)), (7, 7)), (7, 7));
    assert_eq!(ScrollPolicy::delta(None, (-7, 7)), (-7, 7));
    assert_eq!(ScrollPolicy::delta(Some((160, 112)), (0, -7)), (0, -7));
}

#[test]
fn edge_scroll_clamps_camera_not_pointer_and_maps_visible_edge_cells() {
    for (region, min, max) in [(Region::Full, 32, 2016), (Region::Centered, 512, 1536)] {
        let mut camera = Camera { x: min, y: min };
        let top_left = screen_cursor(0, 0).unwrap();
        let (dx, dy) = ScrollPolicy::delta(Some(top_left), (0, 0));
        camera.pan(region, dx, dy);
        assert_eq!(camera, Camera { x: min, y: min });
        assert_eq!(
            camera.cell(top_left.0, top_left.1),
            Cell::new((min / 32) as u8, (min / 32) as u8).ok()
        );

        let bottom_right = screen_cursor(319, 223).unwrap();
        let (dx, dy) = ScrollPolicy::delta(Some(bottom_right), (0, 0));
        let before = camera.cell(bottom_right.0, bottom_right.1);
        camera.pan(region, dx, dy);
        assert_eq!(
            camera,
            Camera {
                x: min + 7,
                y: min + 7
            }
        );
        assert_ne!(camera.cell(bottom_right.0, bottom_right.1), before);
        for _ in 0..300 {
            camera.pan(region, dx, dy);
        }
        assert_eq!(
            camera,
            Camera {
                x: max - WIDTH as i32,
                y: max - HEIGHT as i32
            }
        );
        let last = (max / 32 - 1) as u8;
        assert_eq!(
            camera.cell(bottom_right.0, bottom_right.1),
            Cell::new(last, last).ok()
        );
        assert_eq!(bottom_right, (319, 223));
        assert_eq!(camera.cell(320, 223), None);
        assert_eq!(camera.cell(319, 224), None);
    }
}
