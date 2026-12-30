//! Presentation of the current battlefield and outgoing modal frames.

use super::*;
use renderer::BattlefieldSource;

impl Host {
    /// Publish the outgoing picture or the new gameplay view after simulation.
    ///
    /// - `view` The projection from logical pixels to the current host window.
    /// - `transition` The panel transition gate observed at frame entry.
    /// - `texture` The outgoing reusable texture, if it still matches the surface.
    /// - `display_tick` The mission display clock before input and simulation.
    /// - `published_panel_entry` Whether the initial panel observation was prepared.
    ///
    /// Returns the instruction for the next frame.
    pub(super) async fn present_gameplay(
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
            let cursor = match self.present_battlefield(
                view,
                BattlefieldSource::Retained,
                steps,
                texture == GameplayTexture::Battlefield,
            ) {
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
                    self.last_live.clone(),
                    self.last_palette,
                    FadeDirection::Black,
                    1,
                );
                if let Some(raster) = fade.raster() {
                    view.present(&self.texture, &raster);
                }
                (fade, false)
            } else {
                let fade = RasterFade::battlefield(
                    self.last_palette,
                    FadeDirection::Black,
                    openburseg::presentation::palette::MISSION_FADE_DELAY,
                );
                let cursor = match self.present_battlefield(
                    view,
                    BattlefieldSource::Retained,
                    0,
                    texture == GameplayTexture::Battlefield,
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
            let source = if switch_ready {
                BattlefieldSource::Published
            } else {
                BattlefieldSource::Playing
            };
            let game_cursor = match self.present_battlefield(
                view,
                source,
                0,
                texture == GameplayTexture::Battlefield,
            ) {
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
                self.panel_fade = Some(PanelFade {
                    phase: PanelFadePhase::Revealing,
                    fade,
                });
                self.fade_clock.clear();
            }
            let arrow = self.draw_mouse_selection(view).or_else(|| {
                view.window_mouse
                    .filter(|_| !game_cursor && self.mouse.active)
            });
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
