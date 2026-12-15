//! Suspended simulation passes and production-panel input and display transitions.

use super::*;

impl MissionSimulation {
    /// A mission result or reload can disable input after the last frame.
    /// Apply the mode exit before the old world is frozen or discarded.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    ///
    /// Returns the control mode.
    pub fn leave_control_mode(
        &mut self,
        assets: &GameAssets,
        control: &mut super::super::control::Control,
    ) -> crate::assets::Result<()> {
        if self.frame.is_some() {
            return Err(crate::assets::AssetError::invalid(
                "control exit during frame work",
            ));
        }
        control.change_mode(
            assets,
            &mut self.world,
            super::super::control::ControlMode::Inactive,
        )
        .map_err(|e| crate::assets::AssetError::invalid(format!("control exit: {e}")))?;
        self.collect_sound(assets);
        Ok(())
    }
    /// Input and its random draws commit together, only at a completed frame boundary.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    /// - `input` The input to interpret or dispatch.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns the resulting `InputResult`, or a live-world error if the action cannot be resolved.
    pub fn apply_input(
        &mut self,
        assets: &GameAssets,
        control: &mut super::super::control::Control,
        input: super::super::control::Input,
        viewport: Viewport,
    ) -> Result<super::super::control::InputResult, LiveError> {
        self.apply_input_with_panel_wait(assets, control, input, viewport, false)
    }

    /// Apply the input with panel wait.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    /// - `input` The input to interpret or dispatch.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `wait_for_panel` Whether to wait for panel.
    ///
    /// Returns the resulting `InputResult`, or a live-world error if the action cannot be resolved.
    pub(crate) fn apply_input_with_panel_wait(
        &mut self, assets: &GameAssets, control: &mut super::super::control::Control,
        input: super::super::control::Input, viewport: Viewport, wait_for_panel: bool,
    ) -> Result<super::super::control::InputResult, LiveError> {
        if self.suspended_panel.is_some() {
            return Ok(super::super::control::InputResult::Unavailable);
        }
        let result = self.apply_input_before_sound(assets, control, input, viewport, wait_for_panel)?;
        if result != super::super::control::InputResult::Unavailable {
            self.collect_sound(assets);
        }
        Ok(result)
    }

    /// Apply the input before sound.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    /// - `input` The input to interpret or dispatch.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `wait_for_panel` Whether to wait for panel.
    ///
    /// Returns the resulting `InputResult`, or a live-world error if the action cannot be resolved.
    pub(super) fn apply_input_before_sound(
        &mut self,
        assets: &GameAssets,
        control: &mut super::super::control::Control,
        input: super::super::control::Input,
        viewport: Viewport,
        wait_for_panel: bool,
    ) -> Result<super::super::control::InputResult, LiveError> {
        if self.restart_requested || self.frame.is_some() || self.result != MissionOutcome::Running {
            return Ok(super::super::control::InputResult::Unavailable);
        }
        let market = control
            .panel
            .is_some_and(|id| self.world.building(id).is_some_and(|b| b.kind.id() == 11));
        let market_price = if market {
            match input {
                super::super::control::Input::Product(k) if (0..27).contains(&k) => self
                    .world
                    .starport
                    .row(k as usize)
                    .map(|r| u32::from(r.price)),
                _ => None,
            }
        } else {
            None
        };
        let prior_balance = self.world.houses[self.world.mission.house.id()].credits.max(0) as u32;
        let mut next = *control;
        let mut world = self.world.clone();
        let mut random = self.random;
        let result = next.apply_with_panel_entry(assets, &mut world, &mut random, input, viewport, !wait_for_panel)?;
        if wait_for_panel && result == super::super::control::InputResult::Panel {
            self.suspend_panel_pass(&next, self.last_tick.saturating_add(1), viewport)?;
            let panel = self.suspended_panel.as_mut().unwrap();
            if world.building(panel.producer).is_some_and(|b| b.kind.id() == 11) {
                panel.continuation = PanelContinuation::OpeningStarport;
            }
        }
        if next.panel.is_none() && result == super::super::control::InputResult::Changed {
            if let Some(paid) = market_price {
                // Source display debit precedes the batch allocator; a
                // refunded order does not undo the immediate display change.
                self.credit.market_debit(self.credit_tick(), paid, prior_balance,
                    self.credit_elapsed, &mut world.credit_warning);
            }
        }
        self.world = world;
        self.random = random;
        *control = next;
        Ok(result)
    }
    /// Save the live input caller that has already consumed its display
    /// observation. Direct/headless menu calls do not need this boundary.
    ///
    /// - `control` The player's selection and input state.
    /// - `tick` The logical tick at which to perform the operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn suspend_panel_pass(
        &mut self, control: &super::super::control::Control, tick: u64, viewport: Viewport,
    ) -> Result<(), LiveError> {
        let producer = control.panel.ok_or(LiveError::InvalidPosition)?;
        if self.frame.is_some() || self.suspended_panel.is_some()
            || self.market_elapsed_since_pass == 0 || tick != self.last_tick.saturating_add(1)
            || self.result != MissionOutcome::Running
        {
            return Err(LiveError::InvalidPosition);
        }
        self.suspended_panel = Some(SuspendedPanelPass {
            producer, tick, elapsed: self.market_elapsed_since_pass, viewport,
            continuation: PanelContinuation::Selecting,
        });
        Ok(())
    }

    /// Initialize the Starport catalog after hidden screen assets have loaded,
    /// using the RNG left by the outgoing battlefield callback.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn prepare_panel_entry(&mut self, assets: &GameAssets) -> Result<(), LiveError> {
        if let Some(panel) = self.suspended_panel.as_mut()
            .filter(|p| p.continuation == PanelContinuation::OpeningStarport)
        {
            self.world.open_starport(assets, panel.producer, &mut self.random)?;
            panel.continuation = PanelContinuation::Selecting;
        }
        Ok(())
    }

    /// Restore common mission art before the reveal. With an active
    /// delivery, Starport refreshes the ship and ordinary production
    /// refreshes the selected marker. Return whether the yard also hides
    /// its restriction before the saved input tail applies the order.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    ///
    /// Returns whether the panel reveal test or action succeeded.
    pub fn prepare_panel_reveal(&mut self, assets: &GameAssets, control: &mut super::super::control::Control) -> bool {
        if self.suspended_panel.is_some_and(|saved| {
            matches!(saved.continuation, PanelContinuation::Product(_) | PanelContinuation::Starport)
        }) {
            self.restore_loaded_marker();
        }
        self.prepare_loaded_panel_reveal(assets, control)
    }

    /// Prepare the loaded panel reveal.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    ///
    /// Returns whether the loaded panel reveal test or action succeeded.
    pub fn prepare_loaded_panel_reveal(
        &mut self, assets: &GameAssets, control: &mut super::super::control::Control,
    ) -> bool {
        let Some(saved) = self.suspended_panel else { return false };
        if !matches!(saved.continuation, PanelContinuation::Product(_) | PanelContinuation::Starport) {
            return false;
        }
        self.world.map.restore_common_frigate_graphics();
        if let Some(ship) = self.world.starport.frigate {
            if let Some(sprite) = self.world.unit(ship).map(|unit| unit.sprite) {
                if saved.continuation == PanelContinuation::Starport {
                    self.world.map.select_frigate_graphic(ship, sprite.image);
                } else {
                    self.world.refresh_panel_indicator(assets, saved.producer);
                }
            } // coverage-exclude: Assigning the active frigate records its allocated actor, and retiring the actor clears that identity.
        }
        let clear = matches!(saved.continuation, PanelContinuation::Product(0 | 1 | 14))
            && self.world.building(saved.producer).is_some_and(|b| b.kind.id() == 8);
        if clear {
            control.set_production_gate(false);
        }
        clear
    }

    /// After the mission reveal, run the saved ordinary return (the market
    /// already committed its action inside the window) and selected gate.
    /// The host then refreshes the HUD/cursor before resuming FIELD.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn restore_panel_input(
        &mut self, assets: &GameAssets, control: &mut super::super::control::Control,
    ) -> Result<bool, LiveError> {
        use super::super::control::InputResult;
        let Some(saved) = self.suspended_panel else { return Ok(false); };
        if control.panel.is_some() || self.frame.is_some() {
            return Err(LiveError::InvalidPosition);
        }
        let mut next = self.clone();
        let mut next_control = *control;
        match saved.continuation {
            PanelContinuation::Product(choice) => {
                next_control.panel = Some(saved.producer);
                let result = next_control.apply_restored_product(
                    assets, &mut next.world, &mut next.random, choice, saved.viewport,
                )?;
                if next_control.panel.is_some() || result == InputResult::Unavailable {
                    return Err(LiveError::InvalidPosition);
                }
            }
            PanelContinuation::Starport => {
                next_control.observe_idle_gameplay(assets, &mut next.world);
                next_control.clear_secondary_hud = true;
            }
            PanelContinuation::Restored => return Ok(false),
            PanelContinuation::OpeningStarport | PanelContinuation::Selecting => {
                return Err(LiveError::InvalidPosition);
            }
        }
        next_control.refresh_production_gate(assets, &next.world);
        next.collect_sound(assets);
        next.suspended_panel.as_mut().unwrap().continuation = PanelContinuation::Restored;
        *self = next;
        *control = next_control;
        Ok(true)
    }

    /// Consume the same input pass once, without another controller poll,
    /// display observation, elapsed-clock or music prefix.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the resume panel pass.
    pub fn resume_panel_pass(&mut self, assets: &GameAssets) -> Progress {
        let Some(saved) = self.suspended_panel.filter(|p| p.continuation == PanelContinuation::Restored) else {
            return Progress::Waiting;
        };
        self.suspended_panel = None;
        self.frame = Some(self.start_frame(saved.tick, saved.viewport, saved.elapsed, false));
        self.advance(assets, saved.tick, saved.viewport)
    }

    /// Display the tick.
    ///
    /// Returns the tick.
    pub fn display_tick(&self) -> u32 {
        self.display_tick
    }

    /// The session display clock survives the cold mission's local reset.
    /// Timed menus read it even while gameplay and credit clocks are frozen.
    ///
    /// Returns the session display tick.
    pub fn session_display_tick(&self) -> u32 {
        self.session_display_tick
    }

    /// Observe the startup display.
    pub fn observe_startup_display(&mut self) {
        self.advance_display_clock(1);
    }

    /// Advance the display clock.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(super) fn advance_display_clock(&mut self, elapsed: u32) {
        self.display_tick = self.display_tick.wrapping_add(elapsed);
        self.session_display_tick = self.session_display_tick.wrapping_add(elapsed);
    }

    /// Return the loading.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the loading.
    pub fn return_loading(&self, assets: &GameAssets) -> crate::presentation::palette::MissionReturnLoading {
        use super::super::map::MissionSprite;
        let refresh_frigate = self.suspended_panel.is_none_or(|panel| {
            panel.continuation == PanelContinuation::Starport
        }) && self.world.starport.frigate.is_some_and(|ship| {
            self.world.map.sprite_publication(MissionSprite::Body(ship)).is_some()
        });
        crate::presentation::palette::MissionReturnLoading::new(
            assets, refresh_frigate, self.suspended_panel.is_none(),
        )
    }

    /// Restore the loaded marker.
    pub(crate) fn restore_loaded_marker(&mut self) {
        self.world.map.restore_terrain_marker_graphic();
    }

    /// The product/market fade waits consume display interrupts, not
    /// gameplay observations or modal input/idle RNG. Their elapsed time
    /// is charged to the source music countdown without selecting music.
    pub fn panel_transition_tick(&mut self) {
        self.result_sound_tick();
        if let Some(audio) = self.audio.as_mut() {
            audio.music_deadline = audio.music_deadline.wrapping_sub(1);
        }
    }

    /// Palette waits can run the retained gameplay callback while the
    /// main loop is still suspended, without dispatching input or actors.
    pub(crate) fn modal_gameplay_display_tick(&mut self) {
        self.panel_transition_tick();
        if !self.first_callback_pending() {
            self.observe_gameplay_display(1);
        }
    }

    /// The campaign caller can retain the old callback during black
    /// waits, outside the mission's music loop.
    pub(crate) fn retained_gameplay_display_tick(&mut self) {
        self.result_sound_tick();
        if !self.first_callback_pending() {
            self.observe_gameplay_display(1);
        }
    }

    /// Project the mission reveal.
    ///
    /// - `project` The callback that projects the updated world into display state.
    pub fn project_mission_reveal(&mut self, project: impl FnOnce(&mut World, u32, u32)) {
        if !self.first_callback_pending() {
            project(&mut self.world, self.credit.glyphs(), self.display_tick);
        }
    }

    /// The initialized menu observes its first display wait while still
    /// black. Its palette and opening cue become visible after the wait.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(crate) fn panel_entry_tick(&mut self, assets: &GameAssets) {
        self.panel_transition_tick();
        if let Some(audio) = self.audio.as_mut() {
            audio.cue(&assets.audio.maps, crate::audio::dispatch::Cue::Direct(44));
        }
    }

    /// One ordinary product-window observation. The gameplay phase and
    /// deadlines are frozen; source idle draws and music use the same RNG.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    /// - `modal` The modal to update.
    /// - `held` The controller buttons currently held.
    /// - `pointer` The pointer, if supplied.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns the resulting `InputResult`, or a live-world error if the action cannot be resolved.
    pub fn advance_product_panel(
        &mut self,
        assets: &GameAssets,
        control: &mut super::super::control::Control,
        modal: &mut super::super::control::product::ProductModal,
        held: u8,
        pointer: Option<usize>,
        viewport: Viewport,
    ) -> Result<super::super::control::InputResult, LiveError> {
        use super::super::control::{product::Action, Input, InputResult};
        use crate::{audio::dispatch::Cue, catalog::panel::PowerIndicator};
        if self.frame.is_some() || self.result != MissionOutcome::Running {
            return Ok(InputResult::Unavailable);
        }
        let Some(id) = control.panel else {
            return Ok(InputResult::Unavailable);
        };
        let grid = self.world.ordinary_product_grid(assets, id);
        if grid.is_empty() || modal.selection >= grid.len() {
            return Ok(InputResult::Unavailable);
        }
        let positions = assets.live.product_positions();
        let mut next = modal.clone();
        next.clock = self.session_display_tick();
        let mut rng = self.random;
        let mut audio = self.audio.clone();
        let mut credit = self.credit;
        let mut warning = self.world.credit_warning;
        let owner = self.world.mission.house;
        let balance = self.world.houses[owner.id()].credits.max(0) as u32;
        let mut music_ok = true;
        let mut rejected = false;
        if let Some(slot) = pointer {
            next.pointer_select(slot, &positions, &grid);
        }
        let observation = next.step_with(held, &grid, &positions, &mut rng, |rng, event| {
            if !event.settled {
                return;
            }
            if let Action::Confirm(choice) = event.action {
                rejected = !self.world.product_accepts(assets, id, choice);
            }
            if let Some(a) = audio.as_mut() {
                if rejected {
                    // The source refusal precedes the music/credit/idle
                    // children and their display interrupt.
                    a.cue(&assets.audio.maps, Cue::Effect(47));
                }
                if event.moved {
                    a.cue(&assets.audio.maps, Cue::Direct(25));
                }
                music_ok = a.mission_prefix(&assets.audio.maps, rng, 0);
            }
            // Mode zero uses credit time, which is frozen during the modal.
            if let Some(change) = credit.advance_with_warning(self.credit_tick(), balance,
                self.credit_elapsed, &mut warning) {
                if let (Some(a), Some(sound)) = (audio.as_mut(), change.sound) {
                    a.cue(&assets.audio.maps, Cue::Effect(sound));
                }
            }
        });
        if !music_ok {
            return Err(LiveError::InvalidPosition);
        }
        let detail = self
            .world
            .product_detail(assets, id, grid[next.selection])
            .ok_or(LiveError::InvalidPosition)?;
        match detail.power {
            PowerIndicator::Hidden => next.power = None,
            PowerIndicator::Shape(shape) => next.power = Some(shape),
            PowerIndicator::Retain => {}
        }
        if let Some(a) = audio.as_mut() {
            a.interrupt();
            a.music_deadline = a.music_deadline.wrapping_sub(1);
        }
        self.random = rng;
        self.audio = audio;
        self.credit = credit;
        self.world.credit_warning = warning;
        self.advance_display_clock(1);
        *modal = next;
        match observation.action {
            Action::Confirm(_) if rejected => Ok(InputResult::Rejected),
            Action::Confirm(choice) => {
                if let Some(saved) = self.suspended_panel.as_mut() {
                    if saved.producer != id || saved.continuation != PanelContinuation::Selecting {
                        return Err(LiveError::InvalidPosition);
                    }
                    saved.continuation = PanelContinuation::Product(choice);
                    control.panel = None;
                    if let Some(audio) = self.audio.as_mut() {
                        audio.cue(&assets.audio.maps, Cue::Effect(38));
                    }
                    Ok(InputResult::Changed)
                } else {
                    self.apply_input(assets, control, Input::Product(choice), viewport)
                }
            }
            Action::None => Ok(InputResult::Panel),
        }
    }

    /// Starport uses the same source controller, cursor waits and display
    /// boundary as an ordinary panel. Purchase commits before the final idle
    /// child; the shared RNG and credits remain transactional.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `control` The player's selection and input state.
    /// - `modal` The modal to update.
    /// - `held` The controller buttons currently held.
    /// - `pointer` The pointer, if supplied.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns the resulting `InputResult`, or a live-world error if the action cannot be resolved.
    pub fn advance_starport_panel(
        &mut self, assets: &GameAssets, control: &mut super::super::control::Control,
        modal: &mut super::super::control::product::ProductModal, held: u8,
        pointer: Option<usize>, viewport: Viewport,
    ) -> Result<super::super::control::InputResult, LiveError> {
        use super::super::control::{product::Action, Input, InputResult};
        use crate::audio::dispatch::Cue;
        if self.frame.is_some() || self.result != MissionOutcome::Running
            || self.suspended_panel.is_some_and(|p| p.continuation == PanelContinuation::OpeningStarport)
        {
            return Ok(InputResult::Unavailable);
        }
        let Some(id) = control.panel else { return Ok(InputResult::Unavailable); };
        if !self.world.building(id).is_some_and(|b| b.kind.id() == 11) {
            return Ok(InputResult::Unavailable);
        }
        let grid = self.world.starport_grid(assets, id);
        if grid.is_empty() || modal.selection >= grid.len() { return Ok(InputResult::Unavailable); }
        let positions = assets.live.modal_positions(true);
        let mut next = self.clone();
        let mut next_control = *control;
        let mut state = modal.clone();
        state.clock = next.session_display_tick();
        let mut animation = next.world.starport.animation;
        let mut random = next.random;
        let mut result = Ok(InputResult::Panel);
        let mut purchased = false;
        if let Some(slot) = pointer { state.pointer_select(slot, &positions, &grid); }
        state.step_market_with(held, &grid, &positions, &mut random, &mut animation, |rng, event| {
            if event.settled {
                if let Action::Confirm(choice) = event.action {
                    next.random = *rng;
                    result = next.apply_input_before_sound(
                        assets, &mut next_control, Input::Product(choice), viewport, false,
                    );
                    *rng = next.random;
                    if result.is_err() { return; }
                    if result == Ok(InputResult::Rejected) {
                        next.collect_sound(assets);
                    }
                    purchased = result == Ok(InputResult::Changed) && (0..27).contains(&choice);
                }
                if let Some(audio) = next.audio.as_mut() {
                    if event.moved { audio.cue(&assets.audio.maps, Cue::Direct(25)); }
                    if !audio.mission_prefix(&assets.audio.maps, rng, 0) {
                        result = Err(LiveError::InvalidPosition);
                        return;
                    }
                }
                let owner = next.world.mission.house;
                let balance = next.world.houses[owner.id()].credits.max(0) as u32;
                if let Some(change) = next.credit.advance_with_warning(next.credit_tick(), balance,
                    next.credit_elapsed, &mut next.world.credit_warning) {
                    if let (Some(audio), Some(sound)) = (next.audio.as_mut(), change.sound) {
                        audio.cue(&assets.audio.maps, Cue::Effect(sound));
                    }
                }
            }
            if let Some(audio) = next.audio.as_mut() {
                audio.interrupt();
                audio.music_deadline = audio.music_deadline.wrapping_sub(1);
            }
        });
        let result = result?;
        if next_control.panel.is_none() {
            if let Some(saved) = next.suspended_panel.as_mut() {
                if saved.producer != id || saved.continuation != PanelContinuation::Selecting {
                    return Err(LiveError::InvalidPosition);
                }
                saved.continuation = PanelContinuation::Starport;
            }
        }
        // Accepted selections issue the close cue after the final modal
        // observation. In particular its deferred sound must wait for
        // the first fade interrupt, rather than the menu's last interrupt.
        next.collect_sound(assets);
        next.world.starport.animation = animation;
        next.random = random;
        next.advance_display_clock(1);
        state.market_purchase_returned = purchased;
        *self = next;
        *control = next_control;
        *modal = state;
        Ok(result)
    }

    /// The modal screen pauses mission deadlines but shares the original RNG.
    ///
    /// - `control` The player's selection and input state.
    pub fn idle_starport(&mut self, control: &super::super::control::Control) {
        if self.frame.is_none()
            && control
                .panel
                .is_some_and(|id| self.world.building(id).is_some_and(|b| b.kind.id() == 11))
        {
            self.world.starport.animation.idle(&mut self.random);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::House,
        presentation::live::Camera,
        test_fixtures,
        world::control::{product::ProductModal, Control, Input, InputResult},
    };

    mod boundaries;

    #[test]
    fn product_panel_rejects_disabled_cards_and_requires_confirmation_before_restoring_input() {
        let assets = test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let site = crate::mission::Cell { x: 27, y: 24 };
        let yard = world.map.at(site).building.unwrap();
        let viewport = Camera::new(&world).viewport();
        let mut sim = MissionSimulation::new(world, GameRandom::new([71, 111, 191]), 0, u64::MAX);
        sim.enable_sound(crate::audio::dispatch::Preferences::default());
        let mut control = Control::default();
        let positions = assets.live.product_positions();
        let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
        assert_eq!(
            sim.advance_product_panel(&assets, &mut control, &mut modal, 0, None, viewport),
            Ok(InputResult::Unavailable)
        );
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(site), viewport),
            Ok(InputResult::Changed)
        );
        assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
        assert_eq!(
            sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(site), viewport, true),
            Ok(InputResult::Panel)
        );
        let saved = sim.suspended_panel.unwrap();
        let original_modal = modal.clone();
        assert_eq!(sim.suspend_panel_pass(&control, 1, viewport), Err(LiveError::InvalidPosition));
        assert_eq!(
            sim.advance_starport_panel(&assets, &mut control, &mut modal, 0, None, viewport),
            Ok(InputResult::Unavailable)
        );
        let after = sim.suspended_panel.unwrap();
        assert_eq!((after.producer, after.tick, after.continuation), (saved.producer, saved.tick, saved.continuation));
        assert_eq!(modal, original_modal);
        assert!(!sim.prepare_loaded_panel_reveal(&assets, &mut control));
        let grid = sim.world.ordinary_product_grid(&assets, yard);
        let disabled = grid.iter().position(|&choice| choice == -4).unwrap();
        assert_eq!(
            sim.advance_product_panel(&assets, &mut control, &mut modal, 64, Some(disabled), viewport),
            Ok(InputResult::Rejected)
        );
        assert_eq!(control.panel, Some(yard));
        assert!(sim.world.building(yard).unwrap().construction.production.is_none());
        assert_eq!(sim.tick(), 0);

        let mut returned_early = control;
        returned_early.panel = None;
        assert_eq!(
            sim.restore_panel_input(&assets, &mut returned_early),
            Err(LiveError::InvalidPosition)
        );
        assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
        assert_eq!(sim.suspended_panel.unwrap().continuation, PanelContinuation::Selecting);
    }

    #[test]
    fn unfunded_starport_confirmation_keeps_the_panel_open_until_the_exit_card() {
        use crate::audio::{Delivery, dispatch::Command};
        use crate::battlefield::sprites::FieldImage;
        use crate::mission::{
            BuildingKind, Cell, FieldKind, HealthRatio, Setup, StructureMode, StructureSpawn,
        };

        let mut assets = test_fixtures::mission_return_assets();
        let debit_sound = 57;
        assets.audio.maps.events[53] = Some(debit_sound);
        assets.audio.maps.delivery[usize::from(debit_sound)] = Delivery::Direct;
        let house = House::Atreides;
        let site = Cell { x: 29, y: 30 };
        let kind = FieldKind::from_id(9).unwrap();
        let mission = test_fixtures::mission(
            house,
            5,
            vec![
                Setup::Map(1),
                Setup::Structure(StructureSpawn {
                    owner: house,
                    kind: BuildingKind::from_id(11).unwrap(),
                    cell: site,
                    mode: StructureMode::FindOrCreate {
                        scenario_id: 47,
                        declared_health: HealthRatio::from_raw(256),
                    },
                }),
                Setup::StarportStock { kind, quantity: Some(4) },
            ],
        );
        let mut world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let port = world.map.at(site).building.unwrap();
        let viewport = Camera::new(&world).viewport();
        let mut random = GameRandom::new([71, 112, 191]);
        let ship = world
            .spawn_transport(
                &assets,
                house,
                FieldKind::from_id(26).unwrap(),
                Some(crate::world::traversal::Target::Building(port)),
                viewport,
                &mut random,
            )
            .unwrap()
            .unwrap();
        let FieldImage::Frigate { variant, .. } = world.unit(ship).unwrap().sprite.image else {
            panic!("expected an active frigate graphic"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        assert_ne!(variant, 3);
        let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
        sim.world.houses[house.id()].credits = 0;
        sim.enable_sound(crate::audio::dispatch::Preferences::default());
        let mut control = Control::default();
        let positions = assets.live.modal_positions(true);
        let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
        assert_eq!(
            sim.advance_starport_panel(&assets, &mut control, &mut modal, 0, None, viewport),
            Ok(InputResult::Unavailable)
        );
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(site), viewport),
            Ok(InputResult::Changed)
        );
        assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
        assert_eq!(
            sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(site), viewport, true),
            Ok(InputResult::Panel)
        );
        assert_eq!(
            sim.advance_starport_panel(&assets, &mut control, &mut modal, 0, None, viewport),
            Ok(InputResult::Unavailable)
        );
        sim.prepare_panel_entry(&assets).unwrap();
        let mut expected_animation = sim.world.starport.animation;
        let mut expected_random = sim.random();
        expected_animation.idle(&mut expected_random);
        sim.idle_starport(&control);
        assert_eq!(sim.world.starport.animation, expected_animation);
        assert_eq!(sim.random(), expected_random);
        let stock = sim.world.starport.row(kind.id()).unwrap().stock;
        let grid = sim.world.starport_grid(&assets, port);
        let slot = grid.iter().position(|&item| item == kind.id() as i16).unwrap();
        let mut out_of_range = modal.clone();
        out_of_range.selection = grid.len();
        assert_eq!(
            sim.advance_starport_panel(
                &assets, &mut control, &mut out_of_range, 0, None, viewport,
            ),
            Ok(InputResult::Unavailable)
        );
        sim.credit = CreditCounter::new(96);
        sim.take_sound_commands();
        assert_eq!(
            sim.advance_starport_panel(&assets, &mut control, &mut modal, 64, Some(slot), viewport),
            Ok(InputResult::Rejected)
        );
        assert_eq!(control.panel, Some(port));
        assert_eq!(sim.world.starport.row(kind.id()).unwrap().stock, stock);
        assert_eq!(sim.world.houses[house.id()].credits, 0);
        assert_eq!(sim.credit().displayed, 93);
        assert!(sim.take_sound_commands().contains(&Command::Start(debit_sound)));
        assert_eq!(sim.tick(), 0);

        let mut funded = sim.clone();
        funded.world.houses[house.id()].credits = 2400;
        funded.random = GameRandom::new([0x55; 3]);
        let audio = funded.audio.as_mut().unwrap();
        assert!(audio.music(&assets.audio.maps, 8, &mut funded.random));
        audio.music_deadline = u16::MAX;
        let before = funded.random();
        let display = funded.display_tick();
        let mut purchase = ProductModal::new(funded.session_display_tick(), 0, positions[0]);
        let mut market = control;
        assert_eq!(
            funded.advance_starport_panel(
                &assets,
                &mut market,
                &mut purchase,
                64,
                Some(slot),
                viewport
            ),
            Err(LiveError::InvalidPosition)
        );
        assert_eq!(market.panel, Some(port));
        assert_eq!(purchase.selection, 0);
        assert_eq!(funded.world.starport.row(kind.id()).unwrap().stock, stock);
        assert_eq!(funded.world.houses[house.id()].credits, 2400);
        assert_eq!(funded.display_tick(), display);
        assert_eq!(funded.random(), before);

        boundaries::reject_stale_starport_producer(&assets, &sim, &control, viewport);

        let mut exit = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
        assert_eq!(
            sim.advance_starport_panel(&assets, &mut control, &mut exit, 64, Some(0), viewport),
            Ok(InputResult::Changed)
        );
        assert!(control.panel.is_none());
        sim.world.map.restore_common_frigate_graphics();
        assert_eq!(sim.world.map.frigate_variant(), Some(3));
        assert_eq!(
            sim.return_loading(&assets),
            crate::presentation::palette::MissionReturnLoading::new(&assets, true, false)
        );
        assert!(!sim.prepare_panel_reveal(&assets, &mut control));
        assert_eq!(sim.world.map.frigate_variant(), Some(variant));
        assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(true));
        assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(false));
        assert!(matches!(sim.resume_panel_pass(&assets), Progress::Completed(_)));
        assert_eq!(sim.tick(), 1);
    }

    #[test]
    fn observed_yard_panel_commits_the_product_only_after_the_reveal() {
        let mut assets = test_fixtures::mission_return_assets();
        let house = House::Atreides;
        let world = World::from_assets(&assets, house, 5).unwrap();
        let yard = world
            .buildings()
            .iter()
            .find(|b| b.owner == house && b.kind.id() == 8)
            .unwrap();
        let (id, cell) = (yard.id, yard.origin);
        let viewport = Camera::new(&world).viewport();
        let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
        let mut control = Control::default();
        assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(false));
        assert_eq!(
            sim.suspend_panel_pass(&control, 1, viewport),
            Err(LiveError::InvalidPosition)
        );
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
            Ok(InputResult::Changed)
        );
        assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
        assert_eq!(
            sim.apply_input_with_panel_wait(&assets, &mut control, Input::A(cell), viewport, true),
            Ok(InputResult::Panel)
        );
        assert_eq!(
            sim.restore_panel_input(&assets, &mut control),
            Err(LiveError::InvalidPosition)
        );
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::B, viewport),
            Ok(InputResult::Unavailable)
        );
        assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);

        let grid = sim.world().ordinary_product_grid(&assets, id);
        let slot = grid.iter().position(|&choice| choice == 0).unwrap();
        let positions = assets.live.product_positions();
        let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
        assert_eq!(
            sim.advance_product_panel(&assets, &mut control, &mut modal, 64, Some(slot), viewport),
            Ok(InputResult::Changed)
        );
        assert!(control.panel.is_none());
        assert!(sim
            .world()
            .building(id)
            .unwrap()
            .construction
            .production
            .is_none());
        assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
        assert!(sim.prepare_panel_reveal(&assets, &mut control));
        assert_eq!(control.production_gate, Some(false));
        let houses = assets.catalog.buildings[0].stats.house_mask;
        assets.catalog.buildings[0].stats.house_mask = 0;
        let before = sim.random();
        assert_eq!(
            sim.restore_panel_input(&assets, &mut control),
            Err(LiveError::InvalidPosition)
        );
        assert!(control.panel.is_none());
        assert_eq!(sim.random(), before);
        assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
        assets.catalog.buildings[0].stats.house_mask = houses;
        assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(true));
        assert_eq!(sim.restore_panel_input(&assets, &mut control), Ok(false));
        assert!(sim
            .world()
            .building(id)
            .unwrap()
            .construction
            .production
            .is_some());
        assert_eq!(sim.tick(), 0);
        assert!(matches!(
            sim.resume_panel_pass(&assets),
            Progress::Completed(_)
        ));
        assert_eq!(sim.tick(), 1);
        assert_eq!(sim.resume_panel_pass(&assets), Progress::Waiting);
    }

    #[test]
    fn yard_menu_can_start_and_cancel_repair_and_preserve_an_active_upgrade() {
        use crate::mission::{BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn};

        let mut assets = test_fixtures::assets();
        let house = House::Atreides;
        assets.world_rules.buildings[8].upgrade_levels = [1, 2, 0];
        for building in &mut assets.catalog.buildings {
            if !matches!(building.stats.id, 0 | 8 | 9 | 18) {
                building.stats.minimum_technology = 20;
            }
        }
        let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: house,
            kind: BuildingKind::from_id(18).unwrap(),
            cell: Cell { x: 35, y: 35 },
            mode: StructureMode::FindOrCreate {
                scenario_id: 18,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
        let mut world = World::initialize(
            mission, &assets.catalog, &assets.battlefield, &assets.world_rules, &assets.programs,
        ).unwrap();
        let yard = world.buildings().iter().find(|b| b.owner == house && b.kind.id() == 8).unwrap();
        let (id, cell) = (yard.id, yard.origin);
        assert_ne!(world.houses[house.id()].technology & (1 << 18), 0);
        world.buildings[id.0].health = assets.catalog.buildings[8].stats.max_health - 13;
        let viewport = Camera::new(&world).viewport();
        let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
        let mut control = Control::default();
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
            Ok(InputResult::Changed)
        );
        for (choice, repairing, upgrading) in [
            (-2, true, false),
            (-3, false, false),
            (19, false, true),
            (19, false, true),
            (-3, false, false),
        ] {
            assert_eq!(
                sim.apply_input(&assets, &mut control, Input::A(cell), viewport),
                Ok(InputResult::Panel)
            );
            if choice == 19 {
                let grid = sim.world().ordinary_product_grid(&assets, id);
                let slot = grid.iter().position(|&item| item == choice).unwrap();
                let positions = assets.live.product_positions();
                let mut modal = ProductModal::new(sim.session_display_tick(), 0, positions[0]);
                modal.power = Some(5);
                assert_eq!(
                    sim.advance_product_panel(&assets, &mut control, &mut modal, 64, Some(slot), viewport),
                    Ok(InputResult::Changed)
                );
                assert_eq!(modal.power, Some(5));
            } else {
                assert_eq!(
                    sim.apply_input(&assets, &mut control, Input::Product(choice), viewport),
                    Ok(InputResult::Changed),
                    "yard menu choice {choice}" // coverage-exclude: This diagnostic runs only when the test fails.
                );
            }
            assert!(control.panel.is_none());
            let state = &sim.world().building(id).unwrap().construction;
            assert_eq!(state.repairing, repairing);
            assert_eq!(state.upgrade.map(|order| (order.prior_choice, order.remaining)), upgrading.then_some((16, 100)));
        }
        assert_eq!(sim.tick(), 0);
    }
}
