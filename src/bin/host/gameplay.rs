//! Mission frame input, production panels, simulation, and presentation.

use super::*;
use panel_transition::{PanelFade, PanelFadePhase, PanelFrameState};
use pointer::battlefield_cursor_visible;
use std::ops::ControlFlow;

/// The last logical picture available for reuse in the shared host texture.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum GameplayTexture {
    /// No completed gameplay or panel picture can be reused.
    #[default]
    Unavailable,
    /// A completed battlefield picture is available.
    Battlefield,
    /// A completed production panel picture is available.
    Panel,
}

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
        #[cfg(not(test))]
        let view = {
            let mut sample = view;
            if self.control.panel.is_none()
                && self.panel_fade.is_none()
                && self.shown_panel.is_none()
            {
                let camera = self
                    .sprite_frames
                    .published()
                    .map_or(self.camera, |s| s.camera);
                self.renderer
                    .layout(&mut sample, camera, self.simulation.world().map.region);
                self.sprite_frames.request_view(self.renderer.view);
                if let (Some(v), Some(p), Some(frame)) = (
                    self.renderer.view,
                    sample.window_mouse,
                    self.sprite_frames.published(),
                ) {
                    use live::projection::{DescriptorId, UiRole};
                    let visible = frame
                        .pieces()
                        .iter()
                        .any(|item| item.id == DescriptorId::Ui(UiRole::Radar));
                    let point = (p.x.into(), p.y.into());
                    let radar = v.radar_world(point, visible);
                    let hit = frame.pieces().iter().any(|item| {
                        let DescriptorId::Ui(role) = item.id else {
                            return false;
                        };
                        if matches!(
                            role,
                            UiRole::Cursor
                                | UiRole::Selection
                                | UiRole::RadarCursor
                                | UiRole::Radar
                        ) {
                            return false;
                        }
                        let (x, y) = v.hud().place(role, item.position);
                        (x..x + item.piece.columns() as f64 * 8. * v.ui).contains(&point.0)
                            && (y..y + item.piece.rows() as f64 * 8. * v.ui).contains(&point.1)
                    });
                    if hit || radar.is_some() {
                        sample.mouse_inside = false;
                        sample.mouse = None;
                    }
                    if let Some((x, y)) =
                        radar.filter(|_| is_mouse_button_pressed(MouseButton::Left))
                    {
                        let region = self.simulation.world().map.region;
                        self.camera
                            .pan(region, x - self.camera.x - 160, y - self.camera.y - 112);
                    }
                }
                let cell = sample
                    .window_mouse
                    .filter(|_| sample.mouse_inside)
                    .and_then(|p| self.renderer.view?.cell((p.x.into(), p.y.into())));
                self.sprite_frames.request_pointer(cell);
            }
            sample
        };
        let mut texture = std::mem::take(&mut self.gameplay_texture);
        let display_tick = self.simulation.display_tick();
        let transition = match self.step_panel_transition(frame_time, view).await {
            Ok(transition) => transition,
            Err(flow) => return flow,
        };
        let published_panel_entry = if transition == PanelFrameState::Gameplay {
            let left_click = view.mouse_inside && is_mouse_button_pressed(MouseButton::Left);
            let right_click = view.mouse_inside && is_mouse_button_pressed(MouseButton::Right);
            if let Err(flow) = self.observe_gameplay_frame(view.mouse, left_click, right_click) {
                return flow;
            }
            if let Some(id) = self.control.panel {
                self.poll_product_panel(id, frame_time, view, left_click, right_click, &mut texture)
            } else {
                if let Err(flow) =
                    self.advance_gameplay(frame_time, view, held, left_click, right_click)
                {
                    return flow;
                }
                false
            }
        } else {
            false
        };
        self.present_gameplay(
            view,
            transition,
            texture,
            display_tick,
            published_panel_entry,
        )
        .await
    }

    /// Reconcile controls and remember opening and closing input boundaries.
    ///
    /// - `mouse` The pointer position in the logical view.
    /// - `left_click` Whether the primary pointer button was pressed inside the view.
    /// - `right_click` Whether the secondary pointer button was pressed inside the view.
    ///
    /// Returns an exit instruction when Escape stops a halted mission.
    fn observe_gameplay_frame(
        &mut self,
        mouse: Option<(i32, i32)>,
        left_click: bool,
        right_click: bool,
    ) -> Result<(), FrameFlow> {
        if self.control.panel.is_none() {
            self.navigation.mouse(mouse, left_click || right_click);
        }
        self.control.reconcile(self.simulation.world());
        if is_key_pressed(KeyCode::Escape) && self.halted && self.control.panel.is_none() {
            return Err(FrameFlow::Stop);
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
        Ok(())
    }

    /// Poll an open production panel while the mission clock is suspended.
    ///
    /// - `id` The producer with the open panel.
    /// - `frame_time` The duration of the current host frame.
    /// - `view` The current pointer projection.
    /// - `left_click` Whether the primary pointer button was pressed.
    /// - `right_click` Whether the secondary pointer button was pressed.
    /// - `texture` The reusable outgoing texture, invalidated when its raster changes.
    ///
    /// Returns whether the first visible panel observation has completed.
    fn poll_product_panel(
        &mut self,
        id: BuildingId,
        frame_time: f32,
        view: FrameView,
        left_click: bool,
        right_click: bool,
        texture: &mut GameplayTexture,
    ) -> bool {
        let FrameView {
            mouse,
            mouse_inside: inside,
            ..
        } = view;
        let mut published_panel_entry = false;
        let grid = self
            .assets
            .live
            .product_grid(&self.assets, self.simulation.world(), id);
        let window = self.panel_window(id);
        let starport = window == ModalWindow::Starport;
        if self.ordinary_panel.is_none() {
            self.ordinary_panel = Some(self.create_panel_modal(window, inside));
            self.selection = 0;
        }
        if !grid.is_empty() {
            let modal = self.ordinary_panel.as_mut().unwrap();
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
            let hit = mouse
                .and_then(|(x, y)| self.assets.live.panel_hit_kind(x, y, grid.len(), starport));
            // The native absolute pointer is an explicit adapter, not a
            // manufactured controller direction. A stationary pointer
            // must not undo keyboard navigation.
            if !modal.moving() && (mouse != self.ordinary_mouse || left_click) {
                self.ordinary_pointer = hit;
            }
            self.ordinary_mouse = mouse;
            if (!self.panel_palette_pending || self.halted)
                && !modal.moving()
                && (is_key_pressed(KeyCode::Escape) || right_click)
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
                            key(KeyCode::Enter) || key(KeyCode::Space) || (left && hit.is_some()),
                        ) << 6)
                };
                self.ordinary_edges |= buttons(true);
                self.panel_clock.add_frame(frame_time);
                while !self.halted && self.control.panel.is_some() && self.panel_clock.take_tick() {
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
                                    self.modal_projection
                                        .as_mut()
                                        .map(|state| (state, self.simulation.display_tick())),
                                ) {
                                    Ok((raster, palette)) => {
                                        *texture = GameplayTexture::Unavailable;
                                        self.last_live = raster;
                                        self.last_palette = palette;
                                    }
                                    Err(e) => {
                                        eprintln!("OpenBurseg market return projection: {e}");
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
        published_panel_entry
    }

    /// Sample host input and advance each due 20 ms gameplay observation.
    ///
    /// - `frame_time` The duration of the current host frame.
    /// - `view` The current pointer projection.
    /// - `held` The controller buttons currently held.
    /// - `left_click` Whether the primary pointer button was pressed.
    /// - `right_click` Whether the secondary pointer button was pressed.
    ///
    /// Returns an exit instruction if a logical tick interrupts the host frame.
    fn advance_gameplay(
        &mut self,
        frame_time: f32,
        view: FrameView,
        held: u8,
        left_click: bool,
        right_click: bool,
    ) -> Result<(), FrameFlow> {
        let inside = view.mouse_inside;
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
            #[cfg(not(test))]
            let input = if self.renderer.view.is_some() && left_click {
                self.sprite_frames.pointer_cell().map(Input::A)
            } else {
                input
            };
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
                if self.step_gameplay_tick(held)?.is_break() {
                    break;
                }
            }
        }
        Ok(())
    }

    /// Observe and dispatch one logical gameplay tick in scheduler order.
    ///
    /// - `held` The controller buttons currently held.
    ///
    /// Returns whether the frame can spend another tick or must leave gameplay.
    fn step_gameplay_tick(&mut self, held: u8) -> Result<ControlFlow<()>, FrameFlow> {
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
        let pan = gameplay_directions([KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right]);
        let relative = if self.pending_mouse.is_some() {
            0
        } else {
            gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D])
        };
        let mouse_input = self.pending_mouse.take();
        let actions =
            gameplay_actions(false) | (held & 128) | std::mem::take(&mut self.gameplay_edges);
        let pause_requested = self.navigation.settings_requested();
        let Some(observed_input) =
            self.simulation
                .observe_gameplay_tick(&self.assets, |observed_simulation| {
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
                        self.navigation
                            .move_without_poll(&mut self.camera, mode, Some((sx, sy)));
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
                        let action = observation.action;
                        // Absolute confirmation must latch the same target as a click.
                        #[cfg(not(test))]
                        let (action, mouse_input) = if action == Some(Button::A)
                            && self.renderer.view.is_some()
                            && !self.navigation.relative()
                        {
                            (
                                None,
                                mouse_input
                                    .or_else(|| self.sprite_frames.pointer_cell().map(Input::A)),
                            )
                        } else {
                            (action, mouse_input)
                        };
                        self.navigation.observe_gameplay_input(
                            action,
                            mouse_input,
                            self.camera,
                            &self.assets,
                            observed_simulation.world(),
                            &self.control,
                        )
                    }
                })
        else {
            eprintln!("OpenBurseg: blocked logical music selection");
            self.halted = true;
            return Ok(ControlFlow::Break(()));
        };
        self.simulation
            .project_gameplay_tick(|world, credits, display_tick| {
                // Publish the earlier geometry before preparing
                // the source-order list for the next callback.
                if pause_requested {
                    self.sprite_frames
                        .observe_suspended_battlefield(&self.assets, world, credits);
                } else {
                    self.sprite_frames
                        .observe_battlefield(&self.assets, world, credits);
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
                    return Err(FrameFlow::Abort);
                }
            };
            self.settings_fade = Some((
                RasterFade::with_delay(outgoing, self.last_palette, FadeDirection::Black, 1),
                held | 128,
                ModalWindow::Settings.loading_observations(&self.assets),
            ));
            self.pause_clock.clear();
            self.pause_edges = 0;
            return Ok(ControlFlow::Break(()));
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
                            self.sprite_frames.begin_panel(self.simulation.world(), id);
                        }
                        self.selection = 0;
                        self.ordinary_panel = None;
                        self.clock.clear();
                        self.gameplay_edges = 0;
                        self.pending_mouse = None;
                        return Ok(ControlFlow::Break(()));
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
                    Ok(_) => self
                        .sprite_frames
                        .observe_cursor_action(previous_selection, self.control.selection),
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
        Ok(ControlFlow::Continue(()))
    }

    /// Publish the outgoing picture or the new gameplay view after simulation.
    ///
    /// - `view` The projection from logical pixels to the current host window.
    /// - `transition` The panel transition gate observed at frame entry.
    /// - `texture` The outgoing reusable texture, if it still matches the surface.
    /// - `display_tick` The mission display clock before input and simulation.
    /// - `published_panel_entry` Whether the initial panel observation was prepared.
    ///
    /// Returns the instruction for the next frame.
    async fn present_gameplay(
        &mut self,
        view: FrameView,
        transition: PanelFrameState,
        texture: GameplayTexture,
        display_tick: u32,
        published_panel_entry: bool,
    ) -> FrameFlow {
        let FrameView {
            left,
            top,
            scale,
            mouse_inside: inside,
            ..
        } = view;
        let switch_ready = transition == PanelFrameState::SwitchReady;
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
            self.autosave_victory();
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
        if self.shown_panel != self.control.panel && !switch_ready {
            let phase = if let Some(id) = self.control.panel {
                let window = self.panel_window(id);
                let waits =
                    window.panel_loading_observations(&self.assets, self.simulation.world(), id);
                self.ordinary_panel = Some(self.create_panel_modal(window, inside));
                self.selection = 0;
                PanelFadePhase::Opening { waits }
            } else {
                PanelFadePhase::Closing
            };
            #[cfg(not(test))]
            if self.shown_panel.is_none() && texture == GameplayTexture::Battlefield {
                match self.renderer.outgoing(&self.assets) {
                    Ok(Some(picture)) => self.last_live = picture,
                    Ok(None) => {}
                    Err(_) => return FrameFlow::Stop,
                }
            }
            let fade = if phase == PanelFadePhase::Closing {
                RasterFade::with_delay(
                    self.last_live.clone(),
                    self.last_palette,
                    FadeDirection::Black,
                    1,
                )
            } else {
                RasterFade::new(
                    self.last_live.clone(),
                    self.last_palette,
                    FadeDirection::Black,
                )
            };
            present_live(&self.texture, &fade.raster(), left, top, scale);
            self.panel_fade = Some(PanelFade { phase, fade });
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
            if texture == GameplayTexture::Panel
                && transition == PanelFrameState::Gameplay
                && self.shown_panel == Some(id)
                && self.simulation.display_tick() == display_tick
                && !self.halted
            {
                Ok((None, self.last_palette))
            } else {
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
            }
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
                    .is_some_and(|id| self.panel_window(id) == ModalWindow::Starport)
                // coverage-exclude-start: A shown Starport with a cleared control panel starts the closing fade before presentation. Return loading clears the projection before presenting the mission.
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
            #[cfg(not(test))]
            if !switch_ready {
                let projection = self.renderer.view;
                if let Some(color) = self.renderer.native(&self.assets, &self.sprite_frames) {
                    let mut pointer_drawn = true;
                    if let Some(project) = projection {
                        clear_background(BLACK);
                        draw_texture_ex(
                            &color,
                            project.offset.0 as f32,
                            project.offset.1 as f32,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(project.size.0 as f32, project.size.1 as f32)),
                                ..Default::default()
                            },
                        );
                        let cursor = if self.navigation.relative() {
                            let (x, y) = self.navigation.point();
                            let (x, y) = project
                                .project(((x + self.camera.x) as f64, (y + self.camera.y) as f64));
                            Some(vec2(x as f32, y as f32))
                        } else if self
                            .control
                            .ready_placement(self.simulation.world())
                            .is_some()
                        {
                            self.sprite_frames
                                .published()
                                .and_then(|frame| frame.placement)
                                .filter(|_| view.mouse_inside)
                                .map(|cell| {
                                    let (x, y) =
                                        project.project((cell.x as f64 * 32., cell.y as f64 * 32.));
                                    vec2(x as f32, y as f32)
                                })
                        } else {
                            view.window_mouse
                        };
                        pointer_drawn = cursor.is_some();
                        self.renderer.overlay(cursor);
                    } else {
                        draw_live(&color, left, top, scale);
                    }
                    self.shown_panel = None;
                    self.last_palette = self.assets.battlefield.atlas.palette;
                    self.panel_palette_pending = false;
                    self.gameplay_texture = GameplayTexture::Battlefield;
                    let game_cursor = pointer_drawn
                        && battlefield_cursor_visible(&self.assets, &self.sprite_frames);
                    view.finish_frame(game_cursor).await;
                    return FrameFlow::Next;
                }
            }
            self.renderer
                .update(
                    &self.assets,
                    &self.sprite_frames,
                    texture == GameplayTexture::Battlefield,
                )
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
            let fade = RasterFade::with_delay(
                self.last_live.clone(),
                self.last_palette,
                FadeDirection::Reveal,
                1,
            );
            present_live(&self.texture, &fade.raster(), left, top, scale);
            self.panel_fade = Some(PanelFade {
                phase: PanelFadePhase::Revealing,
                fade,
            });
            self.fade_clock.clear();
        } else if self.panel_palette_pending {
            clear_background(BLACK);
        } else {
            if repaint {
                present_live(&self.texture, &self.last_live, left, top, scale);
            } else {
                draw_screen(&self.texture, left, top, scale);
            }
            self.gameplay_texture = if self.shown_panel.is_some() {
                GameplayTexture::Panel
            } else {
                GameplayTexture::Battlefield
            };
        }
        let game_cursor = self.shown_panel.is_none()
            && battlefield_cursor_visible(&self.assets, &self.sprite_frames);
        view.finish_frame(game_cursor).await;
        FrameFlow::Next
    }
}
