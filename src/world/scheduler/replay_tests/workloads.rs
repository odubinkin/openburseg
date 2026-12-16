use super::*;
use crate::{
    emc::StackValue,
    mission::{FieldKind, Heading},
    world::{
        allocation::FieldPresence,
        combat::ImpactCue,
        geometry::{Direction, Position},
        live::RouteProgress,
        map::{FieldMarker, MapContact, MissionSprite},
        route::RouteError,
        scripts::ScriptState,
        traversal::Target,
    },
};

const RECORD_FIELDS: [(&str, &str); 16] = [
    ("scheduler", "progress"),
    ("scheduler", "visit_order"),
    ("scheduler", "clocks"),
    ("random", "stream_state"),
    ("actors", "units_and_buildings"),
    ("actors", "admissions"),
    ("actors", "script_contexts"),
    ("terrain", "cells"),
    ("terrain", "contact_order"),
    ("terrain", "active_effects"),
    ("input", "requested_and_committed"),
    ("audio", "commands"),
    ("display", "camera"),
    ("display", "publication"),
    ("display", "palette"),
    ("display", "pixels"),
];

const TICKS: u64 = 48;
const RETRY_TICK: u64 = 21;
const INTERVAL: usize = 12;
const ABSENT: u64 = u64::MAX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Record {
    tick: u64,
    observation: u8,
    fields: [u64; RECORD_FIELDS.len()],
}

fn signed(value: impl Into<i64>) -> u64 {
    value.into() as u64
}

fn point(value: Option<Position>) -> [u64; 2] {
    value.map_or([ABSENT; 2], |p| [signed(p.x), signed(p.y)])
}

fn optional<T>(value: Option<T>, encode: impl FnOnce(T) -> u64) -> u64 {
    value.map_or(ABSENT, encode)
}

fn script(digest: &mut Digest, state: &ScriptState) {
    let vm = &state.vm;
    digest.words([
        vm.module() as u64,
        u64::from(state.delay),
        optional(vm.pc(), u64::from),
        signed(vm.result),
        vm.frame_base() as u64,
        optional(vm.pending_callback(), |req| u64::from(req.slot)),
        vm.stack().len() as u64,
    ]);
    digest.words(vm.registers.map(signed));
    for value in vm.stack() {
        digest.words(match *value {
            StackValue::Word(word) => [0, signed(word)],
            StackValue::ReturnAddress(pc) => [1, u64::from(pc)],
            StackValue::SavedFrame(index) => [2, index as u64],
        });
    }
}

fn input_key(input: Option<Input>) -> [u64; 2] {
    match input {
        None => [0, 0],
        Some(Input::A(cell)) => [1, cell.index() as u64],
        Some(Input::B) => [2, 0],
        Some(Input::Product(product)) => [3, signed(product)],
    }
}

fn sound_key(command: Command) -> [u64; 3] {
    match command {
        Command::SetMode(mode) => [3, mode as u64, 0],
        Command::Start(sequence) => [0, u64::from(sequence), 0],
        Command::Stop(sequence) => [1, u64::from(sequence), 0],
        Command::MuteTrack { sequence, track } => [2, u64::from(sequence), u64::from(track)],
    }
}

struct Observed<'a> {
    tick: u64,
    observation: u8,
    visits: Digest,
    progress: Progress,
    input: Option<Input>,
    input_result: Option<InputResult>,
    route: Option<RouteError>,
    contacts: Vec<MapContact>,
    commands: Vec<Command>,
    simulation: &'a MissionSimulation,
    camera: Camera,
    frames: &'a MissionFrames,
}

fn record(assets: &GameAssets, observation: Observed<'_>) -> Record {
    let Observed {
        tick,
        observation,
        visits,
        progress,
        input,
        input_result,
        route,
        contacts,
        commands,
        simulation,
        camera,
        frames,
    } = observation;
    let world = simulation.world();
    let mut digests = [Digest::default(); RECORD_FIELDS.len()];
    let [
        status,
        order,
        clock,
        random,
        actors,
        admissions,
        scripts,
        terrain,
        contact,
        effects,
        controls,
        sound,
        view,
        publication,
        palette,
        pixels,
    ] = &mut digests;
    *order = visits;
    let report = match progress {
        Progress::Completed(report) => {
            status.words([0]);
            report
        }
        Progress::Blocked { report, at } => {
            status.words([
                1,
                u64::from(at.reason == BlockReason::Host(HostError::MissingContext)),
            ]);
            status.words(actor_key(PassBoundary::Actor(at.actor)));
            report
        }
        other => panic!("unexpected authored progress at {tick}: {other:?}"),
    };
    status.words([
        report.tick,
        report.elapsed_ticks,
        report.phase as u64,
        u64::from(report.interrupted),
        u64::from(report.secondary_skipped),
        report.units as u64,
        report.moved as u64,
        report.buildings as u64,
        report.teams as u64,
        report.houses as u64,
        simulation.outcome() as u64,
        optional(report.outcome, |outcome| outcome as u64),
    ]);
    let time = simulation.timing();
    clock.words([
        time.now,
        time.credit_now,
        time.phase as u64,
        time.stock,
        time.outcome,
    ]);
    clock.words(time.field);
    clock.words(time.building);
    clock.words(time.house);
    random.bytes(&simulation.random().state());

    actors.words([world.units().len() as u64, world.buildings().len() as u64]);
    let mut fields = world.active_fields().collect::<Vec<_>>();
    fields.sort_unstable_by_key(|unit| unit.id);
    for unit in fields {
        actors.words([
            unit.id.0 as u64,
            unit.kind.id() as u64,
            unit.owner.id() as u64,
            u64::from(unit.health),
            unit.order as u64,
            u64::from(unit.heading().units()),
        ]);
        actors.words(point(unit.position()));
        actors.words(point(unit.motion.destination));
        admissions.words([
            unit.id.0 as u64,
            optional(world.field_allocations.global_rank(unit.id), |rank| {
                rank as u64
            }),
        ]);
    }
    let mut buildings = world.active_buildings().collect::<Vec<_>>();
    buildings.sort_unstable_by_key(|building| building.id);
    for building in buildings {
        actors.words([
            building.id.0 as u64,
            building.kind.id() as u64,
            building.owner.id() as u64,
            u64::from(building.health),
            building.origin.index() as u64,
        ]);
        admissions.words([
            building.id.0 as u64,
            optional(building.admission, |rank| rank as u64),
        ]);
    }
    admissions.words([world.build_roster.len() as u64]);
    admissions.words(world.build_roster.iter().map(|rank| *rank as u64));
    for house in &world.houses {
        actors.words([signed(house.credits), u64::from(house.technology)]);
    }
    for (id, script_state) in &world.scripts.units {
        scripts.words([0, id.0 as u64]);
        script(scripts, script_state);
    }
    for (id, script_state) in &world.scripts.buildings {
        scripts.words([1, id.0 as u64]);
        script(scripts, script_state);
    }
    for (index, script_state) in world.scripts.teams.iter().enumerate() {
        scripts.words([2, index as u64]);
        script(scripts, script_state);
    }

    for cell in world.map.cells() {
        terrain.words([
            u64::from(cell.ground),
            u64::from(cell.overlay),
            u64::from(cell.revealed),
            optional(cell.owner, |owner| owner.id() as u64),
            optional(cell.unit, |id| id.0 as u64),
            optional(cell.building, |id| id.0 as u64),
            optional(cell.shared_admission(), |rank| rank as u64),
            u64::from(cell.has_field_registration()),
            u64::from(cell.has_building_registration()),
        ]);
    }
    contact.words(world.house_automation.map(u64::from));
    for item in contacts {
        contact.words(match item {
            MapContact::Field(FieldMarker::Issued(id)) => [0, id.0 as u64],
            MapContact::Field(FieldMarker::Unissued(rank)) => [1, rank as u64],
            MapContact::BuildingAt(cell) => [2, cell.index() as u64],
        });
    }
    for effect in world.map.sprite_animations() {
        effects.words([
            effect.id,
            optional(effect.publication, |id| id),
            u64::from(effect.effect),
            signed(effect.position.x),
            signed(effect.position.y),
            effect.owner.id() as u64,
            u64::from(effect.slot),
            signed(effect.remaining),
            effect.frame_index as u64,
        ]);
    }

    controls.words(input_key(input));
    controls.words([
        optional(input_result, |value| value as u64),
        optional(route, |value| value as u64),
    ]);
    sound.words([commands.len() as u64]);
    for command in commands {
        sound.words(sound_key(command));
    }
    let published = frames.published().unwrap();
    view.words([
        signed(camera.x),
        signed(camera.y),
        signed(published.camera.x),
        signed(published.camera.y),
    ]);
    publication.words([
        u64::from(simulation.session_display_tick()),
        u64::from(published.tick),
    ]);
    palette.words(assets.battlefield.atlas.palette.map(u64::from));
    for &sprite in world.map.sprite_order() {
        publication.words(match sprite {
            MissionSprite::Body(id) => [0, id.0 as u64],
            MissionSprite::Secondary(id) => [1, id.0 as u64],
            MissionSprite::Marker(id) => [2, id.0 as u64],
            MissionSprite::Effect(id) => [3, id],
            MissionSprite::ResultFlag => [4, 0],
        });
        publication.words([world.map.sprite_publication(sprite).unwrap()]);
    }
    for piece in published.pieces() {
        publication.words([
            u64::from(piece.piece.tile.0),
            u64::from(piece.piece.size),
            signed(piece.piece.x),
            signed(piece.piece.y),
            signed(piece.position.0),
            signed(piece.position.1),
        ]);
    }
    let picture = frames.raster(assets).unwrap();
    pixels.bytes(&picture.rgba);
    Record {
        tick,
        observation,
        fields: digests.map(|digest| digest.0),
    }
}

fn workload(extra_draw: Option<u64>, range: std::ops::RangeInclusive<u64>) -> Vec<Record> {
    let assets = crate::test_fixtures::mission_return_assets();
    let mut simulation = MissionSimulation::load_scenario(
        &assets,
        House::Atreides,
        5,
        GameRandom::new([44, 183, 19]),
    )
    .unwrap();
    simulation.world.mission.conditions.ending_flags = 0;
    simulation.world.map.trace_replay_contacts();
    simulation.enable_sound(Preferences::default());
    let mut camera = Camera::new(simulation.world());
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

    let stationary = simulation.world.field_active_order()[1];
    let mover = simulation.world.field_active_order()[0];
    let stopped = simulation.world.unit(stationary).unwrap().position();
    let start = simulation.world.unit(mover).unwrap().position();
    simulation
        .world
        .unit_mut(mover)
        .unwrap()
        .motion
        .primary
        .current = Direction::West.heading();
    let mut positions_changed = false;
    let mut churned = None;
    let mut retired = 0;
    let mut records = Vec::new();
    for tick in 1..=*range.end() {
        if tick % 6 == 1 {
            if let Some(id) = churned.take() {
                simulation.world.release_unit(&assets, id).unwrap();
                assert!(simulation.world.unit(id).is_none());
                retired += 1;
            }
            churned = simulation
                .world
                .create_positioned_ground(
                    &assets,
                    House::Atreides,
                    FieldKind::from_id(8).unwrap(),
                    Cell { x: 20, y: 25 },
                    Heading::from_byte(41),
                    FieldPresence::Allocated,
                    &mut simulation.random,
                )
                .unwrap();
            assert!(churned.is_some());
        }
        if tick == 4 {
            let target = Target::Cell(Cell { x: 22, y: 26 });
            let route = simulation
                .world
                .route_unit(&assets, mover, Some(target), &mut simulation.random)
                .unwrap();
            assert_eq!(route.progress, RouteProgress::Started);
        }
        if tick == 6 {
            for i in 0..32 {
                simulation.world.map.start_sprite_animation(
                    &assets.battlefield,
                    ImpactCue {
                        effect: 1,
                        position: Position::center(Cell {
                            x: 22 + i % 8,
                            y: 25 + i / 8,
                        }),
                        owner: House::Atreides,
                        duration: Some(5 + u16::from(i)),
                    },
                );
            }
            assert_eq!(simulation.world.map.sprite_animations().len(), 32);
        }
        if (7..=15).contains(&tick) {
            camera.pan(simulation.world.map.region, 3, 1);
        }
        let route = (tick == 16).then(|| {
            let target = Target::Cell(Cell { x: 64, y: 27 });
            simulation
                .world
                .plan_unit_route(&assets, mover, target)
                .unwrap_err()
        });
        assert!(
            simulation.sound_tick_projected(&assets, |world, credit, observed_tick| {
                frames.observe_battlefield(&assets, world, credit);
                control.reconcile(world);
                frames.prepare_observed_battlefield(
                    &assets,
                    world,
                    camera,
                    &control,
                    &navigation,
                    credit,
                    observed_tick,
                );
            })
        );
        let input = match tick {
            2 => Some(Input::A(Cell { x: 23, y: 26 })),
            3 => Some(Input::A(Cell { x: 25, y: 27 })),
            _ => None,
        };
        let input_result = input.map(|input| {
            simulation
                .apply_input(&assets, &mut control, input, camera.viewport())
                .unwrap()
        });
        let removed = (tick == RETRY_TICK)
            .then(|| simulation.world.scripts.units.remove(&stationary).unwrap());
        for observation in 0..if removed.is_some() { 3 } else { 1 } {
            let mut visits = Digest::default();
            let progress =
                simulation.advance_observed(&assets, tick, camera.viewport(), |boundary| {
                    visits.words(actor_key(boundary));
                    tick == 12 && boundary == PassBoundary::Actor(Actor::Unit(mover))
                });
            if observation == 0 && extra_draw == Some(tick) {
                simulation.random.next_byte();
            }
            let contacts = simulation.world.map.take_replay_contacts();
            let commands = simulation.take_sound_commands();
            if range.contains(&tick) {
                records.push(record(
                    &assets,
                    Observed {
                        tick,
                        observation,
                        visits,
                        progress,
                        input,
                        input_result,
                        route,
                        contacts,
                        commands,
                        simulation: &simulation,
                        camera,
                        frames: &frames,
                    },
                ));
            }
            if let Some(removed) = &removed {
                if observation < 2 {
                    assert!(
                        matches!(progress, Progress::Blocked { at: Blocked {
                        actor: Actor::Unit(id), reason: BlockReason::Host(HostError::MissingContext),
                    }, .. } if id == stationary),
                        "blocked retry at {tick} returned {progress:?}"
                    );
                    if observation == 1 {
                        simulation
                            .world
                            .scripts
                            .units
                            .insert(stationary, removed.clone());
                    }
                } else {
                    assert!(matches!(progress, Progress::Completed(report) if report.tick == tick));
                }
            }
            if tick == 12 {
                assert!(matches!(progress, Progress::Completed(report) if report.interrupted));
            }
        }
        positions_changed |= simulation
            .world
            .unit(mover)
            .and_then(|unit| unit.position())
            != start;
    }
    if *range.end() == TICKS {
        assert_eq!(retired, 7);
        assert_eq!(
            simulation.world.unit(stationary).unwrap().position(),
            stopped
        );
        assert!(
            positions_changed,
            "the authored movement never left its initial position"
        );
    }
    records
}

fn reference() -> Vec<Record> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/mission-replay-v1.tsv");
    let contents = std::fs::read_to_string(path).unwrap();
    let mut lines = contents.lines();
    assert_eq!(
        lines.next(),
        Some("# Authored mission replay version 1, SplitMix64 v1")
    );
    let mut header = lines.next().unwrap().split('\t');
    assert_eq!(header.next(), Some("tick"));
    assert_eq!(header.next(), Some("retry"));
    for (phase, field) in RECORD_FIELDS {
        assert_eq!(header.next().unwrap(), format!("{phase}.{field}"));
    }
    assert_eq!(header.next(), None);
    lines
        .map(|line| {
            let mut words = line.split('\t');
            let tick = words.next().unwrap().parse().unwrap();
            let observation = words.next().unwrap().parse().unwrap();
            let fields =
                std::array::from_fn(|_| u64::from_str_radix(words.next().unwrap(), 16).unwrap());
            assert_eq!(words.next(), None);
            Record {
                tick,
                observation,
                fields,
            }
        })
        .collect()
}

fn checkpoint(interval: &[Record]) -> u64 {
    let mut digest = Digest::default();
    for record in interval {
        digest.words([record.tick, u64::from(record.observation)]);
        digest.words(record.fields);
    }
    digest.0
}

fn first_difference(reference: &[Record], candidate: &[Record]) -> Option<String> {
    if reference.len() != candidate.len() {
        return Some(format!(
            "record count {} != {}",
            reference.len(),
            candidate.len()
        ));
    }
    for (expected, actual) in reference.iter().zip(candidate) {
        if (expected.tick, expected.observation) != (actual.tick, actual.observation) {
            return Some(format!(
                "record index changed from tick {} retry {} to tick {} retry {}",
                expected.tick, expected.observation, actual.tick, actual.observation,
            ));
        }
        if let Some(index) = expected
            .fields
            .iter()
            .zip(actual.fields)
            .position(|(a, b)| *a != b)
        {
            let (phase, field) = RECORD_FIELDS[index];
            return Some(format!(
                "tick {}, retry {}, {phase}.{field}: {:016x} != {:016x}",
                actual.tick, actual.observation, expected.fields[index], actual.fields[index],
            ));
        }
    }
    None
}

#[test]
fn native_workload_matches_the_recorded_scheduler_and_display() {
    let expected = reference();
    assert_eq!(expected.len(), TICKS as usize + 2);
    let current = workload(None, 1..=TICKS);
    assert_eq!(
        expected.len(),
        current.len(),
        "native replay record count changed"
    );
    for start in (1..=TICKS).step_by(INTERVAL) {
        let end = (start + INTERVAL as u64 - 1).min(TICKS);
        let expected = interval_records(&expected, start, end);
        let measured = interval_records(&current, start, end);
        if checkpoint(expected) != checkpoint(measured) {
            let detailed = workload(None, start..=end);
            panic!(
                "native replay mismatch: {}",
                first_difference(expected, &detailed).unwrap()
            );
        }
    }

    let before = interval_records(&expected, 13, 24);
    let modified = workload(Some(17), 13..=24);
    let failure = first_difference(before, &modified).unwrap();
    assert!(
        failure.starts_with("tick 17, retry 0, random.stream_state: "),
        "{failure}"
    );
    assert_eq!(
        first_difference(&expected, &current[..current.len() - 1]).as_deref(),
        Some("record count 50 != 49"),
    );
    let mut extra = current;
    extra.push(*extra.last().unwrap());
    assert_eq!(
        first_difference(&expected, &extra).as_deref(),
        Some("record count 50 != 51")
    );
}

fn interval_records(records: &[Record], start: u64, end: u64) -> &[Record] {
    let first = records.partition_point(|record| record.tick < start);
    let after = records.partition_point(|record| record.tick <= end);
    &records[first..after]
}
