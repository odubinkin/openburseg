//! Drive the host's wheel and presentation decisions with authored observations.
use super::zoom::{complete_observation, projection};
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

const WINDOW: (f64, f64) = (960., 672.);
const DPI: f64 = 1.;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Choice {
    Target,
    Intermediate,
    UngainedCoverage,
    SkippedUsable,
}

#[derive(Clone, Copy, Debug)]
struct Refresh {
    ms: u32,
    input: f32,
    remainder: f32,
    target: u8,
    prepared: Capture,
    published: Capture,
    displayed: u8,
    camera: Camera,
    observation: u32,
    shown_observation: u32,
    choice: Choice,
}

/// Exact requested capture, using the actual publication clock order.
pub(super) struct Wheel {
    frames: MissionFrames,
    world: World,
    camera: Camera,
    navigation: Navigation,
    graphics: Graphics,
    remainder: f32,
    prepared: ViewPreferences,
    published: ViewPreferences,
    shown: (Scene, View),
    tick: u32,
}

impl Wheel {
    pub(super) fn new(assets: &GameAssets, region: Region, starting_zoom: u8) -> Self {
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
        let mut remainder = 0.;
        let prefs = projection(&mut graphics, &mut remainder, 0., WINDOW, DPI, region).unwrap();
        let mut frames = MissionFrames::default();
        frames.request_view(Some(prefs));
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
            remainder,
            prepared: prefs,
            published: prefs,
            shown,
            tick: 0,
        }
    }

    pub(super) fn step(
        &mut self,
        assets: &GameAssets,
        input: f32,
        ticks: u32,
        ms: u32,
    ) -> (Scene, View) {
        self.sample(assets, input, ticks, ms).1
    }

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
            &mut self.remainder,
            input,
            WINDOW,
            DPI,
            region,
        );
        self.frames.request_view(request);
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
            self.prepared = request.unwrap();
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
        let useful = latest.supports(candidate) && toward(candidate.scale);

        let (scene, view) = complete_observation(
            latest.clone(),
            request,
            Some((&self.shown.0, Some(self.shown.1))),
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
            remainder: self.remainder,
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
}

#[test]
fn zoom_baseline_skips_complete_intermediate_publications() {
    let assets = openburseg::authored_host_assets();
    let shown = |frames: Vec<Refresh>| frames.iter().map(|f| f.displayed).collect::<Vec<_>>();
    let delayed = exact(&assets, 1, false);
    assert_eq!(shown(delayed.clone()), [100, 100, 100, 100, 88]);
    assert_eq!(
        delayed.iter().map(|f| f.choice).collect::<Vec<_>>(),
        [
            Choice::Target,
            Choice::UngainedCoverage,
            Choice::SkippedUsable,
            Choice::SkippedUsable,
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
            out.iter().any(|f| f.choice == Choice::SkippedUsable),
            "{hz} Hz"
        );
        assert_eq!(out.last().unwrap().displayed, 52);
        assert!(scheduled(&assets, hz, true)
            .iter()
            .all(|f| f.choice == Choice::Target));
    }
}
