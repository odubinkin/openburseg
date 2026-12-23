//! Mission entry and full host restart.

use super::*;
use renderer::BattlefieldSource;

impl Host {
    /// Observe mission entry or restart and present the appropriate frame.
    ///
    /// - `frame_time` The wall-clock duration of this host frame in seconds.
    /// - `view` The logical game view and its projection into the host window.
    /// - `restarting` Whether restarting applies to this operation.
    ///
    /// Returns the instruction for the next phase or for leaving the frame loop.
    pub(super) async fn step_entry(
        &mut self,
        frame_time: f32,
        view: FrameView,
        restarting: bool,
    ) -> FrameFlow {
        if let Some(entry) = self.mission_entry.as_mut() {
            self.clock.clear();
            self.entry_clock.add_frame(frame_time);
            let mut ready = false;
            while self.entry_clock.take_tick() {
                match entry.observe(&self.assets, &mut self.simulation) {
                    Ok(true) => {
                        ready = true;
                        break;
                    }
                    Ok(false) => {}
                    Err(e) => {
                        eprintln!("OpenBurseg mission entry: {e}");
                        return FrameFlow::Abort;
                    }
                }
            }
            for command in self.simulation.take_sound_commands() {
                self.audio.accept(command);
            }
            let loading = entry.loading();
            let game_cursor = if loading {
                clear_background(BLACK);
                false
            } else {
                match self.present_battlefield(view, BattlefieldSource::Published, 0, false) {
                    Ok(cursor) => cursor,
                    Err(e) => {
                        eprintln!("OpenBurseg mission entry presentation: {e}");
                        return FrameFlow::Abort;
                    }
                }
            };
            if ready {
                self.cold_entry = false;
                self.mission_entry = None;
                self.entry_clock.clear();
                self.gameplay_edges = 0;
                self.mouse = Default::default();
                self.pending_mouse = None;
                self.camera_mouse = Default::default();
                self.navigation.reset_buttons(gameplay_actions(false));
            }
            view.finish_frame(game_cursor).await;
            return FrameFlow::Next;
        }
        if restarting {
            self.cold_entry = true;
            self.house_cursor_x = HouseChooser::FIRST_X;
            match startup_host::restart(
                &mut self.assets,
                &mut self.simulation,
                &mut self.audio,
                &self.texture,
                &mut self.settings,
            )
            .await
            {
                Ok(openburseg::startup::Destination::Exit) => {
                    exit_game();
                    return FrameFlow::Stop;
                }
                Ok(openburseg::startup::Destination::Load(id)) => {
                    if let Some(snapshot) = saves::load(&self.assets, id) {
                        if self.restore(snapshot) {
                            return FrameFlow::Next;
                        }
                    }
                    return FrameFlow::Stop;
                }
                Ok(destination) => {
                    match openburseg::startup::route_destination(
                        &self.assets,
                        &mut self.simulation,
                        destination,
                    ) {
                        Ok((chooser, flow)) => {
                            self.menu_pointer = MenuPointer::default();
                            self.house_chooser = chooser;
                            self.briefing_flow = flow;
                        }
                        // coverage-exclude-start: Restart returns a chooser or a validated password destination with complete loaded briefing records.
                        Err(e) => {
                            eprintln!("OpenBurseg startup campaign: {e}");
                            return FrameFlow::Abort;
                        } // coverage-exclude-end
                    }
                }
                Err(e) => {
                    eprintln!("OpenBurseg startup: {e}");
                    return FrameFlow::Abort;
                }
            }
            self.finale = None;
            self.ending = None;
            self.pause_menu = None;
            self.settings_fade = None;
            self.settings_opening = None;
            self.control = Control::for_mission(self.simulation.world());
            self.camera = Camera::new(self.simulation.world());
            self.navigation = Navigation::new(FIELD_CENTER);
            self.sprite_frames = live::MissionFrames::default();
            self.renderer.invalidate();
            self.gameplay_edges = 0;
            self.mouse = Default::default();
            self.pending_mouse = None;
            self.camera_mouse = Default::default();
            self.selection = 0;
            self.tick = 0;
            self.halted = false;
            self.panel_was_open = false;
            self.shown_panel = None;
            self.panel_fade = None;
            self.panel_palette_pending = false;
            self.ordinary_panel = None;
            self.ordinary_edges = 0;
            self.ordinary_pointer = None;
            self.ordinary_mouse = None;
            self.modal_projection = None;
            for reset_clock in [
                &mut self.clock,
                &mut self.finale_clock,
                &mut self.result_clock,
                &mut self.pause_clock,
                &mut self.panel_clock,
                &mut self.fade_clock,
            ] {
                reset_clock.clear();
            }
            self.result_edges = 0;
            self.pause_edges = 0;
            self.finale_edges = 0;
            return FrameFlow::Next;
        }
        FrameFlow::Proceed
    }
}
