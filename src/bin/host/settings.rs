//! User preferences shared by the title and pause menus.
use openburseg::{
    audio::dispatch::SoundMode,
    pause::{Graphics, DISPLAY_EFFECTS, EFFECTS, PIXEL_FILTERS},
    world::scheduler::MissionSimulation,
};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

/// Stored overrides. Missing keys preserve the application's or saved mission's defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Preferences {
    /// Whether to show the radar.
    radar: Option<bool>,
    /// Saved Modern or Classic mouse control override.
    modern_mouse: Option<bool>,
    /// Saved primary-button handedness override.
    left_hand: Option<bool>,
    /// Whether orders against owned buildings are allowed.
    attack_own_base: Option<bool>,
    /// Show the order under the pointer.
    adaptive_cursor: Option<bool>,
    /// Whether to extend battlefield coverage.
    extended: Option<bool>,
    /// Last selected desktop window mode.
    fullscreen: Option<bool>,
    /// HUD size as a percentage of the Classic fit.
    ui_scale: Option<u8>,
    /// Whether to interpolate resolved colors.
    linear: Option<bool>,
    /// Single effect for Classic output.
    effect: Option<usize>,
    /// Explicit Extended graphics settings, when present.
    pixel_filter: Option<usize>,
    /// Saved drawable mask index for Extended graphics.
    display_effect: Option<usize>,
    /// Whether to play music.
    music: Option<bool>,
    /// Whether to play sound effects.
    sound_effects: Option<bool>,
    /// Selected output voicing.
    sound_mix: Option<SoundMode>,
}

impl Preferences {
    /// Capture settings controlled by the menu before or after input.
    /// - `menu` Current display and control preferences.
    /// - `simulation` Mission with the current sound and radar settings.
    /// Returns the current values without runtime display state.
    pub(crate) fn capture(
        menu: &openburseg::pause::PauseMenu,
        simulation: &MissionSimulation,
    ) -> Self {
        let graphics = menu.graphics;
        let sound = simulation.sound_preferences();
        Self {
            modern_mouse: Some(menu.modern_mouse),
            left_hand: Some(menu.left_hand),
            attack_own_base: Some(menu.attack_own_base),
            adaptive_cursor: Some(menu.adaptive_cursor),
            radar: Some(simulation.world().radar_enabled),
            extended: Some(graphics.extended),
            fullscreen: None,
            ui_scale: Some(graphics.ui),
            linear: Some(graphics.linear),
            effect: Some(graphics.effect),
            pixel_filter: Some(graphics.pixel_filter),
            display_effect: Some(graphics.display_effect),
            music: Some(sound.music),
            sound_effects: Some(sound.effects),
            sound_mix: Some(sound.mode),
        }
    }

    /// Parse the values this version of the game understands.
    /// - `text` Settings file contents.
    /// Returns any valid overrides found in the file.
    fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value.trim();
            match key.trim() {
                "mouse_mode" => {
                    settings.modern_mouse = match value {
                        "modern" => Some(true),
                        "classic" => Some(false),
                        _ => None,
                    }
                }
                "left_hand" => settings.left_hand = value.parse().ok(),
                "attack_own_base" => settings.attack_own_base = value.parse().ok(),
                "adaptive_cursor" => settings.adaptive_cursor = value.parse().ok(),
                "radar" => settings.radar = value.parse().ok(),
                "extended" => settings.extended = value.parse().ok(),
                "window_mode" => {
                    settings.fullscreen = match value {
                        "windowed" => Some(false),
                        "fullscreen" => Some(true),
                        _ => None,
                    }
                }
                "ui_scale" => {
                    settings.ui_scale = value.parse().ok().filter(|n| (50..=150).contains(n))
                }
                "linear" => settings.linear = value.parse().ok(),
                "graphics_effect" => settings.effect = named(&EFFECTS, value).or(settings.effect),
                "graphics_pixel_filter" => {
                    settings.pixel_filter = named(&PIXEL_FILTERS, value).or(settings.pixel_filter);
                }
                "graphics_display_effect" => {
                    settings.display_effect =
                        named(&DISPLAY_EFFECTS, value).or(settings.display_effect);
                }
                "music" => settings.music = value.parse().ok(),
                "sound_effects" => settings.sound_effects = value.parse().ok(),
                "sound_mix" => {
                    settings.sound_mix = match value {
                        "clear" => Some(SoundMode::Clear),
                        "balanced" => Some(SoundMode::Balanced),
                        "warm" => Some(SoundMode::Warm),
                        _ => None,
                    };
                }
                _ => {}
            }
        }
        settings
    }

    /// Format the configured overrides as key/value pairs.
    /// Returns the settings text.
    fn encode(self) -> String {
        let mix = self.sound_mix.map(|mode| match mode {
            SoundMode::Clear => "clear",
            SoundMode::Balanced => "balanced",
            SoundMode::Warm => "warm",
        });
        let fields = [
            (
                "mouse_mode",
                self.modern_mouse
                    .map(|v| if v { "modern" } else { "classic" }.to_owned()),
            ),
            ("left_hand", self.left_hand.map(|v| v.to_string())),
            (
                "attack_own_base",
                self.attack_own_base.map(|v| v.to_string()),
            ),
            (
                "adaptive_cursor",
                self.adaptive_cursor.map(|v| v.to_string()),
            ),
            ("radar", self.radar.map(|v| v.to_string())),
            ("extended", self.extended.map(|v| v.to_string())),
            (
                "window_mode",
                self.fullscreen
                    .map(|v| if v { "fullscreen" } else { "windowed" }.to_owned()),
            ),
            ("ui_scale", self.ui_scale.map(|v| v.to_string())),
            ("linear", self.linear.map(|v| v.to_string())),
            (
                "graphics_effect",
                self.effect.map(|v| EFFECTS[v].to_ascii_lowercase()),
            ),
            (
                "graphics_pixel_filter",
                self.pixel_filter
                    .map(|v| PIXEL_FILTERS[v].to_ascii_lowercase()),
            ),
            (
                "graphics_display_effect",
                self.display_effect
                    .map(|v| DISPLAY_EFFECTS[v].to_ascii_lowercase()),
            ),
            ("music", self.music.map(|v| v.to_string())),
            ("sound_effects", self.sound_effects.map(|v| v.to_string())),
            ("sound_mix", mix.map(str::to_owned)),
        ];
        fields
            .into_iter()
            .filter_map(|(key, value)| value.map(|value| format!("{key}={value}\n")))
            .collect()
    }

    /// Merge the settings changed by this menu observation.
    /// - `before` Preferences before processing the input.
    /// - `after` Preferences after processing the input.
    fn update(&mut self, before: Self, after: Self) {
        self.modern_mouse = changed(self.modern_mouse, before.modern_mouse, after.modern_mouse);
        self.left_hand = changed(self.left_hand, before.left_hand, after.left_hand);
        self.attack_own_base = changed(
            self.attack_own_base,
            before.attack_own_base,
            after.attack_own_base,
        );
        self.adaptive_cursor = changed(
            self.adaptive_cursor,
            before.adaptive_cursor,
            after.adaptive_cursor,
        );
        self.radar = changed(self.radar, before.radar, after.radar);
        self.extended = changed(self.extended, before.extended, after.extended);
        self.fullscreen = changed(self.fullscreen, before.fullscreen, after.fullscreen);
        self.ui_scale = changed(self.ui_scale, before.ui_scale, after.ui_scale);
        self.linear = changed(self.linear, before.linear, after.linear);
        // A later Classic edit must not re-seed an already loaded Extended pair.
        if before.effect != after.effect {
            self.pixel_filter = self.pixel_filter.or(before.pixel_filter);
            self.display_effect = self.display_effect.or(before.display_effect);
        }
        self.effect = changed(self.effect, before.effect, after.effect);
        self.pixel_filter = changed(self.pixel_filter, before.pixel_filter, after.pixel_filter);
        self.display_effect = changed(
            self.display_effect,
            before.display_effect,
            after.display_effect,
        );
        self.music = changed(self.music, before.music, after.music);
        self.sound_effects = changed(
            self.sound_effects,
            before.sound_effects,
            after.sound_effects,
        );
        self.sound_mix = changed(self.sound_mix, before.sound_mix, after.sound_mix);
    }
}

/// Look up a saved effect name without regard to ASCII case.
///
/// - `names` Supported names in menu index order.
/// - `value` Text read from the preferences file.
///
/// Returns the index of the first matching name, if any.
fn named(names: &[&str], value: &str) -> Option<usize> {
    names
        .iter()
        .position(|name| name.eq_ignore_ascii_case(value))
}

/// Keep the saved override unless the corresponding menu value changed.
/// - `stored` Previously stored override.
/// - `before` Value before processing the input.
/// - `after` Value after processing the input.
/// Returns the override to keep in the settings file.
fn changed<T: PartialEq>(stored: Option<T>, before: Option<T>, after: Option<T>) -> Option<T> {
    if before == after {
        stored
    } else {
        after
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
#[allow(unsafe_code, reason = "Browser env ABI")]
// SAFETY: the bundled plugin exchanges only scalar values and takes no pointers.
unsafe extern "C" {
    /// Returns -1 if unavailable, 0 if windowed, or 1 if fullscreen.
    safe fn obs_window_mode() -> i32;
    /// Request a browser transition. The next menu tick reads the actual mode.
    /// - `fullscreen` One to enter fullscreen, zero to exit.
    safe fn obs_set_fullscreen(fullscreen: i32);
}

/// In-memory preferences and the desktop file that backs them.
#[derive(Default)]
pub(crate) struct Settings {
    /// File to read and update on desktop.
    path: Option<PathBuf>,
    /// User preferences available in the current session.
    preferences: Preferences,
    /// Multiplayer endpoint, separate from per-frame menu snapshots.
    relay_url: Option<String>,
    /// Last mode observed from the macOS window.
    #[cfg(any(target_os = "macos", test))]
    observed_fullscreen: Option<bool>,
}

impl Settings {
    /// Resolve the initial desktop window mode from the INI file.
    /// Returns true when fullscreen was saved.
    pub(crate) fn start_fullscreen(&self) -> bool {
        self.preferences.fullscreen.unwrap_or(false)
    }

    /// Resolve the mode to display in the Graphics menu.
    /// Returns the current fullscreen state, or none if switching is unavailable.
    pub(crate) fn window_mode(&self) -> Option<bool> {
        #[cfg(target_arch = "wasm32")]
        return match obs_window_mode() {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        };
        #[cfg(any(target_os = "macos", test))]
        if let Some(fullscreen) = self.observed_fullscreen {
            return Some(fullscreen);
        }
        #[cfg(not(target_arch = "wasm32"))]
        Some(self.start_fullscreen())
    }

    /// Observe native fullscreen changes, including the macOS title bar button.
    pub(crate) fn refresh_window_mode(&mut self) {
        #[cfg(all(target_os = "macos", not(test)))]
        if let Some(fullscreen) = super::macos_pointer::fullscreen() {
            self.observe_window_mode(fullscreen);
        }
    }

    /// Apply a change requested by the Graphics menu.
    /// - `mode` The newly selected fullscreen state when a window is available.
    pub(crate) fn request_window_mode(&mut self, mode: Option<bool>) {
        let Some(fullscreen) = mode else { return };
        if self.window_mode() == mode {
            return;
        }
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        macroquad::window::set_fullscreen(fullscreen);
        #[cfg(target_arch = "wasm32")]
        obs_set_fullscreen(i32::from(fullscreen));
        // AppKit transitions asynchronously and reports the mode via the window.
        #[cfg(all(not(target_arch = "wasm32"), any(not(target_os = "macos"), test)))]
        self.save_window_mode(fullscreen);
    }

    /// Save changes from the native window after the first observation.
    /// - `fullscreen` The current AppKit fullscreen state.
    #[cfg(any(target_os = "macos", test))]
    fn observe_window_mode(&mut self, fullscreen: bool) {
        // Establish a baseline while the initial fullscreen animation may still be running.
        if self
            .observed_fullscreen
            .replace(fullscreen)
            .is_some_and(|old| old != fullscreen)
        {
            self.save_window_mode(fullscreen);
        }
    }

    /// Persist the window mode alongside the other preferences.
    /// - `fullscreen` Whether fullscreen should be restored on the next launch.
    #[cfg(any(not(target_arch = "wasm32"), test))]
    fn save_window_mode(&mut self, fullscreen: bool) {
        self.record(
            Preferences {
                fullscreen: self.preferences.fullscreen,
                ..Preferences::default()
            },
            Preferences {
                fullscreen: Some(fullscreen),
                ..Preferences::default()
            },
        );
    }

    #[cfg(test)]
    pub(super) fn with_mouse(modern: bool, left: bool) -> Self {
        let mut settings = Self::read(None);
        settings.preferences.modern_mouse = Some(modern);
        settings.preferences.left_hand = Some(left);
        settings
    }

    /// Resolve the current mouse control mode.
    ///
    /// Returns whether Modern mouse controls are active, defaulting to true.
    pub(crate) fn modern_mouse(&self) -> bool {
        self.preferences.modern_mouse.unwrap_or(true)
    }

    /// Resolve the current primary-button handedness.
    ///
    /// Returns whether the right mouse button is primary, defaulting to false.
    pub(crate) fn left_hand(&self) -> bool {
        self.preferences.left_hand.unwrap_or(false)
    }

    /// Resolve whether attacks on the player's own base are allowed.
    ///
    /// Returns the saved preference, defaulting to true when the setting is absent.
    pub(crate) fn attack_own_base(&self) -> bool {
        self.preferences.attack_own_base.unwrap_or(true)
    }

    /// Existing settings files opt into contextual cursor hints.
    /// Returns whether the cursor follows the input context.
    pub(crate) fn adaptive_cursor(&self) -> bool {
        self.preferences.adaptive_cursor.unwrap_or(true)
    }

    /// Populate the pause menu's controls from saved preferences.
    ///
    /// - `menu` Pause controller that receives the active control choices.
    pub(crate) fn apply_controls(&self, menu: &mut openburseg::pause::PauseMenu) {
        menu.modern_mouse = self.modern_mouse();
        menu.left_hand = self.left_hand();
        menu.attack_own_base = self.attack_own_base();
        menu.adaptive_cursor = self.adaptive_cursor();
    }

    /// Load the user's preferences from the desktop data directory.
    /// Returns the settings for the graphical session.
    pub(crate) fn load() -> Self {
        #[cfg(all(not(test), not(target_arch = "wasm32")))]
        let path =
            openburseg::native_storage::data_directory().map(|root| root.join("settings.ini"));
        #[cfg(any(test, target_arch = "wasm32"))]
        let path = None;
        Self::read(path)
    }

    /// Load overrides from the configured path, if present.
    /// - `path` Settings file path when file storage is enabled.
    /// Returns the current overrides and their storage path.
    pub(super) fn read(path: Option<PathBuf>) -> Self {
        let contents = path
            .as_ref()
            .and_then(|path| match fs::read_to_string(path) {
                Ok(text) => Some(text),
                Err(error) => {
                    if error.kind() != io::ErrorKind::NotFound {
                        eprintln!("OpenBurseg: could not read {}: {error}", path.display());
                    }
                    None
                }
            })
            .unwrap_or_default();
        Self {
            path,
            preferences: Preferences::parse(&contents),
            relay_url: contents
                .lines()
                .filter_map(|line| line.split_once('='))
                .filter(|(key, _)| key.trim() == "relay_url")
                .map(|(_, value)| value.trim())
                .filter(|url| valid_relay(url))
                .next_back()
                .map(str::to_owned),
            ..Self::default()
        }
    }

    /// Overlay the user's settings on a new or loaded mission.
    /// - `simulation` Mission to configure.
    pub(crate) fn apply_mission(&self, simulation: &mut MissionSimulation) {
        let settings = self.preferences;
        let mut sound = simulation.sound_preferences();
        sound.music = settings.music.unwrap_or(sound.music);
        sound.effects = settings.sound_effects.unwrap_or(sound.effects);
        sound.mode = settings.sound_mix.unwrap_or(sound.mode);
        simulation.set_sound_preferences(sound);
        if let Some(radar) = settings.radar {
            simulation.set_radar_preference(radar);
        }
    }

    /// Local radar visibility for a projected network seat.
    /// Returns the saved radar choice, if set.
    #[cfg(not(test))]
    pub(crate) fn radar(&self) -> Option<bool> {
        self.preferences.radar
    }

    /// Overlay persisted display settings on the detected renderer capabilities.
    /// - `current` Renderer capabilities and defaults.
    /// Returns display preferences supported by the current renderer.
    pub(crate) fn graphics(&self, current: Graphics) -> Graphics {
        let settings = self.preferences;
        let seeded_pixel = settings.effect.map(|effect| {
            if effect < PIXEL_FILTERS.len() {
                effect
            } else {
                0
            }
        });
        let seeded_display = settings.effect.map(|effect| {
            if effect < PIXEL_FILTERS.len() {
                0
            } else {
                effect - PIXEL_FILTERS.len() + 1
            }
        });
        Graphics {
            extended: current.native && settings.extended.unwrap_or(current.extended),
            ui: settings.ui_scale.unwrap_or(current.ui),
            linear: settings.linear.unwrap_or(current.linear),
            effect: settings.effect.unwrap_or(current.effect),
            pixel_filter: settings
                .pixel_filter
                .or(seeded_pixel)
                .unwrap_or(current.pixel_filter),
            display_effect: settings
                .display_effect
                .or(seeded_display)
                .unwrap_or(current.display_effect),
            ..current
        }
    }

    /// Save only settings changed by processing menu input.
    /// - `before` Preferences before the menu step.
    /// - `after` Preferences after the menu step.
    pub(crate) fn record(&mut self, before: Preferences, after: Preferences) {
        if before == after {
            return;
        }
        self.preferences.update(before, after);
        self.save();
    }

    /// Toggle the shared music preference without changing other overrides.
    /// - `simulation` Local session used by the options menu.
    pub(crate) fn toggle_music(&mut self, simulation: &mut MissionSimulation) {
        let mut sound = simulation.sound_preferences();
        sound.music = !sound.music;
        simulation.set_sound_preferences(sound);
        self.preferences.music = Some(sound.music);
        self.save();
    }

    /// Return the saved endpoint or the build's default server.
    /// Returns the configured relay endpoint.
    pub(crate) fn relay_url(&self) -> &str {
        self.relay_url.as_deref().unwrap_or_else(|| default_relay())
    }

    /// Remember a menu edit. Clearing the field restores the default.
    /// - `url` Endpoint entered in the multiplayer menu.
    pub(crate) fn save_relay(&mut self, url: &str) {
        if !url.is_empty() && !valid_relay(url) {
            return;
        }
        let value = (!url.is_empty() && url != default_relay()).then_some(url);
        if self.relay_url.as_deref() != value {
            self.relay_url = value.map(str::to_owned);
            self.save();
        }
    }

    /// Write all settings together so other menus preserve the endpoint.
    fn save(&self) {
        if let Some(path) = &self.path {
            let mut contents = self.preferences.encode();
            if let Some(url) = &self.relay_url {
                contents.push_str(&format!("relay_url={url}\n"));
            }
            if let Err(error) = replace(path, &contents) {
                eprintln!("OpenBurseg: could not write {}: {error}", path.display());
            }
        }
    }
}

/// Accept a single printable endpoint without credentials or query data.
/// - `url` Candidate from the settings file or multiplayer menu.
/// Returns whether the endpoint is supported.
fn valid_relay(url: &str) -> bool {
    url.len() <= 160
        && url.bytes().all(|b| b.is_ascii_graphic())
        && !url.contains(['@', '#', '?', '\\'])
        && (url
            .strip_prefix("wss://")
            .is_some_and(|host| !host.is_empty() && !host.starts_with('/'))
            || url
                .strip_prefix("ws://")
                .and_then(|host| host.parse::<std::net::SocketAddr>().ok())
                .is_some_and(|addr| addr.ip().is_loopback()))
}

/// Return the endpoint used before a player chooses another server.
/// Returns the built-in relay endpoint.
fn default_relay() -> &'static str {
    option_env!("BURSEG_RELAY")
        .filter(|url| valid_relay(url))
        .unwrap_or("wss://ob-relay.dubinkin.me")
}

/// Write a complete replacement beside the current file before renaming it.
/// - `path` Destination file under the per-user data directory.
/// - `contents` Complete settings text.
/// Returns whether the replacement was written and renamed successfully.
fn replace(path: &Path, contents: &str) -> io::Result<()> {
    /// Distinguishes successive writes in this process.
    static NEXT_TEMP: AtomicU32 = AtomicU32::new(0);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let number = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
    let temporary = path.with_extension(format!("{}.{}.tmp", std::process::id(), number));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let written = file
        .write_all(contents.as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loaded(text: &str) -> Settings {
        Settings {
            preferences: Preferences::parse(text),
            ..Settings::default()
        }
    }

    #[test]
    fn fullscreen_startup_preserves_the_preference_during_the_native_transition() {
        assert!(!crate::window_config(&loaded("music=false")).fullscreen);
        assert!(!crate::window_config(&loaded("window_mode=unknown")).fullscreen);
        let mut session = loaded("window_mode=fullscreen\nmusic=false");
        assert!(crate::window_config(&session).fullscreen);

        session.observe_window_mode(false);
        assert!(session.start_fullscreen());
        session.observe_window_mode(true);
        assert_eq!(session.window_mode(), Some(true));

        session.observe_window_mode(false);
        assert_eq!(session.window_mode(), Some(false));
        assert!(!crate::window_config(&loaded(&session.preferences.encode())).fullscreen);
        session.observe_window_mode(true);
        assert!(crate::window_config(&loaded(&session.preferences.encode())).fullscreen);
        assert_eq!(session.preferences.music, Some(false));
    }

    #[test]
    fn legacy_effects_seed_both_modes_and_valid_extended_keys_override() {
        for (effect, name) in EFFECTS.into_iter().enumerate() {
            let graphics = loaded(&format!("graphics_effect={name}")).graphics(Graphics::default());
            let extended = match effect {
                5 => (0, 1),
                6 => (0, 2),
                _ => (effect, 0),
            };
            assert_eq!(graphics.effect, effect);
            assert_eq!((graphics.pixel_filter, graphics.display_effect), extended);
        }
        let defaults = Graphics::default();
        assert_eq!(loaded("").graphics(defaults), defaults);
        assert_eq!(
            loaded(
                "graphics_effect=unknown\ngraphics_pixel_filter=none\ngraphics_display_effect=none"
            )
            .graphics(defaults),
            defaults
        );
        let mixed = loaded("graphics_effect=crt\ngraphics_pixel_filter=Scale3x\ngraphics_display_effect=unknown\nui_scale=115");
        let graphics = mixed.graphics(defaults);
        assert_eq!(
            (
                graphics.effect,
                graphics.pixel_filter,
                graphics.display_effect,
                graphics.ui
            ),
            (6, 2, 2, 115)
        );
        let explicit = loaded(
            "graphics_effect=sharpen\ngraphics_pixel_filter=off\ngraphics_display_effect=scanlines",
        );
        let graphics = explicit.graphics(defaults);
        assert_eq!(
            (
                graphics.effect,
                graphics.pixel_filter,
                graphics.display_effect
            ),
            (3, 0, 1)
        );
    }

    #[test]
    fn changing_classic_freezes_an_implicit_extended_pair() {
        let mut session = loaded("graphics_effect=crt\nui_scale=115\nmusic=false");
        let before = Preferences {
            effect: Some(6),
            pixel_filter: Some(0),
            display_effect: Some(2),
            ..Default::default()
        };
        let after = Preferences {
            effect: Some(1),
            ..before
        };
        session.record(before, after);
        let settings = &session.preferences.encode();
        assert!(settings.contains("music=false"));
        let restarted = loaded(settings);
        let graphics = restarted.graphics(Graphics {
            zoom: 92,
            ..Default::default()
        });
        assert_eq!(
            (
                graphics.effect,
                graphics.pixel_filter,
                graphics.display_effect,
                graphics.ui,
                graphics.zoom
            ),
            (1, 0, 2, 115, 92)
        );

        let reset = Preferences {
            effect: Some(0),
            pixel_filter: Some(0),
            display_effect: Some(0),
            ..after
        };
        session.record(after, reset);
        let graphics = session.graphics(Graphics::default());
        assert_eq!(
            (
                graphics.effect,
                graphics.pixel_filter,
                graphics.display_effect
            ),
            (0, 0, 0)
        );
        assert!(session.path.is_none());
    }
}
