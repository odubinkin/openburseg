//! Check rollback and retry behavior.

/// Force a transaction failure before the UNIT VM can run, then repair it.
/// The first successful actor remains committed while the next actor retries.
///
/// - `emit` Receives each formatted observation.
pub fn retry(emit: impl Fn(&str)) {
    let assets = crate::test_fixtures::assets();
    let mut sim = Scenario::new(&assets, false).simulation;
    let viewport = Camera::new(sim.world()).viewport();
    let mut continuous = sim.clone();
    let mut actors = Vec::new();
    let reference = continuous.advance_observed(&assets, 1, viewport, |at| {
        if let PassBoundary::Actor(Actor::Unit(id)) = at {
            actors.push(id);
        }
        false
    });
    assert!(matches!(reference, Progress::Completed(_)));
    let id = actors[1];
    let missing = sim.world.scripts.units.remove(&id).unwrap();
    let mut previous = None;
    for step in 1..=3 {
        if step == 3 {
            sim.world.scripts.units.insert(id, missing.clone());
        }
        let mut visits = Vec::new();
        let result = sim.advance_observed(&assets, 1, viewport, |at| {
            visits.push(at);
            false
        });
        let mut bytes = Vec::new();
        sim.write(&mut bytes);
        if step < 3 {
            assert!(matches!(result, Progress::Blocked {at, ..} if at.actor == Actor::Unit(id)));
            if let Some(first) = previous.as_ref() {
                assert!(visits.is_empty());
                assert!(&bytes == first);
            }
            previous = Some(bytes.clone());
        } else {
            assert_eq!(result, reference);
            let mut uninterrupted = Vec::new();
            continuous.write(&mut uninterrupted);
            assert!(bytes == uninterrupted);
        }
        let events = format!("{result:?}{visits:?}");
        emit(&format!(
            "perf retry {step} state={} events={} rng={}",
            blake3::hash(&bytes),
            blake3::hash(events.as_bytes()),
            blake3::hash(&sim.random.state())
        ));
    }
}
