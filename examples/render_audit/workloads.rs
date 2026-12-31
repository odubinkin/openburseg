//! Warmed Extended measurements without readback or captured output.
use super::{
    allocations,
    battle::Battle,
    device::{DrawMetrics, METRICS},
    filter,
    zoom_audit::Wheel,
};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    mission::{Cell, House, Region},
    presentation::live::{
        audit,
        navigation::Navigation,
        scene::Scene,
        view::{Mode, View, ViewPreferences},
        Camera, MissionFrames,
    },
    world::{control::Control, geometry::Position, scripts::GameRandom, World},
};

/// Refreshes per warmed run, keeping the workloads short enough for software WebGL.
const FRAMES: usize = 36;

/// Independent costs that would be obscured by a blended replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    /// Reuse one observation and submit only the final composition.
    Idle,
    /// Scroll a complete world projection over uneven terrain.
    Scroll,
    /// Overlap many complete one-shot animations.
    Combat,
    /// Publish new credits at the same clocked world position.
    Hud,
    /// Accept radar image writes and incremental rows with a stationary view.
    Radar,
    /// Change only the palette at each observation.
    Fade,
    /// Retain a projection showing the full width of the map.
    Fit,
    /// Rebuild the sampling grid across distinct sizes with an effect active.
    Resize,
    /// Change the requested coverage while the previous preparation publishes.
    Zoom {
        /// Initial stored zoom step.
        starting: u8,
        /// Whether to use linear final sampling.
        linear: bool,
        /// Pixel filter index.
        mode: usize,
        /// Whether to allow the direct drawable grid.
        direct: bool,
    },
    /// Isolate retained output at the map-fit endpoint.
    FitKernel {
        /// Pixel filter index.
        mode: usize,
        /// Whether to allow the direct drawable grid.
        direct: bool,
    },
}

/// Logical workload and its current displayed state.
struct Driver {
    /// Deterministic synthetic mission.
    world: World,
    /// Published scene camera.
    camera: Camera,
    /// Retained publications for that camera.
    frames: MissionFrames,
    /// RNG for the authored combat input.
    random: GameRandom,
    /// Unchanged pointer navigation.
    nav: Navigation,
    /// Capture independent of the output extent.
    capture: ViewPreferences,
    /// Wheel and publication state for the zoom workload.
    wheel: Option<Wheel>,
}

impl Driver {
    /// Seed the exact same starting state before each run.
    /// - `assets` Authored mission resources.
    /// - `work` Workload that owns the capture.
    /// Returns a fresh driver with a complete scene.
    fn new(assets: &GameAssets, work: Work) -> Self {
        let mut world = World::from_assets(assets, House::Atreides, 5).unwrap();
        if work == Work::Radar {
            let house = &mut world.houses[House::Atreides.id()];
            house.technology |= 1 << 18;
            house.power_used = 0;
            world.update_radar();
        }
        let camera = Camera {
            x: 20 * 32,
            y: 20 * 32,
        };
        let capture = if work == Work::Resize {
            // Capture the full map using a square geometry before changing window aspect.
            ViewPreferences {
                window: (512., 512.),
                ..options(Work::Fit, 0)
            }
        } else {
            options(work, 0)
        };
        let nav = Navigation::new((40, 90));
        let mut frames = MissionFrames::default();
        frames.request_view(Some(capture));
        frames.seed_battlefield(
            assets,
            &world,
            camera,
            &Control::default(),
            &nav,
            111_000,
            0,
        );
        Self {
            world,
            camera,
            frames,
            random: GameRandom::new([29, 139, 197]),
            nav,
            capture,
            wheel: if let Work::Zoom { starting, .. } = work {
                Some(Wheel::new(assets, Region::Full, starting))
            } else {
                None
            },
        }
    }

    /// Apply the next authored input, independently of view or refresh work.
    /// - `assets` Original synthetic pack.
    /// - `work` Workload governing logical changes.
    /// - `frame` Refresh within the measured sequence.
    /// Returns the immutable scene, complete projection and palette step.
    fn observe(&mut self, assets: &GameAssets, work: Work, frame: usize) -> (Scene, View, u8) {
        if let Some(wheel) = &mut self.wheel {
            let Work::Zoom { starting, .. } = work else {
                unreachable!()
            };
            let direction = if starting == 100 { -1. } else { 1. };
            let delta = if (1..=22).contains(&frame) {
                direction
            } else {
                0.
            };
            let ticks = (frame * 50 / 60).saturating_sub(frame.saturating_sub(1) * 50 / 60);
            let (scene, view) = wheel.step(assets, delta, ticks as u32, (frame * 1000 / 60) as u32);
            return (scene, view, 0);
        }
        if matches!(work, Work::Scroll | Work::Combat | Work::Hud | Work::Radar) {
            if work == Work::Scroll {
                self.camera.pan(
                    self.world.map.region,
                    if frame < FRAMES / 2 { 5 } else { -5 },
                    2,
                );
            }
            if work == Work::Combat {
                if frame % 4 == 0 {
                    for i in 0..18 {
                        let site = Cell {
                            x: 21 + i % 6,
                            y: 21 + i / 6,
                        };
                        self.world
                            .impact(
                                assets,
                                u16::from(1 + i % 4),
                                Position::center(site),
                                0,
                                None,
                                &mut self.random,
                            )
                            .unwrap();
                    }
                }
                self.world.advance_visual_animations(assets, 1);
            }
            if work == Work::Radar && self.world.advance_radar(&assets.radar, 1) {
                self.world.update_radar();
            }
            let credits = if work == Work::Hud {
                111_000 + 10_000 * (frame % 9) as u32
            } else {
                111_000
            };
            let control = Control::default();
            self.frames.prepare_observed_battlefield(
                assets,
                &mut self.world,
                self.camera,
                &control,
                &self.nav,
                credits,
                frame as u32 + 1,
            );
            self.frames
                .observe_battlefield(assets, &mut self.world, credits);
        }
        let scene = self.frames.scene(1).unwrap();
        let sprites = scene.sprites();
        let view = if work == Work::Resize {
            options(work, frame)
        } else {
            self.capture
        }
        .project(sprites.camera, sprites.region)
        .unwrap();
        assert!(scene.supports(view));
        let step = if work == Work::Fade {
            (frame % 8) as u8
        } else {
            0
        };
        (scene, view, step)
    }
}

/// Return the same projection preferences for each measured refresh.
/// - `work` Workload controlling view coverage.
/// - `frame` Index used to cycle the resize configurations.
/// Returns the requested projection preferences.
fn options(work: Work, frame: usize) -> ViewPreferences {
    let window = if work == Work::Resize {
        [(320., 224.), (640., 360.), (360., 540.), (960., 360.)][frame % 4]
    } else {
        (960., 672.)
    };
    let zoom = if matches!(work, Work::Fit | Work::FitKernel { .. }) {
        0.
    } else {
        2.
    };
    ViewPreferences {
        window,
        dpi: 1.,
        mode: Mode::Extended(zoom),
        integer: false,
        ui: 1.,
    }
}

/// Execute one warm-up followed by three measured runs for each workload.
/// - `assets` Synthetic resources shared by all measurements.
pub(super) async fn run(assets: &GameAssets) {
    for work in [
        Work::Idle,
        Work::Scroll,
        Work::Combat,
        Work::Hud,
        Work::Radar,
        Work::Fade,
        Work::Fit,
        Work::Resize,
    ]
    .into_iter()
    .chain([100, 12].into_iter().flat_map(|starting| {
        [
            (false, 0, false),
            (true, 0, false),
            (false, 3, false),
            (false, 1, false),
            (false, 1, true),
            (false, 2, false),
            (false, 2, true),
        ]
        .map(|(linear, mode, direct)| Work::Zoom {
            starting,
            linear,
            mode,
            direct,
        })
    }))
    .chain(
        [1, 2]
            .into_iter()
            .flat_map(|mode| [false, true].map(|direct| Work::FitKernel { mode, direct })),
    ) {
        let mut battle = Battle::new(assets).unwrap();
        let mut filter = filter::Chain::default();
        let (linear, mode, direct) = match work {
            Work::Resize => (false, 3, false),
            Work::Zoom {
                linear,
                mode,
                direct,
                ..
            } => (linear, mode, direct),
            Work::FitKernel { mode, direct } => (false, mode, direct),
            _ => (false, 0, false),
        };
        let settings = filter::Settings {
            linear,
            pixel_filter: mode,
            ..Default::default()
        };
        filter::SETTINGS.set(settings);
        for run in 0..=3 {
            let mut driver = Driver::new(assets, work);
            let before = battle.atlas.transfers;
            let mut intervals = [0.; FRAMES];
            let (mut prep, mut configure, mut layers, mut filtering, mut submit) =
                (0., 0., 0., 0., 0.);
            let allocated = allocations::count();
            let requested = allocations::bytes();
            audit::take();
            METRICS.with_borrow_mut(|stats| {
                let bytes = stats.bytes;
                *stats = DrawMetrics {
                    bytes,
                    peak: bytes,
                    ..Default::default()
                };
            });
            for (n, interval) in intervals.iter_mut().enumerate() {
                let start = get_time();
                let (scene, view, steps) = driver.observe(assets, work, n);
                let prepared = get_time();
                battle.configure_display(Some(view), settings).unwrap();
                let configured = get_time();
                let changed = battle.render_faded(assets, &scene, steps).unwrap() != 0;
                let rendered = get_time();
                let source = &battle.color.target.texture;
                let color = if direct {
                    filter.apply_world_for(source, changed, view)
                } else {
                    filter.apply_world(source, changed)
                };
                let filtered = get_time();
                battle.compose(
                    &color,
                    Some(vec2(80., 120.)),
                    vec2(screen_width(), screen_height()),
                    screen_dpi_scale(),
                );
                set_default_camera();
                prep += prepared - start;
                configure += configured - prepared;
                layers += rendered - configured;
                filtering += filtered - rendered;
                submit += get_time() - filtered;
                next_frame().await;
                *interval = (get_time() - start) * 1000.;
            }
            if run == 0 {
                continue;
            }
            let allocated = allocations::count() - allocated;
            let requested = allocations::bytes() - requested;
            let copies = audit::take();
            intervals.sort_by(f64::total_cmp);
            let percentile = |percentage: usize| intervals[(FRAMES * percentage).div_ceil(100) - 1];
            METRICS.with_borrow(|stats| info!(
                "audit profile {work:?} run={run} frames={FRAMES} hz={:.2} prep_ms={:.3} configure_ms={:.3} layers_ms={:.3} filtering_ms={:.3} submit_ms={:.3} p50={:.3} p95={:.3} p99={:.3} cells={} lookups={} atlas_hits={} atlas_misses={} terrain={} sprites={} resolve={} hud={} hud_collect={} hud_rebuilds={} hud_filter_pixels={} hud_composition_draws={} hud_hits={} hud_misses={} pointer={} compositions={} world_filter_draws={} world_filter_pixels={} targets={} shaders={} target_ms={:.3} compile_ms={:.3} peak_bytes={} uploads={} upload_bytes={} allocations={allocated} requested_bytes={requested} copied_bytes={} full_radar_rows={} radar_updates={}",
                FRAMES as f64 * 1000. / intervals.iter().sum::<f64>(), 1000. * prep / FRAMES as f64,
                1000. * configure / FRAMES as f64, 1000. * layers / FRAMES as f64, 1000. * filtering / FRAMES as f64,
                1000. * submit / FRAMES as f64,
                percentile(50), percentile(95), percentile(99), stats.ground_cells, stats.lookups, stats.atlas_hits, stats.atlas_misses, stats.indexed[0], stats.indexed[1], stats.indexed[2],
                stats.overlay[0], stats.hud_collections, stats.hud_rebuilds, stats.hud_filter_pixels,
                stats.hud_composition_draws, stats.hud_cache_hits, stats.hud_cache_misses,
                stats.overlay[1], stats.compositions,
                stats.world_filter_draws, stats.world_filter_pixels, stats.targets, stats.shaders,
                stats.target_seconds * 1000. / FRAMES as f64, stats.shader_seconds * 1000. / FRAMES as f64, stats.peak,
                battle.atlas.transfers.updates - before.updates, battle.atlas.transfers.bytes - before.bytes,
                copies.copied_bytes, copies.full_radar_rows, copies.radar_updates,
            ));
        }
    }
    filter::SETTINGS.set(Default::default());
}

/// Verify index layers, resolved color and retained old publications with forced rebuilds.
/// - `assets` Authored mission resources.
pub(super) async fn verify_rebuilds(assets: &GameAssets) {
    /// Number of full comparisons for each active workload.
    const OBSERVATIONS: usize = 18;
    let mut comparisons = 0;
    for work in [
        Work::Scroll,
        Work::Combat,
        Work::Hud,
        Work::Radar,
        Work::Fade,
        Work::Fit,
        Work::Resize,
    ] {
        let mut cached = Battle::new(assets).unwrap();
        let mut forced = Battle::new(assets).unwrap();
        let mut driver = Driver::new(assets, work);
        let mode = if matches!(work, Work::Hud | Work::Radar | Work::Resize) {
            3
        } else {
            0
        };
        let settings = filter::Settings {
            pixel_filter: mode,
            ..Default::default()
        };
        let mut final_target = None;
        let mut first = None;
        for n in 0..OBSERVATIONS {
            let (scene, view, step) = driver.observe(assets, work, n);
            cached.configure_display(Some(view), settings).unwrap();
            forced.configure_display(Some(view), settings).unwrap();
            let cached_work = cached.render_faded(assets, &scene, step).unwrap();
            if work == Work::Hud && n > 0 {
                assert_eq!(cached_work, 0, "HUD publication changed the indexed world");
            }
            forced.force_redraw();
            forced.render_faded(assets, &scene, step).unwrap();
            let (cached_land, cached_sprites) = cached.audit_layers();
            let (forced_land, forced_sprites) = forced.audit_layers();
            for (layer, a, b) in [
                ("terrain", cached_land, forced_land),
                ("sprites", cached_sprites, forced_sprites),
                (
                    "resolve",
                    cached.color.target.texture.get_texture_data(),
                    forced.color.target.texture.get_texture_data(),
                ),
            ] {
                let first_difference = a
                    .bytes
                    .chunks_exact(4)
                    .zip(b.bytes.chunks_exact(4))
                    .position(|(a, b)| a != b)
                    .map(|at| (at % usize::from(a.width), at / usize::from(a.width)));
                assert_eq!(
                    first_difference, None,
                    "{work:?} rebuild observation {n}, {layer}"
                );
            }
            if matches!(work, Work::Hud | Work::Radar) {
                let destination = final_target
                    .get_or_insert_with(|| super::device::Surface::new(view.extent()).unwrap());
                let cached = super::parity::draw(&mut cached, destination, vec2(80., 120.));
                let forced = super::parity::draw(&mut forced, destination, vec2(80., 120.));
                super::parity::hud_pixels(
                    n as u64,
                    &cached.bytes,
                    &forced.bytes,
                    usize::from(cached.width),
                )
                .expect("first filtered HUD rebuild difference");
            }
            if n == 0 {
                first = Some((scene, view, cached.color.target.texture.get_texture_data()));
            }
            comparisons += 1;
            if n % 6 == 0 {
                next_frame().await;
            }
        }
        let (pinned, view, pixels) = first.unwrap();
        cached.configure_display(Some(view), settings).unwrap();
        cached.render(assets, &pinned).unwrap();
        assert!(
            cached.color.target.texture.get_texture_data().bytes == pixels.bytes,
            "{work:?} older publication changed while pinned"
        );
    }
    info!(
        "audit forced index and color rebuilds={} older_publications=7",
        comparisons
    );
}

/// Keep a live cache across seam crossings, scale changes, replacement of
/// the source bank and recreation of the device. Compare both indexed
/// planes and the resolved surface independently on every observation.
///
/// - `assets` Original terrain and sprite resources used before device recovery.
pub(super) async fn verify_scroll_recovery(assets: &GameAssets) {
    let mut replacement = openburseg::authored_host_assets();
    for byte in &mut replacement.battlefield.atlas.terrain.bytes {
        *byte ^= 0x33;
    }
    let mut cached = Battle::new(assets).unwrap();
    let mut forced = Battle::new(assets).unwrap();
    let mut driver = Driver::new(assets, Work::Scroll);
    for n in 0..24 {
        let (mut scene, view, _) = driver.observe(assets, Work::Scroll, n);
        let view = match n {
            5 | 6 => View {
                scale: 2.5,
                origin: (view.origin.0 + 0.5, view.origin.1 + 0.5),
                ..view
            },
            8 | 9 => View {
                size: (640., 448.),
                ..view
            },
            11 | 12 => View { scale: 3., ..view },
            _ => view,
        };
        assert!(scene.supports(view));
        let pack = if (14..18).contains(&n) {
            scene.generation = 2;
            &replacement
        } else {
            assets
        };
        if n == 20 {
            super::device::FAIL.set(Some("context lost"));
            assert_eq!(cached.render(pack, &scene), Err("context lost"));
            cached = Battle::new(pack).unwrap();
        }
        cached.configure(Some(view)).unwrap();
        forced.configure(Some(view)).unwrap();
        cached.render(pack, &scene).unwrap();
        forced.force_redraw();
        forced.render(pack, &scene).unwrap();
        let (land, sprites) = cached.audit_layers();
        let (full_land, full_sprites) = forced.audit_layers();
        for (name, a, b) in [
            ("terrain", land, full_land),
            ("sprites", sprites, full_sprites),
            (
                "resolve",
                cached.color.target.texture.get_texture_data(),
                forced.color.target.texture.get_texture_data(),
            ),
        ] {
            assert_eq!((a.width, a.height), (b.width, b.height));
            if let Some(i) = a.bytes.iter().zip(&b.bytes).position(|(l, r)| l != r) {
                panic!("scroll recovery {n} {name} byte {i}");
            }
        }
        next_frame().await;
    }
    info!("audit scroll recovery passed observations=24");
}
