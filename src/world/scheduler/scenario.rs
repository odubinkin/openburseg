//! Shared, independently authored scheduler workload for renderer tests.
use super::*;
use crate::{
    audio::dispatch::Command,
    mission::Cell,
    presentation::live::{navigation::Navigation, Camera, MissionFrames},
    save::Save,
    world::control::{Control, Input, InputResult},
};
use std::time::{Duration, Instant};

/// Replay evidence for a single scheduler observation, kept in memory.
pub struct Observation {
    /// Completed scheduler report.
    pub report: FrameReport,
    /// Committed result of this observation’s scheduled command.
    pub input: Option<InputResult>,
    /// Ordered actor and scheduler boundaries.
    pub passes: Vec<PassBoundary>,
    /// Audio commands emitted by this observation.
    pub sound: Vec<Command>,
    /// Simulation camera after this observation.
    pub logical_camera: Camera,
    /// Active mission geometry.
    pub region: crate::mission::Region,
    /// Active campaign stage.
    pub stage: u8,
    /// Scheduler display clock after the observation.
    pub display_tick: u32,
    /// Encoded semantic state compared only in memory.
    pub state: Vec<u8>,
}

/// Fixed-seed simulation with retained display history.
pub struct Scenario {
    /// Live mission owned by this scenario.
    pub(super) simulation: MissionSimulation,
    /// Logical control camera.
    pub(super) camera: Camera,
    /// Selection and command state.
    control: Control,
    /// Cursor and navigation history.
    navigation: Navigation,
    /// Prepared and published pictures.
    pub(super) frames: MissionFrames,
    /// Enable scrolling and mission changes.
    direct_entry: bool,
}

impl Scenario {
    /// Seed one workload with the supplied synthetic resources.
    ///
    /// - `assets` Authored mission fixture.
    /// - `direct_entry` Include scrolling and campaign reload.
    ///
    /// Returns a fresh scenario before the first observation.
    pub fn new(assets: &GameAssets, direct_entry: bool) -> Self {
        Self::with_view(assets, direct_entry, None)
    }

    /// Seed a workload with a requested view on its first publication.
    /// - `assets` Authored mission resources.
    /// - `direct_entry` Include camera scrolling and campaign reload.
    /// - `view` Optional camera-independent display settings.
    ///
    /// Returns a seeded workload before the first scheduler observation.
    pub fn with_view(
        assets: &GameAssets,
        direct_entry: bool,
        view: Option<crate::presentation::live::view::ViewPreferences>,
    ) -> Self {
        let seed = GameRandom::new([0, 6, 0]);
        let mut simulation = if direct_entry {
            MissionSimulation::load_scenario(assets, House::Atreides, 5, seed).unwrap()
        } else {
            let world = World::from_assets(assets, House::Atreides, 5).unwrap();
            MissionSimulation::new(world, seed, 0, u64::MAX)
        };
        let camera = Camera::new(simulation.world());
        simulation.enable_sound(Preferences::default());
        let control = Control::default();
        let navigation = Navigation::new((64, 64));
        let mut frames = MissionFrames::default();
        frames.request_view(view);
        frames.seed_battlefield(
            assets,
            simulation.world(),
            camera,
            &control,
            &navigation,
            0,
            0,
        );

        Self {
            simulation,
            camera,
            control,
            navigation,
            frames,
            direct_entry,
        }
    }
    /// Apply a host coverage request without changing the logical camera.
    ///
    /// - `view` Projection for upcoming observations.
    pub fn request_view(&mut self, view: crate::presentation::live::view::View) {
        self.frames.request_view(Some(
            crate::presentation::live::view::ViewPreferences::for_extended(view),
        ));
    }

    /// Advance once and expose a single immutable observation to all renderers.
    ///
    /// - `assets` Original synthetic resources.
    /// - `tick` Sequential observation number starting at one.
    ///
    /// Returns the retained frames for this observation.
    pub fn observe(&mut self, assets: &GameAssets, tick: u64) -> &MissionFrames {
        self.step(assets, tick, false, false, &mut Duration::default(), |_| {});
        self.simulation.take_sound_commands();
        &self.frames
    }

    /// Run the same workload and compare its actual simulation and event stream.
    ///
    /// - `assets` Resource generation driving the synthetic workload.
    /// - `tick` Sequential host observation number.
    ///
    /// Returns the replay evidence retained for the comparison.
    pub fn audit_observe(&mut self, assets: &GameAssets, tick: u64) -> Observation {
        let mut passes = Vec::new();
        let (report, input) = self.step(
            assets,
            tick,
            false,
            false,
            &mut Duration::default(),
            |boundary| passes.push(boundary),
        );
        let sound = self.simulation.take_sound_commands();
        let mut state = Vec::new();
        self.simulation.write(&mut state);
        self.control.write(&mut state);
        self.navigation.write(&mut state);
        Observation {
            report,
            input,
            passes,
            sound,
            state,
            logical_camera: self.camera,
            region: self.simulation.world.map.region,
            stage: self.simulation.world.mission.stage,
            display_tick: self.simulation.display_tick(),
        }
    }
    /// Execute the replay with optional test fault injection.
    ///
    /// - `assets` Original fixture.
    /// - `tick` Observation number.
    /// - `perturb` Advance the random stream once more.
    /// - `omit_input` Drop the scheduled command.
    /// - `actor` Accumulated actor duration for the native sparse workload.
    /// - `visit` Observer of scheduler boundaries.
    ///
    /// Returns the completed report and semantic input outcome.
    pub(super) fn step(
        &mut self,
        assets: &GameAssets,
        tick: u64,
        perturb: bool,
        omit_input: bool,
        actor: &mut Duration,
        mut visit: impl FnMut(PassBoundary),
    ) -> (FrameReport, Option<InputResult>) {
        if self.direct_entry && tick == 81 {
            self.simulation = self
                .simulation
                .reload_scenario(assets, House::Atreides, 6)
                .unwrap();
            self.camera = Camera::new(self.simulation.world());
            self.control = Control::default();
            self.frames = self.frames.reload_mission();
            self.frames.seed_battlefield(
                assets,
                self.simulation.world(),
                self.camera,
                &self.control,
                &self.navigation,
                0,
                self.simulation.display_tick,
            );
        }
        if self.direct_entry && (12..24).contains(&tick) {
            self.camera.pan(self.simulation.world.map.region, 3, 1);
        }
        assert!(
            self.simulation
                .sound_tick_projected(assets, |world, credits, display_tick| {
                    self.frames.observe_battlefield(assets, world, credits);
                    self.control.reconcile(world);
                    self.frames.prepare_observed_battlefield(
                        assets,
                        world,
                        self.camera,
                        &self.control,
                        &self.navigation,
                        credits,
                        display_tick,
                    );
                }),
            "display observation stopped before tick {tick}"
        );
        let margin = self.simulation.world.map.region.margin();
        let action = |x| {
            Input::A(Cell {
                x: x + margin,
                y: 26 + margin,
            })
        };
        let command = match tick {
            2 => Some(action(23)),
            3 => Some(action(25)),
            82 if self.direct_entry => Some(action(23)),
            83 if self.direct_entry => Some(action(25)),
            _ => None,
        };
        let input = command.filter(|_| !omit_input).map(|input| {
            self.simulation
                .apply_input(assets, &mut self.control, input, self.camera.viewport())
                .unwrap()
        });

        let progress = if self.direct_entry {
            self.simulation
                .advance_observed(assets, tick, self.camera.viewport(), |boundary| {
                    visit(boundary);
                    false
                })
        } else {
            let start = Instant::now();
            let progress = self
                .simulation
                .advance(assets, tick, self.camera.viewport());
            *actor += start.elapsed();
            progress
        };
        let Progress::Completed(report) = progress else {
            panic!("tick {tick}: {progress:?}");
        };
        if perturb {
            self.simulation.random.next_byte();
        }

        (report, input)
    }
}

impl Scenario {
    /// Returns the current display history without sampling the world again.
    pub fn retained(&self) -> &MissionFrames {
        &self.frames
    }

    /// Render the first supported production panel without advancing gameplay.
    ///
    /// - `assets` Fixture used to construct the scenario.
    ///
    /// Returns the software reference for the panel.
    pub fn panel(&self, assets: &GameAssets) -> crate::presentation::Raster {
        let world = self.simulation.world();
        world
            .buildings()
            .iter()
            .find_map(|building| {
                crate::presentation::live::production_panel_frame_observed(
                    assets,
                    world,
                    building.id,
                    0,
                    0,
                    None,
                    None,
                    None,
                )
                .ok()
                .map(|frame| frame.0)
            })
            .expect("fixture must contain a producer")
    }

    /// Exercise a paused screen and the in-memory manual save boundary.
    ///
    /// - `assets` Fixture used to construct the scenario.
    /// - `tick` Completed host observations.
    ///
    /// Returns the pause picture before restoration.
    pub fn pause_restore(&mut self, assets: &GameAssets, tick: u64) -> crate::presentation::Raster {
        use crate::{pause::PauseOpening, save::Snapshot};
        let menu = PauseOpening::new(assets, 0, false);
        let picture =
            crate::presentation::pause::pause(assets, menu.menu(), &self.simulation).unwrap();
        let save = Snapshot {
            simulation: self.simulation.clone(),
            control: self.control,
            camera: self.camera,
            navigation: self.navigation.clone(),
            tick,
            selection: 0,
        };
        let bytes = save.encode(0).unwrap();
        let restored = Snapshot::decode(assets, &bytes).unwrap();
        assert_eq!(restored.tick, tick);
        assert_eq!(restored.camera, self.camera);
        self.simulation = restored.simulation;
        self.camera = restored.camera;
        self.navigation = restored.navigation;
        self.control = restored.control;
        picture
    }
}
