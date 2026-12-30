//! Logical 3-bit channel transitions and display-observation waits.
//! Whole-screen black transitions can recolor a frozen canonical raster
//! without retaining device palette addresses or emulating video hardware.

use super::Raster;

/// Type alias for the palette used by palette.
pub type Palette = [u16; 64];
/// Mission fade delay on this subsystem's clock.
pub const MISSION_FADE_DELAY: u16 = 3;

/// Equal full words survive; otherwise move each color channel one step.
///
/// - `old` The old used by this operation.
/// - `goal` The goal used by this operation.
///
/// Returns the color step.
pub fn color_step(old: u16, goal: u16) -> u16 {
    if old == goal {
        return old;
    }
    [(0xe, 2), (0xe0, 0x20), (0xe00, 0x200)]
        .into_iter()
        .map(|(mask, step)| {
            let (x, y) = (old & mask, goal & mask);
            if x < y {
                x + step
            } else if x > y {
                x - step
            } else {
                x
            }
        })
        .fold(0, |a, b| a | b)
}

/// Return equality BEFORE applying this pass. The final equal pass is
/// itself published and followed by the complete observation wait.
///
/// - `colors` The colors to update.
/// - `target` The selected entity, cell, or other target.
///
/// Returns whether the palette pass test or action succeeded.
pub fn palette_pass(colors: &mut Palette, target: &Palette) -> bool {
    let equal = colors == target;
    for (color, &goal) in colors.iter_mut().zip(target) {
        *color = color_step(*color, goal);
    }
    equal
}

/// The palette fade used by the palette module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteFade {
    /// The colors stored for this palette fade.
    colors: Palette,
    /// The selected entity, cell, or other target.
    target: Palette,
    /// The delay stored for this palette fade.
    delay: u32,
    /// The remaining stored for this palette fade.
    remaining: u32,
    /// The passes stored for this palette fade.
    passes: u32,
    /// Whether equal before applies to this palette fade.
    equal_before: bool,
}

impl PaletteFade {
    /// Construct the palette fade with the supplied initial state.
    ///
    /// - `colors` The colors used by this operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `delay` The delay used by this operation.
    ///
    /// Returns the constructed palette fade.
    pub fn new(colors: Palette, target: Palette, delay: u16) -> Self {
        let delay = if delay == 0 { 65536 } else { u32::from(delay) };
        let mut state = Self {
            colors,
            target,
            delay,
            remaining: 0,
            passes: 0,
            equal_before: false,
        };
        state.pass();
        state
    }
    /// Apply the pass operation to the palette fade.
    fn pass(&mut self) {
        self.equal_before = palette_pass(&mut self.colors, &self.target);
        self.remaining = self.delay;
        self.passes += 1;
    }
    /// Obtain the colors for the palette fade.
    ///
    /// Returns the colors.
    pub fn colors(&self) -> &Palette {
        &self.colors
    }
    /// Read the passes recorded in the palette fade.
    ///
    /// Returns the passes.
    pub fn passes(&self) -> u32 {
        self.passes
    }
    /// Check the awaiting publication condition for the palette fade.
    ///
    /// Returns whether the awaiting publication test or action succeeded.
    pub(crate) fn awaiting_publication(&self) -> bool {
        self.remaining == self.delay
    }
    /// Obtain the blacken published pixel buffer for the palette fade.
    ///
    /// - `raster` The destination or source pixel buffer.
    ///
    /// Returns the blacken published pixel buffer.
    pub fn blacken_published_raster(&self, raster: Raster) -> Raster {
        blacken(raster, self.passes - u32::from(self.awaiting_publication()))
    }

    /// Returns the blackening step shown by the latest completed observation.
    pub fn blackening_steps(&self) -> u8 {
        if self.target == [0; 64] && self.equal_before && !self.awaiting_publication() {
            // Procedural white must also be black during the equal-palette wait.
            return 7;
        }
        (self.passes - u32::from(self.awaiting_publication())).min(7) as u8
    }
    /// Check the equal before condition for the palette fade.
    ///
    /// Returns whether the equal before test or action succeeded.
    pub fn equal_before(&self) -> bool {
        self.equal_before
    }
    /// Check the finished condition for the palette fade.
    ///
    /// Returns whether the finished test or action succeeded.
    pub fn finished(&self) -> bool {
        self.remaining == 0
    }
    /// Consume exactly one distinct display observation, never wall time.
    ///
    /// Returns whether the observe test or action succeeded.
    pub fn observe(&mut self) -> bool {
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 && !self.equal_before {
                self.pass();
            }
        }
        self.finished()
    }
}

/// The scenario loader already publishes its stock battlefield palette.
/// The following reveal still publishes an equal color pass and waits
/// three display observations; the cold caller has one additional wait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionEntry {
    /// The fade stored for this mission entry.
    fade: PaletteFade,
    /// Whether cold reset applies to this mission entry.
    cold_reset: bool,
    /// Whether ready applies to this mission entry.
    ready: bool,
    /// The blanked observations stored for this mission entry.
    blanked_observations: usize,
}

impl MissionEntry {
    /// Construct the mission entry with the supplied initial state.
    ///
    /// - `palette` The color palette used for selection or rendering.
    /// - `cold` Whether cold applies to this operation.
    ///
    /// Returns the constructed mission entry.
    pub fn new(palette: Palette, cold: bool) -> Self {
        Self {
            fade: PaletteFade::new(palette, palette, MISSION_FADE_DELAY),
            cold_reset: cold,
            ready: false,
            blanked_observations: 0,
        }
    }

    /// Obtain the after briefing for the mission entry.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cold` Whether cold applies to this operation.
    ///
    /// Returns the constructed mission entry.
    pub fn after_briefing(assets: &crate::assets::GameAssets, cold: bool) -> Self {
        let mut entry = Self::new(assets.battlefield.atlas.palette, cold);
        // The cleared map waits through the equal black pass, one
        // initial map publication, the terrain and palette, and the
        // common sprite art. The last blank observation publishes the
        // loaded HUD before the reveal. No actor or input callback runs.
        // Cold campaign entry retains the title's one-observation fade
        // delay until the loader returns. Mission reloads retain three.
        let loader_fade_delay = if cold { 1 } else { MISSION_FADE_DELAY };
        entry.blanked_observations = usize::from(loader_fade_delay)
            + 1
            + assets.screens.tiles[&4].chunks.len()
            + 1
            + assets.battlefield.atlas.common.len()
            + 1;
        entry
    }

    /// Check the loading condition for the mission entry.
    ///
    /// Returns whether the loading test or action succeeded.
    pub fn loading(&self) -> bool {
        self.blanked_observations != 0
    }

    /// Obtain the colors for the mission entry.
    ///
    /// Returns the colors.
    pub fn colors(&self) -> &Palette {
        if self.loading() {
            &[0; 64]
        } else {
            self.fade.colors()
        }
    }

    /// Consume a distinct display observation. The actor/input clock
    /// remains frozen until this returns true, and completion is idempotent.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    ///
    /// Returns the observe.
    pub fn observe(
        &mut self,
        assets: &crate::assets::GameAssets,
        simulation: &mut crate::world::scheduler::MissionSimulation,
    ) -> crate::assets::Result<bool> {
        if self.ready {
            return Ok(true);
        }
        if self.loading() {
            if self.blanked_observations == 1 {
                simulation.mission_entry_display(assets);
            } else {
                simulation.pause_interrupt();
            }
            self.blanked_observations -= 1;
            return Ok(false);
        }
        simulation.mission_entry_display(assets);
        if !self.fade.finished() {
            if !self.fade.observe() || self.cold_reset {
                return Ok(false);
            }
        }
        simulation.finish_mission_entry(assets, self.cold_reset)?;
        self.ready = true;
        Ok(true)
    }
}

/// Ordered work needed to restore the already decoded battlefield art.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReturnPhase {
    /// Restore the battlefield banks and prepare geometry.
    Restore,
    /// Restore marker art before observing its periodic update.
    Marker,
    /// Publish the prepared battlefield.
    Publish,
    /// The next observation can resume the caller.
    Complete,
}

/// Battlefield publication while the actor and input pass are suspended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionReturnLoading {
    /// The next restoration phase to observe.
    phase: ReturnPhase,
    /// Whether the suspended caller is the Settings menu.
    settings: bool,
}

impl MissionReturnLoading {
    /// Start the return to a battlefield already loaded in memory.
    ///
    /// - `settings` Whether to restore the Settings-specific cursor.
    ///
    /// Returns a pending battlefield publication.
    pub(crate) fn new(settings: bool) -> Self {
        Self {
            phase: ReturnPhase::Restore,
            settings,
        }
    }

    /// Check whether this observation restores the battlefield banks.
    ///
    /// Returns whether bank restoration is due.
    pub fn mission_assets_starting(&self) -> bool {
        self.phase == ReturnPhase::Restore
    }

    /// Check whether the return came from Settings.
    ///
    /// Returns whether to restore the Settings-specific cursor.
    pub(crate) fn settings(&self) -> bool {
        self.settings
    }

    /// Advance one restoration phase in presentation order.
    ///
    /// - `simulation` The suspended mission.
    ///
    /// Returns whether the battlefield is ready to present.
    pub fn observe(&mut self, simulation: &mut crate::world::scheduler::MissionSimulation) -> bool {
        self.phase = match self.phase {
            ReturnPhase::Restore => ReturnPhase::Marker,
            ReturnPhase::Marker => {
                simulation.restore_loaded_marker();
                ReturnPhase::Publish
            }
            ReturnPhase::Publish => ReturnPhase::Complete,
            ReturnPhase::Complete => return true,
        };
        simulation.modal_gameplay_display_tick();
        self.phase == ReturnPhase::Complete
    }
}

/// The possible fade direction values used by palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeDirection {
    /// The black alternative for fade direction.
    Black,
    /// The reveal alternative for fade direction.
    Reveal,
}

/// Hidden asset publications before the window's first projected frame.
/// The surrounding clear, card and palette work belong to their callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalWindow {
    /// The settings alternative for modal window.
    Settings,
    /// The password alternative for modal window.
    Password,
    /// The production alternative for modal window.
    Production,
    /// The starport alternative for modal window.
    Starport,
}

impl ModalWindow {
    /// Obtain the loading observations for the modal window.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the loading observations.
    pub fn loading_observations(self, assets: &crate::assets::GameAssets) -> usize {
        let selector = match self {
            Self::Settings => 14,
            Self::Password => 10,
            Self::Production => 5,
            Self::Starport => 6,
        };
        let screen = &assets.screens.screens[selector];
        // 021B90's cursor is queued ahead of the first full tile batch.
        let cursor = usize::from(self == Self::Settings);
        cursor
            + assets.screens.tiles[&screen.tile_bank].chunks.len()
            + usize::from(screen.map.is_some())
            + usize::from(screen.shared_font)
            + usize::from(self == Self::Password)
    }

    /// Obtain the panel loading observations for the modal window.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `producer` The facility producing or offering the selected item.
    ///
    /// Returns the panel loading observations.
    pub fn panel_loading_observations(
        self,
        assets: &crate::assets::GameAssets,
        world: &crate::world::World,
        producer: crate::world::BuildingId,
    ) -> usize {
        // Both panels clear the hidden window before loading it. Ordinary
        // production drains the cursor and power art, then each grid icon.
        // Starport shares its icon uploads with the card and font wait.
        let ordinary_icons = if self == Self::Production {
            1 + world.ordinary_product_grid(assets, producer).len()
        } else {
            0
        };
        1 + self.loading_observations(assets) + ordinary_icons
    }
}

/// Keep an outgoing modal raster during fade-to-black, or hold the
/// already-colored mission raster through selector four's equal pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterFade {
    /// The original stored for this pixel buffer fade.
    original: Option<Raster>,
    /// The state stored for this pixel buffer fade.
    state: PaletteFade,
    /// The direction stored for this pixel buffer fade.
    direction: FadeDirection,
}

impl RasterFade {
    /// Construct the pixel buffer fade with the supplied initial state.
    ///
    /// - `original` The original used by this operation.
    /// - `palette` The color palette used for selection or rendering.
    /// - `direction` The direction used by this operation.
    ///
    /// Returns the constructed pixel buffer fade.
    pub fn new(original: Raster, palette: Palette, direction: FadeDirection) -> Self {
        Self::with_delay(original, palette, direction, MISSION_FADE_DELAY)
    }

    /// Construct or update the pixel buffer fade with the supplied delay.
    ///
    /// - `original` The original used by this operation.
    /// - `palette` The color palette used for selection or rendering.
    /// - `direction` The direction used by this operation.
    /// - `delay` The delay used by this operation.
    ///
    /// Returns the updated pixel buffer fade.
    pub fn with_delay(
        original: Raster,
        palette: Palette,
        direction: FadeDirection,
        delay: u16,
    ) -> Self {
        let mut fade = Self::battlefield(palette, direction, delay);
        fade.original = Some(original);
        fade
    }

    /// Run a palette fade over separately published battlefield observations.
    /// - `palette` Battlefield colors.
    /// - `direction` Direction of the transition.
    /// - `delay` Display waits between color steps.
    ///
    /// Returns a fade clock without allocating a fixed-size picture.
    pub fn battlefield(palette: Palette, direction: FadeDirection, delay: u16) -> Self {
        let (from, to) = match direction {
            FadeDirection::Black => (palette, [0; 64]),
            FadeDirection::Reveal => (palette, palette),
        };
        Self {
            original: None,
            state: PaletteFade::new(from, to, delay),
            direction,
        }
    }
    /// Read the direction recorded in the pixel buffer fade.
    ///
    /// Returns the direction.
    pub fn direction(&self) -> FadeDirection {
        self.direction
    }
    /// Check the observe condition for the pixel buffer fade.
    ///
    /// Returns whether the observe test or action succeeded.
    pub fn observe(&mut self) -> bool {
        self.state.observe()
    }
    /// Check the finished condition for the pixel buffer fade.
    ///
    /// Returns whether the finished test or action succeeded.
    pub fn finished(&self) -> bool {
        self.state.finished()
    }

    /// Update the undimmed surface when the outgoing display is still live.
    ///
    /// - `raster` The destination or source pixel buffer.
    pub fn replace_frame(&mut self, raster: Raster) {
        self.original = Some(raster);
    }

    /// Observe the panel transition.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `entering` Whether entering applies to this operation.
    ///
    /// Returns whether the panel transition test or action succeeded.
    pub fn observe_panel_transition(
        &mut self,
        assets: &crate::assets::GameAssets,
        simulation: &mut crate::world::scheduler::MissionSimulation,
        entering: bool,
    ) -> bool {
        if entering && self.state.finished() {
            simulation.panel_entry_tick(assets);
            return true;
        }
        match self.direction {
            FadeDirection::Black if !entering => simulation.panel_transition_tick(),
            _ => simulation.modal_gameplay_display_tick(),
        }
        self.observe() && !entering
    }
    /// Settings disables the display after fading out the previous screen.
    /// The cleared window waits one more display tick before its assets.
    ///
    /// - `simulation` The simulation to update.
    /// - `gameplay_callback` Whether gameplay callback applies to this operation.
    ///
    /// Returns whether the settings entry test or action succeeded.
    pub fn observe_settings_entry(
        &mut self,
        simulation: &mut crate::world::scheduler::MissionSimulation,
        gameplay_callback: bool,
    ) -> bool {
        if self.state.finished() {
            simulation.pause_interrupt();
            return true;
        }
        if gameplay_callback {
            simulation.modal_gameplay_display_tick();
        } else {
            simulation.pause_interrupt();
        }
        self.observe();
        false
    }
    /// Obtain the pixel buffer for the pixel buffer fade.
    ///
    /// Returns the authored picture when the fade owns one.
    pub fn raster(&self) -> Option<Raster> {
        let raster = self.original.clone()?;
        Some(match self.direction {
            FadeDirection::Black => self.state.blacken_published_raster(raster),
            FadeDirection::Reveal => raster,
        })
    }

    /// Returns the displayed blackening step for the original or a retained scene.
    pub fn blackening_steps(&self) -> u8 {
        match self.direction {
            FadeDirection::Black => self.state.blackening_steps(),
            FadeDirection::Reveal => 0,
        }
    }
}

/// Obtain the blacken for the palette.
///
/// - `raster` The destination or source pixel buffer.
/// - `passes` The passes used by this operation.
///
/// Returns the blacken.
pub(crate) fn blacken(mut raster: Raster, passes: u32) -> Raster {
    let steps = passes.min(7) as u16;
    if raster.picture.is_some() {
        raster.fade = raster.fade.saturating_add(steps as u8).min(7);
        return raster;
    }
    let mut table = [0; 256];
    for (byte, result) in table.iter_mut().enumerate() {
        let level = (byte as u16 * 7 + 127) / 255;
        let next = level.saturating_sub(steps);
        *result = (next * 255 / 7) as u8;
    }
    for pixel in raster.rgba.chunks_exact_mut(4) {
        for channel in &mut pixel[..3] {
            *channel = table[usize::from(*channel)];
        }
    }
    raster
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::GameAssets,
        battlefield::color_rgb,
        mission::House,
        test_fixtures,
        world::{scheduler::MissionSimulation, scripts::GameRandom, World},
    };

    fn simulation(assets: &GameAssets) -> MissionSimulation {
        let world = World::from_assets(assets, House::Atreides, 1).unwrap();
        MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 17, u64::MAX)
    }

    #[test]
    fn fade_increases_and_decreases_channels_and_supports_wrapping_delay() {
        assert_eq!(color_step(0x02e4, 0x0e6a), 0x04c6);
        assert_eq!(color_step(0x0aaa, 0x0aaa), 0x0aaa);
        let mut fade = PaletteFade::new([0; 64], [2; 64], 0);
        assert_eq!(fade.colors(), &[2; 64]);
        assert_eq!(fade.passes(), 1);
        assert!(!fade.equal_before());
        for _ in 0..u16::MAX {
            assert!(!fade.observe());
        }
        assert!(!fade.observe());
        assert_eq!(fade.passes(), 2);
        assert!(fade.equal_before());
        for _ in 0..u16::MAX {
            assert!(!fade.observe());
        }
        assert!(fade.observe());
        assert!(fade.finished());
    }

    #[test]
    fn mission_entry_blanks_loading_and_resets_the_clock_only_on_cold_entry() {
        let assets = test_fixtures::assets();
        for cold in [false, true] {
            let mut sim = simulation(&assets);
            let mut entry = MissionEntry::after_briefing(&assets, cold);
            let blanked = if cold { 5 } else { 7 } + assets.battlefield.atlas.common.len();
            for _ in 0..blanked {
                assert!(entry.loading());
                assert_eq!(entry.colors(), &[0; 64]);
                assert!(!entry.observe(&assets, &mut sim).unwrap());
            }
            assert!(!entry.loading());
            assert_eq!(entry.colors(), &assets.battlefield.atlas.palette);
            let reveal = if cold { 4 } else { 3 };
            for observation in 1..=reveal {
                assert_eq!(
                    entry.observe(&assets, &mut sim).unwrap(),
                    observation == reveal
                );
            }
            assert_eq!(sim.game_tick(), if cold { 0 } else { 17 });
            assert!(entry.observe(&assets, &mut sim).unwrap());
        }
    }

    #[test]
    fn settings_and_product_fades_observe_their_distinct_final_waits() {
        let assets = test_fixtures::assets();
        let mut sim = simulation(&assets);
        let mut raster = Raster::new(1, 1);
        let mut reveal = RasterFade::with_delay(raster.clone(), [0; 64], FadeDirection::Reveal, 1);
        assert_eq!(reveal.direction(), FadeDirection::Reveal);
        raster.put(0, 0, [255, 36, 0]);
        reveal.replace_frame(raster.clone());
        assert_eq!(reveal.raster().as_ref(), Some(&raster));
        assert!(!reveal.observe_panel_transition(&assets, &mut sim, true));
        assert!(reveal.finished());
        assert!(reveal.observe_panel_transition(&assets, &mut sim, true));

        let mut exit = RasterFade::with_delay(raster.clone(), [0; 64], FadeDirection::Black, 1);
        assert_eq!(exit.direction(), FadeDirection::Black);
        assert!(exit.observe_panel_transition(&assets, &mut sim, false));

        for gameplay_callback in [false, true] {
            let mut settings =
                RasterFade::with_delay(raster.clone(), [0; 64], FadeDirection::Black, 1);
            assert!(!settings.observe_settings_entry(&mut sim, gameplay_callback));
            assert!(settings.finished());
            assert!(settings.observe_settings_entry(&mut sim, gameplay_callback));
        }
        assert_eq!(sim.game_tick(), 17);
    }

    #[test]
    fn returning_to_the_battlefield_restores_and_publishes_in_three_observations() {
        let assets = test_fixtures::mission_return_assets();
        for settings in [false, true] {
            let mut sim = simulation(&assets);
            let mut loading = MissionReturnLoading::new(settings);
            assert_eq!(loading.settings(), settings);
            assert!(loading.mission_assets_starting());
            assert!(!loading.observe(&mut sim));
            assert_eq!(loading.phase, ReturnPhase::Marker);
            assert!(!loading.observe(&mut sim));
            assert_eq!(loading.phase, ReturnPhase::Publish);
            assert!(loading.observe(&mut sim));
            assert!(loading.observe(&mut sim));
            assert_eq!(sim.game_tick(), 17);
        }
    }

    #[test]
    fn battlefield_white_reaches_black_during_a_sparse_palettes_final_wait() {
        let mut fade = RasterFade::battlefield([2; 64], FadeDirection::Black, 2);
        assert!(fade.raster().is_none());
        assert_eq!(fade.blackening_steps(), 0);
        assert!(!fade.observe());
        assert_eq!(fade.blackening_steps(), 1);
        assert!(!fade.observe());
        assert_eq!(fade.blackening_steps(), 1);
        assert!(!fade.observe());
        assert_eq!(fade.blackening_steps(), 7);
        assert!(fade.observe());
        assert_eq!(fade.blackening_steps(), 7);
    }

    #[test]
    fn native_palette_raster_uses_exact_source_levels_and_final_equal_wait() {
        let palette = std::array::from_fn(|i| {
            ((i as u16 & 7) << 1) | (((i as u16 / 8) & 7) << 5) | (((i as u16 + 3) & 7) << 9)
        });
        let mut raster = Raster::new(64, 1);
        for (x, &c) in palette.iter().enumerate() {
            raster.put(x, 0, color_rgb(c));
        }
        let mut fade = RasterFade::new(raster.clone(), palette, FadeDirection::Black);
        let mut displayed = palette;
        for observation in 0..24 {
            let frame = fade.raster().unwrap();
            for (x, &c) in displayed.iter().enumerate() {
                assert_eq!(&frame.rgba[x * 4..x * 4 + 3], &color_rgb(c));
                assert_eq!(frame.rgba[x * 4 + 3], 255);
            }
            displayed = *fade.state.colors();
            assert_eq!(fade.observe(), observation == 23);
        }
        let mut reveal = RasterFade::new(raster.clone(), palette, FadeDirection::Reveal);
        for observation in 0..3 {
            assert_eq!(reveal.raster().as_ref(), Some(&raster));
            assert_eq!(reveal.observe(), observation == 2);
        }
        assert!(reveal.observe());
        let mut equal = PaletteFade::new([0; 64], [0; 64], 3);
        assert!(equal.equal_before());
        assert!(!equal.observe());
        assert!(!equal.observe());
        assert!(equal.observe());
    }
}
