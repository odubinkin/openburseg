//! Measure snapshot costs by component.
/// Compare the cost of cloning individual parts with a whole-world snapshot.
/// Drop the copy before the next iteration. No mutation reaches the simulation.
///
/// - `name` Workload label.
/// - `world` Baseline snapshot.
/// - `clock` Monotonic timer for measuring elapsed time.
/// - `emit` Receives each formatted observation.
fn components(name: &str, world: &World, clock: fn() -> f64, emit: &impl Fn(&str)) {
    use std::hint::black_box;
    let mut large = world.mission.clone();
    for _ in 0..4 {
        large.setup.extend_from_within(..);
    }
    let elapsed = |action: &mut dyn FnMut()| {
        let start = clock();
        for _ in 0..2000 {
            action();
        }
        (clock() - start) * 500.
    };
    for run in 0..=5 {
        let snapshot = elapsed(&mut || {
            black_box(world.clone());
        });
        let mission = elapsed(&mut || {
            black_box(world.mission.clone());
        });
        let expanded = elapsed(&mut || {
            black_box(large.clone());
        });
        let scripts = elapsed(&mut || {
            black_box(world.scripts.clone());
        });
        let map = elapsed(&mut || {
            black_box(world.map.clone());
        });
        let write = elapsed(&mut || {
            let mut trial = world.map.clone();
            trial.at_mut(Cell { x: 22, y: 22 }).revealed ^= true;
            black_box(trial);
        });
        emit(&format!("component {name} run={run} setup={} snapshot={snapshot:.4} mission={mission:.4} expanded={expanded:.4} scripts={scripts:.4} map={map:.4} write={write:.4}",world.mission.setup.len()));
    }
}
