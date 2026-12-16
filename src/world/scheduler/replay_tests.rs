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

fn picture_hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    })
}

fn replay() -> (Vec<Sample>, Measurements) {
    let assets = crate::test_fixtures::mission_return_assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    world.mission.conditions.ending_flags = 0;
    let camera = Camera::new(&world);
    let mut simulation = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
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

    let mut samples = Vec::new();
    let mut timing = Measurements::default();
    for tick in 1..=120 {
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
            _ => None,
        };
        let input = command.map(|input| {
            simulation
                .apply_input(&assets, &mut control, input, camera.viewport())
                .unwrap()
        });
        let start = Instant::now();
        let progress = simulation.advance(&assets, tick, camera.viewport());
        timing.actor += start.elapsed();
        assert!(
            matches!(progress, Progress::Completed(_)),
            "tick {tick}: {progress:?}"
        );

        let picture = (tick % 10 == 0).then(|| {
            let start = Instant::now();
            let raster = frames.raster(&assets).unwrap();
            timing.paint += start.elapsed();
            timing.paints += 1;
            picture_hash(black_box(&raster.rgba))
        });
        samples.push(Sample {
            progress,
            input,
            rng: simulation.random(),
            units: simulation.world().units().to_vec(),
            buildings: simulation.world().buildings().to_vec(),
            credits: simulation.world().houses[House::Atreides.id()].credits,
            sound: simulation.take_sound_commands(),
            picture,
        });
    }
    (samples, timing)
}

#[test]
fn synthetic_mission_replay() {
    let (reference, _) = replay();
    let (repeated, timing) = replay();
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
