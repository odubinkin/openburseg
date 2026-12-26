//! Mission frame input, production panels, simulation, and presentation.

use super::*;
use live::projection::{DescriptorId, UiRole};
use panel_transition::{PanelFade, PanelFadePhase, PanelFrameState};
use renderer::BattlefieldSource;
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
        let (primary, secondary) = self.action_buttons();
        self.sprite_frames.modern_mouse = self.modern_field();
        self.sprite_frames.adaptive_cursor = self.settings.adaptive_cursor()
            .then(|| self.settings.attack_own_base());
        let (view, selection_view) = if self.control.panel.is_none()
            && self.panel_fade.is_none()
            && self.shown_panel.is_none()
        {
            #[cfg(not(test))]
            let view = {
                let mut view = view;
                let region = self.simulation.world().map.region;
                if let Some(center) = self.renderer.layout(&mut view, region, self.camera) {
                    self.camera_mouse.center = Some(center);
                }
                let coverage = if gamepad::zoom() < 0. {
                    self.renderer.preferences.map(renderer::zoom::outward_coverage)
                } else {
                    self.renderer.preferences
                };
                self.sprite_frames.request_view(coverage);
                view
            };
            self.battlefield_pointer(view, primary)
        } else {
            (view, view)
        };
        let mut texture = std::mem::take(&mut self.gameplay_texture);
        let display_tick = self.simulation.display_tick();
        if self.control.panel.is_some() && is_key_pressed(KeyCode::Escape) {
            if let Some(modal) = &mut self.ordinary_panel {
                modal.request_exit();
            }
        }
        let transition = match self.step_panel_transition(frame_time, view).await {
            Ok(transition) => transition,
            Err(flow) => return flow,
        };
        let published_panel_entry = if transition == PanelFrameState::Gameplay {
            let left_click = view.mouse_inside && is_mouse_button_pressed(primary);
            let right_click = view.mouse_inside && is_mouse_button_pressed(secondary);
            if let Err(flow) = self.observe_gameplay_frame(view, left_click, right_click) {
                return flow;
            }
            if let Some(id) = self.control.panel {
                self.poll_product_panel(id, frame_time, view, left_click, right_click, &mut texture)
            } else {
                if let Err(flow) =
                    self.advance_gameplay(frame_time, view, selection_view, held, left_click, right_click)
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

    /// Route the pointer using the HUD and viewport of the last displayed frame.
    /// - `view` Window fit and pointer projected into the battlefield.
    /// - `primary` Physical button selected by the handedness setting.
    /// Returns the filtered navigation sample and the sample for Modern selection.
    fn battlefield_pointer(&mut self, mut view: FrameView, primary: MouseButton) -> (FrameView, FrameView) {
        let frame = self.renderer.presented.as_ref().map(|scene| scene.sprites())
            .or_else(|| self.sprite_frames.published());
        let extended = self.renderer.view;
        let mut hud = false;
        let mut portrait = None;
        let mut radar = None;
        if let Some(frame) = frame {
            #[cfg(not(test))]
            let picking = if let (None, Some(fit)) = (extended, self.renderer.classic_fit) {
                view.with_displayed_fit(fit)
            } else {
                view
            };
            #[cfg(test)]
            let picking = view;
            view.mouse = picking.mouse;
            view.mouse_inside = picking.mouse_inside;
            let projection = picking.radar_projection(extended, frame);
            radar = projection.filter(|_| frame.radar_visible());
            if let Some((v, point)) = projection {
                for item in frame.pieces() {
                    let DescriptorId::Ui(role) = item.id else { continue };
                    if matches!(role, UiRole::Cursor | UiRole::Selection | UiRole::Radar) {
                        continue;
                    }
                    let shortcut = matches!(role, UiRole::Primary | UiRole::Secondary);
                    if extended.is_none() && !shortcut {
                        continue;
                    }
                    let (x, y) = v.hud().place(role, item.position);
                    if (x..x + item.piece.columns() as f64 * 8. * v.ui).contains(&point.0)
                        && (y..y + item.piece.rows() as f64 * 8. * v.ui).contains(&point.1)
                    {
                        hud = true;
                        if shortcut {
                            portrait = frame.hud_selection.map(|focus| (focus, role));
                            break;
                        }
                    }
                }
            }
        }
        let selecting = self.mouse.selecting() && self.modern_field();
        let pressed = !selecting && is_mouse_button_pressed(primary);
        let radar = self.camera_mouse.radar(radar, pressed, is_mouse_button_down(primary));
        self.camera_mouse.over_portrait = portrait.is_some() && !selecting && !radar;
        if pressed && self.camera_mouse.over_portrait && !self.halted {
            self.mouse.active = true;
            self.camera_mouse.portrait = portrait;
            self.pending_mouse = None;
        }
        if radar && pressed {
            self.pending_mouse = None;
        }
        let unmasked = view;
        if hud || radar {
            view.mouse_inside = false;
            view.mouse = None;
        }
        self.sprite_frames.request_pointer(extended.and_then(|v| view.extended_cell(v)));
        let selection = if selecting && radar {
            FrameView { mouse_inside: unmasked.window_mouse.is_some(), ..unmasked }
        } else {
            view
        };
        (view, selection)
    }

    /// Reconcile controls and remember opening and closing input boundaries.
    ///
    /// - `view` The logical and physical pointer sample.
    /// - `left_click` Whether the primary pointer button was pressed inside the view.
    /// - `right_click` Whether the secondary pointer button was pressed inside the view.
    ///
    /// Returns an exit instruction when Escape stops a halted mission.
    fn observe_gameplay_frame(
        &mut self,
        view: FrameView,
        left_click: bool,
        right_click: bool,
    ) -> Result<(), FrameFlow> {
        let mouse = view.mouse;
        if self.control.panel.is_none() {
            let clicked = left_click || right_click;
            if self.mouse.observe_position(view.window_mouse, clicked) {
                self.navigation.mouse(mouse, clicked);
            }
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
            self.ordinary_mouse = view.window_mouse;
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
            let primary = self.action_buttons().0;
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
            if gamepad::any_pressed() {
                self.ordinary_pointer = None;
            } else if !modal.moving() && (view.window_mouse != self.ordinary_mouse || left_click) {
                self.ordinary_pointer = hit;
            }
            self.ordinary_mouse = view.window_mouse;
            if right_click || gamepad::buttons(true) & 16 != 0 || is_key_pressed(KeyCode::Escape) {
                modal.request_exit();
            }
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
                    inside && is_mouse_button_down(primary)
                };
                (modal_buttons(pressed, inside) & 0x8f)
                    | (u8::from(
                        gamepad::buttons(pressed) & 64 != 0 || key(KeyCode::Enter)
                            || key(KeyCode::Space) || (left && hit.is_some()),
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
    /// - `selection_view` The pointer for a selection gesture captured on the battlefield.
    /// - `held` The controller buttons currently held.
    /// - `left_click` Whether the primary pointer button was pressed.
    /// - `right_click` Whether the secondary pointer button was pressed.
    ///
    /// Returns an exit instruction if a logical tick interrupts the host frame.
    fn advance_gameplay(
        &mut self,
        frame_time: f32,
        view: FrameView,
        selection_view: FrameView,
        held: u8,
        left_click: bool,
        right_click: bool,
    ) -> Result<(), FrameFlow> {
        let inside = view.mouse_inside;
        if !self.halted && self.control.panel.is_none() {
            #[cfg(not(test))]
            let clicked_camera = self.renderer.presented.as_ref().map(|scene| scene.sprites().camera)
                .or_else(|| self.sprite_frames.published().map(|frame| frame.camera)).unwrap_or(self.camera);
            #[cfg(test)]
            let clicked_camera = self.camera;
            if self.modern_field() {
                self.sample_mouse(selection_view, clicked_camera, left_click, right_click);
                self.sample_gamepad_actions(selection_view, clicked_camera, frame_time);
            } else {
                self.mouse.cancel();
                let action = if left_click {
                    Some(Button::A)
                } else if right_click {
                    Some(Button::B)
                } else {
                    None
                };
                let input = self.navigation.command(
                    action,
                    clicked_camera,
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
        }
        if !self.halted && self.control.panel.is_none() {
            if let Some(forward) = gamepad::cycle_forward() {
                self.camera_mouse.cycles.push_back(forward);
            }
            self.camera_mouse.recall |= is_key_pressed(KeyCode::R) || gamepad::recall_selection();
            if is_key_pressed(KeyCode::H) || gamepad::return_to_base() {
                self.camera_mouse.base_pan = mouse::BasePan::new(self.simulation.world(), self.camera);
            }
            self.gameplay_edges |= self.field_actions(true) | (modal_buttons(true, inside) & 128);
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
        let pan = gamepad::pan()
            | gameplay_directions([KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right]);
        let relative = if self.pending_mouse.is_some() { 0 } else { cursor_directions() };
        if pan != 0 || relative != 0 || self.camera_mouse.center.is_some() {
            self.camera_mouse.base_pan = None;
        } else if let Some(movement) = &mut self.camera_mouse.base_pan {
            if movement.advance(&mut self.camera) {
                self.camera_mouse.base_pan = None;
            }
        }
        if let Some((x, y)) = self.camera_mouse.center.take() {
            self.camera.pan(
                self.simulation.world().map.region,
                x - self.camera.x - WIDTH as i32 / 2,
                y - self.camera.y - HEIGHT as i32 / 2,
            );
        }
        let mouse_input = self.pending_mouse.take();
        let actions =
            self.field_actions(false) | (held & 128) | std::mem::take(&mut self.gameplay_edges);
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
                self.mouse.group.reconcile(world, &mut self.control);
                self.sprite_frames.request_group(self.mouse.group.members());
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
            self.mouse.cancel();
            self.camera_mouse = Default::default();
            self.settings_fade = Some((
                RasterFade::battlefield(self.last_palette, FadeDirection::Black, 1),
                held | 128,
                ModalWindow::Settings.loading_observations(&self.assets),
            ));
            self.pause_clock.clear();
            self.pause_edges = 0;
            return Ok(ControlFlow::Break(()));
        }
        // Dispatch the latched button before FIELD.
        if !self.halted {
            self.mouse.group.remember(self.simulation.world(), &self.control);
            if let Some(Input::A(cell)) = observed_input {
                if !self.settings.attack_own_base() {
                    self.mouse.group.prepare_own_building_click(
                        &self.assets, self.simulation.world(), &mut self.control, cell,
                    );
                }
            }
            let observed_input = observed_input.or_else(|| {
                if !callback_free && self.camera_mouse.portrait.is_some() {
                    self.dispatch_portrait()
                } else if !callback_free && std::mem::take(&mut self.camera_mouse.recall) {
                    self.recall_focus();
                    None
                } else if !callback_free && !self.camera_mouse.cycles.is_empty() {
                    self.cycle_focus();
                    None
                } else if !callback_free && self.modern_field() {
                    self.dispatch_mouse()
                } else {
                    None
                }
            });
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
            self.mouse.group.remember(self.simulation.world(), &self.control);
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
            let steps = fade.blackening_steps();
            let cursor = match self.present_battlefield(view, BattlefieldSource::Retained, steps, texture == GameplayTexture::Battlefield) {
                Ok(cursor) => cursor,
                Err(e) => {
                    eprintln!("OpenBurseg settings fade: {e}");
                    return FrameFlow::Stop;
                }
            };
            view.finish_frame(cursor).await;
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
            let (fade, game_cursor) = if phase == PanelFadePhase::Closing {
                let fade = RasterFade::with_delay(
                    self.last_live.clone(), self.last_palette, FadeDirection::Black, 1,
                );
                if let Some(raster) = fade.raster() {
                    view.present(&self.texture, &raster);
                }
                (fade, false)
            } else {
                let fade = RasterFade::battlefield(
                    self.last_palette, FadeDirection::Black, openburseg::presentation::palette::MISSION_FADE_DELAY,
                );
                let cursor = match self.present_battlefield(
                    view, BattlefieldSource::Retained, 0, texture == GameplayTexture::Battlefield,
                ) {
                    Ok(cursor) => cursor,
                    Err(e) => {
                        eprintln!("OpenBurseg panel fade: {e}");
                        return FrameFlow::Stop;
                    }
                };
                (fade, cursor)
            };
            self.panel_fade = Some(PanelFade { phase, fade });
            self.fade_clock.clear();
            self.clock.clear();
            self.panel_clock.clear();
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
            let source = if switch_ready { BattlefieldSource::Published } else { BattlefieldSource::Playing };
            let game_cursor = match self.present_battlefield(view, source, 0, texture == GameplayTexture::Battlefield) {
                Ok(cursor) => cursor,
                Err(e) => {
                    eprintln!("OpenBurseg battlefield presentation: {e}");
                    return FrameFlow::Stop;
                }
            };
            self.shown_panel = None;
            self.panel_palette_pending = false;
            if switch_ready {
                let fade = RasterFade::battlefield(self.last_palette, FadeDirection::Reveal, 1);
                self.panel_fade = Some(PanelFade { phase: PanelFadePhase::Revealing, fade });
                self.fade_clock.clear();
            }
            let arrow = self.draw_mouse_selection(view)
                .or_else(|| view.window_mouse.filter(|_| !game_cursor && self.mouse.active));
            view.finish_with_arrow(arrow).await;
            return FrameFlow::Next;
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
        if self.panel_palette_pending {
            clear_background(BLACK);
        } else {
            if repaint {
                present_live(&self.texture, &self.last_live, left, top, scale);
            } else {
                draw_screen(&self.texture, left, top, scale);
            }
            self.gameplay_texture = GameplayTexture::Panel;
        }
        view.finish_frame(false).await;
        FrameFlow::Next
    }
}
