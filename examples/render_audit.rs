//! In-memory release workload. Only an explicit desktop flag reads a local pack.
#![deny(
    unsafe_code,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks
)]
#[path = "render_audit/allocations.rs"]
mod allocations;
#[cfg(not(target_arch = "wasm32"))]
#[path = "render_audit/classic.rs"]
mod classic;
#[path = "../src/bin/host/renderer/battle.rs"]
mod battle;
#[path = "render_audit/composition.rs"]
mod composition;
#[path = "render_audit/conformance.rs"]
mod conformance;
#[path = "../src/bin/host/renderer/device.rs"]
mod device;
#[path = "../src/bin/host/renderer/display.rs"]
mod display;
#[path = "render_audit/effects.rs"]
mod effects;
#[path = "render_audit/ending.rs"]
mod ending;
#[path = "../src/bin/host/renderer/filter.rs"]
mod filter;
#[path = "../src/bin/host/renderer/hud.rs"]
mod hud;
#[path = "render_audit/kernels.rs"]
mod kernels;
#[path = "render_audit/parity.rs"]
mod parity;
#[path = "render_audit/qualification.rs"]
mod qualification;
#[path = "../src/bin/host/renderer/screen.rs"]
mod screen;
#[path = "render_audit/screens.rs"]
mod screens;
#[path = "render_audit/workloads.rs"]
mod workloads;
#[path = "../src/bin/host/renderer/zoom.rs"]
mod zoom;
#[path = "render_audit/zoom.rs"]
mod zoom_audit;
use macroquad::prelude::*;
use openburseg::{
    presentation::live::{BattlefieldPaint, HEIGHT, WIDTH},
    world::scheduler::scenario::Scenario,
};

/// Readback layout as supplied by the test device.
struct Readback<'a> {
    /// Raw RGBA or BGRA rows.
    bytes: &'a [u8],
    /// Bytes between consecutive row starts.
    stride: usize,
    /// Whether the device starts with the bottom row.
    bottom_up: bool,
    /// Whether blue precedes red.
    bgra: bool,
}

/// Locate a mismatch without exposing pixel contents.
///
/// - `publication` Identity of the retained observation.
/// - `reference` Top-down tightly packed software image.
/// - `actual` Device readback and packing.
///
/// Returns the first mismatched publication, column and row on failure.
fn compare(
    publication: u64,
    reference: &[u8],
    actual: Readback<'_>,
) -> Result<(), (u64, usize, usize)> {
    assert_eq!(reference.len(), WIDTH * HEIGHT * 4);
    assert!(actual.stride >= WIDTH * 4);
    assert_eq!(actual.bytes.len(), actual.stride * HEIGHT);
    for y in 0..HEIGHT {
        let row = if actual.bottom_up { HEIGHT - 1 - y } else { y };
        for x in 0..WIDTH {
            let i = row * actual.stride + 4 * x;
            let mut pixel: [u8; 4] = actual.bytes[i..i + 4].try_into().unwrap();
            if actual.bgra {
                pixel.swap(0, 2);
            }
            let j = (y * WIDTH + x) * 4;
            if reference[j..j + 4] != pixel {
                return Err((publication, x, y));
            }
        }
    }
    Ok(())
}

/// Exercise padding, row direction and every channel using coordinate formulas.
#[test]
fn fault_location() {
    let stride = WIDTH * 4 + 8;
    let mut reference = vec![0; WIDTH * HEIGHT * 4];
    let mut device = vec![0; stride * HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let i = (y * WIDTH + x) * 4;
            let j = (HEIGHT - 1 - y) * stride + x * 4;
            let mut p = [x as u8, y as u8, (x ^ y) as u8, 255];
            reference[i..i + 4].copy_from_slice(&p);
            p.swap(0, 2);
            device[j..j + 4].copy_from_slice(&p);
        }
    }
    let check = |bytes: &[u8]| {
        compare(
            23,
            &reference,
            Readback {
                bytes,
                stride,
                bottom_up: true,
                bgra: true,
            },
        )
    };
    assert_eq!(check(&device), Ok(()));
    for channel in 0..4 {
        let at = (HEIGHT - 1 - 37) * stride + 11 * 4 + channel;
        device[at] ^= 1;
        assert_eq!(check(&device), Err((23, 11, 37)));
        device[at] ^= 1;
    }
}

/// Configure the same initial window as the interactive host.
///
/// Returns a single-sample graphics configuration.
fn config() -> Conf {
    let title = "Synthetic render audit";
    #[cfg(not(target_arch = "wasm32"))]
    let title = if std::env::args().nth(1).as_deref() == Some("--wheel-device") {
        "OpenBurseg wheel check"
    } else {
        title
    };
    Conf {
        window_title: title.into(),
        window_width: 960,
        window_height: 672,
        sample_count: 1,
        ..Default::default()
    }
}

/// Graphics is option six, four pixels below its top edge.
const GRAPHICS_ROW: i32 = 36 + 6 * 16 + 4;
/// Sound immediately follows Graphics on the mission pause page.
const SOUND_ROW: i32 = GRAPHICS_ROW + 16;

/// Check the actual offscreen transfer before measuring presentation.
#[macroquad::main(config)]
async fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--wheel-device") {
        zoom_audit::device_events(&openburseg::authored_host_assets(), false).await;
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--local-graphics") {
        classic::graphics_menu(&openburseg::assets::GameAssets::load("assets").unwrap());
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--local-pack") {
        local_comparison().await;
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().nth(1).as_deref() == Some("--profile-workloads") {
        let assets = openburseg::authored_host_assets();
        qualification::describe_device();
        zoom_audit::report(&assets);
        workloads::run(&assets).await;
        kernels::profile_reuse().await;
        info!("audit complete");
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    qualification::describe_device();
    sampling();
    #[cfg(not(target_arch = "wasm32"))]
    classic::interactions();
    placement_audit();
    effects::run();
    kernels::compare_grids();
    let start = get_time();
    let assets = openburseg::authored_host_assets();
    #[cfg(target_arch = "wasm32")]
    assert!(
        zoom_audit::device_events(&assets, true).await,
        "browser wheel delivery or visible reversal"
    );
    composition::run(&assets);
    let (w, h) = (WIDTH as f32, HEIGHT as f32);
    let texture = Texture2D::from_rgba8(WIDTH as u16, HEIGHT as u16, &vec![0; WIDTH * HEIGHT * 4]);
    texture.set_filter(FilterMode::Nearest);
    let target = render_target(WIDTH as u32, HEIGHT as u32);
    let camera = Camera2D {
        render_target: Some(target.clone()),
        ..Camera2D::from_display_rect(Rect::new(0., 0., w, h))
    };
    info!("audit cold_ms={:.3}", 1000. * (get_time() - start));
    let small = conformance::centered(openburseg::authored_host_assets(), &[1, 5]);
    qualification::windows(&assets).await;
    qualification::windows(&small).await;
    terrain_audit(&assets);
    let small_reload = conformance::centered(openburseg::authored_host_assets(), &[6]);
    parity::run(&small_reload, true).await;
    parity::run(&small, false).await;
    conformance::run(openburseg::authored_host_assets()).await;
    conformance::run(conformance::centered(
        openburseg::authored_host_assets(),
        &[5],
    ))
    .await;
    conformance::actors::run(openburseg::authored_host_assets()).await;
    conformance::actors::run(conformance::centered(
        openburseg::authored_host_assets(),
        &[5],
    ))
    .await;
    extended_audit(&assets);
    ending::run(&assets).await;
    ending::run(&small).await;
    qualification::atlas_capacity();
    screens::run(&assets);
    let mut scenario = Scenario::new(&assets, true);
    let mut paint = BattlefieldPaint::default();
    let check = |tick, reference: &[u8]| {
        set_camera(&camera);
        clear_background(BLACK);
        draw_texture(&texture, 0., 0., WHITE);
        set_default_camera();
        let image = target.texture.get_texture_data();
        compare(
            tick,
            reference,
            Readback {
                bytes: &image.bytes,
                stride: WIDTH * 4,
                bottom_up: true,
                bgra: false,
            },
        )
        .expect("publication, x, y");
    };
    let mut native = battle::Battle::new(&assets).unwrap();
    for tick in 1..=120 {
        let frames = scenario.observe(&assets, tick);
        let reference = frames.raster(&assets).unwrap();
        let scene = frames.scene(0).unwrap();
        if tick == 45 {
            device::FAIL.set(Some("context lost"));
            assert!(matches!(
                native.render(&assets, &scene),
                Err("context lost")
            ));
            drop(native);
            native = battle::Battle::new(&assets).unwrap();
        }
        native.render(&assets, &scene).unwrap();
        let image = native.color.target.texture.get_texture_data();
        compare(
            tick,
            &reference.rgba,
            Readback {
                bytes: &image.bytes,
                stride: WIDTH * 4,
                bottom_up: false,
                bgra: false,
            },
        )
        .expect("native publication, x, y");
        let before = native.atlas.transfers;
        assert_eq!(native.render(&assets, &scene).unwrap(), 0);
        assert_eq!(before, native.atlas.transfers);
        if let Some(frame) = paint.update(&assets, frames, tick != 1).unwrap() {
            texture.update_from_bytes(WIDTH as u32, HEIGHT as u32, &frame.rgba);
        }
        assert!(paint.update(&assets, frames, true).unwrap().is_none());
        check(tick, &reference.rgba);
        if matches!(tick, 35 | 65) {
            let screen = if tick == 35 {
                scenario.panel(&assets)
            } else {
                scenario.pause_restore(&assets, tick)
            };
            texture.update_from_bytes(WIDTH as u32, HEIGHT as u32, &screen.rgba);
            check(tick, &screen.rgba);
            let restored = paint
                .update(&assets, scenario.retained(), false)
                .unwrap()
                .unwrap();
            texture.update_from_bytes(WIDTH as u32, HEIGHT as u32, &restored.rgba);
            check(tick, &reference.rgba);
        }
        if tick % 10 == 0 {
            next_frame().await;
        }
    }
    info!("audit comparisons=124 idle_reuses=120");
    info!("audit native comparisons=120 idle_reuses=120");
    drop(native);
    drop(camera);
    drop(target);
    zoom_audit::report(&assets);
    qualification::recover_during_zoom(&assets);
    workloads::verify_rebuilds(&assets).await;
    for mode in ["software", "native", "extended"] {
        let mut candidate = if mode != "software" {
            Some(battle::Battle::new(&assets).unwrap())
        } else {
            None
        };
        for run in 0..=3 {
            let before = candidate
                .as_ref()
                .map(|gpu| gpu.atlas.transfers)
                .unwrap_or_default();
            let mut draws = 0;
            use openburseg::presentation::live::view::{Mode, ViewPreferences};
            let options = (mode == "extended").then_some(ViewPreferences {
                window: (960., 672.),
                dpi: 1.,
                mode: Mode::Extended(2.),
                integer: true,
                ui: 2.,
            });
            let mut scenario = Scenario::with_view(&assets, true, options);
            let mut paint = BattlefieldPaint::default();
            let mut area = (WIDTH, HEIGHT);
            let mut intervals = Vec::with_capacity(120);
            let (mut prep, mut submit, mut updates) = (0., 0., 0);
            let mut tick = 0;
            let allocated = allocations::count();
            for frame in 0..120 {
                let begin = get_time();
                // One idle refresh followed by a two-tick catch-up every ten frames.
                let advance = match frame % 10 {
                    5 => 0,
                    6 => 2,
                    _ => 1,
                };
                for _ in 1..advance {
                    tick += 1;
                    scenario.observe(&assets, tick);
                }
                let frames = if advance != 0 {
                    tick += 1;
                    scenario.observe(&assets, tick)
                } else {
                    scenario.retained()
                };
                let ready;
                let source = if let Some(gpu) = candidate.as_mut() {
                    let scene = frames.scene(0).unwrap();
                    if let Some(options) = options {
                        let view = options
                            .project(scene.sprites().camera, scene.sprites().region)
                            .unwrap();
                        assert!(scene.supports(view));
                        area = (960, 672);
                        gpu.configure(Some(view)).unwrap();
                    }
                    ready = get_time();
                    draws += gpu.render(&assets, &scene).unwrap();
                    &gpu.color.target.texture
                } else {
                    let raster = paint.update(&assets, frames, frame != 0).unwrap();
                    ready = get_time();
                    if let Some(frame) = raster {
                        texture.update_from_bytes(WIDTH as u32, HEIGHT as u32, &frame.rgba);
                        updates += 1;
                    }
                    &texture
                };
                draws += 1;
                let scale = (screen_width() / w).min(screen_height() / h);
                let size = vec2(w, h) * scale;
                clear_background(BLACK);
                draw_texture_ex(
                    source,
                    (screen_width() - size.x) / 2.,
                    (screen_height() - size.y) / 2.,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(size),
                        ..Default::default()
                    },
                );
                if mode == "extended" {
                    candidate.as_ref().unwrap().overlay(None);
                }
                set_default_camera();
                prep += ready - begin;
                submit += get_time() - ready;
                next_frame().await;
                intervals.push((get_time() - begin) * 1000.);
            }
            let allocations = allocations::count() - allocated;
            if run == 0 {
                continue;
            }
            intervals.sort_by(f64::total_cmp);
            let mut bytes = updates * WIDTH * HEIGHT * 4;
            if let Some(gpu) = candidate.as_ref() {
                updates = gpu.atlas.transfers.updates - before.updates;
                bytes = gpu.atlas.transfers.bytes - before.bytes;
            }
            info!("audit {} run={} requested=vsync hz={:.2} prep_ms={:.3} submit_ms={:.3} p50={:.3} p95={:.3} p99={:.3} quads={} updates={} bytes={} surface_bytes={} allocations={allocations} gpu_time=unavailable",
            mode,run,120000./intervals.iter().sum::<f64>(),prep*1000./120.,submit*1000./120.,intervals[59],intervals[113],intervals[118],draws,updates,bytes,area.0*area.1*4*if candidate.is_some(){3}else{1});
        }
    }
    #[cfg(target_arch = "wasm32")]
    workloads::run(&assets).await;
    kernels::profile_reuse().await;
    info!("audit complete");
}

/// Exercise all banks and reflections against independent coordinate formulas.
fn sampling() {
    use device::*;
    use openburseg::{
        battlefield::{color_rgb, TileRef},
        presentation::live::scene::Tile,
    };
    assert!(footprint((0, 224), 1, 4096).is_err());
    assert!(footprint((4096, 4096), 3, 4096).is_err());
    assert!(footprint((u32::MAX, u32::MAX), 3, u32::MAX).is_err());
    let index = shader(INDEX, &[]).unwrap();
    let resolve = shader(RESOLVE, &["Sprites", "Palette"]).unwrap();
    let base = Surface::new((32, 32)).unwrap();
    let empty = Surface::new((32, 32)).unwrap();
    let output = Surface::new((32, 32)).unwrap();
    let ink = |x: usize, y: usize| ((x + 3 * y) % 16) as u8;
    let pixels =
        std::array::from_fn(|i| ink(2 * (i % 4), i / 4) * 16 + ink(2 * (i % 4) + 1, i / 4));
    let palette = |phase: usize| {
        std::array::from_fn(|i| {
            let c = (i + phase) as u16;
            (c % 8) << 1 | (c / 8 % 8) << 5 | (c * 3 % 8) << 9
        })
    };
    let mut atlas = Atlas::new(palette(0)).unwrap();
    let mut replacement = Atlas::new(palette(1)).unwrap();
    // Place the tested region at the start of page two. Distinct coordinates
    // in the first two bytes make every filler tile unique.
    for n in 0..51u16 * 51 {
        let mut filler = [0; 32];
        filler[..2].copy_from_slice(&n.to_le_bytes());
        replacement
            .region(Tile {
                attributes: TileRef(0),
                pixels: &filler,
            })
            .unwrap();
    }
    for generation in 0..3 {
        let current = if generation == 1 {
            &mut replacement
        } else {
            &mut atlas
        };
        for phase in 0..2 {
            let colors = palette(phase);
            current.recolor(colors);
            let before = current.transfers;
            base.pass(Some(&index), || {
                for bank in 0..4 {
                    for flip in 0..4 {
                        let attributes = TileRef((bank << 13) | (flip << 11));
                        let region = current
                            .region(Tile {
                                attributes,
                                pixels: &pixels,
                            })
                            .unwrap();
                        let at = (flip as i32 * 8, bank as i32 * 8);
                        current.draw(&region, at, true);
                        current.draw(&region, at, false);
                    }
                }
            });
            if phase == 1 || generation == 2 {
                assert_eq!(current.transfers, before);
            }
            current.resolve(&resolve, &base, &empty, &output);
            let result = output.target.texture.get_texture_data();
            for y in 0..32 {
                for x in 0..32 {
                    let sx = if x & 8 == 0 { x % 8 } else { 7 - x % 8 };
                    let sy = if x & 16 == 0 { y % 8 } else { 7 - y % 8 };
                    let n = ink(sx, sy) as usize;
                    let rgb = color_rgb(colors[if n == 0 { 0 } else { 16 * (y / 8) + n }]);
                    let start = (y * 32 + x) * 4;
                    assert!(
                        result.bytes[start..start + 4] == [rgb[0], rgb[1], rgb[2], 255],
                        "sampling mismatch at {x},{y} phase {phase}"
                    );
                }
            }
        }
    }
    // A low front sprite claims its opaque pixels even behind high terrain.
    // The rear high sprite remains visible only through the front holes.
    let high = 1 << 15;
    let solid = |ink: u8| [ink * 17; 32];
    let ground = atlas
        .region(Tile {
            attributes: TileRef(high),
            pixels: &solid(1),
        })
        .unwrap();
    let rear = atlas
        .region(Tile {
            attributes: TileRef(high),
            pixels: &solid(2),
        })
        .unwrap();
    let mut holes = solid(3);
    holes[0] &= 15;
    let front = atlas
        .region(Tile {
            attributes: TileRef(0),
            pixels: &holes,
        })
        .unwrap();
    base.pass(Some(&index), || atlas.draw(&ground, (0, 0), false));
    empty.pass(Some(&index), || {
        atlas.draw(&rear, (0, 0), false);
        atlas.draw(&front, (0, 0), false);
    });
    atlas.resolve(&resolve, &base, &empty, &output);
    let image = output.target.texture.get_texture_data();
    for x in 0..8 {
        let expected = color_rgb(palette(1)[if x == 0 { 2 } else { 1 }]);
        assert!(
            image.bytes[4 * x..4 * x + 3] == expected,
            "occlusion column {x}"
        );
    }
    // Odd extents put samples directly on shared edges at fractional zoom.
    // A transparent gutter would expose the lower layer on those samples.
    let mut masked = Surface::new((97, 81)).unwrap();
    let cover: Vec<_> = (0..4)
        .map(|flip| {
            atlas
                .region(Tile {
                    attributes: TileRef(high | (flip << 11)),
                    pixels: &solid(5),
                })
                .unwrap()
        })
        .collect();
    for zoom in [1.25, 1.5, 1.75, 2.25, 2.5, 3.25, 3.75] {
        masked.project(Vec2::ZERO, vec2(97., 81.) / zoom);
        masked.pass(Some(&index), || {
            for y in -6..6 {
                for x in -6..6 {
                    let at = (x * 8, y * 8);
                    atlas.draw(&ground, at, true);
                    atlas.draw(&cover[((x & 1) + 2 * (y & 1)) as usize], at, false);
                }
            }
        });
        let image = masked.target.texture.get_texture_data();
        let leaks = image
            .bytes
            .chunks_exact(4)
            .filter(|p| *p != [5, 255, 255, 255])
            .count();
        assert_eq!(leaks, 0, "shroud seam at zoom {zoom}");
    }
    info!("audit fractional shroud passed");
    info!("audit indexed sampling passed");
}

#[path = "../src/bin/host/renderer/land.rs"]
mod land;

/// Compare both terrain channels over all pixel offsets and the four corners.
///
/// - `assets` Independently authored scenario resources.
fn terrain_audit(assets: &openburseg::assets::GameAssets) {
    use device::*;
    use openburseg::{
        mission::House,
        presentation::live::{Camera, TerrainSnapshot},
        world::World,
    };
    let mut world = World::from_assets(assets, House::Atreides, 1).unwrap();
    let origin = Camera::new(&world);
    let size = (WIDTH as u32, HEIGHT as u32);
    let mut land = land::Land::new(size).unwrap();
    let mut atlas = Atlas::new(assets.battlefield.atlas.palette).unwrap();
    let empty = Surface::new(size).unwrap();
    let output = Surface::new(size).unwrap();
    let index = shader(INDEX, &[]).unwrap();
    let resolve = shader(RESOLVE, &["Sprites", "Palette"]).unwrap();
    let mut previous = Vec::new();
    for n in 0..70 {
        let mut camera = origin;
        if n < 64 {
            camera.x += n % 8;
            camera.y += n / 8;
        } else {
            camera.pan(
                world.map.region,
                if n & 1 == 0 { -2048 } else { 2048 },
                if n & 2 == 0 { -2048 } else { 2048 },
            );
        }
        if n < 69 {
            world.advance_visual_animations(assets, 1);
        }
        if n >= 68 {
            camera = origin;
            world.hide_shroud = true;
        }
        let mut snapshot = TerrainSnapshot::capture(assets, &world, camera);
        if n == 69 {
            snapshot.audit_partial_cell();
        }
        let (reference, mask) = snapshot.reference(assets).unwrap();
        land.render(&mut atlas, &index, assets, &snapshot, None)
            .unwrap();
        let transfers = atlas.transfers;
        assert_eq!(
            land.render(&mut atlas, &index, assets, &snapshot, None)
                .unwrap(),
            None
        );
        assert_eq!(atlas.transfers, transfers);
        atlas.resolve(&resolve, &land.surface, &empty, &output);
        let color = output.target.texture.get_texture_data();
        compare(
            n as u64,
            &reference.rgba,
            Readback {
                bytes: &color.bytes,
                stride: WIDTH * 4,
                bottom_up: false,
                bgra: false,
            },
        )
        .expect("terrain observation, x, y");
        if n == 68 {
            previous = color.bytes.clone();
        }
        if n == 69 {
            for (i, (a, b)) in previous
                .chunks_exact(4)
                .zip(color.bytes.chunks_exact(4))
                .enumerate()
            {
                let col = (i % WIDTH + camera.x as usize % 32) / 32;
                let row = (i / WIDTH + camera.y as usize % 32) / 32;
                assert!(
                    (col, row) == (1, 1) || a == b,
                    "unrelated tile changed at pixel {i}"
                );
            }
        }
        let packed = land.surface.target.texture.get_texture_data();
        for (i, (pixel, high)) in packed.bytes.chunks_exact(4).zip(mask).enumerate() {
            assert_eq!(
                pixel[1] != 0,
                high,
                "terrain priority at observation {n}, {},{}",
                i % WIDTH,
                i / WIDTH
            );
        }
    }
    info!("audit terrain comparisons=70 priority=70");
}

/// Exercise the installed pack without exposing any resources or screen data.
#[cfg(not(target_arch = "wasm32"))]
async fn local_comparison() {
    let Ok(assets) = openburseg::assets::GameAssets::load("assets") else {
        error!("local pack unavailable");
        std::process::exit(2);
    };
    classic::panels(&assets);
    classic::sequences(&assets).await;
    classic::campaign(&assets).await;
    screens::run(&assets);
    parity::run(&assets, false).await;
    classic::graphics_menu(&assets);
}

/// Exercise the drawable target, additional coverage and aligned Classic area.
///
/// - `assets` Authored mission resources.
fn extended_audit(assets: &openburseg::assets::GameAssets) {
    use openburseg::{
        mission::Region,
        presentation::live::view::{Mode, View},
    };
    let mut scenario = Scenario::new(assets, true);
    let camera = scenario.observe(assets, 1).published().unwrap().camera;
    let mut gpu = battle::Battle::new(assets).unwrap();
    let projection = |size, zoom| {
        View::new(
            size,
            1.,
            camera,
            Region::Full,
            Mode::Extended(zoom),
            true,
            2.,
        )
        .unwrap()
    };
    let view = projection((1920., 1080.), 3.);
    scenario.request_view(view);
    scenario.observe(assets, 2);
    let frames = scenario.observe(assets, 3);
    let scene = frames.scene(0).unwrap();
    gpu.configure(Some(view)).unwrap();
    gpu.render(assets, &scene).unwrap();
    let image = gpu.color.target.texture.get_texture_data();
    assert_eq!((image.width, image.height), (1920, 1080));
    let original = scene.world_reference(assets).unwrap();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let at = view.project((
                camera.x as f64 + x as f64 + 0.5,
                camera.y as f64 + y as f64 + 0.5,
            ));
            let i = (at.1 as usize * 1920 + at.0 as usize) * 4;
            let j = (y * WIDTH + x) * 4;
            assert!(
                image.bytes[i..i + 4] == original.rgba[j..j + 4],
                "Extended overlap {x},{y}"
            );
        }
    }
    // The first outgoing frame must be the exact last world picture.
    // Palette steps change color only, including after idle redraws.
    for steps in [0, 1, 3, 6, 7, 0] {
        gpu.render_faded(assets, &scene, steps).unwrap();
        assert_eq!(gpu.render_faded(assets, &scene, steps).unwrap(), 0);
        let faded = gpu.color.target.texture.get_texture_data();
        assert_eq!((faded.width, faded.height), (image.width, image.height));
        for (before, after) in image.bytes.chunks_exact(4).zip(faded.bytes.chunks_exact(4)) {
            for channel in 0..3 {
                let level = (u16::from(before[channel]) * 7 + 127) / 255;
                let expected = level.saturating_sub(u16::from(steps)) * 255 / 7;
                assert_eq!(
                    u16::from(after[channel]),
                    expected,
                    "Extended fade step {steps}"
                );
            }
        }
    }
    info!("audit Extended panel fades passed");
    for resized in [
        projection((1600., 540.), 2.),
        projection((540., 960.), 1.5),
        view,
    ] {
        let drawable = if scene.supports(resized) {
            resized
        } else {
            view
        };
        gpu.configure(Some(drawable)).unwrap();
        gpu.render(assets, &scene).unwrap();
        assert_eq!(gpu.render(assets, &scene).unwrap(), 0);
    }
    let hud = device::Surface::new(view.extent()).unwrap();
    // Exact integral edges give two independently predictable outlines.
    for zoom in [2., 4.] {
        let mut radar = projection((1920., 1024.), zoom);
        radar.origin = (640., 640.);
        hud.pass(None, || battle::draw_radar_rect(radar, 0));
        let rgba = hud.target.texture.get_texture_data();
        let width = (120. / zoom) as usize;
        let height = (64. / zoom) as usize;
        let white = rgba
            .bytes
            .chunks_exact(4)
            .filter(|p| *p == [255; 4])
            .count();
        assert_eq!(white, width * height - (width - 4) * (height - 4));
    }
    hud.pass(None, || gpu.overlay(Some(vec2(500., 400.))));
    let first = hud.target.texture.get_texture_data();
    assert!(
        first.bytes.chunks_exact(4).any(|p| p[3] != 0),
        "HUD must contain visible glyphs"
    );
    let mut large = view;
    large.ui = 3.;
    gpu.configure(Some(large)).unwrap();
    gpu.render(assets, &scene).unwrap();
    hud.pass(None, || gpu.overlay(Some(vec2(500., 400.))));
    assert!(first.bytes != hud.target.texture.get_texture_data().bytes);
    assert!(image.bytes == gpu.color.target.texture.get_texture_data().bytes);
    info!("audit Extended overlap, HUD independence and resize passed");
    let mut effects = filter::Chain::default();
    for pixel_filter in 0..openburseg::pause::PIXEL_FILTERS.len() {
        let settings = filter::Settings {
            pixel_filter,
            linear: pixel_filter == 0,
            ..Default::default()
        };
        filter::SETTINGS.set(settings);
        gpu.configure_display(Some(view), settings).unwrap();
        let changed = gpu.render(assets, &scene).unwrap() != 0;
        let source = &gpu.color.target.texture;
        assert_eq!((source.width(), source.height()), (640., 360.));
        let output = effects.apply_world(source, changed);
        assert!(filter::SETTINGS.get().warning.is_none());
        hud.pass(None, || {
            draw_texture_ex(
                &output,
                0.,
                0.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(1920., 1080.)),
                    ..Default::default()
                },
            )
        });
        let displayed = hud.target.texture.get_texture_data();
        assert!(
            displayed.bytes != image.bytes,
            "Extended filter {pixel_filter} had no visible effect"
        );
    }
    filter::SETTINGS.set(Default::default());
    info!("audit Extended world sampling and effects passed");

    // Keep the full rectangular target at the zoom-out limit, including during pause.
    let whole = projection((960., 672.), 0.);
    assert_eq!(whole.extent(), (960, 672));
    assert_eq!(whole.capture().start.0, 32);
    assert_eq!(whole.capture().end.0, 2016);
    assert!(whole.capture().end.1 - whole.capture().start.1 < 1984);
    scenario.request_view(whole);
    scenario.observe(assets, 4);
    let visible = scenario.observe(assets, 5).scene(0).unwrap();
    gpu.configure(Some(whole)).unwrap();
    gpu.render(assets, &visible).unwrap();
    let retained = gpu.color.target.texture.clone();
    let before = retained.get_texture_data();
    assert!(before.bytes.chunks_exact(4).any(|p| p[..3] != [0; 3]));
    for step in 0..=7 {
        gpu.render_faded(assets, &visible, step).unwrap();
        assert!(gpu.color.target.texture == retained);
    }
    let black = retained.get_texture_data();
    assert!(black.bytes.chunks_exact(4).all(|p| p[..3] == [0; 3]));
    gpu.render(assets, &visible).unwrap();
    assert!(before.bytes == gpu.color.target.texture.get_texture_data().bytes);
    info!("audit maximum zoom-out pause and resume passed");

    // Scale3x must fit even when the original world-pixel grid is too large.
    let settings = filter::Settings {
        pixel_filter: 2,
        ..Default::default()
    };
    filter::SETTINGS.set(settings);
    assert!(filter::extent((1984, 1389), settings.pixel_filter).is_err());
    gpu.configure_display(Some(whole), settings).unwrap();
    gpu.render(assets, &visible).unwrap();
    let source = &gpu.color.target.texture;
    let output = effects.apply_world(source, true);
    assert_eq!(source.width(), 1984.);
    assert_eq!(source.height(), 1389.);
    assert_eq!(output.width(), 4096.);
    assert!(output.height() > source.height());
    assert!(filter::SETTINGS.get().warning.is_none());
    filter::SETTINGS.set(Default::default());
    info!("audit bounded Extended Scale3x passed");
}

/// Check the authored footprint in the world pass at its published cell.
fn placement_audit() {
    use openburseg::presentation::live::projection::UiRole;
    let mut last = None;
    let mut count = 0;
    let mut gpu = None;
    openburseg::presentation::live::placement_observations(|assets, frames, view, valid| {
        let device = gpu.get_or_insert_with(|| battle::Battle::new(assets).unwrap());
        let scene = frames.scene(0).unwrap();
        let cell = scene.sprites().placement.unwrap();
        let crop = view.capture();
        device
            .configure_display(
                Some(view),
                filter::Settings {
                    linear: true,
                    ..Default::default()
                },
            )
            .unwrap();
        device.render(assets, &scene).unwrap();
        let image = device.color.target.texture.get_texture_data();
        let expected = scene.world_reference_crop(assets, crop).unwrap().raster;
        let background = scene
            .audit_without_role(UiRole::Cursor)
            .world_reference_crop(assets, crop)
            .unwrap()
            .raster;
        assert_eq!(
            (image.width, image.height),
            (expected.width, expected.height)
        );

        let width = usize::from(image.width);
        let mut preview = Vec::new();
        for (i, (actual, (expected, ground))) in image
            .bytes
            .chunks_exact(4)
            .zip(
                expected
                    .rgba
                    .chunks_exact(4)
                    .zip(background.rgba.chunks_exact(4)),
            )
            .enumerate()
        {
            let (x, y) = (i % width, i / width);
            assert!(
                actual == expected,
                "placement observation {count}, coordinate ({x}, {y})"
            );
            if actual != ground {
                preview.push((
                    x as i32 + crop.start.0 - i32::from(cell.x) * 32,
                    y as i32 + crop.start.1 - i32::from(cell.y) * 32,
                    <[u8; 4]>::try_from(actual).unwrap(),
                ));
            }
        }
        assert!(!preview.is_empty(), "missing preview {count}");
        if let Some((previous, pixels)) = last.take() {
            assert_eq!(previous == valid, preview == pixels, "preview {count}");
        }
        last = Some((valid, preview));
        count += 1;
        if count % 4 == 0 {
            last = None;
        }
    });
    assert_eq!(count, 32);
    info!("audit placement comparisons={}", count);
}
