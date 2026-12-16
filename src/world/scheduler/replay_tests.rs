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

fn picture_hash(bytes: &[u8]) -> u64 {
    let mut digest = Digest::default();
    digest.bytes(bytes);
    digest.0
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
    mut observe: impl FnMut(Observation<'_>),
) -> Measurements {
    let assets = crate::test_fixtures::mission_return_assets();
    let seed = GameRandom::new([0, 6, 0]);
    let mut simulation = if direct_entry {
        MissionSimulation::load_scenario(&assets, House::Atreides, 5, seed).unwrap()
    } else {
        let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        MissionSimulation::new(world, seed, 0, u64::MAX)
    };
    simulation.world.mission.conditions.ending_flags = 0;
    let mut camera = Camera::new(simulation.world());
    simulation.enable_sound(Preferences::default());
    let mut control = Control::default();
    let navigation = Navigation::new((64, 64));
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(
        &assets,
        simulation.world(),
        camera,
        &control,
        &navigation,
        0,
        0,
    );

    let mut timing = Measurements::default();
    for tick in 1..=120 {
        if direct_entry && tick == 81 {
            simulation = simulation
                .reload_scenario(&assets, House::Atreides, 6)
                .unwrap();
            simulation.world.mission.conditions.ending_flags = 0;
            camera = Camera::new(simulation.world());
            control = Control::default();
            frames.seed_battlefield(
                &assets,
                simulation.world(),
                camera,
                &control,
                &navigation,
                0,
                simulation.display_tick,
            );
        }
        if direct_entry && (12..24).contains(&tick) {
            camera.pan(simulation.world.map.region, 3, 1);
        }
        assert!(
            simulation.sound_tick_projected(&assets, |world, credits, display_tick| {
                frames.observe_battlefield(&assets, world, credits);
                control.reconcile(world);
                frames.prepare_observed_battlefield(
                    &assets,
                    world,
                    camera,
                    &control,
                    &navigation,
                    credits,
                    display_tick,
                );
            }),
            "display observation stopped before tick {tick}"
        );
        let command = match tick {
            2 => Some(Input::A(Cell { x: 23, y: 26 })),
            3 => Some(Input::A(Cell { x: 25, y: 26 })),
            82 if direct_entry => Some(Input::A(Cell { x: 23, y: 26 })),
            83 if direct_entry => Some(Input::A(Cell { x: 25, y: 26 })),
            _ => None,
        };
        let input = command.map(|input| {
            simulation
                .apply_input(&assets, &mut control, input, camera.viewport())
                .unwrap()
        });
        let mut actor_order = Digest::default();
        let progress = if direct_entry {
            simulation.advance_observed(&assets, tick, camera.viewport(), |boundary| {
                actor_order.words(actor_key(boundary));
                false
            })
        } else {
            let start = Instant::now();
            let progress = simulation.advance(&assets, tick, camera.viewport());
            timing.actor += start.elapsed();
            progress
        };
        let Progress::Completed(report) = progress else {
            panic!("tick {tick}: {progress:?}");
        };
        if extra_draw == Some(tick) {
            simulation.random.next_byte();
        }

        let picture = (direct_entry || tick % 10 == 0).then(|| {
            let start = (!direct_entry).then(Instant::now);
            let raster = frames.raster(&assets).unwrap();
            if let Some(start) = start {
                timing.paint += start.elapsed();
            }
            timing.paints += 1;
            picture_hash(black_box(&raster.rgba))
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
    let timing = run_replay(false, None, |step| {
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
    run_replay(true, extra_draw, |step| {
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
    let expected = [
        [
            12439246731440156521,
            9134953085614575711,
            17131323803844131287,
            14995759275540679913,
            9003814389122893039,
            7484757489352029227,
        ],
        [
            13123245717297792677,
            14091641680820601878,
            12372534926534001450,
            11427023768792377685,
            18242793507865052238,
            7770348721690338717,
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
