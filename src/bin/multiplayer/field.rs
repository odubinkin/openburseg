//! Multiplayer session actions around the shared gameplay display.
use super::*;
use crate::{
    frame_clock::FrameClock,
    host::{self, seat::Seat, settings::Preferences, MenuPointer},
};
use net::{Handle, PlayerWorldView, DRAW};
use openburseg::pause::{Outcome, PauseMenu};

/// Local settings advance one frame at a time alongside the network pump.
struct Options {
    /// Shared game settings and cursor.
    menu: PauseMenu,
    /// Fixed-step time for settings input.
    clock: FrameClock,
    /// Buttons pressed since the last input tick.
    edges: u8,
    /// Pointer movement pending a settings tick.
    pointer: MenuPointer,
}
impl Options {
    /// Process local input and return whether settings should remain visible.
    /// - `assets` Loaded menu resources.
    /// - `sound` Local audio output.
    /// - `seat` Local seat receiving preference changes.
    /// Returns whether the menu remains open or a presentation error.
    fn frame(
        &mut self,
        assets: &GameAssets,
        sound: &mut Sound,
        seat: &mut Seat,
    ) -> openburseg::assets::Result<bool> {
        let view = host::FrameView::from_sampled_pad();
        let menu = &mut self.menu;
        let screen = Some(menu.screen);
        let held = host::menu_buttons(false, view.mouse_inside, screen);
        self.edges |= host::menu_buttons(true, view.mouse_inside, screen);
        self.pointer.observe(view);
        self.clock.add_frame(get_frame_time());
        sound.settings.refresh_window_mode();
        while self.clock.take_tick() {
            menu.fullscreen = sound.settings.window_mode();
            menu.sync_graphics(assets, seat.graphics(None));
            let before = Preferences::capture(menu, sound.simulation);
            let outcome = menu.step_with_pointer(
                assets,
                sound.simulation,
                held | std::mem::take(&mut self.edges),
                self.pointer.take(),
            )?;
            sound
                .settings
                .record(before, Preferences::capture(menu, sound.simulation));
            sound.settings.request_window_mode(menu.fullscreen);
            seat.graphics(Some(menu.graphics));
            sound.dispatch.preferences = sound.simulation.sound_preferences();
            for command in sound.simulation.take_sound_commands() {
                sound.output.accept(command);
            }
            if outcome == Outcome::Resume {
                return Ok(false);
            }
        }
        view.present(
            sound.texture,
            &openburseg::presentation::pause::pause(assets, menu, sound.simulation)?,
        );
        Ok(true)
    }
}

/// Action requested by the battlefield UI during one frame.
pub enum Event {
    /// Send an order for the selected actors.
    Issue(Vec<Handle>, Intent),
    /// Leave the current match or playback.
    Leave,
    /// Save the available replay.
    Save,
    /// Watch this match without requiring a file export.
    Watch,
    /// Request a rematch.
    Rematch,
    /// Continue without emitting an action.
    None,
}

/// Match display and local menu state.
pub struct Battlefield {
    /// Local settings screen, independent of the host or guest simulation.
    preferences: Option<Options>,
    /// Presentation state for the current player.
    seat: Option<Seat>,
    /// Identity bound to the active seat.
    identity: Option<(u64, u64, u8)>,
    /// Local presentation time, since the match clock freezes at the result.
    results_since: Option<f64>,
    /// Status text shown over the battlefield.
    pub notice: String,
    /// Pending confirmation state.
    confirm: u8,
    /// Whether the multiplayer action menu is visible.
    popup: bool,
}
impl Drop for Battlefield {
    /// Restore the system pointer when leaving the battlefield.
    fn drop(&mut self) {
        show_mouse(true);
    }
}
impl Battlefield {
    /// Return whether local settings currently own audio playback.
    /// Returns whether the local options menu is open.
    pub fn options_open(&self) -> bool {
        self.preferences.is_some()
    }

    /// Associate a purchase with the local command sequence.
    /// - `id` Assigned command number.
    /// - `port` Purchasing facility when applicable.
    pub fn submitted(&mut self, id: u64, port: Option<Handle>) {
        if let (Some(seat), Some(h)) = (&mut self.seat, port) {
            seat.scene.pending_purchase(id, h)
        }
    }
    /// Resolve pending purchases without adding network-only order notices.
    /// - `results` Local or remote order outcomes.
    pub fn receive(&mut self, results: &mut net::orders::Results) {
        for r in results.drain() {
            if let Some(seat) = &mut self.seat {
                seat.scene.complete_purchase(&r);
            }
        }
    }

    /// Initialize local state for this session.
    /// Returns the initialized state.
    pub fn new() -> Self {
        Self {
            preferences: None,
            results_since: None,
            seat: None,
            identity: None,
            notice: String::new(),
            confirm: 0,
            popup: false,
        }
    }
    /// Deliver visible camera effects and drain local sounds.
    /// - `cues` Events visible to this seat.
    /// Returns the local sound cues to play.
    pub fn feedback(&mut self, cues: &[net::Cue]) -> Vec<openburseg::audio::dispatch::Cue> {
        let Some(seat) = self.seat.as_mut() else {
            return Vec::new();
        };
        for cue in cues {
            if let net::Cue::Shake(n) = cue {
                seat.request_shake(*n)
            }
        }
        seat.sounds()
    }

    /// Export the available replay through the platform's save path.
    ///
    /// - `replay` recording to export if one is available.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&mut self, replay: Option<&net::replay::Archive>) {
        let Some(replay) = replay else {
            self.notice = "Recording unavailable".into();
            return;
        };
        {
            let Some(root) = openburseg::native_storage::data_directory() else {
                self.notice = "No storage".into();
                return;
            };
            let directory = root.join("replays");
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let path = directory.join(format!("{stamp}.obsr"));
            self.notice =
                if std::fs::create_dir_all(directory).is_ok() && replay.save(&path).is_ok() {
                    "Replay saved"
                } else {
                    "Save failed"
                }
                .into()
        }
    }

    /// Render the spectator map independently of gameplay controls.
    /// - `a` Loaded graphics resources.
    /// - `v` Current spectator observation.
    /// - `tick` Playback position.
    /// - `settings` Local display preferences.
    /// - `height` Map area above the toolbar.
    /// - `zoom` Camera magnification.
    /// - `drag` Camera displacement.
    /// Returns success or a rendering error.
    pub(super) fn replay(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        tick: u64,
        settings: &Settings,
        height: f32,
        zoom: &mut f64,
        drag: Vec2,
    ) -> openburseg::assets::Result<()> {
        if self.seat.is_none() {
            self.seat = Some(Seat::new(settings, a, v, tick)?);
        }
        self.seat
            .as_mut()
            .unwrap()
            .replay(a, v, tick, height, zoom, drag)
    }
    /// Display the current match and collect local orders.
    /// - `settings` Local preferences for live presentation.
    /// - `a` Loaded game assets.
    /// - `active` Whether local orders are enabled.
    /// - `tick` Logical simulation tick.
    /// - `v` Filtered player view.
    /// Returns the optional outgoing order or a display error.
    fn present(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        tick: u64,
        active: bool,
        settings: &Settings,
    ) -> openburseg::assets::Result<Option<(Vec<Handle>, Intent)>> {
        let id = (v.identity.room, v.identity.match_id, v.identity.seat);
        if self.identity != Some(id) {
            self.seat = Some(Seat::new(settings, a, v, tick)?);
            self.identity = Some(id);
            self.confirm = 0;
            self.popup = false;
        }
        let seat = self.seat.as_mut().unwrap();
        show_mouse(!active || seat.panel());
        seat.draw(a, v, tick, active, settings)
    }
    /// Draw one battlefield frame and process controls.
    /// - `sound` Local audio output for this frame.
    ///
    /// - `assets` game assets used to draw the view.
    /// - `clock` presentation clock.
    /// - `enabled` whether order controls are enabled.
    /// - `host` whether this player is the host.
    /// - `pending` number of pending orders.
    /// - `ui` UI layout and input state.
    /// - `v` replicated world view for the local seat.
    ///
    /// Returns the action requested during this frame, if any.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        ui: &Ui,
        assets: &GameAssets,
        v: &PlayerWorldView,
        host: bool,
        enabled: bool,
        pending: usize,
        clock: u64,
        sound: &mut Sound,
    ) -> Event {
        clear_background(BLACK);
        if v.status.ending.is_some()
            || v.status.winner.is_some()
            || self.identity != Some((v.identity.room, v.identity.match_id, v.identity.seat))
        {
            if let Some(mut options) = self.preferences.take() {
                options.menu.stop_preview(assets, sound.simulation);
                for command in sound.simulation.take_sound_commands() {
                    sound.output.accept(command);
                }
            }
        }
        if let (Some(options), Some(seat)) = (&mut self.preferences, &mut self.seat) {
            show_mouse(true);
            match options.frame(assets, sound, seat) {
                Ok(true) => return Event::None,
                Ok(false) => {}
                Err(error) => self.notice = error.to_string(),
            }
            self.preferences = None;
            return Event::None;
        }
        if v.status.ending.is_some() {
            self.popup = false;
            self.confirm = 0;
            show_mouse(false);
            if let Err(error) = self.present(assets, v, clock, false, sound.settings) {
                self.notice = error.to_string();
            }
            return Event::None;
        }
        let was_open = self.popup || self.confirm != 0;
        if let Some(winner) = v.status.winner {
            self.popup = false;
            self.confirm = 0;
            show_mouse(true);
            let now = get_time();
            let elapsed = ((now - *self.results_since.get_or_insert(now)) * 50.) as u32;
            match openburseg::presentation::campaign::match_statistics(assets, v, elapsed) {
                Ok(raster) => host::present_live(
                    sound.texture,
                    &raster,
                    ui.x + 10. * ui.scale,
                    ui.y + 48. * ui.scale,
                    2.25 * ui.scale,
                ),
                Err(error) => self.notice = error.to_string(),
            }
            let title = if winner == DRAW {
                "Draw".to_string()
            } else {
                format!(
                    "{} wins",
                    HOUSES[v.settings.houses[winner as usize] as usize]
                )
            };
            ui.rect(740., 200., 220., 224., BG);
            ui.text(750., 226., 20., &title, GOLD);
            ui.text(16., 585., 19., &self.notice, PALE);
            if ui.button(746., 257., 198., "Save replay") {
                return Event::Save;
            }
            if ui.button(746., 297., 198., "Watch replay") {
                return Event::Watch;
            }
            if host && ui.button(746., 337., 198., "Rematch") {
                return Event::Rematch;
            }
            if ui.button(746., 377., 198., "Leave") {
                return Event::Leave;
            }
            return Event::None;
        }
        self.results_since = None;
        if self.confirm != 0 && (ui.back() || ui.pad & 128 != 0) {
            self.confirm = 0;
        } else if (is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::P)
            || ui.pad & 128 != 0)
            && !self.seat.as_ref().is_some_and(Seat::panel)
        {
            self.popup = !self.popup;
            self.confirm = 0;
        } else if self.popup && ui.back() {
            self.popup = false;
        }
        let active = enabled && !was_open && !self.popup && self.confirm == 0 && !v.defeated();
        match self.present(assets, v, clock, active, sound.settings) {
            Ok(Some((ids, intent))) if active => return Event::Issue(ids, intent),
            Ok(_) => {}
            Err(e) => {
                self.notice = e.to_string();
                self.popup = true;
                show_mouse(true);
            }
        }
        if self.popup || !enabled {
            ui.rect(740., 200., 220., 340., BG);
            let title = if v.defeated() {
                "Eliminated".to_string()
            } else {
                format!("Pending orders  {pending}")
            };
            ui.text(750., 226., 18., &title, GOLD);
            ui.text(16., 585., 19., &self.notice, PALE);
        }
        if self.confirm != 0 {
            ui.rect(184., 207., 408., 144., BG);
            ui.text(
                204.,
                251.,
                22.,
                if self.confirm == 1 {
                    "Surrender this seat?"
                } else {
                    "Close the match for everyone?"
                },
                GOLD,
            );
            if ui.button(208., 288., 161., "Confirm") {
                let c = self.confirm;
                self.confirm = 0;
                return if c == 1 {
                    Event::Issue(vec![], Intent::Surrender)
                } else {
                    Event::Leave
                };
            }
            if ui.button(390., 288., 161., "Cancel") {
                self.confirm = 0
            }
            return Event::None;
        }
        if self.popup || !enabled {
            let music = sound.simulation.sound_preferences().music;
            if ui.button(
                746.,
                277.,
                198.,
                if music { "Music   ON" } else { "Music   OFF" },
            ) {
                sound.settings.toggle_music(sound.simulation);
            }
            if ui.button(746., 317., 198., "Options") {
                if let Some(seat) = &mut self.seat {
                    let mut menu = PauseMenu::open_multiplayer(
                        assets,
                        sound.simulation,
                        host::menu_buttons(false, true, Some(openburseg::pause::Screen::Options)),
                    );
                    sound.settings.apply_controls(&mut menu);
                    menu.graphics = seat.graphics(None);
                    self.preferences = Some(Options {
                        menu,
                        clock: Default::default(),
                        edges: 0,
                        pointer: Default::default(),
                    });
                }
            }
            if enabled && ui.button(746., 357., 198., "Surrender") {
                self.confirm = 1
            }
            if ui.button(
                746.,
                397.,
                198.,
                if host { "Close hosted match" } else { "Leave" },
            ) {
                if host {
                    self.confirm = 2
                } else {
                    return Event::Leave;
                }
            }
            if enabled && ui.button(746., 437., 198., "Back") {
                self.popup = false
            }
            return Event::None;
        }

        Event::None
    }
}
