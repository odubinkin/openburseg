//! Pause menu entry and observation of its initial reveal.

use super::*;

impl PauseOpening {
    /// Construct the pause opening with the supplied initial state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `held` The controller buttons currently held.
    /// - `startup` Whether startup applies to this operation.
    ///
    /// Returns the constructed pause opening.
    pub fn new(assets: &GameAssets, held: u8, startup: bool) -> Self {
        let mut menu = PauseMenu::options(assets, Controller::new(held), startup);
        // The title's menu reveal leaves its one-observation delay active.
        let delay = if startup { 1 } else { MISSION_FADE_DELAY };
        let fade = PaletteFade::new([0; 64], menu.colors, delay);
        menu.colors = [0; 64];
        Self {
            menu,
            reveal: SettingsReveal {
                fade,
                black_observations: 1,
                gameplay_observations: 0,
                clear_pending: false,
            },
        }
    }

    /// Obtain the menu for the pause opening.
    ///
    /// Returns the menu.
    pub fn menu(&self) -> &PauseMenu {
        &self.menu
    }

    /// Check the observe condition for the pause opening.
    ///
    /// - `simulation` The simulation to update.
    ///
    /// Returns whether the observe test or action succeeded.
    pub fn observe(&mut self, simulation: &mut MissionSimulation) -> bool {
        self.reveal.observe(&mut self.menu.colors, simulation)
    }

    /// Obtain the finish for the pause opening.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    ///
    /// Returns the finish if it is available.
    pub fn finish(
        self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
    ) -> Option<PauseMenu> {
        if !self.reveal.fade.finished() {
            return None;
        }
        let started = simulation.begin_pause(assets);
        (started || self.menu.startup).then_some(self.menu)
    }
}
