//! Fade and loading transitions between the battlefield and its production panels.

use super::*;
use openburseg::world::{
    control::{panel_kind, PanelKind},
    World,
};
use pointer::battlefield_cursor_visible;

/// Phase governed by the palette fade and the panel's asset waits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PanelFadePhase {
    /// Fade the battlefield out before publishing panel art.
    Opening {
        /// Remaining hidden asset publications before the panel may appear.
        waits: usize,
    },
    /// Fade the panel out before reloading battlefield art.
    Closing,
    /// Reveal the battlefield, then resume the saved input pass.
    Revealing,
}

/// Retained palette fade and its owning panel transition.
pub(super) struct PanelFade {
    /// Phase to complete before restoring ordinary input and clocks.
    pub(super) phase: PanelFadePhase,
    /// Palette and outgoing raster of the transition.
    pub(super) fade: RasterFade,
}

/// Caller whose battlefield state needs restoring.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuReturn {
    /// Settings and its retained cursor state.
    Settings,
    /// A product or Starport panel with a suspended input pass.
    Production,
}

/// Input and rendering work permitted after observing the transition.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PanelFrameState {
    /// Run the regular input and simulation paths.
    Gameplay,
    /// Present the returned battlefield after its input restoration.
    RevealComplete,
    /// Publish the panel or returned battlefield without running input.
    SwitchReady,
}

/// Identify the modal artwork used by a production panel.
///
/// - `world` The world containing the producer.
/// - `id` The requested producer.
///
/// Returns the appropriate production window.
fn panel_window_for(world: &World, id: BuildingId) -> ModalWindow {
    let kind = world
        .building(id)
        .and_then(|building| panel_kind(building.kind.id()));
    if kind == Some(PanelKind::Starport) {
        ModalWindow::Starport
    } else {
        ModalWindow::Production
    }
}

impl Host {
    /// Identify the modal artwork for the requested producer.
    ///
    /// - `id` The requested producer.
    ///
    /// Returns the appropriate production window.
    pub(super) fn panel_window(&self, id: BuildingId) -> ModalWindow {
        panel_window_for(self.simulation.world(), id)
    }

    /// Prepare a modal for a new panel before publishing it.
    ///
    /// - `window` Which type of production panel supplies the controls.
    /// - `inside` Whether the pointer is within the logical picture.
    ///
    /// Returns the initial panel controls.
    pub(super) fn create_panel_modal(&self, window: ModalWindow, inside: bool) -> ProductModal {
        let positions = self
            .assets
            .live
            .modal_positions(window == ModalWindow::Starport);
        ProductModal::new(
            self.simulation.session_display_tick(),
            modal_buttons(false, inside),
            positions[0],
        )
    }

    /// Request the current window and settings before capturing a modal return.
    #[cfg(not(test))]
    pub(super) fn refit_battlefield(&mut self) {
        self.renderer.refit(self.simulation.world().map.region, 0.);
        self.sprite_frames.request_view(self.renderer.preferences);
    }

    /// Prepare and publish the restored battlefield within this host frame.
    ///
    /// - `caller` Which menu suspended the battlefield.
    pub(super) fn restore_battlefield(&mut self, caller: MenuReturn) {
        if caller == MenuReturn::Production {
            if self
                .simulation
                .prepare_loaded_panel_reveal(&self.assets, &mut self.control)
            {
                self.sprite_frames.hide_panel_restriction();
            }
            if self
                .shown_panel
                .is_some_and(|id| self.panel_window(id) == ModalWindow::Starport)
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
        #[cfg(not(test))]
        self.refit_battlefield();
        let mut loading = self.simulation.return_loading();
        let directions = Some([
            gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D]),
            gameplay_directions([KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right]),
        ]);
        // Restore the banks, marker and picture in order without waiting
        // between observations for resources that are already in memory.
        while !self.sprite_frames.observe_return_loading(
            &mut loading,
            &self.assets,
            &mut self.simulation,
            &self.control,
            &mut self.camera,
            &mut self.navigation,
            directions,
        ) {}
    }

    /// Preserve the world projection on both sides of the fixed-size panel.
    ///
    /// - `view` Window fit used by the panel and Classic fallback.
    /// - `raster` Retained fallback picture with the published palette step.
    /// - `battlefield` Whether this observation still shows the world.
    /// - `updated` Whether a display interrupt has replaced the visible scene.
    pub(super) fn present_transition(
        &mut self,
        view: FrameView,
        raster: &Raster,
        battlefield: bool,
        updated: bool,
    ) {
        #[cfg(not(test))]
        if battlefield
            && self.renderer.transition(
                &self.assets,
                updated.then_some(&self.sprite_frames),
                raster.fade,
            )
        {
            return;
        }
        #[cfg(test)]
        let _ = (battlefield, updated);
        present_live(&self.texture, raster, view.left, view.top, view.scale);
    }

    /// Advance panel fades and battlefield loading before gameplay input.
    ///
    /// - `frame_time` Wall-clock seconds reported by the graphical host.
    /// - `view` The current logical picture and pointer transform.
    ///
    /// Returns the work remaining in this frame or the host flow if the
    /// transition already presented or ended it.
    pub(super) async fn step_panel_transition(
        &mut self,
        frame_time: f32,
        view: FrameView,
    ) -> Result<PanelFrameState, FrameFlow> {
        // Source modal transitions suspend all normal input, simulation,
        // credit and idle RNG work while still observing display interrupts.
        let mut switch_ready = false;
        let mut transition_only = false;
        if let Some(PanelFade { phase, fade }) = self.panel_fade.as_mut() {
            self.fade_clock.add_frame(frame_time);
            let mut finished = false;
            let mut outgoing_updated = false;
            let entering =
                matches!(phase, PanelFadePhase::Opening { .. }) && self.control.panel.is_some();
            let revealing = *phase == PanelFadePhase::Revealing;
            while self.fade_clock.take_tick() {
                if entering && fade.finished() {
                    if self
                        .sprite_frames
                        .observe_panel_clear_wait(&self.assets, &mut self.simulation)
                    {
                        continue;
                    }
                    if let PanelFadePhase::Opening { waits } = phase {
                        if *waits != 0 {
                            self.simulation.panel_transition_tick();
                            *waits -= 1;
                            continue;
                        }
                    }
                    if let Err(e) = self.simulation.prepare_panel_entry(&self.assets) {
                        // coverage-exclude-start: The validated Starport cannot change during the suspended actor pass, and stock slots are indexed by the FIELD kind count.
                        eprintln!("OpenBurseg panel initialization: {e}");
                        return Err(FrameFlow::Abort);
                        // coverage-exclude-end
                    }
                }
                let outgoing_gameplay = entering && !fade.finished();
                finished =
                    fade.observe_panel_transition(&self.assets, &mut self.simulation, entering);
                if outgoing_gameplay || revealing {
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
                        return Err(FrameFlow::Stop);
                    }
                }
            }
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            if !finished {
                let raster = if revealing {
                    match self.sprite_frames.raster(&self.assets) {
                        Ok(raster) => raster,
                        Err(e) => {
                            eprintln!("OpenBurseg reveal: {e}");
                            return Err(FrameFlow::Stop);
                        }
                    }
                } else {
                    fade.raster()
                };
                let battlefield = revealing || (entering && !fade.finished());
                self.present_transition(
                    view,
                    &raster,
                    battlefield,
                    revealing || outgoing_updated,
                );
                let game_cursor =
                    battlefield && battlefield_cursor_visible(&self.assets, &self.sprite_frames);
                view.finish_frame(game_cursor).await;
                return Err(FrameFlow::Next);
            }
            switch_ready = !revealing;
            transition_only = true;
            self.panel_fade = None;
            self.fade_clock.clear();
            self.clock.clear();
            self.panel_clock.clear();
            self.gameplay_edges = 0;
            self.pending_mouse = None;
            self.pending_radar = None;
            self.ordinary_edges = 0;
            self.ordinary_pointer = None;
            self.ordinary_mouse = view.mouse;
            self.navigation.reset_buttons(gameplay_actions(false));
            if switch_ready && self.control.panel.is_none() {
                self.restore_battlefield(MenuReturn::Production);
                self.modal_projection = None;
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
        Ok(if switch_ready {
            PanelFrameState::SwitchReady
        } else if transition_only {
            PanelFrameState::RevealComplete
        } else {
            PanelFrameState::Gameplay
        })
    }
}
