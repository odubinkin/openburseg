//! Common direct mission entry and frame observation.
impl Scenario {
    /// Enter directly without giving the shared startup menu control.
    /// - `assets` Loaded game resources.
    /// - `mission` Fixture zero or one-based mission number.
    /// Returns a seeded scenario.
    pub fn paired_entry(assets: &GameAssets, mission: usize) -> Self {
        let mut scene = Self::new(assets, true);
        if mission > 0 {
            let house = [House::Atreides, House::Harkonnen, House::Ordos][(mission - 1) / 9];
            let stage = ((mission - 1) % 9 + 1) as u8;
            scene.simulation =
                MissionSimulation::load_scenario(assets, house, stage, GameRandom::new([0, 6, 0]))
                    .unwrap();
            scene.simulation.enable_sound(Preferences::default());
            scene.camera = Camera::new(scene.simulation.world());
            scene.frames = MissionFrames::default();
            scene.frames.seed_battlefield(
                assets,
                scene.simulation.world(),
                scene.camera,
                &scene.control,
                &scene.navigation,
                0,
                0,
            );
        }
        scene
    }

    /// Emit the full canonical state followed by ordered observations and pixels.
    /// - `assets` Loaded game resources.
    /// - `tick` Logical clock.
    /// - `empty` Suppress commands for stock entries.
    /// Returns the complete frame record.
    pub fn paired_step(&mut self, assets: &GameAssets, tick: u64, empty: bool) -> Vec<u8> {
        let mut passes = Vec::new();
        let (report, input) = self.step(
            assets,
            tick,
            false,
            empty,
            &mut Duration::default(),
            |boundary| passes.push(boundary),
        );
        let sound = self.simulation.take_sound_commands();
        let mut state = Vec::new();
        self.simulation.write(&mut state);
        self.control.write(&mut state);
        self.navigation.write(&mut state);
        let events = format!(
            "{passes:?} {report:?} {input:?} {sound:?} {:?}",
            self.camera
        );
        events.len().write(&mut state);
        state.extend(events.as_bytes());
        state.extend(self.frames.raster(assets).unwrap().rgba);
        state
    }
}
