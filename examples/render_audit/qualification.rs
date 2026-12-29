//! Qualification of window layouts, context limits and retained recovery.
use super::{
    battle::Battle,
    device::{self, Atlas, Surface},
    filter,
    zoom_audit::Wheel,
};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    battlefield::{color_rgb, TileRef},
    mission::{House, Region},
    presentation::live::{
        navigation::Navigation,
        scene::Tile,
        view::{Capture, Mode, Pair, View, ViewPreferences},
        BattlefieldPaint, Camera, MissionFrames,
    },
    world::{control::Control, World},
};

/// Window sizes in points and their drawable density.
const WINDOWS: [(Pair, f64); 7] = [
    ((320., 224.), 1.),
    ((240., 168.), 1.),
    ((960., 672.), 1.),
    ((1920., 1080.), 1.),
    ((480., 840.), 1.),
    ((1792., 448.), 1.),
    ((960., 672.), 2.),
];

/// OpenGL query token for the renderer name.
#[cfg(not(target_arch = "wasm32"))]
const GL_RENDERER_NAME: u32 = 0x1f01;

/// OpenGL query token for the framebuffer rasterizer's subpixel precision.
const GL_SUBPIXEL_BITS: u32 = 0x0d50;

/// Returns the guaranteed raster precision of the current GL backend.
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
fn subpixel_bits() -> u32 {
    use macroquad::miniquad::gl;
    let mut bits = 0;
    // SAFETY: Macroquad owns the current context, and the query writes one integer.
    unsafe { gl::glGetIntegerv(GL_SUBPIXEL_BITS, &mut bits) };
    assert!((4..=24).contains(&bits));
    bits as u32
}

/// The renderer name reported by the current desktop GL context.
#[cfg(not(target_arch = "wasm32"))]
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
pub(super) fn describe_device() {
    use macroquad::miniquad::{gl, Backend};
    use std::ffi::CStr;
    // SAFETY: Macroquad has opened the context on this thread. GL owns the returned
    // string throughout the call and we read it before leaving this context.
    let context = unsafe { get_internal_gl().quad_context.info() };
    if context.backend == Backend::OpenGl {
        // SAFETY: GL_RENDERER is available in this current GL context.
        let renderer = unsafe { gl::glGetString(GL_RENDERER_NAME) };
        if !renderer.is_null() {
            // SAFETY: GL owns this non-null, NUL-terminated string until context teardown.
            let name = unsafe { CStr::from_ptr(renderer.cast()) }.to_string_lossy();
            info!(
                "audit device renderer={} gl={} side_limit={} drawable={:.0}x{:.0}",
                name,
                context.gl_version_string,
                device::texture_limit(),
                screen_width() * screen_dpi_scale(),
                screen_height() * screen_dpi_scale()
            );
        }
    }
}

/// Compare selected resolved samples under this drawable projection.
/// - `view` Published crop and logical scale.
/// - `actual` In-memory device target.
/// - `reference` Pixel-aligned world oracle covering all requested crops.
/// - `bounds` Absolute coordinates of the reference.
/// - `bits` Guaranteed drawable rasterizer subpixel precision.
/// Returns the number of unambiguous samples and samples within a raster boundary.
fn samples(
    view: View,
    actual: &Image,
    reference: &openburseg::presentation::Raster,
    bounds: Capture,
    bits: u32,
) -> (usize, usize) {
    let (w, h) = (usize::from(actual.width), usize::from(actual.height));
    let world_size = (view.size.0 / view.scale, view.size.1 / view.scale);
    let half_subpixel = 0.5 / f64::from(1u32 << bits);
    let rounding = (
        half_subpixel * world_size.0 / w as f64,
        half_subpixel * world_size.1 / h as f64,
    );
    let mut checked = 0;
    let mut ties = 0;
    for row in 0..19 {
        let y = (row * h + h / 2) / 19;
        for column in 0..29 {
            let x = (column * w + w / 2) / 29;
            let sx = view.origin.0 - f64::from(bounds.start.0)
                + (x as f64 + 0.5) * world_size.0 / w as f64;
            let sy = view.origin.1 - f64::from(bounds.start.1)
                + (y as f64 + 0.5) * world_size.1 / h as f64;
            let at = (y * w + x) * 4;
            let source = |value: f64, extent: u16, rounding: f64| {
                // Allow the rasterizer's rounding and a small allowance for 32-bit transforms.
                let tie = (value - value.round()).abs() <= rounding + 0.0002;
                let a = value.floor() as i32;
                let b = if tie {
                    2 * value.round() as i32 - 1 - a
                } else {
                    a
                };
                let last = i32::from(extent) - 1;
                ([a.clamp(0, last) as usize, b.clamp(0, last) as usize], tie)
            };
            let (xs, tie_x) = source(sx, reference.width, rounding.0);
            let (ys, tie_y) = source(sy, reference.height, rounding.1);
            // Fractional quads can round to either side of a texel boundary.
            // Reject every sample outside these adjacent source pixels.
            if !ys.into_iter().any(|sy| {
                xs.into_iter().any(|sx| {
                    let expected = (sy * usize::from(reference.width) + sx) * 4;
                    actual.bytes[at..at + 4] == reference.rgba[expected..expected + 4]
                })
            }) {
                error!(
                    "audit first world sample mismatch at {},{} for {:?}",
                    x, y, view
                );
                panic!("qualification world sample mismatch");
            }
            ties += usize::from(tie_x || tie_y);
            checked += usize::from(!tie_x && !tie_y);
        }
    }
    (checked, ties)
}

/// Exercise both zoom endpoints and an intermediate view across UI scales.
/// - `assets` Authored battle resources and requested playable region at stage one.
pub(super) async fn windows(assets: &GameAssets) {
    let bits = subpixel_bits();
    let mut world = World::from_assets(assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    world.hide_shroud = true;
    let region = world.map.region;
    let mut frames = MissionFrames::default();
    frames.request_view(Some(ViewPreferences {
        window: (512., 512.),
        dpi: 1.,
        mode: Mode::Extended(0.),
        integer: false,
        ui: 1.,
    }));
    frames.seed_battlefield(
        assets,
        &world,
        camera,
        &Control::default(),
        &Navigation::new((12, 48)),
        0,
        0,
    );
    let scene = frames.scene(1).unwrap();
    let bounds = scene.capture();
    let reference = scene.world_reference_crop(assets, bounds).unwrap();
    let mut gpu = Battle::new(assets).unwrap();
    let mut count = 0;
    let mut ties = 0;
    let mut radar_left = 0;
    let mut radar_right = 0;
    for (window, dpi) in WINDOWS {
        let classic = View::classic(window, dpi, false).unwrap();
        let half = (classic.scale + View::map_fit(window, region)) * 0.5 * dpi;
        let out = ViewPreferences {
            window,
            dpi,
            mode: Mode::Extended(0.),
            integer: false,
            ui: 0.5,
        };
        for (zoom, ui) in [(0., 0.5), (half, 1.), (half, 1.15), (100., 1.5)] {
            let view = ViewPreferences {
                mode: Mode::Extended(zoom),
                ui: classic.scale * dpi * ui,
                ..out
            }
            .project(camera, region)
            .unwrap();
            assert!(scene.supports(view));
            let minimum = View::map_fit(window, region).min(classic.scale);
            let expected_scale = match zoom {
                0. => minimum,
                100. => classic.scale,
                _ => (minimum + classic.scale) * 0.5,
            };
            assert!((view.scale - expected_scale).abs() < 1e-9);
            assert!((view.ui - classic.scale * ui).abs() < 1e-9);
            let radar = view.hud().place(
                openburseg::presentation::live::projection::UiRole::Radar,
                (240, 144),
            );
            if window.1 < 208. * view.ui {
                assert!((radar.0 - 16. * view.ui).abs() < 1e-8);
                radar_left += 1;
            } else {
                assert!((radar.0 - (window.0 - 80. * view.ui)).abs() < 1e-8);
                radar_right += 1;
            }
            assert!(view
                .radar_outline(scene.sprites().radar_visible())
                .is_some());
            gpu.configure(Some(view)).unwrap();
            gpu.render(assets, &scene).unwrap();
            let texture = gpu.color.target.texture.get_texture_data();
            assert_eq!(
                (u32::from(texture.width), u32::from(texture.height)),
                view.extent()
            );
            let (current, boundary) = samples(view, &texture, &reference.raster, bounds, bits);
            assert!(current > 0);
            count += current;
            ties += boundary;
            assert_eq!(gpu.render(assets, &scene).unwrap(), 0);
        }
        let view = out.project(camera, region).unwrap();
        let linear = filter::Settings {
            linear: true,
            ..Default::default()
        };
        gpu.configure_display(Some(view), linear).unwrap();
        gpu.render(assets, &scene).unwrap();
        assert_eq!(
            (
                gpu.color.target.texture.width() as u32,
                gpu.color.target.texture.height() as u32
            ),
            filter::world_source(view)
        );
        next_frame().await;
    }
    assert!(scene.same(&frames.scene(1).unwrap()));
    gpu.configure(None).unwrap();
    gpu.render_faded(assets, &scene, 4).unwrap();
    let classic = gpu.color.target.texture.get_texture_data();
    drop(gpu);
    let software = BattlefieldPaint::default()
        .paint_faded(assets, &scene, false, 4)
        .unwrap()
        .unwrap();
    assert!(
        software.rgba == classic.bytes,
        "retained recovery after releasing native targets"
    );
    assert!(scene.same(&frames.scene(1).unwrap()));
    assert!(radar_left > 0 && radar_right > 0);
    info!("audit windows region={region:?} configurations={} drawable_samples={count} boundary_samples={ties} subpixel_bits={bits} radar_left={radar_left} radar_right={radar_right} linear_grids={} retained_recovery=1", 4 * WINDOWS.len(), WINDOWS.len());
}

/// Exercise optional faults and recover a moving, partially faded publication.
///
/// - `assets` Mission and graphics resources for the recovery trials.
pub(super) fn recover_during_zoom(assets: &GameAssets) {
    let original_budget = device::remaining_backing();
    let mut checks = 0;
    for region in [Region::Full, Region::Centered] {
        let mut wheel = Wheel::new(assets, region, 100);
        let (initial, first_view) = wheel.step(assets, 0., 1, 0);
        let (scene, view) = wheel.step(assets, -1., 2, 40);
        assert!(!scene.same(&initial) && view.scale < first_view.scale);
        let fade = 3;
        let plain = filter::Settings::default();
        let sharp = filter::Settings {
            pixel_filter: 3,
            ..plain
        };
        let display = filter::Settings {
            display_effect: 2,
            ..plain
        };
        let mut native = Battle::new(assets).unwrap();
        native.configure_display(Some(first_view), sharp).unwrap();
        native.render_faded(assets, &initial, fade - 1).unwrap();

        device::FAIL.set(Some("allocation failed"));
        assert!(matches!(
            native.configure_display(Some(view), sharp),
            Err("allocation failed")
        ));
        native.configure_display(Some(view), sharp).unwrap();
        native.render_faded(assets, &scene, fade).unwrap();
        checks += 1;

        let mut chain = filter::Chain::default();
        filter::SETTINGS.set(sharp);
        let world = &native.color.target.texture;
        device::FAIL.set(Some("shader unavailable"));
        assert_eq!(chain.apply_world_for(world, true, view), *world);
        assert!(filter::SETTINGS.get().warning.is_some());
        assert_eq!(
            chain.apply_world_for(world, true, view),
            *world,
            "failed filter retried without a change"
        );
        checks += 1;

        let target = Surface::new(view.extent()).unwrap();
        let window = vec2(view.hud().window.0 as f32, view.hud().window.1 as f32);
        filter::SETTINGS.set(plain);
        native.configure_display(Some(view), plain).unwrap();
        native.render_faded(assets, &scene, fade).unwrap();
        let world = native.color.target.texture.clone();
        target.pass(None, || native.compose(&world, None, window, 1.));
        let expected = target.target.texture.get_texture_data();
        let previous_limit = device::audit_texture_limit(Some(512));
        filter::SETTINGS.set(display);
        native.configure_display(Some(view), display).unwrap();
        target.pass(None, || native.compose(&world, None, window, 1.));
        assert!(target.target.texture.get_texture_data().bytes == expected.bytes);
        assert!(filter::SETTINGS.get().warning.is_some());
        device::audit_texture_limit(previous_limit);
        checks += 1;

        filter::SETTINGS.set(plain);
        native.configure(None).unwrap();
        native.render_faded(assets, &scene, fade).unwrap();
        let classic = native.color.target.texture.get_texture_data();
        device::FAIL.set(Some("context lost"));
        assert!(matches!(
            native.render_faded(assets, &scene, fade),
            Err("context lost")
        ));
        drop(native);
        let recovered = BattlefieldPaint::default()
            .paint_faded(assets, &scene, false, fade)
            .unwrap()
            .unwrap();
        assert!(
            recovered.rgba == classic.bytes,
            "same scene and palette step after native recovery"
        );
        checks += 1;
    }
    filter::SETTINGS.set(Default::default());
    assert_eq!(
        device::remaining_backing(),
        original_budget,
        "recovery released all temporary targets"
    );
    info!(
        "audit zoom and fade recovery regions=2 checked_faults={}",
        checks
    );
}

/// Fill the fixed atlas past capacity while one live handle stays referenced.
pub(super) fn atlas_capacity() {
    let mut colors = [0; 64];
    colors[3] = 0x444;
    let mut atlas = Atlas::new(colors).unwrap();
    let tile = [0x33; 32];
    let retained = atlas
        .region(Tile {
            attributes: TileRef(0),
            pixels: &tile,
        })
        .unwrap();
    let before = device::remaining_backing();
    for index in 0..8 * 51 * 51 + 12 {
        let mut other = [0; 32];
        other[..4].copy_from_slice(&(index as u32).to_le_bytes());
        atlas
            .region(Tile {
                attributes: TileRef(0),
                pixels: &other,
            })
            .unwrap();
    }
    assert_eq!(before - device::remaining_backing(), 7 * 512 * 512 * 4);
    let ground = Surface::new((8, 8)).unwrap();
    let sprites = Surface::new((8, 8)).unwrap();
    let output = Surface::new((8, 8)).unwrap();
    let index = device::shader(device::INDEX, &[]).unwrap();
    let resolve = device::shader(device::RESOLVE, &["Sprites", "Palette"]).unwrap();
    ground.pass(Some(&index), || atlas.draw(&retained, (0, 0), true));
    atlas.resolve(&resolve, &ground, &sprites, &output);
    let color = color_rgb(colors[3]);
    assert!(output
        .target
        .texture
        .get_texture_data()
        .bytes
        .chunks_exact(4)
        .all(|p| p[..3] == color));
    info!("audit eight atlas pages retained the live tile through eviction");
}
