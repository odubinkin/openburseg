//! Campaign result audio, ceremony, and scenario reload coordination.

use super::*;

impl MissionSimulation {
    /// Result-screen audio has no mission random-music prefix.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `won` Whether won applies to this operation.
    pub(crate) fn begin_result_music(&mut self, assets: &GameAssets, won: bool) {
        self.collect_sound(assets);
        if let Some(audio) = self.audio.as_mut() {
            audio.music(&assets.audio.maps, 0, &mut self.random);
            if !won {
                audio.cue(&assets.audio.maps, crate::audio::dispatch::Cue::Voice(41));
            }
        }
    }
    /// Start the result track.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `track` The track used by this operation.
    pub(crate) fn start_result_track(&mut self, assets: &GameAssets, track: u16) {
        if let Some(audio) = self.audio.as_mut() {
            audio.music(&assets.audio.maps, track, &mut self.random);
        }
    }
    /// The ceremony is part of the old mission, but is not an interactive
    /// gameplay frame: no TEAM/HOUSE pass, credit or ending poll is run.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns the result ceremony.
    pub(crate) fn begin_result_ceremony(
        &mut self,
        assets: &GameAssets,
        viewport: Viewport,
    ) -> crate::assets::Result<bool> {
        let mut world = self.world.clone();
        let saved_radar = world.radar_enabled;
        world.radar_enabled = false;
        // Read each aircraft in admission order. Releasing one can
        // change the links on a later record before its eligibility test.
        let mut admissions = world.field_active_order().to_vec();
        admissions.sort_unstable_by_key(|&id| world.field_allocations.global_rank(id));
        for id in admissions {
            let release = world.unit(id).is_some_and(|unit| {
                !unit.combat.target_disabled
                    && unit.position().is_some()
                    && !unit.cell().is_some_and(|cell| viewport.contains(cell))
                    && (unit.kind.id() == 1
                        || (unit.kind.id() == 0 && unit.transport.cargo.is_empty()))
            });
            if release {
                world.release_unit_slot(assets, id).map_err(|e| {
                    // coverage-exclude-start: The release can only fail for a missing unit. The eligibility check just resolved this unit, with no intervening mutation.
                    crate::assets::AssetError::invalid(format!("ceremony field release: {e:?}"))
                })?;
                // coverage-exclude-end
            }
        }
        self.world = world;
        Ok(saved_radar)
    }
    /// Check the admit result flag condition for the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag used by this operation.
    pub(crate) fn admit_result_flag(
        &mut self,
        assets: &GameAssets,
        flag: &crate::campaign::FlagMotion,
    ) {
        self.world.admit_result_flag(assets, flag);
    }

    /// Advance the result ceremony.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `now` The current tick on this operation's clock.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `flag` The flag, if supplied.
    /// - `observe` The observe used by this operation.
    ///
    /// Returns the result ceremony.
    pub(crate) fn advance_result_ceremony(
        &mut self,
        assets: &GameAssets,
        now: u64,
        viewport: Viewport,
        flag: Option<&crate::campaign::FlagMotion>,
        observe: impl FnOnce(&mut World, Option<&crate::campaign::FlagMotion>, u32, u32) -> bool,
    ) -> crate::assets::Result<()> {
        let mut next = self.clone();
        if let Some(audio) = next.audio.as_mut() {
            // The ceremony reads elapsed time without running the ordinary
            // random-music prefix.
            audio.music_deadline = audio.music_deadline.wrapping_sub(1);
        }
        // The stopped-screen callback updates the flag payload before
        // FIELD/BUILD and animation children allocate any new drawables.
        next.project_result_ceremony(assets, flag, observe);
        let mut frame = next.start_frame(now, viewport, 1, true);
        frame.report.phase = Phase::Buildings;
        next.run_frame(assets, &mut frame, true, &mut |_| false)
            .map_err(|e| crate::assets::AssetError::invalid(format!("ceremony pass: {e:?}")))?;
        next.collect_sound(assets);
        *self = next;
        Ok(())
    }
    /// Project the result ceremony.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag, if supplied.
    /// - `observe` The observe used by this operation.
    pub(super) fn project_result_ceremony(
        &mut self,
        assets: &GameAssets,
        flag: Option<&crate::campaign::FlagMotion>,
        observe: impl FnOnce(&mut World, Option<&crate::campaign::FlagMotion>, u32, u32) -> bool,
    ) {
        if let Some(flag) = flag {
            self.world.update_result_flag(assets, flag);
        }
        if !observe(
            &mut self.world,
            flag,
            self.credit.glyphs(),
            self.display_tick,
        ) {
            self.world.advance_field_effect_display(1);
        }
    }
    /// Project the result fade.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `flag` The flag, if supplied.
    /// - `observe` The observe used by this operation.
    pub(crate) fn project_result_fade(
        &mut self,
        assets: &GameAssets,
        flag: Option<&crate::campaign::FlagMotion>,
        observe: impl FnOnce(&mut World, Option<&crate::campaign::FlagMotion>, u32, u32) -> bool,
    ) {
        self.observe_result_clock();
        self.project_result_ceremony(assets, flag, observe);
    }
    /// Observe the result clock.
    pub(crate) fn observe_result_clock(&mut self) {
        if let Some(clock) = &mut self.runtime_clock {
            clock.observe_gameplay(1, true);
        }
    }
    /// Restore the result radar.
    ///
    /// - `saved_radar` Whether saved radar applies to this operation.
    pub(crate) fn restore_result_radar(&mut self, saved_radar: bool) {
        self.world.radar_enabled = saved_radar;
    }
    /// Finish the result ceremony.
    pub(crate) fn finish_result_ceremony(&mut self) {
        self.world.release_result_flag();
    }
    /// Apply the result sound tick operation to the mission simulation.
    pub(crate) fn result_sound_tick(&mut self) {
        self.advance_display_clock(1);
        if let Some(audio) = self.audio.as_mut() {
            audio.interrupt();
        }
    }
    /// A finale owns display ticks; the suspended mission and its deadlines
    /// are never advanced. Dispatch its source music and raw sound selector.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `finale` The finale to update.
    /// - `buttons` The packed controller button state.
    ///
    /// Returns the finale.
    pub fn advance_finale(
        &mut self,
        assets: &GameAssets,
        finale: &mut crate::campaign::finale::Finale,
        buttons: u8,
    ) -> crate::assets::Result<()> {
        use crate::campaign::finale::{Phase, Sound};
        if finale.phase == Phase::ResetRequested {
            return Ok(());
        }
        self.result_sound_tick();
        let event = finale.step(&assets.screens, buttons)?;
        if let Some(audio) = self.audio.as_mut() {
            match event {
                Some(Sound::Music(selector)) => {
                    audio.music(&assets.audio.maps, selector, &mut self.random);
                }
                Some(Sound::Classified(id)) => audio.classified(&assets.audio.maps, id),
                None => {}
            }
        }
        Ok(())
    }
    /// Apply the result cue operation to the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cue` The cue used by this operation.
    pub(crate) fn result_cue(&mut self, assets: &GameAssets, cue: crate::audio::dispatch::Cue) {
        if let Some(audio) = self.audio.as_mut() {
            audio.cue(&assets.audio.maps, cue);
        }
    }
    /// Begin the result message music.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `final_victory` Whether final victory applies to this operation.
    pub(crate) fn begin_result_message_music(&mut self, assets: &GameAssets, final_victory: bool) {
        if let Some(audio) = self.audio.as_mut() {
            if final_victory {
                audio.music(&assets.audio.maps, 38, &mut self.random);
            }
            audio.cue(
                &assets.audio.maps,
                crate::audio::dispatch::Cue::DirectUngated(41),
            );
        }
    }
    /// Finish the result music.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn finish_result_music(&mut self, assets: &GameAssets) {
        if self.runtime_clock.is_some() {
            self.ending.defer(self.game_tick() as u32);
        }
        if let Some(audio) = self.audio.as_mut() {
            audio.cue(&assets.audio.maps, crate::audio::dispatch::Cue::Stop(41));
        }
    }

    /// Obtain the resume result music for the mission simulation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns the resume result music.
    pub(crate) fn resume_result_music(
        &mut self,
        assets: &GameAssets,
        elapsed: u16,
    ) -> crate::assets::Result<()> {
        if let Some(audio) = self.audio.as_mut() {
            if !audio.mission_prefix(&assets.audio.maps, &mut self.random, elapsed) {
                return Err(crate::assets::AssetError::invalid(
                    "result return music selection blocked",
                ));
            } // coverage-exclude: The blocked selection returns before the block can finish.
        }
        Ok(())
    }

    /// Source scenario reload resets the world, score, counters, script
    /// contexts, without reseeding the game RNG or preferences.
    /// The live scheduler deadlines retain their session time base.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the after result.
    pub fn reload_after_result(&self, assets: &GameAssets) -> crate::assets::Result<Self> {
        let stage = self.world.mission.stage;
        let next = if self.result == MissionOutcome::Defeat {
            stage
        } else {
            self.next_victory_stage()
                .ok_or_else(|| crate::assets::AssetError::invalid("no following scenario"))?
        };
        self.reload_scenario(assets, self.world.mission.house, next)
    }

    /// Returns the next campaign stage after a non-final victory.
    pub fn next_victory_stage(&self) -> Option<u8> {
        let stage = self.world.mission.stage;
        (self.result == MissionOutcome::Victory && stage < 9).then(|| stage + 1)
    }

    /// The pause restart and campaign-code paths share the normal named
    /// scenario constructor and preserve the session preferences and RNG.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the scenario.
    pub fn reload_scenario(
        &self,
        assets: &GameAssets,
        house: House,
        stage: u8,
    ) -> crate::assets::Result<Self> {
        let mut simulation = if let Some(clock) = self.runtime_clock {
            let mut random = self.random;
            let world = World::from_assets_seeded(assets, house, stage, &mut random)?;
            let mut next = Self::new(world, random, 0, u64::MAX);
            next.runtime_clock = Some(RuntimeClock {
                mission_start: clock.now,
                callback: GameplayCallback::Pending,
                ..clock
            });
            next.phase = self.phase;
            next.field = self.field;
            next.building = self.building;
            next.house = self.house;
            next.team = self.team;
            next.ending = self.ending;
            next.upkeep_start = u64::from((clock.now as u32).wrapping_add(70));
            next.credit = self.credit;
            next.initialize_loader_credit();
            next
        } else {
            Self::load_scenario(assets, house, stage, self.random)?
        };
        simulation.world.radar_enabled = self.world.radar_enabled;
        simulation.world.hide_shroud = self.world.hide_shroud;
        simulation.world.damage_protected = self.world.damage_protected;
        simulation.world.house_chooser_ticks = self.world.house_chooser_ticks;
        simulation.world.starport.animation = self.world.starport.animation.for_next_mission();
        simulation.preferences = self.preferences;
        simulation.display_tick = self.display_tick;
        simulation.session_display_tick = self.session_display_tick;
        // The named loader leaves game-bank playback and sequence
        // ownership intact; the preceding deployment stops its own track.
        simulation.audio = self.audio.clone();
        Ok(simulation)
    }
}

#[cfg(test)]
mod tests;
