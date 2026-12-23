//! Drive the host's wheel and presentation decisions with authored observations.
use super::zoom::{complete_observation, projection, WheelInput, ZoomDelta};
use openburseg::{
    assets::GameAssets,
    mission::{House, Region},
    pause::Graphics,
    presentation::live::{
        navigation::Navigation,
        scene::Scene,
        view::{Capture, View, ViewPreferences},
        Camera, MissionFrames,
    },
    world::{control::Control, World},
};

/// Fixed window extent used in wheel trials.
const WINDOW: (f64, f64) = (960., 672.);
/// Drawable pixels per window unit for the trials.
const DPI: f64 = 1.;

/// Outcome of choosing a projection for the current refresh.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Choice {
    /// The requested zoom projection was displayed.
    Target,
    /// A complete intermediate projection was displayed.
    Intermediate,
    /// Coverage could not advance the displayed zoom toward the target.
    UngainedCoverage,
    /// Usable intermediate coverage was skipped.
    SkippedUsable,
}

/// Input, coverage and presentation recorded at one window refresh.
#[derive(Clone, Copy, Debug)]
struct Refresh {
    /// Elapsed milliseconds since the start of the gesture.
    ms: u32,
    /// Wheel delta sampled on this refresh.
    input: f32,
    /// Fractional input remaining after whole steps were consumed.
    remainder: f32,
    /// Requested zoom step after accepting the current input.
    target: u8,
    /// Capture prepared for a later publication.
    prepared: Capture,
    /// Capture available in the latest published scene.
    published: Capture,
    /// Zoom step represented by the displayed projection.
    displayed: u8,
    /// Camera carried by the newest battlefield observation.
    camera: Camera,
    /// Revision of the newest battlefield observation.
    observation: u32,
    /// Revision of the battlefield observation actually shown.
    shown_observation: u32,
    /// Classification of the selected presentation.
    choice: Choice,
}

/// Author the next input and drive the actual publication clock order.
pub(super) struct Wheel {
    /// Retained battlefield publications and pending coverage.
    frames: MissionFrames,
    /// Deterministic world used to prepare each publication.
    world: World,
    /// Camera used to seed and prepare observations.
    camera: Camera,
    /// Pointer and navigation state carried by the fixture.
    navigation: Navigation,
    /// Graphics preferences updated by host zoom input.
    graphics: Graphics,
    /// Fractional wheel input and direction.
    input: WheelInput,
    /// Coverage preferences prepared for the next publication.
    prepared: ViewPreferences,
    /// Coverage preferences from the most recent publication.
    published: ViewPreferences,
    /// Last displayed scene and its projection.
    shown: (Scene, View),
    /// Number of logical publication ticks driven so far.
    tick: u32,
    /// Whether to prepare coverage for one extra outward step.
    lookahead: bool,
}

impl Wheel {
    /// Seed a wheel audit at the specified region and zoom.
    ///
    /// - `assets` Mission and graphics resources.
    /// - `region` Map bounds for the test scene.
    /// - `starting_zoom` Initial zoom step.
    ///
    /// Returns a driver with a complete initial observation.
    pub(super) fn new(assets: &GameAssets, region: Region, starting_zoom: u8) -> Self {
        Self::with_lookahead(assets, region, starting_zoom, false)
    }

    /// Seed a wheel trial with optional extra coverage preparation.
    ///
    /// - `assets` Game resources used to build the world and first scene.
    /// - `region` Map bounds for the fixture.
    /// - `starting_zoom` Initial zoom step.
    /// - `lookahead` Whether to prepare the next outward step early.
    ///
    /// Returns the initialized driver and its first displayed scene.
    fn with_lookahead(
        assets: &GameAssets,
        region: Region,
        starting_zoom: u8,
        lookahead: bool,
    ) -> Self {
        let mut world = World::from_assets(assets, House::Atreides, 5).unwrap();
        world.map.region = region;
        let center = i32::from(region.margin()) * 32 + region.side() as i32 * 16;
        let camera = Camera {
            x: center - 160,
            y: center - 112,
        };
        let navigation = Navigation::new((40, 90));
        let mut graphics = Graphics {
            native: true,
            extended: true,
            zoom: starting_zoom,
            ..Default::default()
        };
        let mut input = WheelInput::default();
        let prefs = projection(
            &mut graphics,
            &mut input,
            ZoomDelta::Wheel(0.),
            WINDOW,
            DPI,
            region,
            None,
        )
        .unwrap();
        let coverage = coverage(prefs, graphics, region, lookahead);
        let mut frames = MissionFrames::default();
        frames.request_view(Some(coverage));
        frames.seed_battlefield(
            assets,
            &world,
            camera,
            &Control::default(),
            &navigation,
            0,
            0,
        );
        let shown = (
            frames.scene(1).unwrap(),
            prefs.project(camera, region).unwrap(),
        );
        Self {
            frames,
            world,
            camera,
            navigation,
            graphics,
            input,
            prepared: coverage,
            published: coverage,
            shown,
            tick: 0,
            lookahead,
        }
    }

    /// Advance one refresh and expose the picture selected by the host.
    ///
    /// - `assets` Resources used to prepare battlefield updates.
    /// - `input` Wheel delta for this refresh.
    /// - `ticks` Logical ticks elapsed since the preceding refresh.
    /// - `ms` Elapsed milliseconds in the trial.
    ///
    /// Returns the scene and view selected for display.
    pub(super) fn step(
        &mut self,
        assets: &GameAssets,
        input: f32,
        ticks: u32,
        ms: u32,
    ) -> (Scene, View) {
        self.sample(assets, input, ticks, ms).1
    }

    /// Drive input, publication and presentation in host order and record the decision.
    ///
    /// - `assets` Resources used by battlefield preparation.
    /// - `input` Wheel delta sampled at this refresh.
    /// - `ticks` Logical ticks to process before selecting the next picture.
    /// - `ms` Elapsed trial time in milliseconds.
    ///
    /// Returns the refresh record and the scene-view pair that was displayed.
    fn sample(
        &mut self,
        assets: &GameAssets,
        input: f32,
        ticks: u32,
        ms: u32,
    ) -> (Refresh, (Scene, View)) {
        let region = self.world.map.region;
        let request = projection(
            &mut self.graphics,
            &mut self.input,
            ZoomDelta::Wheel(input),
            WINDOW,
            DPI,
            region,
            Some(self.shown.1),
        );
        let expanded = coverage(request.unwrap(), self.graphics, region, self.lookahead);
        self.frames.request_view(Some(expanded));
        for _ in 0..ticks {
            self.frames.observe_battlefield(assets, &mut self.world, 0);
            self.published = self.prepared;
            self.tick += 1;
            self.frames.prepare_observed_battlefield(
                assets,
                &mut self.world,
                self.camera,
                &Control::default(),
                &self.navigation,
                0,
                self.tick,
            );
            self.prepared = expanded;
        }

        let latest = self.frames.scene(1).unwrap();
        let sprites = latest.sprites();
        let old = self.shown.1.scale;
        let target = request.unwrap().project(sprites.camera, region).unwrap();
        let candidate = self.published.project(sprites.camera, region).unwrap();
        let covers_target = latest.supports(target);
        let toward = |scale: f64| {
            (target.scale < old && (target.scale..old).contains(&scale))
                || (target.scale > old && scale > old && scale <= target.scale)
        };
        let useful =
            self.input.direction <= 0 && latest.supports(candidate) && toward(candidate.scale);

        let (scene, view) = complete_observation(
            latest.clone(),
            request,
            Some((&self.shown.0, Some(self.shown.1))),
            self.input.direction,
            false, // The trial uses a fixed camera with no pending mouse anchor.
        )
        .unwrap();
        let view = view.unwrap();
        assert!(scene.supports(view));
        assert_eq!(view.region, scene.sprites().region);
        assert_eq!(view.ui, target.ui);
        let choice = if covers_target {
            assert!(scene.same(&latest));
            assert_eq!(view, target);
            Choice::Target
        } else if toward(view.scale) && scene.same(&latest) {
            Choice::Intermediate
        } else if useful {
            Choice::SkippedUsable
        } else {
            Choice::UngainedCoverage
        };
        let prepared = self
            .prepared
            .project(self.camera, region)
            .unwrap()
            .capture()
            .union(Capture::logical(self.camera));
        let displayed =
            (100. * view.scale / View::classic(WINDOW, DPI, false).unwrap().scale).round() as u8;
        let refresh = Refresh {
            ms,
            input,
            remainder: self.input.remainder,
            target: self.graphics.zoom,
            prepared,
            published: latest.capture(),
            displayed,
            camera: sprites.camera,
            observation: sprites.tick,
            shown_observation: scene.sprites().tick,
            choice,
        };
        self.shown = (scene.clone(), view);
        (refresh, (scene, view))
    }
}

/// Measure one additional accepted wheel step without changing the request.
///
/// - `prefs` Current requested view preferences.
/// - `graphics` Copy of the graphics state used to calculate the next step.
/// - `region` Map region that constrains zoom.
/// - `lookahead` Whether to simulate the extra outward step.
///
/// Returns the preferences used for coverage preparation.
fn coverage(
    prefs: ViewPreferences,
    mut graphics: Graphics,
    region: Region,
    lookahead: bool,
) -> ViewPreferences {
    if lookahead {
        projection(
            &mut graphics,
            &mut WheelInput::default(),
            ZoomDelta::Wheel(-1.),
            WINDOW,
            DPI,
            region,
            None,
        )
        .unwrap()
    } else {
        prefs
    }
}

/// Compare retained coverage and first-motion latency with and without lookahead.
///
/// - `assets` Game resources used to seed each wheel trial.
fn lookahead_trial(assets: &GameAssets) {
    /// Calculate a capture rectangle's area in battlefield pixels.
    ///
    /// - `rect` Rectangle with exclusive end coordinates.
    ///
    /// Returns its width times height.
    fn area(rect: Capture) -> i32 {
        (rect.end.0 - rect.start.0) * (rect.end.1 - rect.start.1)
    }
    for (region, starting) in [(Region::Full, 40), (Region::Centered, 56)] {
        for lookahead in [false, true] {
            for run in 0..=3 {
                let mut wheel = Wheel::with_lookahead(assets, region, starting, lookahead);
                let mut peak_area = 0;
                let mut total_area = 0;
                let mut peak_cells = 0;
                let mut latency = None;
                let allocated = super::allocations::bytes();
                let start = macroquad::prelude::get_time();
                for i in 0..12 {
                    let (sample, (scene, _)) =
                        wheel.sample(assets, if i < 7 { -1. } else { 0. }, 1, i * 20);
                    peak_cells = peak_cells.max(scene.terrain().audit_cell_bytes());
                    let prepared = area(sample.prepared);
                    total_area += prepared;
                    peak_area = peak_area.max(prepared);
                    if sample.displayed != starting {
                        latency.get_or_insert(sample.ms);
                    }
                }
                if run != 0 {
                    macroquad::prelude::info!(
                        "audit lookahead region={region:?} one_step={lookahead} run={run} prep_ms={:.3} total_capture_pixels={total_area} peak_capture_pixels={peak_area} peak_terrain_cell_bytes={peak_cells} requested_bytes={} first_motion_ms={latency:?}",
                        (macroquad::prelude::get_time() - start) * 1000. / 12.,
                        super::allocations::bytes() - allocated,
                    );
                }
            }
        }
    }
}

/// Replay a short gesture with a fixed number of ticks between inputs.
///
/// - `assets` Resources used to seed and advance the scene.
/// - `ticks` Publication ticks between refreshes after the first.
/// - `inward` Whether the gesture zooms in.
///
/// Returns the observations in refresh order.
fn exact(assets: &GameAssets, ticks: u32, inward: bool) -> Vec<Refresh> {
    let mut wheel = Wheel::new(assets, Region::Full, if inward { 88 } else { 100 });
    let direction = if inward { 1. } else { -1. };
    [0., direction, direction, direction, 0.]
        .into_iter()
        .enumerate()
        .map(|(i, delta)| {
            wheel
                .sample(assets, delta, if i == 0 { 0 } else { ticks }, i as u32 * 20)
                .0
        })
        .collect()
}

/// Replay a gesture at a fixed refresh rate against the 50 Hz mission clock.
///
/// - `assets` Resources used to seed and advance the trial.
/// - `hz` Window refreshes per second.
/// - `inward` Whether wheel input requests a closer view.
///
/// Returns the recorded refreshes in chronological order.
fn scheduled(assets: &GameAssets, hz: u32, inward: bool) -> Vec<Refresh> {
    let mut wheel = Wheel::new(assets, Region::Full, if inward { 52 } else { 100 });
    let mut time_tick = 0;
    (0..=hz / 2)
        .map(|i| {
            let next = i * 50 / hz;
            let direction = if inward { 1. } else { -1. };
            let delta = if (1..=12).contains(&i) { direction } else { 0. };
            let result = wheel
                .sample(assets, delta, next - time_tick, i * 1000 / hz)
                .0;
            time_tick = next;
            result
        })
        .collect()
}

/// Report visible motion and settlement across a captured wheel trace.
///
/// - `name` Label for the log output.
/// - `frames` Refreshes in chronological order, including wheel input.
fn summary(name: &str, frames: &[Refresh]) {
    let first_input = frames.iter().position(|f| f.input != 0.).unwrap();
    let last_input = frames.iter().rposition(|f| f.input != 0.).unwrap();
    let last_target = frames[last_input].target;
    let first_motion =
        (first_input..frames.len()).find(|&i| frames[i - 1].displayed != frames[i].displayed);
    let settle = (last_input..frames.len()).find(|&i| frames[i].displayed == last_target);
    let mut stationary = 0;
    let mut worst_hold = 0;
    let mut largest_step = 0;
    let mut reversals = 0;
    let mut direction = 0;
    let mut coalesced = 0;
    for (i, pair) in frames.windows(2).enumerate() {
        let change = i32::from(pair[1].displayed) - i32::from(pair[0].displayed);
        largest_step = largest_step.max(change.abs());
        coalesced += (change.abs() / 4 - 1).max(0);
        if change != 0 {
            reversals += usize::from(direction != 0 && direction != change.signum());
            direction = change.signum();
        }
        if (first_input..=last_input).contains(&(i + 1)) {
            stationary = if change == 0 {
                stationary + pair[1].ms - pair[0].ms
            } else {
                0
            };
            worst_hold = worst_hold.max(stationary);
        }
    }
    let skipped = frames
        .iter()
        .filter(|f| f.choice == Choice::SkippedUsable)
        .map(|f| f.observation)
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let waiting = frames
        .iter()
        .filter(|f| f.choice == Choice::UngainedCoverage)
        .count();
    macroquad::prelude::info!(
        "audit zoom {name} first_motion={:?} settle={:?} worst_hold_ms={worst_hold} largest_step={largest_step} reversals={reversals} coalesced={coalesced} skipped_usable={skipped} waiting={waiting}",
        first_motion.map(|i| (i - first_input, frames[i].ms - frames[first_input].ms)),
        settle.map(|i| (i - last_input, frames[i].ms - frames[last_input].ms)),
    );
}

/// Run and report the deterministic wheel and publication trials.
///
/// - `assets` Game resources shared by all wheel fixtures.
pub(super) fn report(assets: &GameAssets) {
    let frames = exact(assets, 1, false);
    for (i, pair) in frames.windows(2).enumerate() {
        let [previous, next] = pair else {
            unreachable!()
        };
        assert_eq!(
            next.published, previous.prepared,
            "publication {}",
            next.observation
        );
        assert_eq!(next.camera, previous.camera, "camera {}", next.observation);
        assert_eq!(next.remainder, 0., "wheel remainder at refresh {}", i + 1);
        assert!(next.shown_observation <= next.observation);
    }
    summary("exact-out", &frames);
    summary("exact-in", &exact(assets, 1, true));
    for hz in [60, 120] {
        summary(&format!("{hz}Hz-out"), &scheduled(assets, hz, false));
        summary(&format!("{hz}Hz-in"), &scheduled(assets, hz, true));
    }
    lookahead_trial(assets);
}

#[test]
fn zoom_out_presents_complete_intermediate_publications() {
    let assets = openburseg::authored_host_assets();
    let shown = |frames: Vec<Refresh>| frames.iter().map(|f| f.displayed).collect::<Vec<_>>();
    let delayed = exact(&assets, 1, false);
    assert_eq!(shown(delayed.clone()), [100, 100, 96, 92, 88]);
    assert_eq!(
        delayed.iter().map(|f| f.choice).collect::<Vec<_>>(),
        [
            Choice::Target,
            Choice::UngainedCoverage,
            Choice::Intermediate,
            Choice::Intermediate,
            Choice::Target,
        ]
    );
    assert_eq!(shown(exact(&assets, 0, false)), [100; 5]);
    assert_eq!(shown(exact(&assets, 3, false)), [100, 96, 92, 88, 88]);
    for ticks in [0, 1, 3] {
        assert_eq!(shown(exact(&assets, ticks, true)), [88, 92, 96, 100, 100]);
    }
    for hz in [60, 120] {
        let out = scheduled(&assets, hz, false);
        assert!(
            out.iter().all(|f| f.choice != Choice::SkippedUsable),
            "{hz} Hz"
        );
        assert_eq!(out.last().unwrap().displayed, 52);
        assert!(out.windows(2).all(|p| p[1].displayed <= p[0].displayed));
        assert!(out
            .iter()
            .skip(12)
            .filter(|f| f.choice == Choice::Target)
            .all(|f| f.displayed == 52));
        assert!(scheduled(&assets, hz, true)
            .iter()
            .all(|f| f.choice == Choice::Target));
    }
}

#[test]
fn zoom_reversal_coalesces_with_pending_coverage() {
    let assets = openburseg::authored_host_assets();
    for region in [Region::Full, Region::Centered] {
        let mut wheel = Wheel::new(&assets, region, 100);
        // No publication during the first coarse gesture. Preparations then
        // trail the request while the next refresh samples the opposite way.
        assert_eq!(wheel.sample(&assets, -43., 0, 0).0.displayed, 100);
        assert_eq!(wheel.sample(&assets, -1., 1, 20).0.displayed, 100);
        assert_eq!(wheel.sample(&assets, -1., 1, 40).0.displayed, 92);
        let reverse = wheel.sample(&assets, 1., 0, 60).0;
        assert_eq!(
            (reverse.target, reverse.displayed, reverse.choice),
            (96, 96, Choice::Target)
        );
        let inward = wheel.sample(&assets, 1., 0, 61).0;
        assert_eq!((inward.target, inward.displayed), (100, 100));

        // A fractional reversal cancels the pending outward step even if
        // that wider publication arrives on the reversal refresh.
        let mut wheel = Wheel::new(&assets, region, 100);
        assert_eq!(wheel.sample(&assets, -1., 1, 80).0.displayed, 100);
        assert_eq!(wheel.sample(&assets, -0.75, 0, 81).0.remainder, -0.75);
        let fractional = wheel.sample(&assets, 0.5, 1, 100).0;
        assert_eq!(
            (
                fractional.remainder,
                fractional.target,
                fractional.displayed
            ),
            (0.5, 100, 100)
        );
    }
}

#[test]
fn zoom_reprojects_a_moving_observation_with_its_camera() {
    let assets = openburseg::authored_host_assets();
    for region in [Region::Full, Region::Centered] {
        let mut wheel = Wheel::new(&assets, region, 100);
        let old = wheel.shown.1;
        wheel.camera.pan(region, 19, -16);
        wheel.step(&assets, 0., 1, 20);
        let (scene, next) = wheel.step(&assets, -1., 1, 40);
        assert_eq!(next.scale, old.scale);
        assert_ne!(next.origin, old.origin);
        assert_eq!(scene.sprites().camera, wheel.camera);
        assert_eq!(next, wheel.published.project(wheel.camera, region).unwrap());
        let (scene, wider) = wheel.step(&assets, 0., 1, 60);
        assert!(wider.scale < next.scale && scene.supports(wider));
    }
}

/// Observe actual Macroquad wheel events while presenting the authored mission.
/// Browser events arrive through the canvas listener. The native entry is an
/// interactive hardware check using the same accumulated input.
///
/// - `assets` Game resources for the interactive battlefield.
/// - `browser` Whether to use the browser event count and timeout.
///
/// Returns whether the trial observed the expected wheel and zoom changes.
pub(super) async fn device_events(assets: &GameAssets, browser: bool) -> bool {
    use macroquad::prelude::*;
    let mut wheel = Wheel::new(assets, Region::Full, 100);
    wheel.world.hide_shroud = true;
    let mut battle = super::battle::Battle::new(assets).unwrap();
    let mut frames = vec![wheel.sample(assets, 0., 0, 0).0];
    let start = get_time();
    let deadline = if browser { 20. } else { 60. };
    let needed = if browser { 8 } else { 1 };
    let mut time_tick = 0;
    let mut counts = [0; 2];
    let mut reversal = None;
    let mut before_reversal = 100;
    let mut outbound = false;
    let mut inbound = false;
    let mut latest_input = 0;
    let mut complete = false;
    if !browser {
        prevent_quit();
    }
    info!("audit wheel device ready browser={}", browser);
    while get_time() - start < deadline && !is_key_pressed(KeyCode::Escape) && !is_quit_requested()
    {
        let delta = mouse_wheel().1;
        let ms = ((get_time() - start) * 1000.) as u32;
        let ticks = ms / 20 - time_tick;
        time_tick += ticks;
        if delta < 0. {
            counts[0] += 1;
            latest_input = ms;
        } else if delta > 0. {
            if outbound && reversal.is_none() {
                reversal = Some(frames.len());
                before_reversal = frames.last().unwrap().displayed;
            }
            counts[1] += 1;
            latest_input = ms;
        }
        let (sample, (scene, view)) = wheel.sample(assets, delta, ticks, ms);
        if !outbound && sample.displayed < 100 {
            outbound = true;
            info!("audit wheel visible outward scale={}", sample.displayed);
        }
        if !inbound && reversal.is_some() && sample.displayed > before_reversal {
            inbound = true;
            info!("audit wheel visible inward scale={}", sample.displayed);
        }
        battle.configure(Some(view)).unwrap();
        battle.render(assets, &scene).unwrap();
        let color = battle.color.target.texture.clone();
        battle.compose(
            &color,
            None,
            vec2(screen_width(), screen_height()),
            screen_dpi_scale(),
        );
        if !browser {
            let instruction = if inbound {
                "INWARD ZOOM REGISTERED"
            } else if outbound {
                "OUTWARD ZOOM REGISTERED. NOW SCROLL IN."
            } else {
                "SCROLL UNTIL THE DISPLAYED PERCENTAGE DECREASES"
            };
            draw_text(instruction, 12., 25., 22., WHITE);
            draw_text(
                &format!(
                    "DISPLAYED {}%   REQUESTED {}%",
                    sample.displayed, sample.target
                ),
                12.,
                50.,
                20.,
                WHITE,
            );
        }
        frames.push(sample);
        if counts[0] >= needed
            && counts[1] >= needed
            && inbound
            && sample.displayed == sample.target
            && ms.saturating_sub(latest_input) >= 100
        {
            complete = true;
            break;
        }
        next_frame().await;
    }

    // Submit the last composed draw before retiring its materials.
    set_default_camera();
    if let Some(reverse) = reversal.filter(|_| inbound) {
        let first_negative = frames.iter().position(|f| f.input < 0.).unwrap();
        let mut outward = frames[first_negative.saturating_sub(1)..reverse].to_vec();
        outward[0].input = 0.;
        summary("device-out", &outward);
        summary("device-in", &frames[reverse.saturating_sub(1)..]);
    }
    info!(
        "audit wheel device browser={} outward_samples={} inward_samples={} visible_outward={} visible_inward={} passed={}",
        browser, counts[0], counts[1], outbound, inbound, complete,
    );
    complete
}
