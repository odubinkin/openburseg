//! Authored construction previews shared by headless tests and the device audit.
use super::{
    camera::{screen_cursor, Camera, ScrollPolicy},
    descriptors::cursor_descriptors,
    projection::{DescriptorOrder, SpritePass},
    render::Painter,
    *,
};
use crate::{
    mission::{
        BuildingKind, House, MissionDefinition, Region, Setup, StructureMode, StructureSpawn,
    },
    world::{construction::Product, control::Selection, scripts::GameRandom},
};

/// Render actual cursor pieces on an isolated logical raster so HUD
/// changes cannot hide a missing or transparent footprint.
#[test]
fn native_gameplay_chain_placement_cursor_pixels() {
    placement_observations(|_, _, _, _| {});
}

/// Publish authored valid and invalid construction previews for both device audits.
///
/// - `visit` Inspect each publication twice per site, with different logical pointer positions.
pub fn placement_observations(
    mut visit: impl FnMut(&GameAssets, &MissionFrames, view::View, bool),
) {
    for region in [Region::Full, Region::Centered] {
        placement_region(region, &mut visit);
    }
}

/// Exercise the same authored footprint and return sequence in one map region.
/// - `region` Playable bounds for the fixture.
/// - `visit` Comparer for the pending placement cursor.
fn placement_region(
    region: Region,
    visit: &mut impl FnMut(&GameAssets, &MissionFrames, view::View, bool),
) {
    let mut assets = crate::test_fixtures::assets();
    let outline = |tile| {
        let mut frame = crate::test_fixtures::sprite_frame(tile);
        frame.source_header = 3;
        let piece = frame.pieces[0];
        frame.pieces = [(3, 3), (35, 3), (3, 35), (35, 35)]
            .into_iter()
            .map(|(x, y)| crate::battlefield::sprites::SpritePiece { x, y, ..piece })
            .collect();
        frame
    };
    assets.battlefield.sprites.slots[1].frame = Some(outline(1980));
    assets.battlefield.sprites.slots[2].frame = Some(outline(1981));
    assets.battlefield.sprites.placement_cursors = (0..16)
        .map(|score| outline(if score < 15 { 1980 } else { 1982 }))
        .collect();
    let concrete = assets.world_rules.concrete;
    assets.battlefield.classes[usize::from(concrete)] = 10;
    let h = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, h, 1).unwrap();
    if region == Region::Centered {
        let side = region.side();
        let margin = usize::from(region.margin());
        let cells = assets.battlefield.maps[0]
            .cells
            .chunks_exact(64)
            .skip(margin)
            .take(side)
            .flat_map(|row| row[margin..margin + side].iter().copied())
            .collect();
        assets
            .battlefield
            .maps
            .push(crate::battlefield::MapTemplate { side, cells });
        mission.region = region;
        mission.map_id = assets.battlefield.maps.len() as u8;
    }
    for x in 19..=26 {
        for y in 19..=23 {
            mission.setup.push(Setup::Structure(StructureSpawn {
                owner: h,
                kind: BuildingKind::from_id(0).unwrap(),
                cell: Cell { x, y },
                mode: StructureMode::Direct,
            }));
        }
    }
    let base = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let yard = base
        .buildings()
        .iter()
        .find(|b| b.owner == h && b.kind.id() == 8)
        .unwrap()
        .id;
    for k in [1, 9, 12, 11] {
        let mut w = base.clone();
        w.houses[h.id()].credits = 10000;
        let kind = BuildingKind::from_id(k).unwrap();
        let mut rng = GameRandom::new([0, 6, 0]);
        assert!(w
            .request_production(&assets, yard, Product::Structure(kind), &mut rng)
            .unwrap());
        let control = Control {
            selection: Some(Selection::Building(yard)),
            ..Default::default()
        };
        for _ in 0..500 {
            if control.ready_placement(&w).is_some() {
                break;
            }
            w.building_economy_tick(&assets, yard, &mut rng).unwrap();
        }
        assert_eq!(control.ready_placement(&w), Some((yard, kind)));
        if k == 1 {
            use super::cursor::{CursorRequest, CursorShape};

            let camera = Camera::new(&w);
            let site = Cell { x: 0, y: 0 };
            let score = w.placement(&assets, h, kind, site).score;
            assert!(score >= 0);
            let complete =
                CursorRequest::for_world(&assets, &w, &control, camera, (37, 37), Some(site));
            assert_eq!(
                complete.primary,
                CursorShape::Placement(score.min(15) as u8)
            );
            assert_eq!(complete.secondary, None);
            assert!(complete.grid_limit.is_some());

            let cursors = std::mem::take(&mut assets.battlefield.sprites.placement_cursors);
            let fallback =
                CursorRequest::for_world(&assets, &w, &control, camera, (37, 37), Some(site));
            assets.battlefield.sprites.placement_cursors = cursors;
            assert_eq!(fallback.selected, control.selection);
            assert_eq!(fallback.primary, CursorShape::Slot(0));
            assert_eq!(fallback.grid_limit, None);
            let outside = Camera { x: -64, y: -64 };
            let mut descriptors = Vec::new();
            assert_eq!(outside.placement_cell(&assets, &w, &control, (0, 0)), None);
            cursor_descriptors(
                &assets,
                &w,
                &control,
                outside,
                (0, 0),
                None,
                false,
                true,
                &mut descriptors,
            );
            assert_eq!(descriptors.len(), 2);
        }
        let shape = &assets.battlefield.animations.footprints
            [usize::from(assets.catalog.buildings[usize::from(k)].footprint_id)];
        let mut colors = Vec::new();
        for valid in [true, false] {
            let site = (17..43)
                .flat_map(|y| (17..43).map(move |x| Cell { x, y }))
                .find(|&c| w.placement(&assets, h, kind, c).valid == valid)
                .unwrap();
            // Keep the hit outside the Classic camera. Moving inside this cell
            // must not sample another footprint via the logical cursor.
            let origin = Camera {
                x: i32::from(site.x) * 32 + 64,
                y: i32::from(site.y) * 32 + 64,
            };
            let view = view::View::new(
                (1920., 1080.),
                1.,
                origin,
                w.map.region,
                view::Mode::Extended(2.),
                false,
                2.,
            )
            .unwrap();
            for (delta, point) in [(0.5, (37, 37)), (31.5, (69, 53))] {
                let mut navigation = navigation::Navigation::new(point);
                navigation.mouse(Some(point), false);
                let hit = view.cell(view.project((
                    f64::from(site.x) * 32. + delta,
                    f64::from(site.y) * 32. + delta,
                )));
                assert_eq!(hit, Some(site));
                let mut frames = frames::MissionFrames::default();
                frames.request_view(Some(super::view::ViewPreferences::for_extended(view)));
                frames.request_pointer(hit);
                assert_eq!(frames.pointer_cell(), Some(site));
                frames.seed_battlefield(&assets, &w, origin, &control, &navigation, 0, 1);
                let expected = cursor::CursorRequest::for_world(
                    &assets,
                    &w,
                    &control,
                    origin,
                    point,
                    Some(site),
                );
                assert_eq!(frames.cursor_state().geometry()[0], expected.primary);
                assert_eq!(frames.published().unwrap().placement, Some(site));
                visit(&assets, &frames, view, valid);
            }
            let camera = Camera {
                x: i32::from(site.x) * 32 - 25,
                y: i32::from(site.y) * 32 - 25,
            };
            let cursor = (37, 37);
            assert_eq!(
                camera.placement_cell(&assets, &w, &control, cursor),
                Some(site)
            );
            let mut painter = Painter {
                assets: &assets,
                raster: Raster::new(WIDTH as u16, HEIGHT as u16),
                phases: [None; 2],
            };
            let mut descriptors = Vec::new();
            cursor_descriptors(
                &assets,
                &w,
                &control,
                camera,
                cursor,
                None,
                false,
                true,
                &mut descriptors,
            );
            painter.paint_descriptors(
                &descriptors,
                &mut DescriptorOrder::default(),
                &mut SpritePass::default(),
                None,
            );
            let mut pixels = Vec::new();
            for &(dx, dy) in &shape.cells {
                let x0 = 25 + usize::from(dx) * 32;
                let y0 = 25 + usize::from(dy) * 32;
                let mut nonblack = 0;
                for tile in &painter.raster.picture.as_ref().unwrap().sprites {
                    if (x0..x0 + 32).contains(&(tile.at.0 as usize))
                        && (y0..y0 + 32).contains(&(tile.at.1 as usize))
                    {
                        nonblack += usize::from(tile.pixels.iter().any(|&ink| ink != 0));
                        pixels.push(tile.tile.palette());
                        pixels.extend_from_slice(&tile.pixels);
                    }
                }
                assert!(
                    nonblack > 0,
                    "invisible footprint cell {dx}/{dy}, type {k}, valid={valid}" // coverage-exclude: This diagnostic runs only when the test fails.
                );
            }
            colors.push(pixels);
            if k == 9 && !valid {
                use super::projection::{DescriptorId, UiRole};

                assert!(w.placement(&assets, h, kind, site).score < 0);
                let selector = usize::from(shape.placement_selectors[1]);
                assert_ne!(selector, 0);
                let art = assets.battlefield.sprites.slots[selector]
                    .frame
                    .take()
                    .unwrap();
                {
                    let mut descriptors = Vec::new();
                    cursor_descriptors(
                        &assets,
                        &w,
                        &control,
                        camera,
                        cursor,
                        None,
                        false,
                        true,
                        &mut descriptors,
                    );
                    let pointer = descriptors
                        .iter()
                        .find(|d| d.id == DescriptorId::Ui(UiRole::Cursor))
                        .unwrap();
                    let ordinary = assets.battlefield.sprites.slots[0]
                        .graphic
                        .as_ref()
                        .unwrap();
                    let graphic = pointer.graphic.as_deref().unwrap();
                    assert_eq!(graphic.first, 1980);
                    assert!(graphic.bytes == ordinary.bytes);
                }
                assets.battlefield.sprites.slots[selector].frame = Some(art);
            }
            // Host click and display must resolve exactly the same
            // clamped cell, even at the bottom-right screen edge.
            let mouse = screen_cursor(319, 223).unwrap();
            let (dx, dy) = ScrollPolicy::delta(Some(mouse), (0, 0));
            let mut scrolled = camera;
            scrolled.pan(w.map.region, dx, dy);
            for view in [camera, scrolled] {
                assert_eq!(
                    view.placement_cell(&assets, &w, &control, mouse),
                    view.cell(
                        i32::from(shape.placement_bounds[0]),
                        i32::from(shape.placement_bounds[1])
                    )
                );
            }
            assert_eq!(mouse, (319, 223));
        }
        assert_ne!(
            colors[0], colors[1],
            "valid and invalid cursor must differ for kind {k}" // coverage-exclude: This diagnostic runs only when the test fails.
        );
        // A real ready product is confirmed via the same navigation
        // command as the graphical host, not a synthetic click cell.
        use super::navigation::{Button, Navigation};
        use crate::world::{
            control::{Input, InputResult},
            scheduler::MissionSimulation,
        };
        let site = (17..43)
            .flat_map(|y| (17..43).map(move |x| Cell { x, y }))
            .find(|&c| w.placement(&assets, h, kind, c).valid)
            .unwrap();
        let mut camera = Camera {
            x: i32::from(site.x) * 32 - 128,
            y: i32::from(site.y) * 32 - 96,
        };
        camera.pan(w.map.region, 0, 0);
        let point = (
            i32::from(site.x) * 32 - camera.x,
            i32::from(site.y) * 32 - camera.y,
        );
        let mut nav = Navigation::new(point);
        let mode = nav.mode(&assets, &w, &control, camera);
        let observation = nav.step(&mut camera, w.map.region, mode, 8, 0, 64);
        assert_eq!(observation.action, Some(Button::A));
        assert_eq!(nav.relative_grid(), Some(site));
        let mut moving = nav;
        let mut scrolling = camera;
        for _ in 0..8 {
            moving.step(&mut scrolling, w.map.region, mode, 8, 0, 0);
        }
        let (px, py) = moving.point();
        let world_point = (scrolling.x + px, scrolling.y + py);
        assert_ne!(world_point.0.rem_euclid(32), 0);
        for (input, origin, expected) in [
            (
                nav,
                camera,
                (i32::from(site.x) * 32, i32::from(site.y) * 32),
            ),
            (moving, scrolling, world_point),
        ] {
            for (dx, dy) in [(0, 0), (5, 3), (-4, -2)] {
                let mut picture = origin;
                picture.pan(w.map.region, dx, dy);
                let display = input.for_render_camera(origin, picture);
                assert_eq!(display.relative_grid(), input.relative_grid());
                let mut seat = frames::MissionFrames::default().next_seat_frame(1);
                seat.seed_battlefield(&assets, &w, picture, &control, &display, 0, 1);
                assert_eq!(seat.published().unwrap().relative_cursor, Some(expected));
            }
        }
        let mut painter = Painter {
            assets: &assets,
            raster: Raster::new(WIDTH as u16, HEIGHT as u16),
            phases: [None; 2],
        };
        let mut descriptors = Vec::new();
        cursor_descriptors(
            &assets,
            &w,
            &control,
            camera,
            nav.point(),
            nav.relative_grid(),
            false,
            true,
            &mut descriptors,
        );
        painter.paint_descriptors(
            &descriptors,
            &mut DescriptorOrder::default(),
            &mut SpritePass::default(),
            None,
        );
        assert!(painter
            .raster
            .picture
            .unwrap()
            .sprites
            .iter()
            .any(|t| t.pixels.iter().any(|&ink| ink != 0)));
        assert_eq!(
            nav.command(observation.action, camera, &assets, &w, &control),
            Some(Input::A(site))
        );
        let mut sim = MissionSimulation::new(w, rng, 0, u64::MAX);
        let mut control = control;
        let before = nav.point();
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(site), camera.viewport())
                .unwrap(),
            InputResult::Changed
        );
        assert!(control.ready_placement(sim.world()).is_none());
        let mut frames = MissionFrames::default();
        frames.finish_placement(&assets, sim.world(), &mut nav);
        assert_eq!(frames.cursor_state().pending_offset(), (0, 0));
        assert_eq!(nav.point(), (before.0 + 16, before.1 + 16));
        let callback_cursor = frames.cursor_state();
        frames.refresh_cursor(&assets, sim.world(), camera, &control, &nav);
        assert_eq!(frames.cursor_state(), callback_cursor);
        assert!(frames
            .navigation_mode(&assets, sim.world(), &control, camera, &nav)
            .grid());
    }
}
