//! Device-independent in-mission settings controller.
//! Observed display ticks advance modal cursors and palettes, not the world.
mod password;
mod pointer;
pub use password::PasswordEditor;
mod house;
pub use house::HouseChooser;
pub(crate) use house::HouseChooserEntry;

use crate::{
    assets::{AssetError, GameAssets, Result},
    audio::dispatch::Cue,
    campaign::SpecialPassword,
    mission::House,
    presentation::{
        palette::{FadeDirection, ModalWindow, Palette, PaletteFade, RasterFade, MISSION_FADE_DELAY},
        Raster,
    },
    screens::PaletteSource,
    world::scheduler::MissionSimulation,
};

/// The possible key values used by pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Key {
    /// No operation is active.
    #[default]
    Idle,
    /// The start alternative for key.
    Start,
    /// The accept alternative for key.
    Accept,
    /// The up alternative for key.
    Up,
    /// The down alternative for key.
    Down,
    /// The left alternative for key.
    Left,
    /// The right alternative for key.
    Right,
}
impl Key {
    /// Construct the key from the supplied buttons.
    ///
    /// - `buttons` The packed controller button state.
    ///
    /// Returns the constructed key.
    pub fn from_buttons(buttons: u8) -> Self {
        [
            (128, Self::Start),
            (64 | 16 | 32, Self::Accept),
            (1, Self::Up),
            (2, Self::Down),
            (4, Self::Left),
            (8, Self::Right),
        ]
        .into_iter()
        .find_map(|(mask, key)| (buttons & mask != 0).then_some(key))
        .unwrap_or(Self::Idle)
    }
    /// Check the direction condition for the key.
    ///
    /// Returns whether the direction test or action succeeded.
    fn direction(self) -> bool {
        matches!(self, Self::Up | Self::Down | Self::Left | Self::Right)
    }
}

/// The controller used by the pause module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Controller {
    /// The previous stored for this controller.
    previous: u8,
}
impl Controller {
    /// Construct the controller with the supplied initial state.
    ///
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the constructed controller.
    pub fn new(held: u8) -> Self {
        Self { previous: held }
    }
    /// Obtain the last polled buttons for the controller.
    ///
    /// Returns the last polled buttons.
    pub(crate) fn last_polled_buttons(&self) -> u8 {
        self.previous
    }
    /// Suppress held buttons only where the screen's mask requests edges.
    /// Retain the complete sampled byte when switching masks.
    ///
    /// - `held` The controller buttons currently held.
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the buttons.
    pub fn sample_buttons(&mut self, held: u8, mask: u8) -> u8 {
        let edges = held & !(self.previous & mask);
        self.previous = held;
        edges
    }
    /// Obtain the sample for the controller.
    ///
    /// - `held` The controller buttons currently held.
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the sample.
    pub fn sample(&mut self, held: u8, mask: u8) -> Key {
        Key::from_buttons(self.sample_buttons(held, mask))
    }
}

/// The possible confirmation values used by pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmation {
    /// The restart alternative for confirmation.
    Restart,
    /// The another house alternative for confirmation.
    AnotherHouse,
}
/// The possible confirmation wait values used by pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConfirmationWait {
    /// The open alternative for confirmation wait.
    Open(Confirmation),
    /// The approve alternative for confirmation wait.
    Approve(Confirmation),
    /// The decline alternative for confirmation wait.
    Decline,
    /// The restore palette alternative for confirmation wait.
    RestorePalette,
    /// The released alternative for confirmation wait.
    Released(Confirmation),
}

/// The possible password opening values used by pause.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PasswordOpening {
    /// The outgoing alternative for password opening.
    Outgoing(PaletteFade),
    /// The battlefield alternative for password opening.
    Battlefield {
        /// The remaining stored for this battlefield.
        remaining: u16,
        /// The hidden loads stored for this battlefield.
        hidden_loads: usize },
    /// The cursor upload alternative for password opening.
    CursorUpload {
        /// The hidden loads stored for this cursor upload.
        hidden_loads: usize },
    /// The hidden alternative for password opening.
    Hidden(usize),
}
/// The possible screen values used by pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The options alternative for screen.
    Options,
    /// The confirmation alternative for screen.
    Confirmation(Confirmation),
    /// The password alternative for screen.
    Password,
}
/// The possible outcome values used by pause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Save,
    Load(u64),
    /// The operation is active.
    Active,
    /// The resume alternative for outcome.
    Resume,
    /// The reload alternative for outcome.
    Reload {
        /// The house selected for this operation.
        house: House,
        /// The campaign mission number.
        stage: u8 },
    /// The choose house alternative for outcome.
    ChooseHouse,
    /// The enter finale alternative for outcome.
    EnterFinale,
}


/// Shared source color-channel step.
pub use crate::presentation::palette::color_step;

/// Obtain the settings colors for the pause.
///
/// - `assets` The loaded game assets and tables used for this operation.
///
/// Returns the settings colors values in the order shown by the signature.
fn settings_colors(assets: &GameAssets) -> [u16; 64] {
    assets
        .screens
        .menu
        .settings_palette
        .as_slice()
        .try_into()
        .expect("validated palette")
}
/// Obtain the password colors for the pause.
///
/// - `assets` The loaded game assets and tables used for this operation.
///
/// Returns the password colors values in the order shown by the signature.
fn password_colors(assets: &GameAssets) -> [u16; 64] {
    let PaletteSource::Fixed(bank) = assets.screens.screens[10].palette else {
        unreachable!("validated password screen") // coverage-exclude: Screen loading permits caller palettes only on the two battlefield selectors.
    };
    assets.screens.palettes[&bank]
        .as_slice()
        .try_into()
        .expect("validated palette")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Item {
    Sound, Radar, Save, Load, Password, Restart, House,
    Music, Effects, MusicTest, EffectTest, Mix, Back,
    Slot, NextPage, PreviousPage,
}

/// The pause menu used by the pause module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauseMenu {
    pub sound_menu: bool,
    pub(crate) load_page: Option<usize>,
    pub saves: Vec<crate::save::Entry>,
    pub message: Option<&'static str>,
    /// Whether startup applies to this pause menu.
    pub startup: bool,
    /// The screen stored for this pause menu.
    pub screen: Screen,
    /// The option stored for this pause menu.
    pub option: u8,
    /// The cursor vertical coordinate stored for this pause menu.
    pub cursor_y: i16,
    /// The option motion stored for this pause menu.
    option_motion: i16,
    /// The highlighted stored for this pause menu.
    highlighted: u8,
    /// The confirmation horizontal coordinate stored for this pause menu.
    pub confirmation_x: i16,
    /// The confirmation motion stored for this pause menu.
    confirmation_motion: i16,
    /// The confirmation wait associated with this pause menu, when present.
    confirmation_wait: Option<ConfirmationWait>,
    /// Music index recorded for this pause menu.
    pub music_index: usize,
    /// Effect index recorded for this pause menu.
    pub effect_index: usize,
    /// The password stored for this pause menu.
    pub password: PasswordEditor,
    /// The password opening associated with this pause menu, when present.
    password_opening: Option<PasswordOpening>,
    /// The password reveal wait stored for this pause menu.
    password_reveal_wait: u16,
    /// The colors stored for this pause menu.
    pub colors: [u16; 64],
    /// The phase stored for this pause menu.
    phase: u8,
    /// The saved phase stored for this pause menu.
    saved_phase: u8,
    /// Whether blink bright applies to this pause menu.
    blink_bright: bool,
    /// The controller stored for this pause menu.
    controller: Controller,
    /// The preview associated with this pause menu, when present.
    preview: Option<u8>,
    /// The feedback associated with this pause menu, when present.
    feedback: Option<u8>,
    /// The exit fade associated with this pause menu, when present.
    exit_fade: Option<(PaletteFade, Outcome)>,
    /// The settings reentry associated with this pause menu, when present.
    settings_reentry: Option<SettingsReveal>,
    /// The mission reveal associated with this pause menu, when present.
    mission_reveal: Option<PaletteFade>,
}

/// The settings reveal used by the pause module.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SettingsReveal {
    /// The fade stored for this settings reveal.
    fade: PaletteFade,
    /// The black observations stored for this settings reveal.
    black_observations: usize,
    /// The gameplay observations stored for this settings reveal.
    gameplay_observations: u16,
    /// Whether clear pending applies to this settings reveal.
    clear_pending: bool,
}

impl SettingsReveal {
    /// Check the observe condition for the settings reveal.
    ///
    /// - `colors` The colors to update.
    /// - `simulation` The simulation to update.
    ///
    /// Returns whether the observe test or action succeeded.
    fn observe(&mut self, colors: &mut [u16; 64], simulation: &mut MissionSimulation) -> bool {
        if self.fade.finished() {
            return true;
        }
        if self.gameplay_observations != 0 {
            self.gameplay_observations -= 1;
            simulation.modal_gameplay_display_tick();
            return false;
        }
        simulation.pause_interrupt();
        if self.clear_pending {
            self.clear_pending = false;
            return false;
        }
        if self.black_observations != 0 {
            self.black_observations -= 1;
            return false;
        }
        *colors = *self.fade.colors();
        self.fade.observe()
    }
}

/// Settings projects its initial cursor while the window is hidden, then
/// enables the black window and publishes each fade pass on the following
/// display observation. Input and the opening cue wait for the equal pass.
pub struct PauseOpening {
    /// The menu stored for this pause opening.
    menu: PauseMenu,
    /// The reveal stored for this pause opening.
    reveal: SettingsReveal,
}

impl PauseOpening {
    /// Construct the pause opening with the supplied initial state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `held` The controller buttons currently held.
    /// - `startup` Whether startup applies to this operation.
    ///
    /// Returns the constructed pause opening.
    pub fn new(assets: &GameAssets, held: u8, startup: bool) -> Self {
        let mut menu = PauseMenu::options(assets, Controller::new(held), startup);
        // The title's menu reveal leaves its one-observation delay active.
        let delay = if startup { 1 } else { MISSION_FADE_DELAY };
        let fade = PaletteFade::new([0; 64], menu.colors, delay);
        menu.colors = [0; 64];
        Self {
            menu,
            reveal: SettingsReveal {
                fade,
                black_observations: 1,
                gameplay_observations: 0,
                clear_pending: false,
            },
        }
    }

    /// Obtain the menu for the pause opening.
    ///
    /// Returns the menu.
    pub fn menu(&self) -> &PauseMenu {
        &self.menu
    }

    /// Check the observe condition for the pause opening.
    ///
    /// - `simulation` The simulation to update.
    ///
    /// Returns whether the observe test or action succeeded.
    pub fn observe(&mut self, simulation: &mut MissionSimulation) -> bool {
        self.reveal.observe(&mut self.menu.colors, simulation)
    }

    /// Obtain the finish for the pause opening.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    ///
    /// Returns the finish if it is available.
    pub fn finish(
        self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
    ) -> Option<PauseMenu> {
        if !self.reveal.fade.finished() {
            return None;
        }
        let started = simulation.begin_pause(assets);
        (started || self.menu.startup).then_some(self.menu)
    }
}

impl PauseMenu {
    /// Open the pause menu.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the pause menu if it is available.
    pub fn open(assets: &GameAssets, simulation: &mut MissionSimulation, held: u8) -> Option<Self> {
        simulation
            .begin_pause(assets)
            .then(|| Self::options(assets, Controller::new(held), false))
    }
    /// Startup settings omit saving and have
    /// no selected mission owner, no restart and no gameplay resume.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the constructed pause menu.
    pub fn open_startup(assets: &GameAssets, simulation: &mut MissionSimulation, held: u8) -> Self {
        simulation.begin_pause(assets);
        Self::options(assets, Controller::new(held), true)
    }
    /// Obtain the last polled buttons for the pause menu.
    ///
    /// Returns the last polled buttons.
    pub fn last_polled_buttons(&self) -> u8 {
        self.controller.last_polled_buttons()
    }

    /// Check the password opening gameplay condition for the pause menu.
    ///
    /// Returns whether the password opening gameplay test or action succeeded.
    pub fn password_opening_gameplay(&self) -> bool {
        matches!(self.password_opening, Some(PasswordOpening::Battlefield { .. }))
    }

    /// Check the password cursor upload pending condition for the pause menu.
    ///
    /// Returns whether the password cursor upload pending test or action succeeded.
    pub(crate) fn password_cursor_upload_pending(&self) -> bool {
        matches!(self.password_opening, Some(PasswordOpening::CursorUpload { .. }))
    }

    /// Check the settings clear pending condition for the pause menu.
    ///
    /// Returns whether the settings clear pending test or action succeeded.
    pub(crate) fn settings_clear_pending(&self) -> bool {
        self.settings_reentry.as_ref().is_some_and(|reveal| {
            reveal.gameplay_observations == 0 && reveal.clear_pending
        })
    }

    /// The equal-black waits on both sides of the keyboard can run the
    /// retained battlefield callback before the next screen takes over.
    ///
    /// Returns whether the password gameplay wait test or action succeeded.
    pub fn password_gameplay_wait(&self) -> bool {
        self.password_opening_gameplay()
            || self.settings_reentry.as_ref().is_some_and(|reveal| reveal.gameplay_observations != 0)
    }

    /// Record the battlefield poll.
    ///
    /// - `held` The controller buttons currently held.
    pub(crate) fn record_battlefield_poll(&mut self, held: u8) {
        // The next menu inherits the last physical sample when it starts polling.
        self.controller = Controller::new(held);
    }

    /// Obtain the options for the pause menu.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `controller` The controller used by this operation.
    /// - `startup` Whether startup applies to this operation.
    ///
    /// Returns the constructed pause menu.
    fn options(assets: &GameAssets, controller: Controller, startup: bool) -> Self {
        Self {
            startup,
            screen: Screen::Options,
            sound_menu: false,
            load_page: None,
            saves: Vec::new(),
            message: None,
            option: 0,
            cursor_y: 36,
            option_motion: 0,
            highlighted: 0,
            confirmation_x: 112,
            confirmation_motion: 0,
            confirmation_wait: None,
            music_index: 0,
            effect_index: 0,
            password: PasswordEditor::default(),
            password_opening: None,
            password_reveal_wait: 0,
            colors: settings_colors(assets),
            phase: 0,
            saved_phase: 0,
            blink_bright: false,
            controller,
            preview: None,
            feedback: None,
            exit_fade: None,
            settings_reentry: None,
            mission_reveal: None,
        }
    }
    /// Check the moving condition for the pause menu.
    ///
    /// Returns whether the moving test or action succeeded.
    pub fn moving(&self) -> bool {
        if self.exit_fade.is_some() || self.revealing_mission() || self.confirmation_wait.is_some()
            || self.password_opening.is_some() || self.settings_reentry.is_some()
        {
            return true;
        }
        match self.screen {
            Screen::Options => self.option_motion != 0,
            Screen::Confirmation(_) => self.confirmation_motion != 0,
            Screen::Password => self.password_reveal_wait != 0 || self.password.accepted_wait != 0,
        }
    }
    /// Obtain the fade delay for the pause menu.
    ///
    /// Returns the fade delay.
    fn fade_delay(&self) -> u16 {
        if self.startup { 1 } else { MISSION_FADE_DELAY }
    }
    /// Check the closing condition for the pause menu.
    ///
    /// Returns whether the closing test or action succeeded.
    pub(crate) fn closing(&self) -> bool {
        self.exit_fade.is_some()
            || matches!(self.confirmation_wait, Some(ConfirmationWait::Released(_)))
    }
    /// Check the revealing mission condition for the pause menu.
    ///
    /// Returns whether the revealing mission test or action succeeded.
    pub fn revealing_mission(&self) -> bool {
        self.mission_reveal.is_some()
    }
    /// Apply the fade out operation to the pause menu.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `outcome` The outcome used by this operation.
    fn fade_out(&mut self, assets: &GameAssets, outcome: Outcome) {
        let mut shadow = match self.screen {
            Screen::Password => password_colors(assets),
            Screen::Options => settings_colors(assets),
            Screen::Confirmation(_) => {
                let mut colors = settings_colors(assets).map(|v| (v >> 1) & 0xeee);
                colors[49] = 0x666;
                colors
            }
        };
        // The black wrapper reads only the first 33 displayed colors.
        shadow[..33].copy_from_slice(&self.colors[..33]);
        let delay = if self.screen == Screen::Options && outcome == Outcome::Resume {
            1
        } else {
            self.fade_delay()
        };
        let fade = PaletteFade::new(shadow, [0; 64], delay);
        self.exit_fade = Some((fade, outcome));
    }
    /// Apply the feedback operation to the pause menu.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `sound` The sound used by this operation.
    fn feedback(&mut self, assets: &GameAssets, simulation: &mut MissionSimulation, sound: u8) {
        if let Some(old) = self.feedback.replace(sound) {
            simulation.pause_cue(assets, Cue::Stop(old));
        }
        simulation.pause_cue(assets, Cue::Direct(sound));
    }
    /// Stop the preview.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    fn stop_preview(&mut self, assets: &GameAssets, simulation: &mut MissionSimulation) {
        if let Some(old) = self.preview.take() {
            simulation.pause_cue(assets, Cue::Stop(old));
        }
    }
    /// Scroll the tick.
    fn scroll_tick(&mut self) {
        let step = self.option_motion.signum() * 4;
        self.cursor_y += step;
        self.option_motion -= step;
    }
    /// Apply the options tick operation to the pause menu.
    fn options_tick(&mut self) {
        if self.phase & 8 != 0 {
            self.colors[24..30].rotate_left(1);
            self.phase = 0;
        }
        self.phase += 1;
    }
    /// Apply the blink tick operation to the pause menu.
    fn blink_tick(&mut self) {
        if self.phase > 6 {
            self.phase = 0;
            let goal = if self.blink_bright { 0xeee } else { 0x666 };
            self.colors[49] = color_step(self.colors[49], goal);
            if self.colors[49] == goal {
                self.blink_bright = !self.blink_bright;
            }
        }
        self.phase += 1;
    }
    /// Enter the confirmation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    fn enter_confirmation(&mut self, assets: &GameAssets, kind: Confirmation) {
        self.screen = Screen::Confirmation(kind);
        self.confirmation_x = 112;
        self.confirmation_motion = 0;
        self.colors = settings_colors(assets).map(|v| (v >> 1) & 0xeee);
        self.colors[24..32].copy_from_slice(&assets.screens.menu.confirmation_colors);
        self.colors[49] = 0x666;
        self.saved_phase = self.phase;
        self.phase = 0;
        self.blink_bright = false;
    }
    /// Shared cursor and label positions for settings pages.
    pub(crate) fn option_rows(_assets: &GameAssets) -> [i16; 9] {
        std::array::from_fn(|i| 36 + i as i16 * 16)
    }

    pub(crate) const PAGE_SIZE: usize = 6;

    pub(crate) fn pages(&self) -> usize {
        self.saves.len().div_ceil(Self::PAGE_SIZE)
    }

    pub(crate) fn items(&self) -> &'static [Item] {
        use Item::*;
        if let Some(page) = self.load_page {
            let count = (self.saves.len() - page * Self::PAGE_SIZE).min(Self::PAGE_SIZE);
            let rows: &'static [Item] = if self.pages() > 1 {
                &[Slot, Slot, Slot, Slot, Slot, Slot, NextPage, PreviousPage, Back]
            } else {
                &[Slot, Slot, Slot, Slot, Slot, Slot, Back]
            };
            &rows[Self::PAGE_SIZE - count..]
        } else if self.sound_menu {
            &[Music, Effects, MusicTest, EffectTest, Mix, Back]
        } else if self.startup {
            &[Sound, Radar, Load, Password]
        } else {
            &[Sound, Radar, Save, Load, Password, Restart, House]
        }
    }

    fn switch_page(&mut self, sound: bool, load: Option<usize>) {
        self.load_page = load;
        self.sound_menu = sound;
        self.option = 0;
        self.highlighted = 0;
        self.cursor_y = 36;
        self.option_motion = 0;
        self.message = None;
    }

    /// Choose the option.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `key` The input key whose action is being handled.
    ///
    /// Returns the option if it is available.
    fn choose_option(&mut self, assets: &GameAssets, key: Key) -> Option<u8> {
        if self.option_motion != 0 {
            return None;
        }
        let last = self.items().len() as u8 - 1;
        let rows = Self::option_rows(assets);
        match key {
            Key::Up if self.option == 0 => {
                self.option = last;
                self.cursor_y = rows[usize::from(last)];
            }
            Key::Down if self.option == last => {
                self.option = 0;
                self.cursor_y = 36;
            }
            Key::Up => {
                self.option -= 1;
                self.option_motion = rows[usize::from(self.option)] - self.cursor_y;
            }
            Key::Down => {
                self.option += 1;
                self.option_motion = rows[usize::from(self.option)] - self.cursor_y;
            }
            _ => return Some(self.option),
        }
        None
    }
    /// Step the options.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `key` The input key whose action is being handled.
    ///
    /// Returns the options.
    fn step_options(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        key: Key,
    ) -> Outcome {
        if let Some(index) = self.choose_option(assets, key) {
            if index != self.highlighted {
                self.feedback(assets, simulation, 25);
                self.highlighted = index;
            }
            let confirm = key == Key::Accept;
            let toggle = confirm || matches!(key, Key::Left | Key::Right);
            let mut preferences = simulation.sound_preferences();
            use Item::*;
            let item = self.items()[usize::from(index)];
            if key != Key::Idle { self.message = None; }
            if (self.sound_menu || self.load_page.is_some())
                && (key == Key::Start || (item == Back && confirm))
            {
                self.stop_preview(assets, simulation);
                self.switch_page(false, None);
                return Outcome::Active;
            }
            if let Some(page) = self.load_page {
                if matches!(key, Key::Left | Key::Right)
                    || (confirm && matches!(item, NextPage | PreviousPage))
                {
                    let pages = self.pages();
                    let forward = key == Key::Right || (confirm && item == NextPage);
                    let next = if forward { page + 1 } else { page + pages - 1 };
                    self.switch_page(false, Some(next % pages));
                    return Outcome::Active;
                }
                if confirm && item == Slot {
                    return Outcome::Load(self.saves[page * Self::PAGE_SIZE + usize::from(index)].millis);
                }
            }
            match item {
                Sound if confirm => self.switch_page(true, None),
                Save if confirm => return Outcome::Save,
                Load if confirm => {
                    if self.saves.is_empty() {
                        self.message = Some("NO SAVED GAMES");
                    } else {
                        self.switch_page(false, Some(0));
                    }
                }
                Music if toggle => {
                    self.feedback(assets, simulation, 40);
                    preferences.music = !preferences.music;
                    simulation.pause_preferences(preferences);
                    if !preferences.music {
                        self.stop_preview(assets, simulation);
                    }
                }
                Effects if toggle => {
                    self.feedback(assets, simulation, 40);
                    preferences.effects = !preferences.effects;
                    simulation.pause_preferences(preferences);
                }
                Radar if toggle => {
                    simulation.toggle_pause_radar(assets);
                    self.feedback(assets, simulation, 40);
                }
                MusicTest | EffectTest if matches!(key, Key::Left | Key::Right) => {
                    let (value, count) = if item == MusicTest {
                        (
                            &mut self.music_index,
                            assets.audio.maps.music_previews.len(),
                        )
                    } else {
                        (
                            &mut self.effect_index,
                            assets.audio.maps.effect_previews.len(),
                        )
                    };
                    *value = if key == Key::Left {
                        (*value + count - 1) % count
                    } else {
                        (*value + 1) % count
                    };
                    self.feedback(assets, simulation, 40);
                }
                MusicTest if confirm => {
                    if let Some(old) = self.feedback.take() {
                        simulation.pause_cue(assets, Cue::Stop(old));
                    }
                    if preferences.music {
                        simulation.pause_cue(assets, Cue::Stop(self.preview.unwrap_or(255)));
                        let sequence = assets.audio.maps.music_previews[self.music_index].sequence;
                        self.preview = Some(sequence);
                        simulation.pause_cue(assets, Cue::DirectUngated(sequence));
                    }
                }
                EffectTest if confirm => {
                    self.stop_preview(assets, simulation);
                    let sequence = assets.audio.maps.effect_previews[self.effect_index].sequence;
                    self.feedback = Some(sequence);
                    simulation.pause_cue(assets, Cue::Direct(sequence));
                }
                Mix if toggle => {
                    // Keep comparisons free of confirmation sounds and channel stealing.
                    preferences.mode = preferences.mode.cycle(key == Key::Left);
                    simulation.pause_preferences(preferences);
                }
                Password if confirm => {
                    self.feedback(assets, simulation, 40);
                    self.stop_preview(assets, simulation);
                    let mut shadow = settings_colors(assets);
                    shadow[..33].copy_from_slice(&self.colors[..33]);
                    self.password_opening = Some(PasswordOpening::Outgoing(
                        PaletteFade::new(shadow, [0; 64], self.fade_delay()),
                    ));
                    return Outcome::Active;
                }
                Restart | House if confirm => {
                    self.feedback(assets, simulation, 40);
                    // The original waits on the Settings image before
                    // dimming its palette and preparing the question.
                    self.confirmation_wait = Some(ConfirmationWait::Open(if item == Restart {
                        Confirmation::Restart
                    } else {
                        Confirmation::AnotherHouse
                    }));
                    return Outcome::Active;
                }
                _ => {}
            }
        }
        self.scroll_tick();
        self.options_tick();
        if key == Key::Start {
            Outcome::Resume
        } else {
            Outcome::Active
        }
    }
    /// Step the confirmation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `key` The input key whose action is being handled.
    /// - `kind` The entity, resource, or operation type.
    fn step_confirmation(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        key: Key,
        kind: Confirmation,
    ) {
        if self.confirmation_motion == 0 {
            match key {
                Key::Left if self.confirmation_x > 112 => self.confirmation_motion = -68,
                Key::Right if self.confirmation_x < 180 => self.confirmation_motion = 68,
                Key::Accept => {
                    simulation.pause_cue(assets, Cue::Direct(40));
                    // Publish the prompt and the accept sound before
                    // releasing its sprites at the next observation.
                    self.confirmation_wait = Some(if self.confirmation_x == 112 {
                        ConfirmationWait::Approve(kind)
                    } else {
                        ConfirmationWait::Decline
                    });
                }
                _ => {}
            }
        }
        if self.confirmation_motion != 0 {
            let step = self.confirmation_motion.signum() * 4;
            self.confirmation_x += step;
            self.confirmation_motion -= step;
            if self.confirmation_motion == 0 {
                simulation.pause_cue(assets, Cue::Direct(25));
            }
        }
        self.blink_tick();
    }

    /// Exactly one observed menu tick. The mission scheduler is not called,
    /// and its deadline, actor contexts, camera and credit clock are retained.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting `Outcome`, or an error if the operation cannot complete.
    pub fn step(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        held: u8,
    ) -> Result<Outcome> {
        self.step_with_pointer(assets, simulation, held, None)
    }

    /// Advance an observation with an optional pointer movement or click position.
    /// - `assets` Menu assets and navigation geometry.
    /// - `simulation` The paused mission and its audio state.
    /// - `held` The controller buttons currently held.
    /// - `pointer` The new pointer position in logical screen coordinates.
    /// Returns the menu outcome or an error from the pause callback.
    pub fn step_with_pointer(
        &mut self, assets: &GameAssets, simulation: &mut MissionSimulation, held: u8,
        pointer: Option<(i32, i32)>,
    ) -> Result<Outcome> {
        if let Some(reveal) = &mut self.settings_reentry {
            if reveal.observe(&mut self.colors, simulation) {
                self.settings_reentry = None;
                simulation.begin_pause(assets);
            }
            return Ok(Outcome::Active);
        }
        if let Some(reveal) = &mut self.mission_reveal {
            simulation.modal_gameplay_display_tick();
            if !reveal.observe() {
                return Ok(Outcome::Active);
            }
            self.mission_reveal = None;
            if !simulation.finish_pause_reveal(assets) {
                return Err(AssetError::invalid(
                    "pause: random music selection did not converge",
                ));
            }
            return Ok(Outcome::Resume);
        }
        if let Some((fade, outcome)) = &mut self.exit_fade {
            simulation.pause_interrupt();
            self.colors = *fade.colors();
            let finished = fade.observe();
            if !finished {
                return Ok(Outcome::Active);
            }
            let outcome = *outcome;
            self.exit_fade = None;
            if outcome == Outcome::Resume && self.screen == Screen::Password {
                let delay = self.fade_delay();
                let saves = std::mem::take(&mut self.saves);
                *self = Self::options(assets, self.controller, self.startup);
                self.saves = saves;
                let gameplay_observations = if self.startup { 0 } else { delay };
                // Startup has no battlefield image queue, so its equal-black
                // and clear waits are part of the fixed hidden sequence.
                let black_observations = if self.startup { usize::from(delay) + 2 } else { 1 };
                self.settings_reentry = Some(SettingsReveal {
                    fade: PaletteFade::new([0; 64], self.colors, delay),
                    // Equal black still calls the restored mission callback.
                    gameplay_observations,
                    clear_pending: !self.startup,
                    black_observations: black_observations + ModalWindow::Settings.loading_observations(assets),
                });
                self.colors = [0; 64];
                return Ok(Outcome::Active);
            }
            if outcome == Outcome::Resume && !self.startup {
                simulation.prepare_pause_reveal(assets);
                let palette = assets.battlefield.atlas.palette;
                self.mission_reveal = Some(PaletteFade::new(palette, palette, 1));
                return Ok(Outcome::Active);
            }
            return Ok(outcome);
        }
        let password_delay = self.fade_delay();
        if let Some(opening) = &mut self.password_opening {
            match opening {
                PasswordOpening::Outgoing(fade) => {
                    simulation.pause_interrupt();
                    self.colors = *fade.colors();
                    if fade.observe() {
                        let hidden_loads = ModalWindow::Password.loading_observations(assets);
                        *opening = if self.startup {
                            PasswordOpening::Hidden(usize::from(password_delay) + 1 + hidden_loads)
                        } else {
                            PasswordOpening::Battlefield { remaining: password_delay, hidden_loads }
                        };
                    }
                }
                PasswordOpening::Battlefield { remaining, hidden_loads } => {
                    simulation.modal_gameplay_display_tick();
                    *remaining -= 1;
                    if *remaining == 0 {
                        *opening = PasswordOpening::CursorUpload { hidden_loads: *hidden_loads };
                    }
                }
                PasswordOpening::CursorUpload { hidden_loads } => {
                    simulation.pause_interrupt();
                    *opening = PasswordOpening::Hidden(*hidden_loads);
                }
                PasswordOpening::Hidden(remaining) => {
                    simulation.pause_interrupt();
                    *remaining -= 1;
                    if *remaining == 0 {
                        self.password_opening = None;
                        self.screen = Screen::Password;
                        self.password = PasswordEditor::default();
                        self.password_reveal_wait = password_delay;
                        self.colors = password_colors(assets);
                        self.phase = 0;
                        self.blink_bright = false;
                    }
                }
            }
            return Ok(Outcome::Active);
        }
        if self.password_reveal_wait != 0 {
            self.password_reveal_wait -= 1;
            simulation.pause_interrupt();
            return Ok(Outcome::Active);
        }
        if let Some(point) = pointer {
            self.point_at(assets, simulation, point);
        }
        let key = if self.confirmation_wait.is_some()
            || self.screen == Screen::Password && self.password.accepted_wait != 0
        {
            Key::Idle
        } else {
            self.controller.sample(
                held,
                if self.screen == Screen::Password { 0xf0 } else { 0xff },
            )
        };
        let outcome = match self.confirmation_wait.take() {
            Some(ConfirmationWait::Open(kind)) => {
                self.enter_confirmation(assets, kind);
                Outcome::Active
            }
            Some(ConfirmationWait::Approve(kind)) => {
                // 02232E releases the prompt before the outer Settings
                // wait at 021D06. The preview plays through this frame.
                self.confirmation_wait = Some(ConfirmationWait::Released(kind));
                Outcome::Active
            }
            Some(ConfirmationWait::Decline) => {
                self.screen = Screen::Options;
                self.confirmation_wait = Some(ConfirmationWait::RestorePalette);
                Outcome::Active
            }
            Some(ConfirmationWait::RestorePalette) => {
                // The options cursor is visible one observation before the
                // queued palette restores the undimmed interface.
                self.colors = settings_colors(assets);
                self.phase = self.saved_phase;
                self.options_tick();
                Outcome::Active
            }
            Some(ConfirmationWait::Released(Confirmation::Restart)) => Outcome::Reload {
                house: simulation.world().mission.house,
                stage: simulation.world().mission.stage,
            },
            Some(ConfirmationWait::Released(Confirmation::AnotherHouse)) => Outcome::ChooseHouse,
            None => match self.screen {
                Screen::Options => self.step_options(assets, simulation, key),
                Screen::Confirmation(kind) => {
                    self.step_confirmation(assets, simulation, key, kind);
                    Outcome::Active
                }
                Screen::Password => {
                    let waiting = self.password.accepted_wait != 0;
                    let action = self.password.step(assets, simulation, key, self.startup);
                    if !waiting && action == Outcome::Active {
                        self.blink_tick();
                    }
                    action
                }
            },
        };
        simulation.pause_interrupt();
        if outcome != Outcome::Active {
            self.stop_preview(assets, simulation);
            if matches!(self.screen, Screen::Password | Screen::Confirmation(_))
                || outcome == Outcome::Resume
            {
                self.fade_out(assets, outcome);
                return Ok(Outcome::Active);
            } // coverage-exclude: Options emits only Active or Resume, and other screens require the exit fade.
        }
        Ok(outcome)
    }
}


#[cfg(test)]
mod tests;
