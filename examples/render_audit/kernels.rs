//! Compare the capped and ideal grids, plus a bounded output reuse experiment.
use super::{
    device::{bind_world_color, shader_with_uniforms, world_color, DrawMetrics, Surface, METRICS},
    effects,
    filter::{self, Kernel, Settings, SETTINGS},
};
use macroquad::{
    miniquad::{UniformDesc, UniformType},
    prelude::*,
};
use openburseg::{
    mission::Region,
    presentation::live::{
        view::{Mode, ViewPreferences},
        Camera,
    },
};

/// Create a repeatable color pattern for GPU and CPU comparisons.
///
/// - `width` Pattern width in texels.
/// - `height` Pattern height in texels.
///
/// Returns the source texture and its row-major RGBA texels.
fn pattern((width, height): (usize, usize)) -> (Texture2D, Vec<[u8; 4]>) {
    let grid: Vec<_> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| {
            let stripes = (x / 7 + y / 5) % 5;
            let color = if x % 11 == y % 11 || y + 1 == height || x == 0 {
                231
            } else {
                (stripes * 41) as u8
            };
            [color, 255 - color, color / 2, 255]
        })
        .collect();
    let image = Texture2D::from_rgba8(width as u16, height as u16, grid.as_flattened());
    (image, grid)
}

/// Find the nearest texel indices on either side of a rounding tolerance.
///
/// - `at` Source position in texel units.
/// - `len` Number of texels along the sampled axis.
///
/// Returns the clamped indices, which coincide away from a texel boundary.
fn indices(at: f64, len: usize) -> [usize; 2] {
    // Allow adjacent texels only at a boundary within float shader precision.
    [at - 0.001, at + 0.001].map(|x| x.floor().clamp(0., (len - 1) as f64) as usize)
}

/// Compare the renderer's world-filter grids with independent reference pixels.
pub(super) fn compare_grids() {
    let mut total = 0;
    let copy = world_color().unwrap();
    for region in [Region::Full, Region::Centered] {
        let prefs = ViewPreferences {
            window: (960., 672.),
            dpi: 1.,
            mode: Mode::Extended(0.),
            integer: false,
            ui: 1.,
        };
        let view = prefs.project(Camera { x: 760, y: 813 }, region).unwrap();
        let drawing = (960, 672);
        let target = Surface::new(drawing).unwrap();
        let size = filter::world_source(view);
        let (src, data) = pattern((size.0 as usize, size.1 as usize));
        for mode in [1, 2] {
            SETTINGS.set(Settings {
                pixel_filter: mode,
                ..Default::default()
            });
            let mut bounded = filter::Chain::default();
            let mut direct = filter::Chain::default();
            let capped = bounded.apply_world(&src, true);
            let grid = (capped.width() as usize, capped.height() as usize);
            target.pass(None, || {
                bind_world_color(&copy, &capped, false);
                draw_texture_ex(
                    &capped,
                    0.,
                    0.,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(drawing.0 as f32, drawing.1 as f32)),
                        ..Default::default()
                    },
                )
            });
            let capped_pixels = target.target.texture.get_texture_data().bytes;
            let output = direct.apply_world_for(&src, true, view);
            assert_eq!((output.width() as u32, output.height() as u32), drawing);
            let direct_pixels = output.get_texture_data().bytes;
            assert_eq!(direct.apply_world_for(&src, false, view), output);

            let (w, h) = (size.0 as usize, size.1 as usize);
            let ideal = (w * (mode + 1), h * (mode + 1));
            let phase =
                |at: usize, dst: usize, src: usize| (at as f64 + 0.5) * src as f64 / dst as f64;
            let mut different = 0;
            for (i, (direct, bounded)) in direct_pixels
                .chunks_exact(4)
                .zip(capped_pixels.chunks_exact(4))
                .enumerate()
            {
                let (x, y) = (i % drawing.0 as usize, i / drawing.0 as usize);
                let (u, v) = (
                    phase(x, drawing.0 as usize, ideal.0),
                    phase(y, drawing.1 as usize, ideal.1),
                );
                let reference = |u, v, pixel| {
                    indices(u, ideal.0).into_iter().any(|i| {
                        indices(v, ideal.1)
                            .into_iter()
                            .any(|j| effects::reference(&data, w, h, i, j, mode) == pixel)
                    })
                };
                if !reference(u, v, direct) {
                    error!(
                        "direct kernel mode {}, region {:?}, ({}, {})",
                        mode, region, x, y
                    );
                    panic!("direct world kernel reference");
                }
                let (a, b) = (
                    phase(x, drawing.0 as usize, grid.0),
                    phase(y, drawing.1 as usize, grid.1),
                );
                if !indices(a, grid.0).into_iter().any(|i| {
                    indices(b, grid.1).into_iter().any(|j| {
                        reference(
                            phase(i, grid.0, ideal.0),
                            phase(j, grid.1, ideal.1),
                            bounded,
                        )
                    })
                }) {
                    error!(
                        "capped kernel mode {}, region {:?}, ({}, {})",
                        mode, region, x, y
                    );
                    panic!("capped world kernel reference");
                }
                different += usize::from(direct != bounded);
            }
            total += direct_pixels.len() / 4;
            info!(
                "audit world kernel region={:?} scale={} source={}x{} capped={}x{} direct={}x{} different_pixels={}",
                region, mode + 1, w, h, grid.0, grid.1, drawing.0, drawing.1, different,
            );
        }
    }
    SETTINGS.set(Default::default());
    info!("audit world kernel reference pixels={}", total);
}

/// Draw the active part of an oversized backing without sampling its padding.
///
/// - `active` Extent of the valid rectangle in source texels.
/// - `target` Oversized backing texture holding the active rectangle.
/// - `program` Shader that clamps to active texel centers.
/// - `size` Size of the destination quad.
fn clamp(active: (u32, u32), target: &Texture2D, program: &Material, size: Vec2) {
    program.set_uniform("Active", vec2(active.0 as f32, active.1 as f32));
    program.set_uniform("Backing", vec2(target.width(), target.height()));
    gl_use_material(program);
    draw_texture_ex(
        target,
        0.,
        0.,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        },
    );
    gl_use_default_material();
}

/// Fragment shader that samples only the active rectangle of a larger texture.
const CLAMPED: &str = r#"#version 100
precision highp float;
uniform vec2 Active;
uniform vec2 Backing;
uniform sampler2D Texture;
varying highp vec2 uv;
void main(){
 vec2 center=clamp(uv*Active,vec2(0.5),Active-0.5);
 gl_FragColor=texture2D(Texture,center/Backing);
}
"#;

/// Compare exact replacements with one larger reusable backing across repeated resizes.
pub(super) async fn profile_reuse() {
    /// Output extents cycled during the backing-reuse profile.
    const SIZES: [(u32, u32); 4] = [(1920, 1344), (720, 1080), (640, 448), (1917, 767)];
    /// Number of draws profiled under each allocation strategy.
    const FRAMES: usize = 24;
    let (source, _) = pattern((960, 672));
    let kernel = Kernel::new(2).unwrap();
    let program = shader_with_uniforms(
        CLAMPED,
        &[],
        vec![
            UniformDesc::new("Active", UniformType::Float2),
            UniformDesc::new("Backing", UniformType::Float2),
        ],
    )
    .unwrap();
    let reference = Surface::new((373, 269)).unwrap();
    let reusable = Surface::new(SIZES[0]).unwrap();
    for active in SIZES.into_iter().chain([SIZES[2], SIZES[0]]) {
        let exact = Surface::new(active).unwrap();
        let extent = vec2(active.0 as f32, active.1 as f32);
        kernel.render_region(&source, &exact, extent);
        kernel.render_region(&source, &reusable, extent);
        let sample = |surface: &Surface| {
            let texture = &surface.target.texture;
            texture.set_filter(FilterMode::Linear);
            reference.pass(None, || clamp(active, texture, &program, vec2(373., 269.)));
            reference.target.texture.get_texture_data().bytes
        };
        let (a, b) = (sample(&exact), sample(&reusable));
        if let Some(index) = a
            .chunks_exact(4)
            .zip(b.chunks_exact(4))
            .position(|(a, b)| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 1))
        {
            panic!(
                "bounded reuse after resize {active:?}, coordinate ({}, {})",
                index % 373,
                index / 373
            );
        }
    }
    drop(reusable);

    for reuse in [false, true] {
        for run in 0..=3 {
            let mut surface = Surface::new(if reuse { SIZES[0] } else { SIZES[3] }).unwrap();
            METRICS.with_borrow_mut(|stats| {
                let bytes = stats.bytes;
                *stats = DrawMetrics {
                    bytes,
                    peak: bytes,
                    ..Default::default()
                };
            });
            let mut work = 0.0;
            let mut intervals = [0.; FRAMES];
            for (i, interval) in intervals.iter_mut().enumerate() {
                let active = SIZES[i % SIZES.len()];
                let start = get_time();
                if !reuse {
                    surface = Surface::new(active).unwrap();
                }
                kernel.render_region(&source, &surface, vec2(active.0 as f32, active.1 as f32));
                let texture = &surface.target.texture;
                texture.set_filter(FilterMode::Linear);
                clear_background(BLACK);
                clamp(
                    active,
                    texture,
                    &program,
                    vec2(screen_width(), screen_height()),
                );
                set_default_camera();
                work += get_time() - start;
                next_frame().await;
                *interval = (get_time() - start) * 1000.;
            }
            if run != 0 {
                intervals.sort_by(f64::total_cmp);
                let p = |n: usize| intervals[(FRAMES * n).div_ceil(100) - 1];
                METRICS.with_borrow(|stats| info!(
                    "audit reuse candidate={} run={} cpu_ms={:.3} target_ms={:.3} allocations={} peak_bytes={} p50={:.3} p95={:.3} p99={:.3}",
                    reuse, run, work * 1000. / FRAMES as f64, stats.target_seconds * 1000. / FRAMES as f64,
                    stats.targets, stats.peak, p(50), p(95), p(99),
                ));
            }
        }
    }
}
