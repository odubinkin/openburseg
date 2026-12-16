//! Mission frame input, production panels, simulation, and presentation.

use super::*;
use pointer::battlefield_cursor_visible;

impl Host {
    /// Observe battlefield input, advance the simulation, and publish the rendered frame.
    ///
    /// - `frame_time` The wall-clock duration of this host frame in seconds.
    /// - `view` The logical game view and its projection into the host window.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the instruction for the next phase or for leaving the frame loop.
    pub(super) async fn step_gameplay(
        &mut self,
        frame_time: f32,
        view: FrameView,
        held: u8,
    ) -> FrameFlow {
        let mut texture_current = std::mem::take(&mut self.battlefield_texture_current);
        let FrameView {
            left,
            top,
            scale,
            mouse,
            mouse_inside: inside,
            ..
        } = view;
        // Source modal transitions suspend all normal input, simulation,
        // credit and idle RNG work while still observing display interrupts.
        let mut switch_ready = false;
        let mut transition_only = false;
        let mut published_panel_entry = false;
        if let Some(load) = self.return_loading.as_mut() {
            self.fade_clock.add_frame(frame_time);
            while self.fade_clock.take_tick() {
                if load.mission_assets_starting() {
                    if self
                        .simulation
                        .prepare_loaded_panel_reveal(&self.assets, &mut self.control)
                    {
                        self.sprite_frames.hide_panel_restriction();
                    }
                    if self
                        .shown_panel
                        .and_then(|id| self.simulation.world().building(id))
                        .is_some_and(|building| building.kind.id() == 11)
                    {
                        self.sprite_frames.refresh_cursor(
                            &self.assets,
                            self.simulation.world(),
                            self.camera,
                            &self.control,
                            &self.navigation,
                        );
                    }
                }
                if self.sprite_frames.observe_return_loading(
                    load,
                    &self.assets,
                    &mut self.simulation,
                    &self.control,
                    &mut self.camera,
                    &mut self.navigation,
                    Some([
                        gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D]),
                        gameplay_directions([
                            KeyCode::Up,
                            KeyCode::Down,
                            KeyCode::Left,
                            KeyCode::Right,
                        ]),
                    ]),
                ) {
                    switch_ready = true;
                    break;
                }
            }
            for command in self.simulation.take_sound_commands() { // coverage-exclude-start: The closing fade interrupts and drains audio before loading starts. Loading only advances display interrupts and never queues a cue.
                self.audio.accept(command);
            }
            // coverage-exclude-end
            if !switch_ready {
                clear_background(BLACK);
                view.finish_frame(false).await;
                return FrameFlow::Next;
            }
            self.return_loading = None;
            self.modal_projection = None;
            self.fade_clock.clear();
            transition_only = true;
        }
        if let Some(fade) = self.panel_fade.as_mut() {
            self.fade_clock.add_frame(frame_time);
            let mut finished = false;
            let mut outgoing_updated = false;
            let entering = fade.direction() == FadeDirection::Black && self.control.panel.is_some();
            while self.fade_clock.take_tick() {
                if entering && fade.finished() {
                    if self
                        .sprite_frames
                        .observe_panel_clear_wait(&self.assets, &mut self.simulation)
                    {
                        continue;
                    }
                    if self.panel_opening_waits != 0 {
                        self.simulation.panel_transition_tick();
                        self.panel_opening_waits -= 1;
                        continue;
                    }
                    if let Err(e) = self.simulation.prepare_panel_entry(&self.assets) {
                        // coverage-exclude-start: The validated Starport cannot change during the suspended actor pass, and stock slots are indexed by the FIELD kind count.
                        eprintln!("OpenBurseg panel initialization: {e}");
                        return FrameFlow::Abort;
                        // coverage-exclude-end
                    }
                }
                let outgoing_gameplay = entering && !fade.finished();
                finished =
                    fade.observe_panel_transition(&self.assets, &mut self.simulation, entering);
                if outgoing_gameplay || fade.direction() == FadeDirection::Reveal {
                    self.sprite_frames.project_panel_reveal(
                        &self.assets,
                        &mut self.simulation,
                        &self.control,
                        &mut self.camera,
                        &mut self.navigation,
                        [
                            gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D]),
                            gameplay_directions([
                                KeyCode::Up,
                                KeyCode::Down,
                                KeyCode::Left,
                                KeyCode::Right,
                            ]),
                        ],
                    );
                    outgoing_updated |= outgoing_gameplay;
                }
                if finished {
                    break;
                }
            }
            if outgoing_updated && !finished {
                match self.sprite_frames.raster(&self.assets) {
                    Ok(raster) => fade.replace_frame(raster),
                    Err(e) => {
                        eprintln!("OpenBurseg outgoing panel fade: {e}");
                        return FrameFlow::Stop;
                    }
                }
            }
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            if !finished {
                let raster = if fade.direction() == FadeDirection::Reveal {
                    match self.sprite_frames.raster(&self.assets) {
                        Ok(raster) => raster,
                        Err(e) => {
                            eprintln!("OpenBurseg reveal: {e}");
                            return FrameFlow::Stop;
                        }
                    }
                } else {
                    fade.raster()
                };
                let battlefield = fade.direction() == FadeDirection::Reveal
                    || (entering && !fade.finished());
                present_live(&self.texture, &raster, left, top, scale);
                view.finish_frame(
                    battlefield && battlefield_cursor_visible(&self.assets, &self.sprite_frames),
                )
                .await;
                return FrameFlow::Next;
            }
            switch_ready = fade.direction() == FadeDirection::Black;
            transition_only = true;
            self.panel_fade = None;
            self.fade_clock.clear();
            self.clock.clear();
            self.panel_clock.clear();
            self.gameplay_edges = 0;
            self.pending_mouse = None;
            self.ordinary_edges = 0;
            self.ordinary_pointer = None;
            self.ordinary_mouse = mouse;
            self.navigation.reset_buttons(gameplay_actions(false));
            if switch_ready && self.control.panel.is_none() {
                self.return_loading = Some(self.simulation.return_loading(&self.assets));
                clear_background(BLACK);
                view.finish_frame(false).await;
                return FrameFlow::Next;
            }
            if !switch_ready {
                // The reveal is finished. Ordinary product effects belong
                // to the returned caller, not the outgoing menu raster.
                match self
                    .simulation
                    .restore_panel_input(&self.assets, &mut self.control)
                {
                    Ok(true) => {
                        self.halted |= finish_input_pass(
                            &self.assets,
                            &mut self.simulation,
                            &mut self.control,
                            &mut self.sprite_frames,
                            self.camera,
                            &mut self.navigation,
                            &mut self.tick,
                            true,
                        );
                    }
                    Ok(false) => {} // coverage-exclude: The first reveal completes before any earlier restore can consume or mark its saved input pass.
                    Err(e) => {
                        eprintln!("OpenBurseg panel restoration: {e}");
                        self.halted = true;
                    }
                }
            }
        }
        if !transition_only {
            let left_click = inside && is_mouse_button_pressed(MouseButton::Left);
            let right_click = inside && is_mouse_button_pressed(MouseButton::Right);
            if self.control.panel.is_none() {
                self.navigation.mouse(mouse, left_click || right_click);
            }
            self.control.reconcile(self.simulation.world());
            if is_key_pressed(KeyCode::Escape) && self.halted && self.control.panel.is_none() {
                return FrameFlow::Stop;
            }
            if self.control.panel.is_some() && !self.panel_was_open {
                self.selection = 0;
                self.panel_clock.clear();
                self.ordinary_edges = 0;
                self.ordinary_pointer = None;
                self.ordinary_mouse = mouse;
            }
            if self.control.panel.is_none() && self.modal_projection.take().is_some() {
                self.sprite_frames.resume_after_panel();
            }
            if self.panel_was_open && self.control.panel.is_none() {
                self.navigation.reset_buttons(gameplay_actions(false));
                self.gameplay_edges = 0;
                self.pending_mouse = None;
            }
            self.panel_was_open = self.control.panel.is_some();

            if let Some(id) = self.control.panel {
                let grid = self
                    .assets
                    .live
                    .product_grid(&self.assets, self.simulation.world(), id);
                let starport = self
                    .simulation
                    .world()
                    .building(id)
                    .is_some_and(|b| b.kind.id() == 11);
                if !grid.is_empty() {
                    let positions = self.assets.live.modal_positions(starport);
                    let modal = self.ordinary_panel.get_or_insert_with(|| {
                        ProductModal::new(
                            self.simulation.session_display_tick(),
                            modal_buttons(false, inside),
                            positions[0],
                        )
                    });
                    if self
                        .modal_projection
                        .as_ref()
                        .is_none_or(|p| p.producer() != id)
                    {
                        match live::ModalProjection::from_mission_frame(
                            &self.assets,
                            self.simulation.world(),
                            id,
                            &self.sprite_frames,
                        ) {
                            Ok(mut state) => {
                                if let Err(e) = state.observe(
                                    &self.assets,
                                    self.simulation.world(),
                                    modal.selection,
                                    self.simulation.credit().glyphs(),
                                    modal,
                                    self.simulation.display_tick(),
                                ) {
                                    eprintln!("OpenBurseg modal projection: {e}");
                                    self.halted = true;
                                }
                                self.modal_projection = Some(state);
                            }
                            Err(e) => {
                                eprintln!("OpenBurseg modal projection: {e}");
                                self.halted = true;
                            }
                        }
                    }
                    let hit = mouse.and_then(|(x, y)| {
                        self.assets.live.panel_hit_kind(x, y, grid.len(), starport)
                    });
                    // The native absolute pointer is an explicit adapter, not a
                    // manufactured controller direction. A stationary pointer
                    // must not undo keyboard navigation.
                    if !modal.moving() && (mouse != self.ordinary_mouse || left_click) {
                        self.ordinary_pointer = hit;
                    }
                    self.ordinary_mouse = mouse;
                    if (!self.panel_palette_pending || self.halted)
                        && !modal.moving()
                        && (is_key_pressed(KeyCode::Escape)
                            || right_click)
                    {
                        // Desktop exit shortcut; source controllers confirm
                        // the exit card instead.
                        if let Err(e) = self.simulation.apply_input(
                            &self.assets,
                            &mut self.control,
                            Input::B,
                            self.camera.viewport(),
                        ) {
                            eprintln!("OpenBurseg input: {e}"); // coverage-exclude: A suspended panel rejects direct input, and B closes either reconciled panel without a fallible action.
                        }
                    } else {
                        let buttons = |pressed: bool| {
                            let key = |k| {
                                if pressed {
                                    is_key_pressed(k)
                                } else {
                                    is_key_down(k)
                                }
                            };
                            let left = if pressed {
                                left_click
                            } else {
                                inside && is_mouse_button_down(MouseButton::Left)
                            };
                            (modal_buttons(pressed, inside) & 0x8f)
                                | (u8::from(
                                    key(KeyCode::Enter)
                                        || key(KeyCode::Space)
                                        || (left && hit.is_some()),
                                ) << 6)
                        };
                        self.ordinary_edges |= buttons(true);
                        self.panel_clock.add_frame(frame_time);
                        while !self.halted
                            && self.control.panel.is_some()
                            && self.panel_clock.take_tick()
                        {
                            let held = buttons(false) | std::mem::take(&mut self.ordinary_edges);
                            let pointer = self.ordinary_pointer.take();
                            let result = if starport {
                                self.simulation.advance_starport_panel(
                                    &self.assets,
                                    &mut self.control,
                                    modal,
                                    held,
                                    pointer,
                                    self.camera.viewport(),
                                )
                            } else {
                                self.simulation.advance_product_panel(
                                    &self.assets,
                                    &mut self.control,
                                    modal,
                                    held,
                                    pointer,
                                    self.camera.viewport(),
                                )
                            };
                            match result {
                                Ok(InputResult::Unavailable) => {
                                    self.halted = true;
                                    break;
                                }
                                Ok(_) => {
                                    published_panel_entry = self.panel_palette_pending;
                                    self.panel_palette_pending = false;
                                    self.sprite_frames
                                        .observe_credit_glyphs(self.simulation.credit().glyphs());
                                    self.selection = modal.selection;
                                    if self.control.panel == Some(id) {
                                        if let Some(state) = &mut self.modal_projection {
                                            if let Err(e) = state.observe(
                                                &self.assets,
                                                self.simulation.world(),
                                                self.selection,
                                                self.simulation.credit().glyphs(),
                                                modal,
                                                self.simulation.display_tick(),
                                            ) {
                                                eprintln!("OpenBurseg modal projection: {e}");
                                                self.halted = true;
                                                break;
                                            }
                                        // coverage-exclude-start: The panel loop starts only after projection initialization succeeds, and the loop never removes that projection.
                                        }
                                        // coverage-exclude-end
                                    } else {
                                        // The final menu wait publishes the
                                        // credit glyphs and, after a market
                                        // purchase, the updated stock label.
                                        match live::production_panel_frame_observed(
                                            &self.assets,
                                            self.simulation.world(),
                                            id,
                                            self.selection,
                                            self.simulation.credit().glyphs(),
                                            None,
                                            Some(modal),
                                            self.modal_projection.as_mut().map(|state| {
                                                (state, self.simulation.display_tick())
                                            }),
                                        ) {
                                            Ok((raster, palette)) => {
                                                texture_current = false;
                                                self.last_live = raster;
                                                self.last_palette = palette;
                                            }
                                            Err(e) => {
                                                eprintln!(
                                                    "OpenBurseg market return projection: {e}"
                                                );
                                                self.halted = true;
                                            }
                                        }
                                    }
                                    if published_panel_entry {
                                        break;
                                    }
                                }
                                Err(e) => {
                                    eprintln!("OpenBurseg product panel: {e}");
                                    self.halted = true;
                                    break;
                                }
                            }
                        }
                    }
                // coverage-exclude-start: A reconciled panel retains a live supported producer. The ordinary and Starport lists each start with three fixed controls.
                }
                // coverage-exclude-end
                // The original modal production screen suspends mission work.
                self.clock.clear();
            } else {
                if !self.halted && self.control.panel.is_none() {
                    let action = if left_click {
                        Some(Button::A)
                    } else if right_click {
                        Some(Button::B)
                    } else {
                        None
                    };
                    let input = self.navigation.command(
                        action,
                        self.camera,
                        &self.assets,
                        self.simulation.world(),
                        &self.control,
                    );
                    // Keep the sampled cell stable until a logical
                    // observation can consume the edge. No actor or HUD
                    // mutation occurs on a render-only host frame.
                    if let Some(input) = input {
                        self.pending_mouse = Some(input);
                    }
                }
                if !self.halted && self.control.panel.is_none() {
                    self.gameplay_edges |= gameplay_actions(true) | (modal_buttons(true, inside) & 128);
                    self.clock.add_frame(frame_time);
                    // One observed tick at a time. Never manufacture an actor
                    // return or skip a pending call to keep a picture moving.
                    while !self.halted && self.clock.take_tick() {
                        let callback_free = self.simulation.first_callback_pending();
                        if self.control.production_gate.is_none() {
                            self.control
                                .refresh_production_gate(&self.assets, self.simulation.world());
                        }
                        // Publish the prior prepared geometry and camera before
                        // this observation changes navigation or actor state.
                        self.sprite_frames.seed_battlefield(
                            &self.assets,
                            self.simulation.world(),
                            self.camera,
                            &self.control,
                            &self.navigation,
                            self.simulation.credit().glyphs(),
                            self.simulation.display_tick(),
                        );
                        let pan = gameplay_directions([
                            KeyCode::Up,
                            KeyCode::Down,
                            KeyCode::Left,
                            KeyCode::Right,
                        ]);
                        let relative = if self.pending_mouse.is_some() {
                            0
                        } else {
                            gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D])
                        };
                        let mouse_input = self.pending_mouse.take();
                        let actions = gameplay_actions(false)
                            | (held & 128)
                            | std::mem::take(&mut self.gameplay_edges);
                        let pause_requested = self.navigation.settings_requested();
                        let Some(observed_input) = self.simulation.observe_gameplay_tick(
                            &self.assets,
                            |observed_simulation| {
                                if callback_free {
                                    // The first source wait has no installed gameplay
                                    // callback. Only a neutral input pass installs it.
                                    self.gameplay_edges = 0;
                                    self.navigation.reset_buttons(gameplay_actions(false));
                                    self.navigation
                                        .take_mission_entry_input(observed_simulation)
                                } else if let Some((sx, sy)) = observed_simulation
                                    .camera_displacement((self.camera.x, self.camera.y), pan != 0)
                                {
                                    // Shake skips controller sampling. The preceding
                                    // button still uses the hover from before the shake.
                                    let input = self.navigation.observe_gameplay_input(
                                        None,
                                        None,
                                        self.camera,
                                        &self.assets,
                                        observed_simulation.world(),
                                        &self.control,
                                    );
                                    let mode = self.sprite_frames.navigation_mode(
                                        &self.assets,
                                        observed_simulation.world(),
                                        &self.control,
                                        self.camera,
                                        &self.navigation,
                                    );
                                    self.navigation.move_without_poll(
                                        &mut self.camera,
                                        mode,
                                        Some((sx, sy)),
                                    );
                                    input
                                } else {
                                    let mode = self.sprite_frames.navigation_mode(
                                        &self.assets,
                                        observed_simulation.world(),
                                        &self.control,
                                        self.camera,
                                        &self.navigation,
                                    );
                                    let observation = self.navigation.step(
                                        &mut self.camera,
                                        observed_simulation.world().map.region,
                                        mode,
                                        relative,
                                        pan,
                                        actions & 0xf0,
                                    );
                                    self.navigation.observe_gameplay_input(
                                        observation.action,
                                        mouse_input,
                                        self.camera,
                                        &self.assets,
                                        observed_simulation.world(),
                                        &self.control,
                                    )
                                }
                            },
                        ) else {
                            eprintln!("OpenBurseg: blocked logical music selection");
                            self.halted = true;
                            break;
                        };
                        self.simulation
                            .project_gameplay_tick(|world, credits, display_tick| {
                                // Publish the earlier geometry before preparing
                                // the source-order list for the next callback.
                                if pause_requested {
                                    self.sprite_frames.observe_suspended_battlefield(
                                        &self.assets,
                                        world,
                                        credits,
                                    );
                                } else {
                                    self.sprite_frames.observe_battlefield(
                                        &self.assets,
                                        world,
                                        credits,
                                    );
                                }
                                self.control.reconcile(world);
                                self.sprite_frames.prepare_observed_battlefield(
                                    &self.assets,
                                    world,
                                    self.camera,
                                    &self.control,
                                    &self.navigation,
                                    credits,
                                    display_tick,
                                );
                            });
                        if callback_free {
                            self.control.reconcile(self.simulation.world());
                        }
                        if pause_requested {
                            let outgoing = match self.sprite_frames.raster(&self.assets) {
                                Ok(raster) => raster,
                                Err(e) => {
                                    eprintln!("OpenBurseg settings: {e}");
                                    return FrameFlow::Abort;
                                }
                            };
                            self.settings_fade = Some((
                                RasterFade::new(outgoing, self.last_palette, FadeDirection::Black),
                                held | 128,
                                ModalWindow::Settings.loading_observations(&self.assets),
                            ));
                            self.pause_clock.clear();
                            self.pause_edges = 0;
                            break;
                        }
                        // Dispatch the latched button before FIELD.
                        if !self.halted {
                            if let Some(input) = observed_input {
                                let placing = matches!(input, Input::A(_))
                                    && self
                                        .control
                                        .ready_placement(self.simulation.world())
                                        .is_some();
                                let previous_selection = self.control.selection;
                                match self.navigation.dispatch_gameplay_input(
                                    &self.assets,
                                    &mut self.simulation,
                                    &mut self.control,
                                    self.camera,
                                    input,
                                ) {
                                    Ok(InputResult::Panel) => {
                                        if let Some(id) = self.control.panel {
                                            self.sprite_frames
                                                .begin_panel(self.simulation.world(), id);
                                        }
                                        self.selection = 0;
                                        self.ordinary_panel = None;
                                        self.clock.clear();
                                        self.gameplay_edges = 0;
                                        self.pending_mouse = None;
                                        break;
                                    }
                                    Ok(result)
                                        if result == InputResult::PlacementRejected
                                            || (placing
                                                && result == InputResult::Changed
                                                && self
                                                    .control
                                                    .ready_placement(self.simulation.world())
                                                    .is_none()) =>
                                    {
                                        self.sprite_frames.finish_placement(
                                            &self.assets,
                                            self.simulation.world(),
                                            &mut self.navigation,
                                        );
                                    }
                                    Ok(_) => self.sprite_frames.observe_cursor_action(
                                        previous_selection,
                                        self.control.selection,
                                    ),
                                    Err(e) => eprintln!("OpenBurseg gameplay input: {e}"),
                                }
                            } else {
                                // A neutral gameplay observation can reactivate
                                // a retained map object.
                                // Rendering itself must not change selection.
                                if let Some(world) = self.simulation.world_mut() {
                                    self.control.observe_idle_gameplay(&self.assets, world);
                                }
                                self.sprite_frames.refresh_cursor(
                                    &self.assets,
                                    self.simulation.world(),
                                    self.camera,
                                    &self.control,
                                    &self.navigation,
                                );
                            }
                        // coverage-exclude-start: Each iteration starts with halted false, and any failure before input dispatch exits the loop or frame.
                        }
                        // coverage-exclude-end
                        self.halted |= finish_input_pass(
                            &self.assets,
                            &mut self.simulation,
                            &mut self.control,
                            &mut self.sprite_frames,
                            self.camera,
                            &mut self.navigation,
                            &mut self.tick,
                            false,
                        );
                    }
                }
            }
        }
        if self.simulation.restart_requested() {
            return FrameFlow::Next;
        }
        if let Some((fade, _, _)) = &self.settings_fade {
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            present_live(&self.texture, &fade.raster(), left, top, scale);
            view.finish_frame(
                !fade.finished() && battlefield_cursor_visible(&self.assets, &self.sprite_frames),
            )
            .await;
            return FrameFlow::Next;
        }
        if self.simulation.outcome() != openburseg::world::economy::MissionOutcome::Running {
            match CampaignEnding::begin_at_with_control(
                &self.assets,
                &mut self.simulation,
                self.camera.viewport(),
                &mut self.control,
            ) {
                Ok(result) => {
                    self.ending = Some(result);
                    self.result_clock.clear();
                    self.result_edges = 0;
                }
                Err(e) => {
                    eprintln!("OpenBurseg campaign: {e}");
                    return FrameFlow::Stop;
                }
            }
        }
        // Commit logical game commands to the independent audio player.
        for command in self.simulation.take_sound_commands() {
            self.audio.accept(command);
        }
        self.control.reconcile(self.simulation.world());
        let switching_panel = self.shown_panel != self.control.panel;
        if switching_panel && !switch_ready {
            if let Some(id) = self.control.panel {
                let starport = self
                    .simulation
                    .world()
                    .building(id)
                    .is_some_and(|b| b.kind.id() == 11);
                let window = if starport {
                    ModalWindow::Starport
                } else {
                    ModalWindow::Production
                };
                self.panel_opening_waits =
                    window.panel_loading_observations(&self.assets, self.simulation.world(), id);
                let positions = self.assets.live.modal_positions(starport);
                self.ordinary_panel = Some(ProductModal::new(
                    self.simulation.session_display_tick(),
                    modal_buttons(false, inside),
                    positions[0],
                ));
                self.selection = 0;
            }
            let fade = RasterFade::new(
                self.last_live.clone(),
                self.last_palette,
                FadeDirection::Black,
            );
            present_live(&self.texture, &fade.raster(), left, top, scale);
            self.panel_fade = Some(fade);
            self.fade_clock.clear();
            self.clock.clear();
            self.panel_clock.clear();
            let game_cursor = self.shown_panel.is_none()
                && battlefield_cursor_visible(&self.assets, &self.sprite_frames);
            view.finish_frame(game_cursor).await;
            return FrameFlow::Next;
        }
        if published_panel_entry {
            // This wait publishes the initialized panel; the first poll
            // prepares geometry for the following display observation.
            present_live(&self.texture, &self.last_live, left, top, scale);
            view.finish_frame(false).await;
            return FrameFlow::Next;
        }
        let frame = if let Some(id) = self.control.panel {
            let starport = self
                .simulation
                .world()
                .building(id)
                .is_some_and(|b| b.kind.id() == 11);
            if self.ordinary_panel.is_none() { // coverage-exclude-start: Opening installs the modal before entering the fade. Ordinary observation also initializes it before this presentation path.
                let positions = self.assets.live.modal_positions(starport);
                self.ordinary_panel = Some(ProductModal::new(
                    self.simulation.session_display_tick(),
                    modal_buttons(false, inside),
                    positions[0],
                ));
                self.selection = 0;
            } // coverage-exclude-end
            if switch_ready {
                if let Some(modal) = self.ordinary_panel.as_mut() {
                    modal.clock = self.simulation.session_display_tick();
                }
            }
            if self
                .modal_projection
                .as_ref()
                .is_none_or(|p| p.producer() != id)
            {
                match live::ModalProjection::from_mission_frame(
                    &self.assets,
                    self.simulation.world(),
                    id,
                    &self.sprite_frames,
                ) {
                    Ok(state) => self.modal_projection = Some(state),
                    Err(e) => {
                        eprintln!("OpenBurseg modal projection: {e}");
                        return FrameFlow::Stop;
                    }
                }
            }
            live::production_panel_frame_observed(
                &self.assets,
                self.simulation.world(),
                id,
                self.selection,
                self.simulation.credit().glyphs(),
                None,
                self.ordinary_panel.as_ref(),
                self.modal_projection
                    .as_mut()
                    .map(|state| (state, self.simulation.display_tick())),
            )
            .map(|(raster, palette)| (Some(raster), palette))
        } else {
            if self.modal_projection.take().is_some() {
                if self
                    .simulation
                    .prepare_loaded_panel_reveal(&self.assets, &mut self.control)
                {
                    self.sprite_frames.hide_panel_restriction();
                }
                if self
                    .shown_panel
                    .and_then(|id| self.simulation.world().building(id))
                    .is_some_and(|building| building.kind.id() == 11) // coverage-exclude-start: A shown Starport with a cleared control panel starts the closing fade before presentation. Return loading clears the projection before presenting the mission.
                {
                    self.sprite_frames.refresh_cursor(
                        &self.assets,
                        self.simulation.world(),
                        self.camera,
                        &self.control,
                        &self.navigation,
                    );
                } // coverage-exclude-end
                self.sprite_frames.resume_after_panel();
            }
            self.ordinary_panel = None;
            self.sprite_frames.seed_battlefield(
                &self.assets,
                self.simulation.world(),
                self.camera,
                &self.control,
                &self.navigation,
                self.simulation.credit().glyphs(),
                self.simulation.display_tick(),
            );
            self.battlefield_paint
                .update(&self.assets, &self.sprite_frames, texture_current)
                .map(|raster| (raster, self.assets.battlefield.atlas.palette))
        };
        let (raster, palette) = match frame {
            Ok(v) => v,
            Err(e) => {
                eprintln!("OpenBurseg presentation: {e}");
                return FrameFlow::Stop;
            }
        };
        self.shown_panel = self.control.panel;
        self.last_palette = palette;
        let repaint = raster.is_some();
        if let Some(raster) = raster {
            self.last_live = raster;
        }
        // The loaded panel queues its full palette after the final
        // hidden wait. The first modal observation publishes those colors.
        self.panel_palette_pending =
            self.shown_panel.is_some() && (switch_ready || self.panel_palette_pending);
        if switch_ready && self.shown_panel.is_none() {
            // Selector four has already published the mission palette.
            // Keep it visible while the source's equal pass waits.
            let fade = RasterFade::new(
                self.last_live.clone(),
                self.last_palette,
                FadeDirection::Reveal,
            );
            present_live(&self.texture, &fade.raster(), left, top, scale);
            self.panel_fade = Some(fade);
            self.fade_clock.clear();
        } else if self.panel_palette_pending {
            clear_background(BLACK);
        } else {
            if repaint {
                present_live(&self.texture, &self.last_live, left, top, scale);
            } else {
                draw_live(&self.texture, left, top, scale);
            }
            self.battlefield_texture_current = self.shown_panel.is_none();
        }
        let game_cursor = self.shown_panel.is_none()
            && battlefield_cursor_visible(&self.assets, &self.sprite_frames);
        view.finish_frame(game_cursor).await;
        FrameFlow::Next
    }
}
