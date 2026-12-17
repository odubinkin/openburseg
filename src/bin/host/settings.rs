//! User preferences shared by the title and pause menus.
use openburseg::{
    audio::dispatch::SoundMode,
    pause::{Graphics, EFFECTS},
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
    /// Whether to extend battlefield coverage.
    extended: Option<bool>,
    /// HUD size as a percentage of the Classic fit.
    ui_scale: Option<u8>,
    /// Whether to interpolate resolved colors.
    linear: Option<bool>,
    /// Index of the selected display effect.
    effect: Option<usize>,
    /// Whether to play music.
    music: Option<bool>,
    /// Whether to play sound effects.
    sound_effects: Option<bool>,
    /// Selected output voicing.
    sound_mix: Option<SoundMode>,
}

impl Preferences {
    /// Capture settings controlled by the menu before or after input.
    /// - `graphics` Current display preferences.
    /// - `simulation` Mission with the current sound and radar settings.
    /// Returns the current values without runtime display state.
    pub(crate) fn capture(graphics: Graphics, simulation: &MissionSimulation) -> Self {
        let sound = simulation.sound_preferences();
        Self {
            radar: Some(simulation.world().radar_enabled),
            extended: Some(graphics.extended),
            ui_scale: Some(graphics.ui),
            linear: Some(graphics.linear),
            effect: Some(graphics.effect),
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
                "radar" => settings.radar = value.parse().ok(),
                "extended" => settings.extended = value.parse().ok(),
                "ui_scale" => {
                    settings.ui_scale = value.parse().ok().filter(|n| (50..=150).contains(n))
                }
                "linear" => settings.linear = value.parse().ok(),
                "graphics_effect" => {
                    settings.effect = EFFECTS
                        .iter()
                        .position(|name| name.eq_ignore_ascii_case(value));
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
            ("radar", self.radar.map(|v| v.to_string())),
            ("extended", self.extended.map(|v| v.to_string())),
            ("ui_scale", self.ui_scale.map(|v| v.to_string())),
            ("linear", self.linear.map(|v| v.to_string())),
            (
                "graphics_effect",
                self.effect.map(|v| EFFECTS[v].to_ascii_lowercase()),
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
        self.radar = changed(self.radar, before.radar, after.radar);
        self.extended = changed(self.extended, before.extended, after.extended);
        self.ui_scale = changed(self.ui_scale, before.ui_scale, after.ui_scale);
        self.linear = changed(self.linear, before.linear, after.linear);
        self.effect = changed(self.effect, before.effect, after.effect);
        self.music = changed(self.music, before.music, after.music);
        self.sound_effects = changed(
            self.sound_effects,
            before.sound_effects,
            after.sound_effects,
        );
        self.sound_mix = changed(self.sound_mix, before.sound_mix, after.sound_mix);
    }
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

/// In-memory preferences and the desktop file that backs them.
#[derive(Default)]
pub(crate) struct Settings {
    /// File to read and update on desktop.
    path: Option<PathBuf>,
    /// User preferences available in the current session.
    preferences: Preferences,
}

impl Settings {
    /// Load the user's preferences from the desktop data directory.
    /// Returns the settings for the graphical session.
    pub(super) fn load() -> Self {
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
        let preferences = path
            .as_ref()
            .and_then(|path| match fs::read_to_string(path) {
                Ok(text) => Some(Preferences::parse(&text)),
                Err(error) => {
                    if error.kind() != io::ErrorKind::NotFound {
                        eprintln!("OpenBurseg: could not read {}: {error}", path.display());
                    }
                    None
                }
            })
            .unwrap_or_default();
        Self { path, preferences }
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

    /// Overlay persisted display settings on the detected renderer capabilities.
    /// - `current` Renderer capabilities and defaults.
    /// Returns display preferences supported by the current renderer.
    pub(super) fn graphics(&self, current: Graphics) -> Graphics {
        let settings = self.preferences;
        Graphics {
            extended: current.native && settings.extended.unwrap_or(current.extended),
            ui: settings.ui_scale.unwrap_or(current.ui),
            linear: settings.linear.unwrap_or(current.linear),
            effect: settings.effect.unwrap_or(current.effect),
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
        if let Some(path) = &self.path {
            if let Err(error) = replace(path, &self.preferences.encode()) {
                eprintln!("OpenBurseg: could not write {}: {error}", path.display());
            }
        }
    }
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
