//! Record scheduler work before each actor visit in the disposable test builds.
#[cfg(test)]
fn paired_boundary(simulation: &MissionSimulation, frame: &Frame) {
    use crate::save::Save;
    use std::io::Write;
    let thread = std::thread::current();
    let case = thread.name().unwrap().rsplit("::").next().unwrap();
    let trace = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    let mut output = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(trace.join(format!("pass-{case}")))
        .unwrap();
    let mut state = Vec::new();
    simulation.write(&mut state);
    writeln!(
        output,
        "{} {frame:?} {:?}",
        state.len(),
        simulation.random()
    )
    .unwrap();
    output.write_all(&state).unwrap();
}
