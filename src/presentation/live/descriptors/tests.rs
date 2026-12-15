use super::{radar::radar_descriptors, *};
use crate::{
    mission::House,
    presentation::live::{
        navigation::Navigation,
        projection::{SpriteTimeline, PIECE_CAPACITY},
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
fn native_visual_shared_ui_budget_and_geometry_only_publication() {
    let (assets, mut world) = fixture();
    world.set_radar_enabled(true);
    let camera = Camera::new(&world);
    let control = Control::default();
    let cursor = (100, 80);
    let mut traces = Vec::new();
    for pixels in [false, true] {
        let mut descriptors = mission_descriptors(
            &assets, &world, camera, &control, cursor, 1000, None, None, pixels, None, None,
        );
        assert_eq!(
            descriptors
                .iter()
                .filter(|d| matches!(d.id, DescriptorId::Ui(_)))
                .count(),
            11
        );
        let frame = &assets.live.radar_cursor_frame;
        // Deliberately overcrowd the actual mission UI and field list.
        // The same source-order projection must stop at the shared limit.
        for i in 0..(MISSION_DESCRIPTOR_CAPACITY as u64 + 16) {
            descriptors.push(WorldDescriptor::new(
                DescriptorId::Effect(10000 + i, 0),
                frame,
                None,
                (120, 80),
                i as i32,
                9,
                0,
                0,
                true,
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
        assert_eq!(pass.emitted(), PIECE_CAPACITY);
        let keys = descriptors
            .iter()
            .map(|d| (d.id, d.priority))
            .collect::<Vec<_>>();
        let admitted = order.reconcile_bounded(&keys, MISSION_DESCRIPTOR_CAPACITY);
        assert_eq!(admitted.len(), MISSION_DESCRIPTOR_CAPACITY);
        assert!(!admitted.contains(&DescriptorId::Effect(
            10000 + MISSION_DESCRIPTOR_CAPACITY as u64,
            0
        )));
        let ui = trace
            .iter()
            .filter(|(id, _, _)| matches!(id, DescriptorId::Ui(_)))
            .count();
        assert!(ui >= 7 && ui < PIECE_CAPACITY);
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
fn native_visual_radar_quadrants_are_actual_sprite_pixels() {
    use crate::battlefield::color_rgb;
    let (assets, _) = fixture();
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        world.set_radar_enabled(true);
        let camera = Camera::new(&world);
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
                priority: vec![false; 320 * 224],
                phases: [None; 2],
            };
            let mut descriptors = Vec::new();
            radar_descriptors(&assets, &world, camera, (-1, -1), true, &mut descriptors);
            p.paint_descriptors(
                &descriptors,
                &mut DescriptorOrder::default(),
                &mut SpritePass::default(),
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
                        [0, 0, 0]
                    } else {
                        color_rgb(
                            assets.battlefield.atlas.palette
                                [usize::from(bank) * 16 + usize::from(n)],
                        )
                    };
                    let at = ((144 + y) * 320 + 240 + x) * 4;
                    assert_eq!(
                        &p.raster.rgba[at..at + 3],
                        &rgb,
                        "house {house:?}, animated={animated}, {x}/{y}"
                    );
                }
            }
        }
    }
}
