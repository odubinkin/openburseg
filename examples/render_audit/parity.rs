//! Classic and Extended observed in lockstep. Readbacks and replay bytes stay in memory.
use super::reference::{self, ClassicReadback, WorldReference};
use super::{battle::Battle, compare, device::Surface, Readback};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    battlefield::color_rgb,
    mission::Region,
    presentation::{
        live::{
            projection::{DescriptorId, UiRole},
            scene::Scene,
            view::{Capture, Mode, Pair, View, ViewPreferences},
            Camera, HEIGHT, WIDTH,
        },
        Raster,
    },
    world::scheduler::scenario::{Observation, Scenario},
};

/// Drawable size for the aligned integral world comparison.
const WINDOW: Pair = (480., 352.);
/// Number of scheduler observations driven by each history.
const OBSERVATIONS: u64 = 120;

/// First differing sample or observation field.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Mismatch {
    /// Scheduler observation containing the failure.
    observation: u64,
    /// First differing layer or field.
    layer: &'static str,
    /// Location within the failing observation.
    location: (i32, i32),
}

/// Identify the first failure without retaining its pixel values.
///
/// - `observation` Scheduler observation.
/// - `layer` Compared layer or field.
/// - `location` World or drawable coordinates.
///
/// Returns a location suitable for audit logs.
fn mismatch(observation: u64, layer: &'static str, location: (i32, i32)) -> Mismatch {
    Mismatch {
        observation,
        layer,
        location,
    }
}

/// Compare scheduler and simulation evidence.
///
/// - `n` Observation number.
/// - `classic` Classic history evidence.
/// - `extended` Extended history evidence.
///
/// Returns the first differing field, if any.
fn replay(n: u64, classic: &Observation, extended: &Observation) -> Result<(), Mismatch> {
    let checks = [
        (
            "logical camera",
            classic.logical_camera == extended.logical_camera,
        ),
        (
            "mission stage and region",
            (classic.stage, classic.region) == (extended.stage, extended.region),
        ),
        (
            "display tick",
            classic.display_tick == extended.display_tick,
        ),
        ("scheduler report", classic.report == extended.report),
        ("input result", classic.input == extended.input),
        ("scheduler events", classic.passes == extended.passes),
        ("audio events", classic.sound == extended.sound),
        ("simulation replay", classic.state == extended.state),
    ];
    checks
        .into_iter()
        .find(|(_, equal)| !equal)
        .map_or(Ok(()), |(layer, _)| {
            Err(mismatch(
                n,
                layer,
                (classic.logical_camera.x, classic.logical_camera.y),
            ))
        })
}

/// Compare the cameras and phases of pinned publications.
///
/// - `n` Observation number.
/// - `classic` Classic publication.
/// - `extended` Extended publication.
///
/// Returns the first differing publication field, if any.
fn publication(n: u64, classic: &Scene, extended: &Scene) -> Result<(), Mismatch> {
    let a = classic.sprites();
    let b = extended.sprites();
    let position = (a.camera.x, a.camera.y);
    if a.camera != b.camera {
        return Err(mismatch(n, "published camera", position));
    }
    if a.tick != b.tick {
        return Err(mismatch(n, "published display phase", position));
    }
    Ok(())
}

/// Build an integral-scale world projection with an independent HUD.
///
/// - `camera` Published camera.
/// - `region` Map geometry.
/// - `size` Drawable dimensions.
/// - `ui` Requested HUD scale.
///
/// Returns the projection used by this audit observation.
fn view(camera: Camera, region: Region, size: Pair, ui: f64) -> View {
    View::new(size, 1., camera, region, Mode::Extended(1.), false, ui).unwrap()
}

/// Compare the two Classic publications where their world samples coincide.
///
/// - `n` Observation number.
/// - `classic` Classic color and masks.
/// - `extended` Extended color and masks.
/// - `camera` Classic origin.
/// - `crop` Extended bounds.
///
/// Returns the first differing aligned sample.
fn overlap(
    n: u64,
    classic: &WorldReference,
    extended: &WorldReference,
    camera: Camera,
    crop: Capture,
) -> Result<(), Mismatch> {
    let width = usize::from(extended.raster.width);
    for y in camera.y.max(crop.start.1)..(camera.y + HEIGHT as i32).min(crop.end.1) {
        for x in camera.x.max(crop.start.0)..(camera.x + WIDTH as i32).min(crop.end.0) {
            let a = (y - camera.y) as usize * WIDTH + (x - camera.x) as usize;
            let b = (y - crop.start.1) as usize * width + (x - crop.start.0) as usize;
            if classic.priority[a] != extended.priority[b] {
                return Err(mismatch(n, "published overlap priority", (x, y)));
            }
            if classic.occupied[a] != extended.occupied[b] {
                return Err(mismatch(n, "published overlap occupancy", (x, y)));
            }
            if classic.raster.rgba[4 * a..4 * a + 4] != extended.raster.rgba[4 * b..4 * b + 4] {
                return Err(mismatch(n, "published overlap color", (x, y)));
            }
        }
    }
    Ok(())
}

/// Compare indexed layers and resolved Extended colors.
///
/// - `n` Observation number.
/// - `expected` Classic color and masks.
/// - `crop` World coordinates of the samples.
/// - `color` Resolved device image.
/// - `terrain` Indexed terrain readback.
/// - `sprites` Indexed sprite readback.
///
/// Returns the first differing layer and world coordinate.
pub(super) fn world(
    n: u64,
    expected: &WorldReference,
    crop: Capture,
    color: &[u8],
    terrain: &[u8],
    sprites: &[u8],
) -> Result<(), Mismatch> {
    assert_eq!(color.len(), expected.raster.rgba.len());
    assert_eq!(terrain.len(), color.len());
    assert_eq!(sprites.len(), color.len());
    let width = usize::from(expected.raster.width);
    for i in 0..expected.priority.len() {
        let at = (
            crop.start.0 + (i % width) as i32,
            crop.start.1 + (i / width) as i32,
        );
        if (terrain[4 * i + 1] != 0) != expected.priority[i] {
            return Err(mismatch(n, "Extended terrain priority", at));
        }
        if (sprites[4 * i + 2] != 0) != expected.occupied[i] {
            return Err(mismatch(n, "Extended sprite occupancy", at));
        }
        if color[4 * i..4 * i + 4] != expected.raster.rgba[4 * i..4 * i + 4] {
            return Err(mismatch(n, "Extended world color", at));
        }
    }
    Ok(())
}

/// Recognize a screen-space HUD role.
///
/// - `id` Published descriptor identity.
///
/// Returns its role if composed separately from the world.
fn hud_role(id: DescriptorId) -> Option<UiRole> {
    match id {
        DescriptorId::Ui(role) if role != UiRole::Selection => Some(role),
        _ => None,
    }
}

/// Compare role visibility, order, anchors, attributes and tile revisions.
///
/// - `n` Observation number.
/// - `assets` Resource generation.
/// - `a` Classic publication.
/// - `b` Extended publication.
///
/// Returns the first differing role and its anchor.
fn hud_publication(n: u64, assets: &GameAssets, a: &Scene, b: &Scene) -> Result<(), Mismatch> {
    let roles = |s: &Scene| {
        s.sprites()
            .pieces()
            .iter()
            .enumerate()
            .filter_map(|(i, p)| hud_role(p.id).map(|_| (i, p.clone())))
            .collect::<Vec<_>>()
    };
    let (a_roles, b_roles) = (roles(a), roles(b));
    if a_roles.len() != b_roles.len() {
        return Err(mismatch(n, "HUD role visibility", (0, 0)));
    }
    for ((i, a_piece), (j, b_piece)) in a_roles.into_iter().zip(b_roles) {
        let at = a_piece.position;
        if a_piece.id != b_piece.id {
            return Err(mismatch(n, "HUD role order", at));
        }
        if a_piece.position != b_piece.position || a_piece.piece != b_piece.piece {
            return Err(mismatch(n, "HUD anchor, frame or palette", at));
        }
        for k in 0..a_piece.piece.rows() * a_piece.piece.columns() {
            if a.sprite_tile(assets, i, k).map(|t| t.pixels)
                != b.sprite_tile(assets, j, k).map(|t| t.pixels)
            {
                return Err(mismatch(n, "HUD source revision", at));
            }
        }
    }
    Ok(())
}

/// An independent nearest sampler uses the destination pixel center to select ink.
///
/// - `pixels` Expected final image.
/// - `scene` Pinned sources.
/// - `assets` Resource generation.
/// - `index` Accepted piece index.
/// - `size` Destination pixel dimensions.
/// - `origin` Piece destination origin.
/// - `scale` Destination pixels per source pixel.
/// - `steps` Published blackening steps.
pub(super) fn hud_piece(
    pixels: &mut [u8],
    scene: &Scene,
    assets: &GameAssets,
    index: usize,
    size: (usize, usize),
    origin: Pair,
    scale: f64,
    steps: u8,
) {
    let piece = scene.sprites().pieces()[index].piece;
    let (cols, rows) = (piece.columns(), piece.rows());
    let tiles: Option<Vec<_>> = (0..cols * rows)
        .map(|i| scene.sprite_tile(assets, index, i))
        .collect();
    let Some(tiles) = tiles else { return };
    let range = |start: f64, len: usize, limit: usize| {
        let first = (start - 0.5).ceil() as isize;
        let end = (start + len as f64 * scale - 0.5).ceil() as isize;
        first.max(0) as usize..end.clamp(0, limit as isize) as usize
    };
    for y in range(origin.1, rows * 8, size.1) {
        for x in range(origin.0, cols * 8, size.0) {
            let sx = ((x as f64 + 0.5 - origin.0) / scale).floor() as usize;
            let sy = ((y as f64 + 0.5 - origin.1) / scale).floor() as usize;
            let sx = if piece.tile.flip_x() {
                cols * 8 - 1 - sx
            } else {
                sx
            };
            let sy = if piece.tile.flip_y() {
                rows * 8 - 1 - sy
            } else {
                sy
            };
            let tile = tiles[sx / 8 * rows + sy / 8];
            let pair = tile.pixels[(sy % 8) * 4 + (sx % 8) / 2];
            let ink = if sx.is_multiple_of(2) {
                pair >> 4
            } else {
                pair & 15
            };
            if ink != 0 {
                let palette = assets.battlefield.atlas.palette;
                let rgb = color_rgb(
                    palette[usize::from(tile.attributes.palette()) * 16 + usize::from(ink)],
                )
                .map(|value| darken(value, steps));
                let at = (y * size.0 + x) * 4;
                pixels[at..at + 3].copy_from_slice(&rgb);
                pixels[at + 3] = 255;
            }
        }
    }
}

/// Derive the expected HUD anchor independently of device layout.
///
/// - `role` Screen-space role.
/// - `view` Projection with the active HUD scale.
/// - `at` Authored piece position.
///
/// Returns the relocated piece origin.
pub(super) fn hud_origin(role: UiRole, view: View, at: (i32, i32)) -> Pair {
    let right = view.size.0 - WIDTH as f64 * view.ui;
    let bottom = view.size.1 - HEIGHT as f64 * view.ui;
    let (x, y) = (f64::from(at.0) * view.ui, f64::from(at.1) * view.ui);
    match role {
        UiRole::Radar if view.size.1 < 208. * view.ui => (x - 224. * view.ui, y + bottom),
        UiRole::Radar => (x + right, y + bottom),
        UiRole::Notice => (x + right / 2., y + bottom / 2.),
        _ => (x + right, y),
    }
}

/// Expected outline pixels, derived independently of the renderer's spans.
///
/// - `pixels` Expected final image.
/// - `view` Published world projection.
/// - `size` Drawable dimensions.
/// - `steps` Published blackening steps.
fn radar(pixels: &mut [u8], view: View, size: (usize, usize), steps: u8) {
    let start = hud_origin(UiRole::Radar, view, (240, 144));
    let stride = (view.region.side() * 32) as f64 / 64.;
    let world_start = f64::from(view.region.margin()) * 32.;
    let bounds = if view.region == Region::Full {
        32. ..2016.
    } else {
        512. ..1536.
    };
    let axis = |anchor: f64, origin: f64, width: f64| {
        let edge = |world: f64| {
            anchor + (world.clamp(bounds.start, bounds.end) - world_start) * view.ui / stride
        };
        (
            edge(origin).floor() as i32,
            edge(origin + width / view.scale).ceil() as i32,
        )
    };
    let (l, r) = axis(start.0, view.origin.0, view.size.0);
    let (t, b) = axis(start.1, view.origin.1, view.size.1);
    let line = view.ui.round().max(1.) as i32;
    for y in t.max(0)..b.min(size.1 as i32) {
        for x in l.max(0)..r.min(size.0 as i32) {
            if x < l + line || x >= r - line || y < t + line || y >= b - line {
                let (x, y) = (x as usize, y as usize);
                let at = (y * size.0 + x) * 4;
                pixels[at..at + 3].fill(darken(255, steps));
                pixels[at + 3] = 255;
            }
        }
    }
}

/// Apply the reference fade to one previously resolved 3-bit color channel.
/// - `channel` Expanded source color.
/// - `steps` Published blackening passes.
/// Returns the faded color channel.
pub(super) fn darken(channel: u8, steps: u8) -> u8 {
    let level = (u16::from(channel) * 7 + 127) / 255;
    (level.saturating_sub(u16::from(steps)) * 255 / 7) as u8
}

/// Sample HUD ink and the pointer over the verified world.
///
/// - `assets` Resource generation.
/// - `scene` Pinned sources.
/// - `view` World coverage and UI scale.
/// - `pointer` Free pointer position.
/// - `world` Independent world raster.
/// - `steps` Published blackening steps already applied to the world.
///
/// Returns the composed RGBA bytes.
pub(super) fn composed(
    assets: &GameAssets,
    scene: &Scene,
    view: View,
    pointer: Vec2,
    world: Raster,
    steps: u8,
) -> Vec<u8> {
    composed_with(assets, scene, view, pointer, world, steps, |_| {})
}

/// Paint the unfiltered reference HUD and finish the display composition.
///
/// - `assets` Graphics and palettes for the authored pieces.
/// - `scene` Publication providing ordered HUD descriptors.
/// - `view` Projection for HUD placement and final overlays.
/// - `pointer` Free pointer hotspot in window coordinates.
/// - `world` Precomposed reference world raster.
/// - `steps` Palette darkening steps.
/// - `display` Callback that applies the display mask before the free pointer.
///
/// Returns the final RGBA8 bytes.
pub(super) fn composed_with(
    assets: &GameAssets,
    scene: &Scene,
    view: View,
    pointer: Vec2,
    mut world: Raster,
    steps: u8,
    display: impl FnOnce(&mut Raster),
) -> Vec<u8> {
    let size = (usize::from(world.width), usize::from(world.height));
    for (index, item) in scene.sprites().pieces().iter().enumerate().rev() {
        if let Some(role) = hud_role(item.id).filter(|r| *r != UiRole::Cursor) {
            hud_piece(
                &mut world.rgba,
                scene,
                assets,
                index,
                size,
                hud_origin(role, view, item.position),
                view.ui,
                steps,
            );
        }
    }
    overlay_finish(assets, scene, view, pointer, world, steps, display)
}

/// Paint the outline and free pointer over an independently composed HUD.
///
/// - `assets` Graphics and palettes for overlay sprites.
/// - `scene` Publication supplying the radar and pointer state.
/// - `view` Projection for overlay placement.
/// - `pointer` Free pointer hotspot in window coordinates.
/// - `world` Reference raster with the HUD already composed.
/// - `steps` Palette darkening steps.
/// - `display` Callback that applies the display mask after the radar outline.
///
/// Returns the final RGBA8 bytes.
pub(super) fn overlay_finish(
    assets: &GameAssets,
    scene: &Scene,
    view: View,
    pointer: Vec2,
    mut world: Raster,
    steps: u8,
    display: impl FnOnce(&mut Raster),
) -> Vec<u8> {
    let size = (usize::from(world.width), usize::from(world.height));
    if scene.sprites().radar_visible() {
        radar(&mut world.rgba, view, size, steps);
    }
    display(&mut world);
    if scene.sprites().placement_mode {
        return world.rgba;
    }
    for (index, item) in scene.sprites().pieces().iter().enumerate().rev() {
        if item.id == DescriptorId::Ui(UiRole::Cursor) {
            let point = (
                f64::from(pointer.x) + f64::from(item.piece.x) * view.scale,
                f64::from(pointer.y) + f64::from(item.piece.y) * view.scale,
            );
            hud_piece(
                &mut world.rgba,
                scene,
                assets,
                index,
                size,
                point,
                view.scale,
                steps,
            );
        }
    }
    world.rgba
}

/// Find a final composition mismatch.
///
/// - `n` Observation number.
/// - `a` Expected destination bytes.
/// - `b` Readback bytes.
/// - `width` Drawable row width.
///
/// Returns the first differing drawable pixel, if any.
pub(super) fn hud_pixels(n: u64, a: &[u8], b: &[u8], width: usize) -> Result<(), Mismatch> {
    assert_eq!(a.len(), b.len());
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .position(|(a, b)| a != b)
        .map_or(Ok(()), |i| {
            Err(mismatch(
                n,
                "Extended composed HUD",
                ((i % width) as i32, (i / width) as i32),
            ))
        })
}

/// Read back the completed device composition.
///
/// - `battle` Rendered battlefield.
/// - `target` Audit-only target.
/// - `pointer` Free pointer position.
///
/// Returns the in-memory image with HUD.
pub(super) fn draw(battle: &mut Battle, target: &Surface, pointer: Vec2) -> Image {
    target.pass(None, || {
        let color = battle.color.target.texture.clone();
        let window = vec2(
            target.target.texture.width(),
            target.target.texture.height(),
        );
        battle.compose(&color, Some(pointer), window, 1.);
    });
    target.target.texture.get_texture_data()
}

/// Occurrences counted during the paired audit histories.
#[derive(Default)]
struct Coverage {
    /// Shared and extra world samples checked.
    samples: (u64, u64),
    /// Published camera changes during the scrolling interval.
    scroll: usize,
    /// Observed production replacements.
    panel: usize,
    /// Observed pause and save restorations.
    restore: usize,
    /// Observed campaign reloads.
    reload: usize,
    /// Injected mutations caught at their expected observation.
    faults: usize,
}

/// Run the three display paths against the same authored command stream.
///
/// - `assets` Synthesized or optional local resources.
/// - `synthetic` Whether to demonstrate fault detection on authored data.
pub async fn run(assets: &GameAssets, synthetic: bool) {
    let mut classic = Scenario::new(assets, true);
    let mut extended = Scenario::with_view(
        assets,
        true,
        Some(ViewPreferences {
            window: WINDOW,
            dpi: 1.,
            mode: Mode::Extended(1.),
            integer: false,
            ui: 1.,
        }),
    );
    let mut native = Battle::new(assets).unwrap();
    let mut wide = Battle::new(assets).unwrap();
    let target = Surface::new((WINDOW.0 as u32, WINDOW.1 as u32)).unwrap();
    let start = classic.retained().published().unwrap();
    let mut camera = start.camera;
    let start_region = start.region;
    let mut counts = Coverage::default();
    let mut prior_large = None;
    let mut last_region = start_region;
    let pointer = vec2(413., 298.);
    for n in 1..=OBSERVATIONS {
        let a = classic.audit_observe(assets, n);
        let b = extended.audit_observe(assets, n);
        replay(n, &a, &b).expect("first replay difference");
        let (base, large) = (
            classic.retained().scene(1).unwrap(),
            extended.retained().scene(1).unwrap(),
        );
        let displayed = base.sprites().camera;
        publication(n, &base, &large).expect("first publication difference");
        counts.scroll += usize::from(displayed != camera && (12..26).contains(&n));
        camera = displayed;
        let region = a.region;
        last_region = region;
        counts.reload += usize::from(n == 81 && a.stage == 6);

        native.render(assets, &base).unwrap();
        let baseline_frame = reference::picture(assets, &base, 0);
        let gpu = native.color.target.texture.get_texture_data();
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
        .expect("first Classic color difference (observation, x, y)");
        assert_eq!(native.render(assets, &base).unwrap(), 0);

        let scale = if n % 10 == 0 { 1.234375 } else { 1. };
        let display = view(camera, region, WINDOW, scale);
        assert!(
            large.supports(display),
            "observation {n}, requested world coverage"
        );
        let crop = display.capture();
        let classic_crop = Capture {
            start: (camera.x, camera.y),
            end: (camera.x + WIDTH as i32, camera.y + HEIGHT as i32),
        };
        wide.configure(Some(display)).unwrap();
        wide.render(assets, &large).unwrap();
        let color = wide.color.target.texture.get_texture_data();
        let (ground, sprite) = wide.audit_layers();
        let (ground, sprite) = (ground.get_texture_data(), sprite.get_texture_data());
        let expected = large.world_reference_crop(assets, crop).unwrap();
        let classic_world = base.world_reference_crop(assets, classic_crop).unwrap();
        overlap(n, &classic_world, &expected, camera, crop).expect("first overlap difference");
        world(
            n,
            &expected,
            crop,
            &color.bytes,
            &ground.bytes,
            &sprite.bytes,
        )
        .expect("first Extended world difference");
        counts.samples.0 += (WIDTH * HEIGHT) as u64;
        counts.samples.1 +=
            u64::from(color.width) * u64::from(color.height) - (WIDTH * HEIGHT) as u64;
        hud_publication(n, assets, &base, &large).expect("first HUD publication difference");
        let expected_pixels =
            composed(assets, &large, display, pointer, expected.raster.clone(), 0);
        let output = draw(&mut wide, &target, pointer);
        hud_pixels(n, &expected_pixels, &output.bytes, color.width as usize)
            .expect("first final composition difference");

        if synthetic && n == 8 {
            let hidden = large.audit_without_role(UiRole::Credits);
            wide.render(assets, &hidden).unwrap();
            assert!(matches!(
                hud_pixels(
                    n,
                    &expected_pixels,
                    &draw(&mut wide, &target, pointer).bytes,
                    color.width as usize
                ),
                Err(Mismatch {
                    observation: 8,
                    layer: "Extended composed HUD",
                    ..
                })
            ));
            assert!(matches!(
                publication(n, &base, prior_large.as_ref().unwrap()),
                Err(Mismatch {
                    observation: 8,
                    layer: "published display phase",
                    ..
                })
            ));

            let mut displaced = display;
            displaced.origin.0 += 1.;
            wide.configure(Some(displaced)).unwrap();
            wide.render(assets, &large).unwrap();
            let moved = wide.color.target.texture.get_texture_data();
            assert!(matches!(
                world(
                    n,
                    &expected,
                    crop,
                    &moved.bytes,
                    &ground.bytes,
                    &sprite.bytes
                ),
                Err(Mismatch {
                    observation: 8,
                    layer: "Extended world color",
                    ..
                })
            ));

            let mut wrong_priority = ground.bytes;
            wrong_priority[1] ^= 255;
            assert_eq!(
                world(
                    n,
                    &expected,
                    crop,
                    &color.bytes,
                    &wrong_priority,
                    &sprite.bytes
                ),
                Err(mismatch(8, "Extended terrain priority", crop.start))
            );

            let mut stale = color.bytes;
            for y in 0..8 {
                for x in 0..8 {
                    stale[4 * (y * color.width as usize + x)] ^= 255;
                }
            }
            assert!(crop.start.0 + 8 <= camera.x && crop.start.1 + 8 <= camera.y);
            wrong_priority[1] ^= 255;
            assert_eq!(
                world(n, &expected, crop, &stale, &wrong_priority, &sprite.bytes),
                Err(mismatch(8, "Extended world color", crop.start))
            );
            counts.faults += 5;
        }

        if n == 35 || n == 65 {
            let panels = if n == 35 {
                counts.panel += 1;
                (classic.panel(assets), extended.panel(assets))
            } else {
                counts.restore += 1;
                (
                    classic.pause_restore(assets, n),
                    extended.pause_restore(assets, n),
                )
            };
            assert!(panels.0 == panels.1, "observation {n}, replacement screen");
            assert!(
                base.same(&classic.retained().scene(1).unwrap()),
                "observation {n}, retained Classic identity"
            );
            assert!(
                large.same(&extended.retained().scene(1).unwrap()),
                "observation {n}, retained Extended identity"
            );
            assert_eq!(wide.render(assets, &large).unwrap(), 0);
            hud_pixels(
                n,
                &expected_pixels,
                &draw(&mut wide, &target, pointer).bytes,
                color.width as usize,
            )
            .expect("first retained composition difference");
        }
        if n % 10 == 0 {
            next_frame().await;
        }
        prior_large = Some(large);
    }
    assert!(
        counts.scroll > 0 && counts.panel == 1 && counts.restore == 1 && counts.reload == 1,
        "missing scrolling, panel, pause/restore or reload observation"
    );
    assert_eq!(counts.faults, if synthetic { 5 } else { 0 });
    info!("audit Classic-Extended regions={start_region:?}->{last_region:?} observations={OBSERVATIONS} shared_samples={} extra_samples={} scroll={} panel={} restore={} reload={} detected_faults={}",
        counts.samples.0, counts.samples.1, counts.scroll, counts.panel, counts.restore, counts.reload, counts.faults);
}
