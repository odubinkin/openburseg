//! Mission entry, pause, audio, and the gameplay display clock.

use super::*;

impl MissionSimulation {
    /// Latch the result rival.
    ///
    /// - `house` The house selected for this operation.
    pub(crate) fn latch_result_rival(&mut self, house: House) {
        self.world.set_result_rival(house);
    }

    /// A real scenario entry consumes its constructor draws from the
    /// session stream before scheduling the first mission frame.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the scenario.
    pub fn load_scenario(
        assets: &GameAssets,
        house: House,
        stage: u8,
        mut random: GameRandom,
    ) -> crate::assets::Result<Self> {
        let world = World::from_assets_seeded(assets, house, stage, &mut random)?;
        let mut simulation = Self::new(world, random, 0, u64::MAX);
        simulation.credit = CreditCounter::new(0);
        simulation.initialize_loader_credit();
        Ok(simulation)
    }

    /// Construct the mission simulation with the supplied initial state.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `start_tick` The start tick used by this operation.
    /// - `mission_deadline` The mission deadline used by this operation.
    ///
    /// Returns the constructed mission simulation.
    pub fn new(
        mut world: World,
        random: GameRandom,
        start_tick: u64,
        mission_deadline: u64,
    ) -> Self {
        world.enable_contact_feedback();
        let selected = world.mission.house;
        let credits = world.houses[selected.id()].credits.max(0) as u32;
        Self {
            schedule: if world.skirmish.is_some() {
                Schedule::Match
            } else {
                Schedule::Campaign
            },
            world,
            random,
            phase: Phase::Teams,
            last_tick: start_tick,
            start_tick,
            display_tick: start_tick as u32,
            session_display_tick: start_tick as u32,
            credit_elapsed: 1,
            marker_observations_since_pass: 0,
            market_elapsed_since_pass: 0,
            suspended_panel: None,
            runtime_clock: None,
            field: FieldClock::default(),
            building: BuildingClock::default(),
            house: HouseClock::default(),
            team: TeamClock::default(),
            ending: OutcomeClock::default(),
            credit: CreditCounter::new(credits),
            result: MissionOutcome::Running,
            restart_requested: false,
            upkeep_start: u64::from((start_tick as u32).wrapping_add(70)),
            mission_deadline,
            current_owner: selected,
            // Scenario finalization seeds both result counters until BUILD
            // first visits the live roster. An empty side cannot end the
            // mission on the preceding TEAM pass.
            building_counts: [1; 2],
            frame: None,
            audio: None,
            preferences: Preferences::default(),
        }
    }

    /// Initialize the loader credit.
    pub(super) fn initialize_loader_credit(&mut self) {
        let balance = self.world.houses[self.world.mission.house.id()]
            .credits
            .max(0) as u32;
        self.world
            .credit_warning
            .observe(u32::from(u16::MAX), balance, 0);
        if let Some(change) = self.credit.initialize_loader(self.credit_tick(), balance) {
            self.world
                .credit_warning
                .credit_text_changed(change.rounded);
            if let Some(sound) = change.sound {
                self.world
                    .sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(sound));
            }
        }
    }

    /// One observed wait during mission entry, with no gameplay callback.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn mission_entry_display(&mut self, assets: &GameAssets) {
        self.collect_sound(assets);
        self.result_sound_tick();
    }

    /// The cold-only final observation resets the local display epoch,
    /// increments the actual balance/floor, and expires the music timer.
    /// The credit glyphs and interpolation state remain as loaded.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cold` Whether cold applies to this operation.
    ///
    /// Returns the mission entry.
    pub(crate) fn finish_mission_entry(
        &mut self,
        assets: &GameAssets,
        cold: bool,
    ) -> crate::assets::Result<()> {
        let now = if cold {
            let selected = self.world.mission.house;
            self.world.houses[selected.id()].credits += 1;
            self.world.credit_floor += 1;
            self.display_tick = 0;
            if let Some(audio) = self.audio.as_mut() {
                audio.music_deadline = u16::MAX;
            }
            0
        } else {
            // The reload tail latches the display clock, selects music,
            // and skips the actor pass on this observation.
            let mut random = self.random;
            let selector = u16::from(random.range(0, 4)) + 8;
            if let Some(audio) = &mut self.audio {
                if !audio.music(&assets.audio.maps, selector, &mut random) {
                    return Err(crate::assets::AssetError::invalid(
                        "entry music selection blocked",
                    ));
                }
            }
            self.random = random;
            let now = self.game_tick();
            self.poll_outcome(now);
            now
        };
        let credit_now = if cold { 0 } else { self.credit_tick() };
        self.runtime_clock = Some(RuntimeClock {
            now,
            credit_now,
            mission_start: now,
            callback: GameplayCallback::Pending,
        });
        Ok(())
    }

    /// Obtain the game tick for the mission simulation.
    ///
    /// Returns the game tick.
    pub fn game_tick(&self) -> u64 {
        self.runtime_clock.map_or(self.last_tick, |clock| clock.now)
    }

    /// Obtain the credit tick for the mission simulation.
    ///
    /// Returns the credit tick.
    pub(super) fn credit_tick(&self) -> u64 {
        self.runtime_clock
            .map_or(self.last_tick, |clock| clock.credit_now)
    }

    /// Obtain the timing for the mission simulation.
    ///
    /// Returns the timing.
    pub fn timing(&self) -> MissionTiming {
        MissionTiming {
            now: self.game_tick(),
            credit_now: self.credit_tick(),
            phase: self.phase,
            field: self.field.deadlines(),
            building: self.building.deadlines(),
            house: self.house.deadlines(),
            team: self.team.deadline,
            stock: self.house.stock_deadline,
            outcome: self.ending.next_poll,
            upkeep_start: self.upkeep_start,
        }
    }

    /// Check the first callback pending condition for the mission simulation.
    ///
    /// Returns whether the first callback pending test or action succeeded.
    pub fn first_callback_pending(&self) -> bool {
        self.runtime_clock
            .is_some_and(|clock| clock.callback != GameplayCallback::Active)
    }

    /// Defer the first gameplay callback.
    pub(crate) fn defer_first_gameplay_callback(&mut self) {
        if let Some(clock) = &mut self.runtime_clock {
            if clock.callback == GameplayCallback::Pending {
                clock.callback = GameplayCallback::Deferred;
            }
        }
    }

    /// Opt in at the live mission entry. Isolated gameplay fixtures can
    /// retain their independently supplied random streams.
    ///
    /// - `preferences` The preferences used by this operation.
    pub fn enable_sound(&mut self, preferences: Preferences) {
        let mut audio = Dispatcher::default();
        audio.update_preferences(preferences);
        self.preferences = preferences;
        self.audio = Some(audio);
    }
    /// Obtain the sound preferences for the mission simulation.
    ///
    /// Returns the sound preferences.
    pub fn sound_preferences(&self) -> Preferences {
        self.preferences
    }
    /// The original settings loop suspends mission deadlines and random
    /// music selection, but the observed display interrupts still play audio.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns whether the pause test or action succeeded.
    pub fn begin_pause(&mut self, assets: &GameAssets) -> bool {
        if self.frame.is_some()
            || self.suspended_panel.is_some()
            || self.result != MissionOutcome::Running
        {
            return false;
        }
        self.collect_sound(assets);
        if let Some(audio) = self.audio.as_mut() {
            use crate::audio::dispatch::Cue;
            audio.cue(&assets.audio.maps, Cue::Stop(audio.published_music as u8));
            audio.cue(&assets.audio.maps, Cue::Stop(41));
            audio.cue(&assets.audio.maps, Cue::Effect(6));
        }
        true
    }
    /// Apply the toggle pause radar operation to the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn toggle_pause_radar(&mut self, assets: &GameAssets) {
        if let Some(world) = self.world_mut() {
            world.set_radar_enabled(!world.radar_enabled);
        }
        self.collect_sound(assets);
    }
    /// Apply the user's radar preference to a new or restored mission.
    ///
    /// - `enabled` Whether gameplay should display the radar.
    pub fn set_radar_preference(&mut self, enabled: bool) {
        self.world.set_radar_enabled(enabled);
    }
    /// Apply the pause cue operation to the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cue` The cue used by this operation.
    pub(crate) fn pause_cue(&mut self, assets: &GameAssets, cue: crate::audio::dispatch::Cue) {
        self.result_cue(assets, cue);
    }
    /// Apply the pause interrupt operation to the mission simulation.
    pub fn pause_interrupt(&mut self) {
        self.result_sound_tick();
    }
    /// Apply sound preferences while preserving playback state.
    ///
    /// - `preferences` New sound settings.
    pub fn set_sound_preferences(&mut self, preferences: Preferences) {
        self.preferences = preferences;
        if let Some(audio) = self.audio.as_mut() {
            audio.update_preferences(preferences);
        }
    }
    /// The stock PLAYTESTER password controls the selected-house damage gate.
    ///
    /// Returns whether the debug enabled test or action succeeded.
    pub fn debug_enabled(&self) -> bool {
        self.world.damage_protected
    }
    /// Apply the toggle debug operation to the mission simulation.
    pub(crate) fn toggle_debug(&mut self) {
        self.world.damage_protected = !self.world.damage_protected;
    }
    /// Obtain the pause random for the mission simulation.
    ///
    /// Returns the pause random.
    pub(crate) fn pause_random(&mut self) -> u8 {
        self.random.range(0, 1)
    }
    /// Check the resume pause condition for the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns whether the resume pause test or action succeeded.
    pub fn resume_pause(&mut self, assets: &GameAssets) -> bool {
        self.prepare_pause_reveal(assets);
        self.finish_pause_reveal(assets)
    }
    /// Prepare the pause reveal.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn prepare_pause_reveal(&mut self, assets: &GameAssets) {
        self.world.map.restore_common_frigate_graphics();
        if let Some(ship) = self.world.starport.frigate {
            if let Some(unit) = self.world.unit(ship) {
                self.world
                    .map
                    .select_frigate_graphic(ship, unit.sprite.image);
            }
        }
        if self.world.radar_enabled {
            self.world.refresh_radar(&assets.radar);
        }
        self.world.map.restore_terrain_marker_graphic();
        self.collect_sound(assets);
    }
    /// Finish the pause reveal.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns whether the pause reveal test or action succeeded.
    pub(crate) fn finish_pause_reveal(&mut self, assets: &GameAssets) -> bool {
        if let Some(audio) = self.audio.as_mut() {
            if audio.preferences.music {
                let selector = u16::from(self.random.range(0, 4)) + 8;
                return audio.music(&assets.audio.maps, selector, &mut self.random);
            }
        }
        true
    }
    /// Obtain the campaign random mut for the mission simulation.
    ///
    /// Returns the campaign random mut.
    pub(crate) fn campaign_random_mut(&mut self) -> &mut GameRandom {
        &mut self.random
    }
    /// Begin the mentat music.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    pub(crate) fn begin_mentat_music(&mut self, assets: &GameAssets, house: House) {
        use crate::audio::dispatch::Cue;
        if let Some(audio) = self.audio.as_mut() {
            audio.music(
                &assets.audio.maps,
                [24, 25, 26][house.id()],
                &mut self.random,
            );
            audio.cue(&assets.audio.maps, Cue::Stop(41));
        }
    }
    /// Apply the briefing deployment music operation to the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn briefing_deployment_music(&mut self, assets: &GameAssets) {
        if let Some(audio) = self.audio.as_mut() {
            audio.music(&assets.audio.maps, 29, &mut self.random);
            audio.cue(&assets.audio.maps, crate::audio::dispatch::Cue::Stop(41));
        }
    }
    /// Begin the house choice.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub fn begin_house_choice(&mut self, assets: &GameAssets) {
        self.pause_cue(assets, crate::audio::dispatch::Cue::DirectUngated(41));
        self.house_choice_music(assets);
    }
    /// Apply the house choice music operation to the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn house_choice_music(&mut self, assets: &GameAssets) {
        if let Some(audio) = self.audio.as_mut() {
            audio.music(&assets.audio.maps, 28, &mut self.random);
            audio.cue(&assets.audio.maps, crate::audio::dispatch::Cue::Stop(41));
        }
    }

    /// Retain the house chooser ticks.
    ///
    /// - `ticks` The number of logical ticks.
    pub(crate) fn retain_house_chooser_ticks(&mut self, ticks: u16) {
        self.world.house_chooser_ticks = ticks;
    }

    /// Obtain the sound for the mission simulation.
    ///
    /// Returns the sound if it is available.
    pub fn sound(&self) -> Option<&Dispatcher> {
        self.audio.as_ref()
    }
    /// Take the sound commands.
    ///
    /// Returns the collection of sound commands.
    pub fn take_sound_commands(&mut self) -> Vec<Command> {
        self.audio
            .as_mut()
            .map_or_else(Vec::new, Dispatcher::take_commands)
    }
    /// Collect the sound.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(super) fn collect_sound(&mut self, assets: &GameAssets) {
        if let Some(audio) = self.audio.as_mut() {
            for cue in self.world.sound_cues.drain(..) {
                audio.cue(&assets.audio.maps, cue);
            }
        }
    }
    /// Ordinary/grid gameplay display observations, before actor work.
    /// The marker image bank belongs to this callback, even when input
    /// opens a modal and no FIELD/BUILD pass follows. Modal and stopped
    /// screens use their own display clocks.
    /// This does not convert PAL display ticks into score or DAC ticks.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns whether the sound tick test or action succeeded.
    pub fn sound_tick(&mut self, assets: &GameAssets, elapsed: u16) -> bool {
        self.sound_tick_inner(assets, elapsed, true, |_| ())
            .is_some()
    }

    /// Observe a single graphical callback. Its projection clocks FIELD
    /// pulses in visit order, independently of the sound and marker prefix.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `project` The callback that projects the updated world into display state.
    ///
    /// Returns whether the sound tick projected test or action succeeded.
    pub fn sound_tick_projected(
        &mut self,
        assets: &GameAssets,
        project: impl FnOnce(&mut World, u32, u32),
    ) -> bool {
        if self.observe_gameplay_tick(assets, |_| ()).is_none() {
            return false;
        }
        self.project_gameplay_tick(project);
        true
    }

    /// Run input sampling and camera motion between the pre-wait music
    /// selection and the interrupt's sound delivery. The callback may
    /// observe input, but must leave its dispatch for the gameplay tail.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `observe_input` The observe input used by this operation.
    ///
    /// Returns the gameplay tick if it is available.
    pub fn observe_gameplay_tick<T>(
        &mut self,
        assets: &GameAssets,
        observe_input: impl FnOnce(&mut Self) -> T,
    ) -> Option<T> {
        self.sound_tick_inner(assets, 1, false, observe_input)
    }

    /// After an accepted display observation, prepare the next frame's
    /// geometry and clock FIELD effects in projection visit order.
    ///
    /// - `project` The callback that projects the updated world into display state.
    pub fn project_gameplay_tick(&mut self, project: impl FnOnce(&mut World, u32, u32)) {
        if !self.restart_requested && !self.first_callback_pending() {
            project(&mut self.world, self.credit.glyphs(), self.display_tick);
        }
    }

    /// Obtain the sound tick inner for the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `field_effects` Whether field effects applies to this operation.
    /// - `observe_input` The observe input used by this operation.
    ///
    /// Returns the sound tick inner if it is available.
    pub(super) fn sound_tick_inner<T>(
        &mut self,
        assets: &GameAssets,
        elapsed: u16,
        field_effects: bool,
        observe_input: impl FnOnce(&mut Self) -> T,
    ) -> Option<T> {
        if self.restart_requested
            || self.result != MissionOutcome::Running
            || self.frame.is_some()
            || self.suspended_panel.is_some()
            || elapsed == 0
        {
            return None;
        }
        self.collect_sound(assets);
        if let Some(audio) = self.audio.as_mut() {
            // The gameplay loop selects music before waiting for VBlank.
            // In particular, it draws RNG before the callback's camera shake.
            let rng = self
                .world
                .skirmish
                .as_mut()
                .map_or(&mut self.random, |net| &mut net.cosmetic);
            if !audio.mission_prefix(&assets.audio.maps, rng, elapsed) {
                return None;
            }
        }
        let input = observe_input(self);
        if let Some(audio) = self.audio.as_mut() {
            audio.interrupt();
        }
        self.credit_elapsed = elapsed;
        // Elapsed time precedes input dispatch, including a catalog opened by it.
        self.world.starport.elapse(elapsed);
        self.market_elapsed_since_pass = self
            .market_elapsed_since_pass
            .saturating_add(u64::from(elapsed));
        self.advance_display_clock(u32::from(elapsed));
        if !self.first_callback_pending() {
            self.observe_gameplay_display(u64::from(elapsed));
            if field_effects {
                self.world.advance_field_effect_display(u64::from(elapsed));
            }
        }
        Some(input)
    }
    /// Observe the gameplay display.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(super) fn observe_gameplay_display(&mut self, elapsed: u64) {
        if let Some(clock) = self.runtime_clock.as_mut() {
            clock.observe_gameplay(
                elapsed,
                self.world.control_mode() != super::super::control::ControlMode::Inactive,
            );
        }
        self.world.map.advance_marker_display(elapsed);
        self.marker_observations_since_pass =
            self.marker_observations_since_pass.saturating_add(elapsed);
    }
    /// Obtain the elapsed ticks for the mission simulation.
    ///
    /// Returns the elapsed ticks.
    pub fn elapsed_ticks(&self) -> u64 {
        self.runtime_clock.map_or_else(
            || self.last_tick.saturating_sub(self.start_tick),
            |clock| clock.now.saturating_sub(clock.mission_start),
        )
    }
    /// Check whether the mission simulation has runtime clock.
    ///
    /// Returns true when the mission simulation has runtime clock.
    pub(crate) fn has_runtime_clock(&self) -> bool {
        self.runtime_clock.is_some()
    }
}

#[cfg(test)]
mod tests;
