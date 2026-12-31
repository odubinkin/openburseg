//! Measure scheduled route callbacks.
/// S2 supplement exercising the scheduled UNIT route callback.
///
/// - `clock` Monotonic timer for measuring elapsed time.
/// - `emit` Receives each formatted observation.
pub fn route_probe(clock: fn() -> f64, emit: impl Fn(&str)) {
    use crate::{
        emc::{Module, Program, Vm},
        mission::{FieldKind, Heading},
        resources::EmcScript,
        world::{allocation::FieldPresence, traversal::Target},
    };
    for run in 0..=6 {
        let mut pack = crate::test_fixtures::assets();
        let mut sim = Scenario::new(&pack, false).simulation;
        let viewport = Camera::new(sim.world()).viewport();
        let target = Target::Cell(Cell { x: 26, y: 14 });
        let word = sim.world.script_target_word(target).unwrap();
        // Set one destination and alternate the routing and delay callbacks.
        let words = [
            0x2300, word, 0x4e05, 0x4c01, 0x2300, word, 0x4e0c, 0x4c01, 0x4305, 0x4e10, 0x4c01,
            0x8004,
        ];
        let program = Program::decode(
            Module::Unit,
            &EmcScript {
                order: vec![0; crate::catalog::FIELD_COUNT],
                bytecode: words.into_iter().flat_map(u16::to_be_bytes).collect(),
            },
        )
        .unwrap();
        for state in sim.world.scripts.units.values_mut() {
            state.vm = Vm::inactive(Module::Unit);
        }
        let mut admitted = 0;
        for x in 12..36 {
            let Some(id) = sim
                .world
                .create_positioned_ground(
                    &pack,
                    House::Atreides,
                    FieldKind::from_id(3).unwrap(),
                    Cell { x, y: 12 },
                    Heading::from_byte(64),
                    FieldPresence::Deployed,
                    &mut sim.random,
                )
                .unwrap()
            else {
                continue;
            };
            sim.world.scripts.units.get_mut(&id).unwrap().vm = Vm::new(&program, 0).unwrap();
            admitted += 1;
            if admitted == 8 {
                break;
            }
        }
        assert_eq!(admitted, 8);
        pack.programs.insert(Module::Unit, program);
        let mut samples = Vec::with_capacity(240);
        let mut moved = 0;
        for tick in 1..=240 {
            let mut visits = Vec::new();
            let start = clock();
            let progress = sim.advance_observed(&pack, tick, viewport, |at| {
                if run == 6 {
                    visits.push(at);
                }
                false
            });
            samples.push((clock() - start) * 1e6);
            let Progress::Completed(report) = progress else {
                panic!("{tick} {progress:?}")
            };
            moved += report.moved;
            if run == 6 {
                let mut bytes = Vec::new();
                sim.write(&mut bytes);
                let events = format!("{visits:?}{report:?}");
                emit(&format!(
                    "perf route {tick} state={} events={} rng={}",
                    blake3::hash(&bytes),
                    blake3::hash(events.as_bytes()),
                    blake3::hash(&sim.random.state())
                ));
            }
        }
        assert!(moved > 0);
        if (1..=5).contains(&run) {
            emit(&format!("times route {run} {samples:.3?}"));
        }
    }
}
