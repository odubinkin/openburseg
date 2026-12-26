//! Multiplayer session actions around the shared gameplay display.
use super::*;
use crate::host::{seat::Seat, settings::Settings};
use net::{Handle, PlayerWorldView, DRAW};

/// Action requested by the battlefield UI during one frame.
pub enum Event {
    /// Send an order for the selected actors.
    Issue(Vec<Handle>, Intent),
    /// Leave the current match or playback.
    Leave,
    /// Save the available replay.
    Save,
    /// Request a rematch.
    Rematch,
    /// Continue without emitting an action.
    None,
}

pub struct Battlefield<'a> {
    settings: &'a Settings,
    seat: Option<Seat<'a>>,
    identity: Option<(u64, u64, u8)>,
    pub notice: String,
    confirm: u8,
    options: bool,
    feedback_message: Option<(f64, String)>,
}
impl Drop for Battlefield<'_> {
    fn drop(&mut self) {
        show_mouse(true);
    }
}
impl<'a> Battlefield<'a> {
    pub fn new(settings: &'a Settings) -> Self {
        Self {
            settings,
            seat: None,
            identity: None,
            notice: String::new(),
            confirm: 0,
            options: false,
            feedback_message: None,
        }
    }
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

    pub fn rejected(&mut self) {
        self.feedback_message = Some((get_time() + 3., "Order rejected".into()));
    }

    pub fn partial(&mut self, (ok, total): (usize, usize)) {
        self.feedback_message = Some((
            get_time() + 3.,
            format!("Order applied to {ok}/{total} units"),
        ));
    }
    /// Export the available replay through the platform's save path.
    ///
    /// - `replay` recording to export if one is available.
    pub fn save(&mut self, replay: Option<&Replay>) {
        let Some(replay) = replay else {
            self.notice = "Recording disabled".into();
            return;
        };
        let bytes = replay.encode();
        #[cfg(target_arch = "wasm32")]
        {
            browser::save(&bytes);
            self.notice = "Replay downloaded".into();
        }
        #[cfg(not(target_arch = "wasm32"))]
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
            self.notice = if std::fs::create_dir_all(directory)
                .and_then(|_| std::fs::write(path, bytes))
                .is_ok()
            {
                "Replay saved"
            } else {
                "Save failed"
            }
            .into()
        }
    }

    pub fn replay(&mut self, ui: &Ui, a: &GameAssets, v: &PlayerWorldView, tick: u64) {
        if let Err(error) = self.present(a, v, tick, false) {
            ui.text(16., 35., 20., &error.to_string(), GOLD);
        }
    }
    fn present(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        tick: u64,
        active: bool,
    ) -> openburseg::assets::Result<Option<(Vec<Handle>, Intent)>> {
        let id = (v.identity.room, v.identity.match_id, v.identity.seat);
        if self.identity != Some(id) {
            self.seat = Some(Seat::new(self.settings, a, v, tick)?);
            self.identity = Some(id);
            self.confirm = 0;
            self.options = false;
        }
        let seat = self.seat.as_mut().unwrap();
        show_mouse(!active || seat.panel());
        seat.draw(a, v, tick, active)
    }
    /// Draw one battlefield frame and process controls.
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
    ) -> Event {
        clear_background(BLACK);
        let was_open = self.options || self.confirm != 0;
        if v.status.winner.is_some() {
            self.options = false;
            self.confirm = 0;
        } else if self.confirm != 0 && (ui.back() || ui.pad & 128 != 0) {
            self.confirm = 0;
        } else if (is_key_pressed(KeyCode::Escape) || ui.pad & 128 != 0)
            && !self.seat.as_ref().is_some_and(Seat::panel)
        {
            self.options = !self.options;
            self.confirm = 0;
        } else if self.options && ui.back() {
            self.options = false;
        }
        let active = enabled
            && !was_open
            && !self.options
            && self.confirm == 0
            && v.status.winner.is_none()
            && !v.defeated();
        match self.present(assets, v, clock, active) {
            Ok(Some((ids, intent))) if active => return Event::Issue(ids, intent),
            Ok(_) => {}
            Err(e) => {
                self.notice = e.to_string();
                self.options = true;
                show_mouse(true);
            }
        }
        if let Some((until, message)) = &self.feedback_message {
            if get_time() < *until {
                ui.text(16., 555., 19., message, GOLD);
            }
        }
        if self.options || !enabled || v.status.winner.is_some() {
            ui.rect(740., 200., 220., 340., BG);
            let title = match v.status.winner {
                Some(DRAW) => "Draw".into(),
                Some(n) => format!("{} wins", HOUSES[v.settings.houses[n as usize] as usize]),
                None if v.defeated() => "Eliminated".into(),
                None => format!("Pending orders  {pending}"),
            };
            ui.text(750., 226., 20., &title, GOLD);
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
        if v.status.winner.is_some() {
            ui.text(
                746.,
                442.,
                18.,
                &format!("Income  {}", v.economy.income),
                PALE,
            );
            ui.text(
                746.,
                469.,
                18.,
                &format!("Units lost  {}", v.economy.unit_losses),
                PALE,
            );
            ui.text(
                746.,
                496.,
                18.,
                &format!("Buildings lost  {}", v.economy.structure_losses),
                PALE,
            );
            if ui.button(746., 257., 198., "Save replay") {
                return Event::Save;
            }
            if host && ui.button(746., 297., 198., "Rematch") {
                return Event::Rematch;
            }
            if ui.button(746., 337., 198., "Leave") {
                return Event::Leave;
            }
            return Event::None;
        }
        if self.options || !enabled {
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
                self.options = false
            }
            return Event::None;
        }

        Event::None
    }
}
