use super::{radar::radar_descriptors, *};
use crate::{
    mission::House,
    presentation::live::{
        navigation::Navigation,
        projection::SpriteTimeline,
        render::{battlefield_with_navigation_observed, observe_battlefield, Painter},
        Raster,
    },
    world::control::Selection,
};

fn fixture() -> (GameAssets, World) {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    (assets, world)
}

#[test]
fn projection_omits_body_cursor_and_effect_frames_missing_from_the_current_bank() {
    use crate::presentation::live::cursor::{CursorPublication, CursorRequest};
    use crate::world::scripts::GameRandom;

    let (mut assets, mut world) = fixture();
    let camera = Camera::new(&world);
    let control = Control::default();
    let pointer = (155, 94);
    let slot = 200u16;
    assets.battlefield.animations.sprite_clips[1].frames[0].id = slot;
    let position = Position::center(Cell { x: 28, y: 28 });
    world
        .impact(
            &assets,
            1,
            position,
            0,
            None,
            &mut GameRandom::new([57, 90, 165]),
        )
        .unwrap();
    let effect = world.map.sprite_animations()[0];
    let id = DescriptorId::Effect(effect.id, effect.frame_index);
    let contains_effect = |assets: &GameAssets| {
        mission_descriptors(
            assets, &world, camera, &control, pointer, 0, None, None, false, false, None,
        )
        .iter()
        .any(|descriptor| descriptor.id == id)
    };
    assert!(contains_effect(&assets));

    assets.battlefield.sprites.slots[usize::from(slot)].frame = None;
    assert!(!contains_effect(&assets));

    let mut actor = world.units()[0].clone();
    actor.sprite.image = FieldImage::Slot(slot);
    let mut out = Vec::new();
    unit_descriptors(
        &assets,
        &actor,
        actor.position(),
        camera,
        world.map.shared_sprite_images(),
        &mut out,
    );
    assert!(out.is_empty());

    assets.battlefield.sprites.slots.truncate(usize::from(slot));
    assert!(!contains_effect(&assets));
    assets.battlefield.sprites.slots[0].frame = None;
    assets.battlefield.sprites.slots[6].frame = None;
    let mut cursor = Vec::new();
    retained_cursor_descriptors(
        &assets,
        &world,
        &control,
        camera,
        pointer,
        None,
        CursorRequest::default(),
        CursorPublication::default(),
        false,
        &mut cursor,
    );
    assert!(cursor.is_empty());
}

#[test]
fn stateless_cursor_projection_preserves_the_pointer_when_a_selection_has_no_position() {
    use crate::{
        mission::{FieldKind, MissionDefinition, Reinforcement, Setup},
        world::UnitLocation,
    };

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, owner, 1).unwrap();
    mission.setup.push(Setup::Reinforcement(Reinforcement {
        slot: 12,
        owner,
        kind: FieldKind::from_id(10).unwrap(),
        location_code: 6,
        delay_passes: 7,
        repeat: false,
    }));
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let deployed = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let detached = world
        .reinforcements()
        .iter()
        .find(|item| item.slot == 12)
        .unwrap()
        .unit;
    assert_eq!(
        world.unit(detached).unwrap().location,
        UnitLocation::Reserve
    );
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let mut after_removal = world.clone();
    after_removal.release_unit(&assets, deployed).unwrap();
    after_removal.demolish_building(&assets, yard).unwrap();
    let camera = Camera::new(&world);
    let pointer = (151, 79);
    for (world, selection, primary, marker_position) in [
        (
            &world,
            Selection::Unit(deployed),
            5,
            world
                .unit(deployed)
                .unwrap()
                .position()
                .map(|pos| camera.screen(pos)),
        ),
        (&world, Selection::Unit(detached), 0, None),
        (&after_removal, Selection::Unit(deployed), 0, None),
        (&after_removal, Selection::Building(yard), 0, None),
    ] {
        let control = Control {
            selection: Some(selection),
            ..Control::default()
        };
        let mut pieces = Vec::new();
        cursor_descriptors(
            &assets,
            world,
            &control,
            camera,
            pointer,
            None,
            false,
            true,
            &mut pieces,
        );
        let [cursor, marker] = pieces.as_slice() else {
            panic!("expected the cursor and selection descriptors"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        assert_eq!(cursor.id, DescriptorId::Ui(UiRole::Cursor));
        assert_eq!(cursor.anchor, pointer);
        assert_eq!(
            Some(cursor.frame),
            assets.battlefield.sprites.slots[primary].frame.as_ref()
        );
        assert_eq!(marker.id, DescriptorId::Ui(UiRole::Selection));
        assert_eq!(marker.anchor, marker_position.unwrap_or(pointer));
        assert_eq!(marker.visible, marker_position.is_some());
    }
}

#[test]
fn returning_from_a_panel_keeps_the_building_marker_with_its_restored_graphic() {
    use crate::{
        mission::FieldKind,
        world::{
            construction::status::Marker,
            control::{product::ProductModal, Input, InputResult},
            scheduler::MissionSimulation,
            scripts::GameRandom,
        },
    };

    let (assets, mut world) = fixture();
    let origin = Cell { x: 27, y: 24 };
    let yard = world.map.at(origin).building.unwrap();
    let camera = Camera::new(&world);
    let viewport = camera.viewport();
    let mut random = GameRandom::new([29, 107, 213]);
    world.starport.frigate = world
        .spawn_transport(
            &assets,
            House::Atreides,
            FieldKind::from_id(26).unwrap(),
            None,
            viewport,
            &mut random,
        )
        .unwrap();
    assert!(world.starport.frigate.is_some());
    let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
    let mut control = Control::default();
    for result in [InputResult::Changed, InputResult::Panel] {
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
            Ok(result)
        );
    }
    let world = sim.world_mut().unwrap();
    world.show_building_indicator(&assets, yard, Marker::Ready(3));
    let (_, _, publication) = world.published_building_indicator(yard).unwrap();
    assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
    sim.suspend_panel_pass(&control, 1, viewport).unwrap();
    let positions = assets.live.product_positions();
    let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
    assert_eq!(
        sim.advance_product_panel(&assets, &mut control, &mut modal, 64, Some(0), viewport),
        Ok(InputResult::Changed)
    );
    sim.prepare_loaded_panel_reveal(&assets, &mut control);
    let world = sim.world();
    let sprite = world.restored_building_indicator_sprite(yard).unwrap();
    let (frame, graphic) = assets.battlefield.sprites.field_frame(sprite).unwrap();

    let mut markers = Vec::new();
    marker_descriptors(&assets, world, &Control::default(), camera, &mut markers);
    let resident = markers
        .iter()
        .find(|marker| marker.id == DescriptorId::BuildingMarker(yard, publication))
        .unwrap();
    assert_eq!(resident.frame, frame);
    assert_eq!(resident.graphic.as_deref(), graphic);
    assert_eq!(resident.palette, sprite.palette);
    assert_eq!(resident.flips, sprite.flips);
}

#[test]
fn crowded_projection_preserves_ui_priority_and_geometry_only_publication() {
    let (assets, mut world) = fixture();
    world.set_radar_enabled(true);
    let camera = Camera::new(&world);
    let control = Control::default();
    let cursor = (100, 80);
    let mut traces = Vec::new();
    for pixels in [false, true] {
        let mut descriptors = mission_descriptors(
            &assets, &world, camera, &control, cursor, 1000, None, None, pixels, pixels, None,
        );
        assert_eq!(
            descriptors
                .iter()
                .filter(|d| matches!(d.id, DescriptorId::Ui(_)))
                .count(),
            10
        );
        let frame = crate::test_fixtures::sprite_frame(1);
        // Render more descriptors than the original display admitted
        // while keeping the interface ahead of the effects.
        for i in 0..224 {
            descriptors.push(WorldDescriptor::new(
                DescriptorId::Effect(10000 + i, 0),
                &frame,
                None,
                (120, 80),
                i as i32,
                9,
                0,
                0,
                true,
                false,
            ));
        }
        let mut pass = SpritePass::default();
        let mut order = DescriptorOrder::default();
        let mut trace = Vec::new();
        project(&descriptors, &mut order, &mut pass, None, |d, p, xy| {
            trace.push((d.id, p, xy))
        });
        assert!(trace.len() > 80);
        let keys = descriptors
            .iter()
            .map(|d| (d.id, d.priority))
            .collect::<Vec<_>>();
        let admitted = order.reconcile(&keys);
        assert_eq!(admitted.len(), descriptors.len());
        assert!(admitted.contains(&DescriptorId::Effect(10223, 0)));
        let ui = trace
            .iter()
            .filter(|(id, _, _)| matches!(id, DescriptorId::Ui(_)))
            .count();
        assert_eq!(ui, 6);
        assert!(!trace
            .iter()
            .any(|(id, _, _)| *id == DescriptorId::Ui(UiRole::Notice)));
        assert_eq!(
            trace
                .iter()
                .take(ui)
                .filter(|(id, _, _)| matches!(id, DescriptorId::Ui(_)))
                .count(),
            ui
        );
        traces.push(trace);
    }
    assert_eq!(traces[0], traces[1]);
}

#[test]
fn native_visual_observation_is_independent_of_raster_frequency() {
    let (assets, world) = fixture();
    let camera = Camera::new(&world);
    let control = Control {
        selection: world.units().first().map(|u| Selection::Unit(u.id)),
        ..Default::default()
    };
    let mut logical = SpriteTimeline::default();
    let mut raster = SpriteTimeline::default();
    for tick in 0..24 {
        let nav = Navigation::new((100 + tick as i32, 80));
        observe_battlefield(
            &assets,
            &world,
            camera,
            &control,
            &nav,
            1000,
            &mut logical,
            tick,
        );
        let expected = battlefield_with_navigation_observed(
            &assets,
            &world,
            camera,
            &control,
            &nav,
            1000,
            Some((&mut raster, tick)),
        )
        .unwrap();
        assert_eq!(logical, raster);
        if tick % 5 == 4 || tick == 23 {
            let saved = logical.clone();
            let actual = battlefield_with_navigation_observed(
                &assets,
                &world,
                camera,
                &control,
                &nav,
                1000,
                Some((&mut logical, tick)),
            )
            .unwrap();
            assert_eq!(expected, actual);
            assert_eq!(logical, saved);
        }
    }
}

#[test]
fn animated_radar_requires_four_contiguous_aligned_quadrants() {
    let (assets, _) = fixture();
    let normal = assets.live.radar_descriptor(false);
    let mut missing = normal.clone();
    missing.pieces.pop();
    let mut misaligned = normal.clone();
    misaligned.pieces[3].x += 1;
    for frame in [missing, misaligned] {
        let error = super::radar::radar_animation_frame(&frame).unwrap_err();
        assert!(error.to_string().contains("radar quadrant geometry"));
    }
    let animated = super::radar::radar_animation_frame(normal).unwrap();
    let tile = animated.pieces[0].tile.id();
    assert!(animated.pieces.iter().all(|piece| piece.tile.id() == tile));
}

#[test]
fn native_visual_radar_quadrants_are_actual_sprite_pixels() {
    use crate::battlefield::color_rgb;
    let (mut assets, _) = fixture();
    let mut radar = crate::assets::MemoryAssets::default();
    for (path, data) in crate::world::radar::test_assets::radar_resources() {
        radar.insert(path, data).unwrap();
    }
    assets.radar = crate::world::radar::RadarAssets::load(&radar).unwrap();
    let mut transparent = 0;
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        world.set_radar_enabled(true);
        for animated in [false, true] {
            if animated {
                world.radar_active = false;
                world.houses[house.id()].technology |= 1 << 18;
                world.houses[house.id()].power_used = 0;
                world.houses[house.id()].power_produced = 100;
                assert!(world.update_radar());
            }
            assert_eq!(world.radar.animation_active(), animated);
            let mut p = Painter {
                assets: &assets,
                raster: Raster::new(320, 224),

                phases: [None; 2],
            };
            let mut descriptors = Vec::new();
            radar_descriptors(&assets, &world, true, &mut descriptors);
            p.paint_descriptors(
                &descriptors,
                &mut DescriptorOrder::default(),
                &mut SpritePass::default(),
                None,
            );
            let bank = if animated {
                assets.radar.palettes[house.id()]
            } else {
                2
            };
            for y in 0..64 {
                for x in 0..64 {
                    let n = world.radar.color(&assets.radar, house, x, y);
                    let rgb = if n == 0 {
                        transparent += 1;
                        [0, 0, 0]
                    } else {
                        color_rgb(
                            assets.battlefield.atlas.palette
                                [usize::from(bank) * 16 + usize::from(n)],
                        )
                    };
                    let tile = p
                        .raster
                        .picture
                        .as_ref()
                        .unwrap()
                        .sprites
                        .iter()
                        .find(|t| t.at == ((240 + x / 8 * 8) as i32, (144 + y / 8 * 8) as i32))
                        .unwrap();
                    let entry = crate::presentation::sample(
                        &tile.pixels,
                        crate::battlefield::TileRef(tile.tile.0 & !0x7ff),
                        x % 8,
                        y % 8,
                    )
                    .unwrap();
                    let actual = entry.map_or([0, 0, 0], |(_, i)| {
                        color_rgb(assets.battlefield.atlas.palette[i])
                    });
                    assert_eq!(
                        &actual, &rgb,
                        "house {house:?}, animated={animated}, {x}/{y}" // coverage-exclude: This diagnostic runs only when the test fails.
                    );
                }
            }
        }
    }
    assert!(transparent > 0);
}

mod cursor;
