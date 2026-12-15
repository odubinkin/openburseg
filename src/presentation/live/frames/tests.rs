use super::*;
use crate::mission::House;

#[test]
fn native_radar_frame_publication_retains_geometry_across_image_changes() {
    use crate::test_fixtures::{radar_pixel, RADAR_OFF, RADAR_ON};

    let assets = crate::test_fixtures::assets();
    let mut observations = 0;
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        world.set_radar_enabled(true);
        let camera = Camera::new(&world);
        let nav = Navigation::new(camera.initial_cursor(&world));
        let control = Control::default();
        let mut frames = MissionFrames::default();
        let mut tick = 0;
        frames.seed_battlefield(&assets, &world, camera, &control, &nav, 1000, tick);
        let radar_id = DescriptorId::Ui(UiRole::Radar);
        let bank = |frame: &SpriteFrameSnapshot| {
            frame
                .pieces()
                .iter()
                .find(|p| p.id == radar_id)
                .unwrap()
                .private_graphic()
                .unwrap()
                .bytes
                .clone()
        };
        let geometry = |frame: &SpriteFrameSnapshot| {
            frame
                .pieces()
                .iter()
                .filter(|p| p.id == radar_id)
                .map(|p| (p.piece, p.position))
                .collect::<Vec<_>>()
        };
        let initial = bank(frames.prepared().unwrap());
        let mut expected = initial.clone();
        for (ready, sequence) in [(true, RADAR_ON), (false, RADAR_OFF)] {
            world.houses[house.id()].technology |= 1 << 18;
            world.houses[house.id()].power_used = 10;
            world.houses[house.id()].power_produced = if ready { 10 } else { 9 };
            assert!(world.update_radar());
            if !ready {
                expected.clone_from(&initial);
            }
            let mut elapsed = 1;
            for (duration, image) in sequence {
                for (at, byte) in expected[..512].iter_mut().enumerate() {
                    let x = (at / 128) * 8 + (at % 4) * 2;
                    let y = (at / 32 % 4) * 8 + (at % 32) / 4;
                    *byte = radar_pixel(image, x, y) << 4 | radar_pixel(image, x + 1, y);
                }
                let before = frames.prepared().unwrap().clone();
                let old_published = frames.published().unwrap().clone();
                world.advance_radar(&assets.radar, elapsed);
                assert!(world.radar.animation_active());
                assert_eq!(frames.published(), Some(&old_published));
                frames.publish_battlefield(&assets, &world, 1000);
                assert_eq!(frames.prepared(), Some(&before));
                assert_eq!(geometry(frames.published().unwrap()), geometry(&before));
                assert_eq!(bank(frames.published().unwrap()), expected);
                tick += 1;
                frames.prepare(
                    &assets,
                    &world,
                    camera,
                    &control,
                    nav.point(),
                    1000,
                    None,
                    nav.relative_grid(),
                    tick,
                    tick.wrapping_sub(1),
                    None,
                );
                let published = frames.published().unwrap().clone();
                assert_eq!(bank(frames.prepared().unwrap()), expected);
                assert_eq!(frames.published(), Some(&published));
                elapsed = duration.max(1);
                observations += 1;
            }
            // Stream completion starts the first ordinary row while
            // the already prepared list still has mirrored geometry.
            let before = frames.prepared().unwrap().clone();
            world.advance_radar(&assets.radar, elapsed);
            assert!(!world.radar.animation_active());
            frames.publish_battlefield(&assets, &world, 1000);
            assert_eq!(geometry(frames.published().unwrap()), geometry(&before));
            let raw = bank(frames.published().unwrap());
            // Only row zero was refreshed in each top quadrant.
            for y in 0..64 {
                for x in (0..64).step_by(2) {
                    let q = (y / 32) * 2 + x / 32;
                    let tile = q * 16 + (x % 32) / 8 * 4 + (y % 32) / 8;
                    let at = tile * 32 + y % 8 * 4 + x % 8 / 2;
                    let pixel = world.radar.color(&assets.radar, house, x, y) << 4
                        | world.radar.color(&assets.radar, house, x + 1, y);
                    assert_eq!(raw[at], pixel);
                }
            }
            tick += 1;
            frames.prepare(
                &assets,
                &world,
                camera,
                &control,
                nav.point(),
                1000,
                None,
                nav.relative_grid(),
                tick,
                tick.wrapping_sub(1),
                None,
            );
            assert_ne!(geometry(&before), geometry(frames.prepared().unwrap()));
        }
    }
    assert_eq!(observations, 3 * (RADAR_ON.len() + RADAR_OFF.len()));
}

#[test]
fn native_cursor_frame_publication_uses_independent_image_observations() {
    use super::super::cursor::CursorImage;
    use crate::world::control::Selection;
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let none = Control::default();
    let selected = Control {
        selection: Some(Selection::Unit(
            world
                .units()
                .iter()
                .find(|u| u.owner == House::Atreides && u.kind.id() != 6 && u.position().is_some())
                .unwrap()
                .id,
        )),
        ..Default::default()
    };
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &none, &nav, 1000, 0);
    let original = frames.published().unwrap().clone();
    frames.refresh_cursor(&assets, &world, camera, &selected, &nav);
    assert_eq!(
        frames.cursor_state().pending(0),
        Some((CursorImage::Slot(5), false))
    );
    assert_eq!(frames.published(), Some(&original));
    frames.publish_battlefield(&assets, &world, 1000);
    assert_eq!(
        frames.cursor_state().pending(0),
        Some((CursorImage::Slot(5), true))
    );
    assert_eq!(frames.published(), Some(&original));
    frames.prepare(
        &assets,
        &world,
        camera,
        &selected,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        1,
        0,
        None,
    );
    let prepared = frames.prepared().unwrap().clone();
    assert_eq!(prepared.cursor_banks(), original.cursor_banks());
    let raster_before = frames.raster(&assets).unwrap();
    assert_eq!(frames.raster(&assets).unwrap(), raster_before);
    frames.publish_battlefield(&assets, &world, 1000);
    assert!(frames.cursor_state().pending(0).is_none());
    let published = frames.published().unwrap().clone();
    assert_eq!(published.pieces(), prepared.pieces());
    assert_eq!(published.cursor_banks().unwrap().0[0], CursorImage::Slot(5));
    assert_ne!(published.cursor_banks(), prepared.cursor_banks());
    frames.refresh_cursor(&assets, &world, camera, &none, &nav);
    assert_eq!(frames.published(), Some(&published));
    frames.prepare_ceremony(&assets, &world, camera, 1000, None, 2);
    assert!(!frames.cursor_state().visible(0) && !frames.cursor_state().visible(1));
    frames.publish_prepared(&assets, &world, 1000);
    assert_eq!(
        frames.cursor_state().pending(0),
        Some((CursorImage::Slot(0), false))
    );
}

#[test]
fn native_frame_publication_retains_input_tail_hud() {
    use crate::world::control::Selection;
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let none = Control::default();
    let mut selected = Control::default();
    selected.selection = Some(Selection::Building(
        world
            .buildings()
            .iter()
            .find(|b| b.owner == House::Atreides)
            .unwrap()
            .id,
    ));
    let mut frames = MissionFrames::default();
    let has_primary = |f: &SpriteFrameSnapshot| {
        f.pieces()
            .iter()
            .any(|p| p.id == DescriptorId::Ui(UiRole::Primary))
    };
    frames.seed_battlefield(&assets, &world, camera, &none, &nav, 1000, 0);
    frames.prepare(
        &assets,
        &world,
        camera,
        &selected,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        1,
        0,
        None,
    );
    assert!(!has_primary(frames.prepared().unwrap()));
    frames.refresh_hud(&assets, &world, &selected);
    assert!(frames.history().hud_history().unwrap().portrait(false).1);
    assert!(!has_primary(frames.prepared().unwrap()));
    frames.publish_prepared(&assets, &world, 1000);
    frames.prepare(
        &assets,
        &world,
        camera,
        &none,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        2,
        1,
        None,
    );
    assert!(has_primary(frames.prepared().unwrap()));
    assert!(!has_primary(frames.published().unwrap()));
    frames.refresh_hud(&assets, &world, &none);
    frames.publish_prepared(&assets, &world, 1000);
    frames.prepare(
        &assets,
        &world,
        camera,
        &none,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        3,
        2,
        None,
    );
    assert!(!has_primary(frames.prepared().unwrap()));
    assert!(has_primary(frames.published().unwrap()));
}

#[test]
fn native_frame_publication_retains_prior_camera_pieces_and_private_graphics() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let ctl = Control::default();
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &ctl, &nav, 1000, 0);
    let previous = frames.published().unwrap().clone();
    let initial_raster = frames.raster(&assets).unwrap();
    let direct = super::super::render::battlefield_with_navigation_observed(
        &assets,
        &world,
        camera,
        &ctl,
        &nav,
        1000,
        Some((&mut SpriteTimeline::default(), 0)),
    )
    .unwrap();
    let first_difference = initial_raster.rgba.chunks_exact(4).zip(direct.rgba.chunks_exact(4))
        .position(|(a, b)| a != b);
    assert_eq!(first_difference, None, "the initial publication differs from direct rendering");
    let original_surface = frames.published_terrain().unwrap().clone();
    let original_background = original_surface.raster(&assets).unwrap();
    let mut changed_cells = 0;
    for y in camera.y / 32..=(camera.y + HEIGHT as i32 - 1) / 32 {
        for x in camera.x / 32..=(camera.x + WIDTH as i32 - 1) / 32 {
            let cell = Cell {
                x: x as u8,
                y: y as u8,
            };
            if world.map.active(cell)
                && world.map.at(cell).building.is_none()
                && world.map.at(cell).unit.is_none()
            {
                changed_cells += usize::from(world.map.change_spice(&assets, cell, 1));
            }
        }
    }
    assert!(changed_cells > 0);
    world.hide_shroud = true;
    assert_eq!(frames.published_terrain(), Some(&original_surface));
    assert_eq!(frames.raster(&assets).unwrap(), initial_raster);
    assert_ne!(
        TerrainSnapshot::capture(&world, camera)
            .raster(&assets)
            .unwrap(),
        original_background
    );
    let actor = previous
        .pieces
        .iter()
        .find_map(|p| match p.id {
            DescriptorId::UnitBody(id) => Some(id),
            _ => None,
        })
        .expect("visible stock field");
    let credit = |snapshot: &SpriteFrameSnapshot| {
        snapshot
            .pieces
            .iter()
            .find(|p| p.id == DescriptorId::Ui(UiRole::Credits))
            .unwrap()
            .graphic
            .clone()
    };
    let original_credit = credit(&previous);
    world.release_unit(&assets, actor).unwrap();
    let mut next_camera = camera;
    next_camera.pan(world.map.region, 7, 7);
    let next_nav = Navigation::new((100, 80));
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        1777,
        None,
        next_nav.relative_grid(),
        1,
        0,
        None,
    );
    let prepared = frames.prepared().unwrap().clone();
    assert_eq!(prepared.tick, 1);
    assert_eq!(prepared.camera, next_camera);
    assert_ne!(prepared.camera, previous.camera);
    assert!(!prepared
        .pieces
        .iter()
        .any(|p| p.id == DescriptorId::UnitBody(actor)));
    assert!(previous
        .pieces
        .iter()
        .any(|p| p.id == DescriptorId::UnitBody(actor)));
    assert_ne!(credit(&prepared), original_credit);
    assert_eq!(frames.published(), Some(&previous));
    let stable = frames.clone();
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        9999,
        None,
        next_nav.relative_grid(),
        1,
        0,
        None,
    );
    assert_eq!(
        frames, stable,
        "a duplicate observation cannot replace prepared state"
    );
    let a = frames.raster(&assets).unwrap();
    assert_eq!(
        a,
        previous
            .raster(&assets, frames.published_terrain().unwrap())
            .unwrap()
    );
    assert_eq!(a, frames.raster(&assets).unwrap());
    assert_eq!(a, initial_raster);
    assert_eq!(frames, stable);
    frames.publish_prepared(&assets, &world, 1777);
    assert_eq!(frames.published(), Some(&prepared));
    assert_eq!(
        frames.published_terrain(),
        Some(&TerrainSnapshot::capture(&world, next_camera))
    );
    // Two more callbacks with no raster in between must not skip the
    // old-list publication or consume a pulse on repaint.
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        2000,
        None,
        next_nav.relative_grid(),
        2,
        1,
        None,
    );
    let second = frames.prepared().unwrap().clone();
    frames.publish_prepared(&assets, &world, 2000);
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        3000,
        None,
        next_nav.relative_grid(),
        3,
        2,
        None,
    );
    assert_eq!(frames.published(), Some(&second));
    assert_eq!(frames.prepared().unwrap().tick, 3);
    frames.resume_after_modal();
    assert!(frames.published().is_none() && frames.prepared().is_none());
    frames.seed_battlefield(&assets, &world, camera, &ctl, &nav, 4000, 8);
    assert_eq!(frames.published(), frames.prepared());
    assert_eq!(frames.published().unwrap().tick, 8);
}
