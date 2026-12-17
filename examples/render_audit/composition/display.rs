//! Independent display-mask expectations, including drawable DPI and fallback.
use super::{
    filter, fixture, shapes, Battle, Camera, Fault, GameAssets, Mode, Region, Scene, Surface, View,
    ViewPreferences,
};
use crate::device::{shader_with_pipeline, FAIL, METRICS};
use macroquad::{
    miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams},
    prelude::*,
};

/// Apply the reference display mask in place without changing alpha.
///
/// - `bytes` Row-major RGBA8 pixels.
/// - `width` Drawable row width in pixels.
/// - `mode` Display effect index, with zero disabling the mask.
/// - `phase` Offset added to the row index before testing parity.
pub(crate) fn mask(bytes: &mut [u8], width: usize, mode: usize, phase: usize) {
    if mode == 0 {
        return;
    }
    for (i, p) in bytes.chunks_exact_mut(4).enumerate() {
        let odd = (i / width + phase) % 2 != 0;
        for (channel, color) in p[..3].iter_mut().enumerate() {
            if odd {
                *color = (u16::from(*color) * 3 / 4) as u8;
            }
            if mode == 2 && i % width % 3 != channel {
                *color = (u16::from(*color) * 3 / 4) as u8;
            }
        }
    }
}

/// Locate the first differing RGBA pixel.
///
/// - `a` Reference pixels.
/// - `b` Pixels to compare at the same extent.
/// - `width` Number of pixels per row.
///
/// Returns the column and row of the first mismatch, or none for equal pictures.
fn first(a: &[u8], b: &[u8], width: usize) -> Option<(usize, usize)> {
    assert_eq!(a.len(), b.len());
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .position(|(a, b)| a != b)
        .map(|i| (i % width, i / width))
}

/// Measure byte differences between GPU multiply blending and the CPU scanline mask.
fn multiplicative_trial() {
    let size = (256, 2);
    let surface = Surface::new(size).unwrap();
    let data: Vec<_> = (0..256)
        .flat_map(|i| [i as u8, (255 - i) as u8, i as u8, 255])
        .collect();
    let source = Texture2D::from_rgba8(256, 1, &data);
    let picture = || {
        draw_texture_ex(
            &source,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(256., 2.)),
                ..Default::default()
            },
        );
        draw_rectangle(32., 0., 192., 2., Color::from_rgba(27, 100, 183, 128));
    };
    surface.pass(None, picture);
    let mut expected = surface.target.texture.get_texture_data().bytes;
    mask(&mut expected, 256, 1, 0);
    let pipeline = PipelineParams {
        color_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::Zero,
            BlendFactor::Value(BlendValue::SourceColor),
        )),
        ..Default::default()
    };
    let multiply = shader_with_pipeline(
        "#version 100\nprecision highp float;\nvoid main(){gl_FragColor=vec4(0.75,0.75,0.75,1.);}",
        &[],
        Vec::new(),
        pipeline,
    )
    .unwrap();
    surface.pass(None, || {
        picture();
        gl_use_material(&multiply);
        draw_rectangle(0., 1., 256., 1., WHITE);
    });
    let actual = surface.target.texture.get_texture_data().bytes;
    let mismatches = actual
        .chunks_exact(4)
        .zip(expected.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        actual[..1024] == expected[..1024],
        "multiplicative trial changed the untouched row"
    );
    info!(
        "audit display multiply trial samples=512 differing_pixels={}",
        mismatches
    );
}

/// Render one display-effect case through the production battlefield compositor.
///
/// - `assets` Game graphics and palettes.
/// - `battle` Battlefield renderer reused across cases.
/// - `target` Surface used for pixel readback.
/// - `scene` Pinned scene to render.
/// - `view` Projection to use for the pinned scene.
/// - `output` Window size and drawable pixel ratio.
/// - `settings` Display settings applied before rendering.
/// - `fault` Optional failure to inject at composition time.
///
/// Returns the rendered RGBA8 bytes.
fn draw(
    assets: &GameAssets,
    battle: &mut Battle,
    target: &Surface,
    scene: &Scene,
    view: View,
    output: (Vec2, f32),
    settings: filter::Settings,
    fault: Option<&'static str>,
) -> Vec<u8> {
    filter::SETTINGS.set(filter::Settings {
        warning: filter::SETTINGS.get().warning,
        ..settings
    });
    battle.configure_display(Some(view), settings).unwrap();
    battle.render_faded(assets, scene, 0).unwrap();
    let (window, dpi) = output;
    if let Some(fault) = fault {
        FAIL.set(Some(fault));
    }
    let color = battle.color.target.texture.clone();
    target.pass(None, || battle.compose(&color, None, window, dpi));
    assert_eq!(
        FAIL.get(),
        None,
        "display fault injection did not reach the requested stage"
    );
    target.target.texture.get_texture_data().bytes
}

/// Check drawable masks across extents, scales and recoverable failures.
///
/// - `assets` Graphics and mission data for the fixtures.
///
/// Returns the number of injected faults detected by the audit.
pub(super) fn run(assets: &GameAssets) -> usize {
    multiplicative_trial();
    let mut observations = 0;
    let mut faults = 0;
    let mut battle = Battle::new(assets).unwrap();
    for (width, height, dpi) in [(320, 224, 1.), (640, 448, 2.), (464, 287, 1.)] {
        let window = vec2(width as f32, height as f32) / dpi;
        let mut target = Surface::new((width, height)).unwrap();
        target.project(window * 0.5, window);
        let output = (window, dpi);
        for (i, (zoom, ui)) in [(1., 1.), (0.83, 1.25), (0.69, 0.8)]
            .into_iter()
            .enumerate()
        {
            let camera = Camera {
                x: 587 + i as i32 * 93,
                y: 670 + i as i32 * 46,
            };
            let prefs = ViewPreferences {
                window: (window.x as f64, window.y as f64),
                dpi: dpi as f64,
                mode: Mode::Extended(zoom * dpi as f64),
                integer: false,
                ui: ui * dpi as f64,
            };
            let view = prefs.project(camera, Region::Full).unwrap();
            let scene = shapes(&fixture(assets, Region::Full, camera, prefs), Fault::None);
            let settings = filter::Settings {
                linear: true,
                ..Default::default()
            };
            let base = draw(
                assets,
                &mut battle,
                &target,
                &scene,
                view,
                output,
                settings,
                None,
            );
            for display_effect in 1..=2 {
                let settings = filter::Settings {
                    display_effect,
                    ..settings
                };
                let normal = draw(
                    assets,
                    &mut battle,
                    &target,
                    &scene,
                    view,
                    output,
                    settings,
                    None,
                );
                let mut expected = base.clone();
                mask(&mut expected, width as usize, display_effect, 0);
                assert_eq!(first(&expected, &normal, width as usize), None, "display effect {display_effect}, observation {observations}, drawable {width}x{height}");
                observations += 1;
            }
            if i == 1 {
                let settings = filter::Settings {
                    display_effect: 2,
                    ..settings
                };
                let shifted = draw(
                    assets,
                    &mut battle,
                    &target,
                    &scene,
                    view,
                    output,
                    settings,
                    Some("display phase"),
                );
                let mut expected = base.clone();
                mask(&mut expected, width as usize, 2, 0);
                let mut wrong_phase = base.clone();
                mask(&mut wrong_phase, width as usize, 2, 1);
                let coordinate = first(&expected, &wrong_phase, width as usize)
                    .expect("phase fault must be visible");
                assert_eq!(
                    first(&expected, &shifted, width as usize),
                    Some(coordinate),
                    "display stripe phase fault"
                );
                assert_eq!(
                    first(&wrong_phase, &shifted, width as usize),
                    None,
                    "phase injection"
                );
                faults += 1;
            }
            if i == 2 {
                let mut recovery = Battle::new(assets).unwrap();
                let base = draw(
                    assets,
                    &mut recovery,
                    &target,
                    &scene,
                    view,
                    output,
                    settings,
                    None,
                );
                let screen = filter::Settings {
                    mode: 5,
                    display_effect: 1,
                    ..settings
                };
                // A fixed screen keeps its single choice, including its local scanlines.
                let mut fixed = filter::Chain::default();
                filter::SETTINGS.set(screen);
                let source = Texture2D::from_rgba8(2, 2, &[192; 16]);
                let actual = fixed.apply(&source, true).get_texture_data();
                assert_eq!(actual.bytes[0], 192);
                assert_eq!(actual.bytes[8], 144);
                filter::SETTINGS.set(settings);
                for fault in ["shader unavailable", "allocation failed"] {
                    let fallback = draw(
                        assets,
                        &mut recovery,
                        &target,
                        &scene,
                        view,
                        output,
                        screen,
                        Some(fault),
                    );
                    assert_eq!(
                        first(&base, &fallback, width as usize),
                        None,
                        "{fault} display fallback"
                    );
                    assert!(filter::SETTINGS.get().warning.is_some());
                    let before = METRICS.with_borrow(|stats| (stats.shaders, stats.targets));
                    let repeated = draw(
                        assets,
                        &mut recovery,
                        &target,
                        &scene,
                        view,
                        output,
                        screen,
                        None,
                    );
                    assert_eq!(
                        first(&base, &repeated, width as usize),
                        None,
                        "repeated display fallback"
                    );
                    assert_eq!(
                        METRICS.with_borrow(|stats| (stats.shaders, stats.targets)),
                        before
                    );
                    draw(
                        assets,
                        &mut recovery,
                        &target,
                        &scene,
                        view,
                        output,
                        settings,
                        None,
                    );
                    faults += 1;
                }
            }
        }
    }
    filter::SETTINGS.set(Default::default());
    info!(
        "audit display mask observations={} detected_faults={}",
        observations, faults
    );
    faults
}
