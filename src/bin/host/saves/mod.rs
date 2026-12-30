//! Persistent storage is confined to the graphical host.
use super::*;
use openburseg::save::{Entry, LocalTime, Snapshot};

/// Convert a stored instant using the time zone rules in effect on that date.
/// - `millis` Unix milliseconds.
/// Returns an unavailable label if the platform cannot represent the date.
#[cfg(not(target_arch = "wasm32"))]
#[allow(unsafe_code, reason = "Thread-safe native calendar conversion")]
pub(crate) fn local_time(millis: u64) -> LocalTime {
    let Ok(seconds) = libc::time_t::try_from(millis / 1000) else {
        return LocalTime::default();
    };
    let mut out = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: both pointers remain valid for the call. Only a successful
    // conversion initializes the caller-owned calendar.
    let t = unsafe {
        #[cfg(windows)]
        let ok = libc::localtime_s(out.as_mut_ptr(), &seconds) == 0;
        #[cfg(not(windows))]
        let ok = !libc::localtime_r(&seconds, out.as_mut_ptr()).is_null();
        if !ok {
            return LocalTime::default();
        }
        out.assume_init()
    };
    LocalTime {
        day: t.tm_mday as u8,
        month: (t.tm_mon + 1) as u8,
        year: t.tm_year.rem_euclid(100) as u8,
        hour: t.tm_hour as u8,
        minute: t.tm_min as u8,
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use web::local_time;

#[cfg(all(not(test), not(target_arch = "wasm32")))]
mod native;
#[cfg(all(not(test), not(target_arch = "wasm32")))]
use native as store;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web as store;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod store {
    use std::{cell::RefCell, collections::BTreeMap};
    thread_local! {static DATA:RefCell<BTreeMap<u64,Vec<u8>>>=RefCell::default();}
    pub fn now() -> u64 {
        1700000000000
    }
    pub fn ids() -> Vec<u64> {
        DATA.with(|d| d.borrow().keys().copied().collect())
    }
    pub fn read(id: u64) -> Option<Vec<u8>> {
        DATA.with(|d| d.borrow().get(&id).cloned())
    }
    pub fn write(id: u64, bytes: &[u8]) -> bool {
        DATA.with(|d| d.borrow_mut().insert(id, bytes.to_vec()).is_none())
    }
}

/// Returns checksum-verified records in reverse chronological order.
pub(crate) fn entries() -> Vec<Entry> {
    let mut entries: Vec<_> = store::ids()
        .into_iter()
        .filter_map(|id| {
            let mut entry = Entry::inspect(&store::read(id)?)?;
            entry.local_time = local_time(id);
            (entry.millis == id).then_some(entry)
        })
        .collect();
    entries.sort_unstable_by_key(|e| std::cmp::Reverse(e.millis));
    entries
}

/// Returns a compatible saved mission if available.
/// - `assets` Loaded resources for this session.
/// - `id` Creation timestamp in milliseconds.
pub(crate) fn load(assets: &GameAssets, id: u64) -> Option<Snapshot> {
    Snapshot::decode(assets, &store::read(id)?)
}

/// Write a snapshot with a timestamp newer than the current saves.
/// - `snapshot` Mission state to store.
/// Returns whether the record was written.
fn persist(snapshot: &Snapshot) -> bool {
    let id = store::now().max(
        store::ids()
            .into_iter()
            .max()
            .unwrap_or(0)
            .saturating_add(1),
    );
    snapshot
        .encode(id)
        .is_some_and(|bytes| store::write(id, &bytes))
}

impl Host {
    /// Returns the game state used by manual saves and campaign checkpoints.
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            simulation: self.simulation.clone(),
            control: self.control,
            camera: self.camera,
            navigation: self.navigation.clone(),
            tick: self.tick,
            selection: self.selection,
        }
    }

    /// Capture the paused battlefield and report the storage result in the menu.
    pub(super) fn save_game(&mut self) {
        let saved = persist(&self.snapshot());
        let menu = self.pause_menu.as_mut().unwrap();
        if saved {
            menu.saves = entries();
        }
        menu.message = Some(if saved { "GAME SAVED" } else { "SAVE FAILED" });
    }

    /// Record the next mission as soon as the current mission is won.
    pub(super) fn autosave_victory(&self) {
        if self.simulation.next_victory_stage().is_some() && !persist(&self.snapshot()) {
            eprintln!("OpenBurseg: could not save the next mission");
        }
    }

    /// Restore a paused battlefield or open the briefing after a campaign victory.
    /// - `snapshot` Decoded mission to resume.
    /// Returns whether the mission resumed.
    pub(super) fn restore(&mut self, mut snapshot: Snapshot) -> bool {
        snapshot.simulation.take_sound_commands();
        self.settings.apply_mission(&mut snapshot.simulation);
        let briefing = match snapshot.simulation.next_victory_stage() {
            Some(stage) => {
                let house = snapshot.simulation.world().mission.house;
                match BriefingFlow::begin_campaign(
                    &self.assets,
                    &mut snapshot.simulation,
                    house,
                    stage,
                ) {
                    Ok(flow) => Some(flow),
                    Err(error) => {
                        eprintln!("OpenBurseg: could not restore the next mission: {error}");
                        return false;
                    }
                }
            }
            None => {
                if !snapshot.simulation.resume_pause(&self.assets) {
                    return false;
                }
                None
            }
        };
        self.audio.reset();
        self.audio
            .accept(openburseg::audio::dispatch::Command::SetMode(
                snapshot.simulation.sound_preferences().mode,
            ));
        self.simulation = snapshot.simulation;
        self.camera = snapshot.camera;
        self.navigation = snapshot.navigation;
        self.control = snapshot.control;
        self.tick = snapshot.tick;
        self.selection = snapshot.selection;
        self.cold_entry = false;
        self.mission_entry = None;
        self.house_chooser = None;
        self.briefing_flow = briefing;
        self.finale = None;
        self.ending = None;
        self.pause_menu = None;
        self.settings_opening = None;
        self.settings_fade = None;
        self.pause_edges = 0;
        self.gameplay_edges = 0;
        self.mouse = Default::default();
        self.pending_mouse = None;
        self.camera_mouse = Default::default();
        self.panel_was_open = false;
        self.shown_panel = None;
        self.panel_fade = None;
        self.ordinary_panel = None;
        self.modal_projection = None;
        self.clock.clear();
        self.pause_clock.clear();
        self.sprite_frames = live::MissionFrames::default();
        self.renderer.invalidate();
        #[cfg(not(test))]
        self.refit_battlefield();
        self.gameplay_texture = GameplayTexture::Unavailable;
        self.sprite_frames.seed_mission_entry(
            &self.assets,
            self.simulation.world(),
            self.camera,
            &self.navigation,
            self.simulation.credit().glyphs(),
            self.simulation.display_tick(),
        );
        self.sprite_frames.refresh_cursor(
            &self.assets,
            self.simulation.world(),
            self.camera,
            &self.control,
            &self.navigation,
        );
        if self.briefing_flow.is_some() {
            self.halted = true;
            return true;
        }
        self.halted = finish_input_pass(
            &self.assets,
            &mut self.simulation,
            &mut self.control,
            &mut self.sprite_frames,
            self.camera,
            &mut self.navigation,
            &mut self.tick,
            false,
        );
        true
    }
}

#[cfg(all(test, unix))]
mod calendar_tests {
    use super::*;

    #[test]
    fn local_calendar_uses_the_recorded_dates_offset() {
        // Run in a child so the host's time zone and parallel tests are unaffected.
        if std::env::var_os("OBS_CALENDAR_CHILD").is_none() {
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .env("OBS_CALENDAR_CHILD", "1")
                .env("TZ", "America/New_York")
                .arg("calendar_tests::local_calendar_uses_the_recorded_dates_offset")
                .status()
                .unwrap();
            assert!(status.success());
            return;
        }
        assert_eq!(local_time(1735689600000).to_string(), "31.12.24 19:00");
        assert_eq!(local_time(1719792000000).to_string(), "30.06.24 20:00");
        assert_eq!(local_time(951827696000).to_string(), "29.02.00 07:34");
    }
}
