//! Local stock mission entry comparisons.
#[test]
fn paired_stock_entries() {
    let assets = GameAssets::load(std::env::var_os("STOCK").unwrap()).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        for stage in 1..=9 {
            let mut scene = Scenario::new(&assets, true);
            scene.simulation =
                MissionSimulation::load_scenario(&assets, house, stage, GameRandom::new([0, 6, 0]))
                    .unwrap();
            scene.simulation.enable_sound(Preferences::default());
            scene.camera = Camera::new(scene.simulation.world());
            scene.frames = MissionFrames::default();
            scene.frames.seed_battlefield(
                &assets,
                scene.simulation.world(),
                scene.camera,
                &scene.control,
                &scene.navigation,
                0,
                0,
            );
            for tick in 1..=8 {
                let name = format!("stock-{house:?}-{stage}-{tick}");
                let mut passes = Vec::new();
                let (report, input) = scene.step(
                    &assets,
                    tick,
                    false,
                    true,
                    &mut Duration::default(),
                    |boundary| passes.push(boundary),
                );
                let sound = scene.simulation.take_sound_commands();
                let mut state = Vec::new();
                scene.simulation.write(&mut state);
                scene.control.write(&mut state);
                scene.navigation.write(&mut state);
                std::fs::write(output.join(format!("{name}-state")), state).unwrap();
                std::fs::write(
                    output.join(format!("{name}-events")),
                    format!(
                        "{passes:?} {report:?} {input:?} {sound:?} {:?}",
                        scene.camera
                    ),
                )
                .unwrap();
                std::fs::write(
                    output.join(format!("{name}-pixels")),
                    scene.frames.raster(&assets).unwrap().rgba,
                )
                .unwrap();
            }
        }
    }
}

#[test]
fn paired_campaign_reload() {
    use crate::save::Snapshot;
    let mut assets = GameAssets::load(std::env::var_os("STOCK").unwrap()).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TRACE").unwrap());
    let reference = std::path::PathBuf::from(std::env::var_os("REFERENCE").unwrap());
    let mut scene = Scenario::new(&assets, true);
    for tick in 1..=12 {
        scene.observe(&assets, tick);
    }
    let save = Snapshot {
        simulation: scene.simulation,
        control: scene.control,
        camera: scene.camera,
        navigation: scene.navigation,
        tick: 12,
        selection: 0,
    };
    std::fs::write(output.join("campaign.obs"), save.encode(0).unwrap()).unwrap();
    let bytes = std::fs::read(reference.join("campaign.obs")).unwrap();
    for iteration in 0..2 {
        if iteration == 1 {
            intermission(&mut assets);
        }
        let mut restored = Snapshot::decode(&assets, &bytes).unwrap();
        let mut state = Vec::new();
        for tick in 13..=32 {
            let sim = &mut restored.simulation;
            assert!(sim.sound_tick(&assets, 1));
            let progress = sim.advance(&assets, tick, restored.camera.viewport());
            assert!(matches!(progress, Progress::Completed(_)));
            sim.write(&mut state);
            state.extend(format!("{progress:?} {:?}", sim.take_sound_commands()).as_bytes());
        }
        std::fs::write(output.join(format!("resume-{iteration}")), state).unwrap();
    }
}
