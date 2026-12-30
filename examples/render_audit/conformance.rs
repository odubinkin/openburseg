//! Targeted synthetic missions for the two playable map sizes.
#[path = "conformance/actors.rs"]
pub(super) mod actors;
use super::reference::{self, ClassicReadback};
use super::{battle::Battle, compare, device::Surface, parity, Readback, HEIGHT, WIDTH};
use macroquad::prelude::*;
use openburseg::{
    assets::{scenario_name, GameAssets},
    battlefield::{MapTemplate, TileRef, TILE_BYTES},
    mission::{Cell, House},
    presentation::live::{
        navigation::Navigation,
        projection::{DescriptorId, UiRole},
        scene::Scene,
        view::{Mode, View, ViewPreferences},
        Camera, MissionFrames,
    },
    world::{control::Control, geometry::Position, scripts::GameRandom, World},
};
use std::collections::{BTreeMap, BTreeSet};

/// Add a small authored map and fit the same mission setup inside it.
/// - `assets` Independently generated audit resources.
/// - `stages` Stages that should load the smaller map.
/// Returns a synthetic pack for the requested region changes.
pub(super) fn centered(mut assets: GameAssets, stages: &[u8]) -> GameAssets {
    // Authored assets already populate all 27 slots. Selector 2 addresses
    // the second template, not a template appended after the campaign.
    assets.battlefield.maps[1] = MapTemplate {
        side: 32,
        cells: assets.battlefield.maps[0]
            .cells
            .chunks_exact(64)
            .take(32)
            .flat_map(|row| row[..32].iter().copied())
            .collect(),
    };
    for &stage in stages {
        let key = scenario_name(House::Atreides.campaign_code().unwrap(), stage).unwrap();
        let scenario = assets.scenarios.get_mut(&key).unwrap();
        scenario.scalars[1] = 1;
        for record in &mut scenario.records {
            match record.key >> 8 {
                1 if record.key == 0x0153 => record.values[0] = 2,
                8 | 9 => {
                    let index = if record.key >> 8 == 8 { 3 } else { 4 };
                    let cell = &mut record.values[index];
                    let (x, y) = (*cell % 64, *cell / 64);
                    // Keep the foreground actors and move distant actors inside the small map.
                    *cell =
                        (if y >= 32 { y - 24 } else { y }) * 64 + if x >= 32 { x - 24 } else { x };
                }
                _ => {}
            }
        }
    }
    assets
}

/// Compare one changing scene before and after separate HUD composition.
/// - `n` Display observation.
/// - `assets` Authored fixture.
/// - `scene` Pinned publication.
/// - `classic` Fixed-layout device renderer.
/// - `wide` Extended device renderer.
/// - `target` Destination with the separate HUD.
/// - `view` Projection for this publication.
fn observe(
    n: u64,
    assets: &GameAssets,
    scene: &Scene,
    classic: &mut Battle,
    wide: &mut Battle,
    target: &Surface,
    view: View,
) {
    classic.render(assets, scene).unwrap();
    let baseline_frame = reference::picture(assets, scene, 0);
    let gpu = classic.color.target.texture.get_texture_data();
    compare(
        n,
        &baseline_frame.rgba,
        Readback {
            bytes: &gpu.bytes,
            stride: WIDTH * 4,
            bottom_up: false,
            bgra: false,
        },
    )
    .expect("first targeted Classic difference");
    assert!(scene.supports(view), "targeted world coverage at {n}");
    wide.configure(Some(view)).unwrap();
    wide.render(assets, scene).unwrap();
    let crop = view.capture();
    let expected = scene.world_reference_crop(assets, crop).unwrap();
    let color = wide.color.target.texture.get_texture_data();
    let (ground, sprites) = wide.audit_layers();
    parity::world(
        n,
        &expected,
        crop,
        &color.bytes,
        &ground.get_texture_data().bytes,
        &sprites.get_texture_data().bytes,
    )
    .expect("first targeted Extended world difference");
    let pointer = vec2(454., 321.);
    let expected = parity::composed(assets, scene, view, pointer, expected.raster, 0);
    let output = parity::draw(wide, target, pointer);
    parity::hud_pixels(n, &expected, &output.bytes, view.extent().0 as usize)
        .expect("first targeted HUD difference");
    if n == 4 || n == 33 {
        for _ in 0..2 {
            assert_eq!(classic.render(assets, scene).unwrap(), 0);
            assert_eq!(wide.render(assets, scene).unwrap(), 0);
            let repeated = parity::draw(wide, target, pointer);
            parity::hud_pixels(n, &output.bytes, &repeated.bytes, view.extent().0 as usize)
                .expect("first repeated changing observation difference");
        }
    }
}

/// Run authored impact and power cycles at both playable extents.
/// - `assets` Fixture including the requested region at stage five.
pub(super) async fn run(mut assets: GameAssets) {
    let battlefield = &mut assets.battlefield;
    battlefield.metatiles[0][0] = TileRef(0x8000 | 1785);
    battlefield.atlas.terrain.bytes.truncate(2047 * TILE_BYTES);
    for phase in 0..3 {
        battlefield.atlas.periodic[phase * 4].bytes[0] &= 0xf0;
    }
    battlefield.animations.sprite_clips[30].frames[0].id = 348;
    let piece = &mut battlefield.sprites.slots[348]
        .frame
        .as_mut()
        .unwrap()
        .pieces[0];
    piece.tile = TileRef(2046);
    piece.size = 1 << 8;
    piece.cull_height = 16;
    let assets = &assets;
    let options = ViewPreferences {
        window: (480., 352.),
        dpi: 1.,
        mode: Mode::Extended(1.),
        integer: false,
        ui: 1.,
    };
    let house = House::Atreides;
    let mut world = World::from_assets(assets, house, 5).unwrap();
    let region = world.map.region;
    let margin = region.margin();
    let cell = |x, y| Cell {
        x: x + margin,
        y: y + margin,
    };
    let mut camera = Camera {
        x: i32::from(19 + margin) * 32,
        y: i32::from(20 + margin) * 32,
    };
    world.hide_shroud = true;
    world.set_radar_enabled(false);
    let mut frames = MissionFrames::default();
    let mut rng = GameRandom::new([31, 83, 193]);
    let mut control = Control::default();
    let navigation = Navigation::new((50, 60));
    frames.request_view(Some(options));
    frames.seed_battlefield(assets, &world, camera, &control, &navigation, 100, 0);
    let target = Surface::new((480, 352)).unwrap();
    let mut classic = Battle::new(assets).unwrap();
    let mut wide = Battle::new(assets).unwrap();
    let mut effects: BTreeMap<u64, (u64, u64, BTreeSet<usize>)> = BTreeMap::new();
    let mut overlap = 0;
    let mut radar_visible = [false; 96];
    let mut radar_tiles = BTreeSet::new();
    let mut credit_tiles = BTreeSet::new();
    let mut clips = [false; 4];
    let mut reflections = BTreeSet::new();
    let mut rows = BTreeSet::new();
    let mut shake_updates = 0;
    let shake_origin = camera;
    let mut dust = Vec::new();
    let mut missing_tile = false;
    let mut replacement = false;
    for n in 0..96 {
        match n {
            1 => {
                world.set_radar_enabled(true);
                world.houses[house.id()].technology |= 1 << 18;
                world.houses[house.id()].power_produced = 100;
                assert!(world.update_radar());
            }
            3 => {
                for at in [
                    cell(18, 22),
                    cell(29, 24),
                    cell(24, 19),
                    cell(24, 27),
                    cell(24, 24),
                    cell(24, 24),
                ] {
                    world
                        .impact(assets, 1, Position::center(at), 0, None, &mut rng)
                        .unwrap();
                }
            }
            12 => world
                .impact(
                    assets,
                    30,
                    Position::center(cell(24, 24)),
                    0,
                    None,
                    &mut rng,
                )
                .unwrap(),
            25 => {
                world.houses[house.id()].power_used = 101;
                assert!(world.update_radar());
            }
            43 => world.set_radar_enabled(false),
            48 => {
                world.houses[house.id()].power_produced = 102;
                world.set_radar_enabled(true);
            }
            53 => camera.pan(region, 7, -2),
            65 => camera.pan(region, -7, 2),
            70 => world.camera_effects.request_shake(6),
            _ => {}
        }
        if let Some((dx, dy)) = world
            .camera_effects
            .step((camera.x, camera.y), false, &mut rng)
        {
            camera.pan(region, dx, dy);
            shake_updates += 1;
        }
        if n != 0 {
            world.advance_visual_animations(assets, 1);
        }
        if world.advance_radar(&assets.radar, 1) {
            world.update_radar();
        }
        let credits = if n < 31 { 112_300 } else { 231_300 };
        frames.prepare_observed_battlefield(
            assets,
            &mut world,
            camera,
            &control,
            &navigation,
            credits,
            n,
        );
        frames.observe_battlefield(assets, &mut world, credits);
        control.reconcile(&world);
        let scene = frames.scene(1).unwrap();
        if n <= 32 {
            let position = (
                i32::from(cell(24, 24).x) * 32 - camera.x,
                i32::from(cell(24, 24).y) * 32 - camera.y,
            );
            let mut found = false;
            scene
                .terrain()
                .ground(assets, |tile| {
                    if tile.position != position {
                        return;
                    }
                    found = true;
                    let sample = tile.overlay.map(|overlay| *overlay.pixels);
                    let expected = world.map.periodic_tile_phases()[0].map(|phase| {
                        *assets.battlefield.atlas.periodic[phase * 4]
                            .tile(1785)
                            .unwrap()
                    });
                    assert!(sample == expected, "observation {n}, dust image and phase");
                    if dust.last() != Some(&sample) {
                        dust.push(sample);
                    }
                })
                .unwrap();
            assert!(found);
        }
        let view = ViewPreferences {
            ui: if n % 19 == 0 { 1.234375 } else { 1. },
            ..options
        }
        .project(camera, region)
        .unwrap();
        observe(
            u64::from(n),
            assets,
            &scene,
            &mut classic,
            &mut wide,
            &target,
            view,
        );
        radar_visible[n as usize] = scene.sprites().radar_visible();
        let mut same_place = 0;
        let mut radar = Vec::new();
        let mut credit = Vec::new();
        for (i, item) in scene.sprites().pieces().iter().enumerate() {
            match item.id {
                DescriptorId::Effect(id, _) => {
                    let Some(animation) = world.map.sprite_animations().iter().find(|a| a.id == id)
                    else {
                        continue;
                    };
                    if animation.effect == 30 {
                        if animation.frame_index == 0 {
                            missing_tile |= scene.sprite_tile(assets, i, 0).is_some()
                                && scene.sprite_tile(assets, i, 1).is_none();
                        } else {
                            replacement |= scene.sprite_tile(assets, i, 0).is_some();
                        }
                        continue;
                    }
                    let trace =
                        effects
                            .entry(id)
                            .or_insert((u64::from(n), u64::from(n), BTreeSet::new()));
                    trace.1 = u64::from(n);
                    trace.2.insert(animation.frame_index);
                    same_place += usize::from(animation.position == Position::center(cell(24, 24)));
                    let (x, y) = item.position;
                    for (seen, outside) in
                        clips
                            .iter_mut()
                            .zip([x < 0, x >= WIDTH as i32, y < 0, y >= HEIGHT as i32])
                    {
                        *seen |= outside;
                    }
                }
                DescriptorId::Ui(role @ (UiRole::Radar | UiRole::Credits)) => {
                    if role == UiRole::Radar {
                        reflections.insert((item.piece.tile.flip_x(), item.piece.tile.flip_y()));
                        if !world.radar.animation_active() {
                            rows.insert(world.radar.next_row());
                        }
                    }
                    let bank = if role == UiRole::Radar {
                        &mut radar
                    } else {
                        &mut credit
                    };
                    bank.extend(
                        (0..item.piece.rows() * item.piece.columns()).filter_map(|tile| {
                            scene.sprite_tile(assets, i, tile).map(|t| *t.pixels)
                        }),
                    );
                }
                _ => {}
            }
        }
        if !radar.is_empty() {
            radar_tiles.insert(radar);
        }
        if !credit.is_empty() {
            credit_tiles.insert(credit);
        }
        overlap += usize::from(same_place >= 2);
        if n % 12 == 0 {
            next_frame().await;
        }
    }
    assert!(
        effects.len() >= 6
            && effects
                .values()
                .all(|(first, last, frames)| first < last && frames.len() >= 2)
    );
    assert!(world.map.sprite_animations().is_empty());
    assert!(
        overlap > 0 && clips.into_iter().all(|seen| seen),
        "effect overlap and margins {clips:?}"
    );
    assert_eq!(
        [
            radar_visible[0],
            radar_visible[24],
            radar_visible[47],
            radar_visible[95]
        ],
        [false, true, false, true]
    );
    assert_eq!(reflections.len(), 4);
    assert!(rows.len() >= 2);
    assert_eq!((shake_updates, camera), (7, shake_origin));
    assert!(dust.len() >= 5 && dust[0].is_none() && dust[1] == dust[4]);
    assert!(missing_tile && replacement);
    assert!(
        radar_tiles.len() >= 3 && credit_tiles.len() >= 2,
        "radar revisions {}, credit revisions {}",
        radar_tiles.len(),
        credit_tiles.len()
    );
    info!("audit targeted region={region:?} observations=96 effect_lifetimes={} overlaps={overlap} margins=4 radar_revisions={} credit_revisions={}", effects.len(), radar_tiles.len(), credit_tiles.len());
}

#[test]
fn centered_stages_select_the_small_template() {
    let assets = centered(openburseg::authored_host_assets(), &[1, 5, 6]);
    assert_eq!(assets.battlefield.maps.len(), 27);
    for (stage, side) in [(1, 32), (2, 64), (5, 32), (6, 32)] {
        let mission =
            openburseg::mission::MissionDefinition::from_assets(&assets, House::Atreides, stage)
                .unwrap();
        assert_eq!(mission.region.side(), side);
        World::from_assets(&assets, House::Atreides, stage).unwrap();
    }
}
