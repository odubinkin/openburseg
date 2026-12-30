use super::*;
use crate::{
    audio::dispatch::{Command, Preferences},
    mission::Cell,
    presentation::live::{navigation::Navigation, Camera, MissionFrames},
    world::control::{Control, Input, InputResult},
};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
struct Sample {
    progress: Progress,
    input: Option<InputResult>,
    rng: GameRandom,
    units: Vec<super::super::Unit>,
    buildings: Vec<super::super::Building>,
    credits: i32,
    sound: Vec<Command>,
    picture: Option<u64>,
}

#[derive(Default)]
struct Measurements {
    actor: Duration,
    paint: Duration,
    paints: usize,
}

#[derive(Clone, Copy)]
struct Digest(u64);

impl Default for Digest {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Digest {
    fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
    }

    fn words(&mut self, values: impl IntoIterator<Item = u64>) {
        for value in values {
            self.bytes(&value.to_le_bytes());
        }
    }
}

// Stable little-endian encoding of the commands sent to Classic.
// Pixel output is checked separately by the device audit.
fn picture_hash(frame: &crate::presentation::Raster) -> u64 {
    let p = frame.picture.as_ref().expect("published game screen");
    let mut d = Digest::default();
    d.words([
        frame.width as u64,
        frame.height as u64,
        frame.fade as u64,
        p.backdrop as u64,
    ]);
    for color in p.colors {
        d.bytes(&color.to_le_bytes());
    }
    for stamps in [&p.planes, &p.sprites] {
        d.words([stamps.len() as u64]);
        for stamp in stamps {
            d.bytes(&stamp.at.0.to_le_bytes());
            d.bytes(&stamp.at.1.to_le_bytes());
            d.bytes(&stamp.tile.0.to_le_bytes());
            d.bytes(&stamp.pixels);
        }
    }
    d.words([p.covered.len() as u64]);
    for &(x, y) in &p.covered {
        d.words([x as u64, y as u64]);
    }
    d.words([p.patches.len() as u64]);
    for &(x, y, rgb) in &p.patches {
        d.words([x as u64, y as u64]);
        d.bytes(&rgb);
    }
    if let Some((index, outline)) = p.radar {
        d.words([index as u64]);
        for r in outline.spans() {
            d.words([r.x as u64, r.y as u64, r.width as u64, r.height as u64]);
        }
    }
    d.0
}

struct Observation<'a> {
    simulation: &'a MissionSimulation,
    camera: Camera,
    report: FrameReport,
    input: Option<InputResult>,
    actor_order: u64,
    sound: Vec<Command>,
    picture: Option<u64>,
}

fn run_replay(
    direct_entry: bool,
    extra_draw: Option<u64>,
    omit_input: Option<u64>,
    mut observe: impl FnMut(Observation<'_>),
) -> Measurements {
    let assets = crate::test_fixtures::mission_return_assets();
    let mut scenario = scenario::Scenario::new(&assets, direct_entry);
    let mut timing = Measurements::default();
    for tick in 1..=120 {
        let mut actor_order = Digest::default();
        let (report, input) = scenario.step(
            &assets,
            tick,
            extra_draw == Some(tick),
            omit_input == Some(tick),
            &mut timing.actor,
            |boundary| actor_order.words(actor_key(boundary)),
        );
        let scenario::Scenario {
            ref mut simulation,
            camera,
            ref frames,
            ..
        } = scenario;
        let picture = (direct_entry || tick % 10 == 0).then(|| {
            let start = (!direct_entry).then(Instant::now);
            let raster = frames.raster(&assets).unwrap();
            if let Some(start) = start {
                timing.paint += start.elapsed();
            }
            timing.paints += 1;
            picture_hash(black_box(&raster))
        });
        let sound = simulation.take_sound_commands();
        observe(Observation {
            simulation: &simulation,
            camera,
            report,
            input,
            actor_order: actor_order.0,
            sound,
            picture,
        });
    }
    timing
}

fn actor_key(boundary: PassBoundary) -> [u64; 2] {
    match boundary {
        PassBoundary::Actor(Actor::Unit(id)) => [0, id.0 as u64],
        PassBoundary::Actor(Actor::Building(id)) => [
            1,
            id.dormant_admission_rank()
                .map_or(id.0 as u64, |rank| (1 << 63) | rank as u64),
        ],
        PassBoundary::Actor(Actor::RetainedTerrain(kind)) => [2, kind.id() as u64],
        PassBoundary::Actor(Actor::Team(index)) => [3, index as u64],
        PassBoundary::Actor(Actor::House(house)) => [4, house.id() as u64],
        PassBoundary::Actor(Actor::Reinforcements) => [5, 0],
        PassBoundary::Actor(Actor::Palace) => [6, 0],
        PassBoundary::Actor(Actor::Visibility) => [7, 0],
        PassBoundary::FieldsFinished => [8, 0],
    }
}

fn replay() -> (Vec<Sample>, Measurements) {
    let mut samples = Vec::new();
    let timing = run_replay(false, None, None, |step| {
        let world = step.simulation.world();
        samples.push(Sample {
            progress: Progress::Completed(step.report),
            input: step.input,
            rng: step.simulation.random(),
            units: world.units().to_vec(),
            buildings: world.buildings().to_vec(),
            credits: world.houses[House::Atreides.id()].credits,
            sound: step.sound,
            picture: step.picture,
        });
    });
    (samples, timing)
}

#[test]
fn synthetic_mission_replay() {
    let (reference, _) = replay();
    let (repeated, timing) = replay();
    assert_eq!(
        reference.len(),
        repeated.len(),
        "replay record count changed"
    );
    for (tick, (expected, actual)) in reference.iter().zip(&repeated).enumerate() {
        assert_eq!(actual, expected, "replay diverged at tick {}", tick + 1);
    }
    assert_eq!(reference.len(), 120);
    assert_eq!(reference[1].input, Some(InputResult::Changed));
    assert_eq!(timing.paints, 12);
    assert!(reference.iter().any(|sample| !sample.sound.is_empty()));
    eprintln!(
        "Synthetic replay: {} actor passes in {:?}, {} paints in {:?}",
        repeated.len(),
        timing.actor,
        timing.paints,
        timing.paint
    );
}

const PHASES: [&str; 6] = ["random", "clock", "actors", "terrain", "sound", "display"];
type Checkpoint = [u64; PHASES.len()];

fn native_checkpoints(extra_draw: Option<u64>) -> Vec<Checkpoint> {
    let mut checkpoints = Vec::new();
    run_replay(true, extra_draw, None, |step| {
        let mut digests = [Digest::default(); PHASES.len()];
        let [random, clock, actors, terrain, sound, display] = &mut digests;
        let simulation = step.simulation;
        let timing = simulation.timing();
        random.bytes(&simulation.random().state());
        clock.words([
            timing.now,
            timing.credit_now,
            timing.phase as u64,
            timing.stock,
            timing.outcome,
        ]);
        clock.words(timing.field);
        clock.words(timing.building);
        clock.words(timing.house);
        let world = simulation.world();
        actors.words([
            step.actor_order,
            world.units().len() as u64,
            world.buildings().len() as u64,
            step.input.map_or(u64::MAX, |input| input as u64),
            step.report.units as u64,
            step.report.moved as u64,
        ]);
        for unit in world.active_fields() {
            actors.words([
                unit.id.0 as u64,
                unit.kind.id() as u64,
                unit.owner.id() as u64,
                u64::from(unit.health),
                unit.order as u64,
                u64::from(unit.heading().units()),
            ]);
            if let Some(position) = unit.position() {
                actors.words([position.x as i64 as u64, position.y as i64 as u64]);
            }
            if let Some(state) = world.scripts.units.get(&unit.id) {
                actors.words([
                    u64::from(state.delay),
                    state.vm.pc().map_or(u64::MAX, u64::from),
                ]);
                actors.words(state.vm.registers.map(|word| word as i64 as u64));
            }
        }
        for building in world.active_buildings() {
            actors.words([
                building.id.0 as u64,
                building.kind.id() as u64,
                building.owner.id() as u64,
                u64::from(building.health),
                building.origin.index() as u64,
            ]);
        }
        for cell in world.map.cells() {
            terrain.words([
                u64::from(cell.ground),
                u64::from(cell.overlay),
                u64::from(cell.revealed),
                cell.unit.map_or(u64::MAX, |id| id.0 as u64),
                cell.building.map_or(u64::MAX, |id| id.0 as u64),
            ]);
        }
        for command in step.sound {
            match command {
                Command::SetMode(mode) => sound.words([3, mode as u64]),
                Command::Start(sequence) => sound.words([0, u64::from(sequence)]),
                Command::Stop(sequence) => sound.words([1, u64::from(sequence)]),
                Command::MuteTrack { sequence, track } => {
                    sound.words([2, u64::from(sequence), u64::from(track)]);
                }
            }
        }
        display.words([
            step.camera.x as i64 as u64,
            step.camera.y as i64 as u64,
            step.picture.unwrap(),
        ]);
        checkpoints.push(digests.map(|digest| digest.0));
    });
    checkpoints
}

#[derive(Debug, PartialEq, Eq)]
enum Divergence {
    Count { reference: usize, candidate: usize },
    Phase { tick: usize, name: &'static str },
}

fn compare(reference: &[Checkpoint], candidate: &[Checkpoint]) -> Result<(), Divergence> {
    if reference.len() != candidate.len() {
        return Err(Divergence::Count {
            reference: reference.len(),
            candidate: candidate.len(),
        });
    }
    for (index, (expected, actual)) in reference.iter().zip(candidate).enumerate() {
        if let Some(phase) = expected.iter().zip(actual).position(|(a, b)| a != b) {
            return Err(Divergence::Phase {
                tick: index + 1,
                name: PHASES[phase],
            });
        }
    }
    Ok(())
}

#[test]
fn native_replay_matches_authored_reference_and_detects_a_changed_stream() {
    let reference = native_checkpoints(None);
    let actual = native_checkpoints(Some(13));
    assert_eq!(
        compare(&reference, &actual),
        Err(Divergence::Phase {
            tick: 13,
            name: "random"
        })
    );
    assert_eq!(
        compare(&reference, &reference[..119]),
        Err(Divergence::Count {
            reference: 120,
            candidate: 119
        })
    );
    let mut extended = reference.clone();
    extended.push(reference[119]);
    assert_eq!(
        compare(&reference, &extended),
        Err(Divergence::Count {
            reference: 120,
            candidate: 121
        })
    );

    // Two native intervals bracket the campaign reload at observation 81.
    let mut observed = [[0; PHASES.len()]; 2];
    for (interval, records) in reference.chunks(80).enumerate() {
        let mut rolling = [Digest::default(); PHASES.len()];
        for record in records {
            for (digest, value) in rolling.iter_mut().zip(record) {
                digest.words([*value]);
            }
        }
        observed[interval] = rolling.map(|digest| digest.0);
    }
    // provenance: Digests from the authored fixture under random stream version 1.
    // Only the display column changed when Classic became the reference.
    let expected = [
        [
            12439246731440156521,
            9134953085614575711,
            17131323803844131287,
            14995759275540679913,
            9003814389122893039,
            13890194622819962491,
        ],
        [
            13123245717297792677,
            14091641680820601878,
            12372534926534001450,
            11427023768792377685,
            18242793507865052238,
            505622496668992506,
        ],
    ];
    for (interval, (observed, expected)) in observed.into_iter().zip(expected).enumerate() {
        for (phase, (observed, expected)) in PHASES.iter().zip(observed.into_iter().zip(expected)) {
            assert_eq!(
                observed,
                expected,
                "native {phase} replay diverged in observations starting at {}",
                1 + interval * 80,
            );
        }
    }
}

mod workloads;

#[test]
fn dropped_command_diverges_at_first_input() {
    let record = |drop| {
        let mut inputs = Vec::new();
        run_replay(true, None, drop, |step| inputs.push(step.input));
        inputs
    };
    let baseline = record(None);
    let altered = record(Some(2));
    assert_eq!(
        baseline
            .iter()
            .zip(&altered)
            .position(|(a, b)| a != b)
            .map(|i| i + 1),
        Some(2)
    );
}

#[test]
fn retained_frame_survives_modal_and_save_boundaries() {
    let assets = crate::test_fixtures::mission_return_assets();
    let mut scenario = scenario::Scenario::new(&assets, true);
    let frames = scenario.observe(&assets, 1);
    let reference = frames.raster(&assets).unwrap();
    assert_eq!(scenario.panel(&assets).width, reference.width);
    assert_eq!(scenario.pause_restore(&assets, 1).width, reference.width);
    assert!(reference == scenario.frames.raster(&assets).unwrap());
}

#[test]
fn retained_scene_never_observes_future_banks() {
    let assets = crate::test_fixtures::mission_return_assets();
    let mut scenario = scenario::Scenario::new(&assets, true);
    let frames = scenario.observe(&assets, 1);
    let scene = frames.scene(7).unwrap();
    assert!(scene.same(&frames.scene(7).unwrap()));
    assert!(!scene.same(&frames.scene(8).unwrap()));
    let expected = frames.raster(&assets).unwrap();
    for tick in 2..=120 {
        let frames = scenario.observe(&assets, tick);
        let next = frames.scene(7).unwrap();
        let mut tiles = 0;
        next.terrain().ground(&assets, |_| tiles += 1).unwrap();
        assert!(tiles > 0);
        assert!(next.picture(&assets).unwrap() == frames.raster(&assets).unwrap());
    }
    assert!(expected == scene.picture(&assets).unwrap());
}

#[test]
fn resized_views_keep_semantic_replay_and_script_budgets() {
    use crate::{
        presentation::live::view::{Mode, View},
        world::scripts::PassPolicy,
    };
    let assets = crate::test_fixtures::mission_return_assets();
    let sample = |resize: bool| {
        let mut samples = Vec::new();
        run_replay(true, None, None, |step| {
            let world = step.simulation.world();
            let logical = step.camera.viewport();
            let n = samples.len();
            let (window, mode) = if resize {
                (
                    [(1280., 720.), (480., 900.), (1920., 1080.)][n % 3],
                    Mode::Extended(1. + (n % 6) as f64),
                )
            } else {
                ((960., 672.), Mode::Classic)
            };
            let view =
                View::new(window, 1.25, step.camera, world.map.region, mode, true, 2.).unwrap();
            let center = (step.camera.x as f64 + 160., step.camera.y as f64 + 112.);
            assert_eq!(view.cell(view.project(center)), step.camera.cell(160, 112));
            let origin = logical.origin;
            assert!(logical.contains(Cell {
                x: origin.x + 10,
                y: origin.y + 7
            }));
            assert!(!logical.contains(Cell {
                x: origin.x + 11,
                y: origin.y
            }));
            assert!(!logical.contains(Cell {
                x: origin.x,
                y: origin.y + 8
            }));
            let budgets: Vec<_> = world
                .units()
                .iter()
                .map(|u| PassPolicy::unit(u, &assets.catalog, House::Atreides, logical).budget())
                .collect();
            samples.push((
                step.report,
                step.input,
                step.simulation.random(),
                step.actor_order,
                step.sound,
                step.camera,
                budgets,
                world.units().to_vec(),
                world.buildings().to_vec(),
            ));
        });
        samples
    };
    assert!(sample(false) == sample(true));
}

#[test]
fn extended_coverage_preserves_classic_history_and_extra_clicks() {
    use crate::presentation::live::view::{Mode, View};
    let assets = crate::test_fixtures::mission_return_assets();
    let mut normal = scenario::Scenario::new(&assets, true);
    let mut wide = scenario::Scenario::new(&assets, true);
    for tick in 1..=24 {
        let camera = wide.camera;
        let view = View::new(
            (1920., 1080.),
            1.,
            camera,
            wide.simulation.world().map.region,
            Mode::Extended(3.),
            true,
            2.,
        )
        .unwrap();
        wide.request_view(view);
        let a = normal.observe(&assets, tick);
        let b = wide.observe(&assets, tick);
        assert!(a.raster(&assets).unwrap() == b.raster(&assets).unwrap());
        let mut count = 0;
        b.published_terrain()
            .unwrap()
            .ground(&assets, |_| count += 1)
            .unwrap();
        assert!(count > 40 * 28);
        assert_eq!(wide.simulation.random(), normal.simulation.random());
        assert_eq!(wide.camera, normal.camera);
    }
    let camera = Camera { x: 800, y: 800 };
    for region in [
        crate::mission::Region::Full,
        crate::mission::Region::Centered,
    ] {
        let view = View::new(
            (1920., 1080.),
            1.,
            camera,
            region,
            Mode::Extended(3.),
            true,
            2.,
        )
        .unwrap();
        for (x, y) in [(-15, 110), (351, 110), (150, -25), (150, 265)] {
            let point = ((camera.x + x) as f64, (camera.y + y) as f64);
            let picked = view.cell(view.project(point)).unwrap();
            assert_eq!(
                (picked.x, picked.y),
                (((camera.x + x) / 32) as u8, ((camera.y + y) / 32) as u8)
            );
            assert!(camera.cell(x, y).is_none());
        }
    }
}
