//! File-driven startup presentation with explicit display waits.
use crate::{
    assets::{GameAssets, Result},
    audio::dispatch::{Command, Preferences},
    campaign::briefing::BriefingFlow,
    mission::House,
    pause::{color_step, Controller, HouseChooser, Key},
    presentation::{
        palette::{FadeDirection, Palette, PaletteFade, RasterFade},
        Raster,
    },
    screens::{ScreenAssets, TitlePosition},
    tutorial::{Player, TutorialAssets},
    world::{scheduler::MissionSimulation, scripts::GameRandom, World},
};

/// The menu owns a placeholder world. Only entering a named scenario
/// spends the session's random draws on its constructors.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `house` The house selected for this operation.
/// - `stage` The campaign mission number.
///
/// Returns the scenario simulation, or an error if the operation cannot complete.
pub fn new_session(assets: &GameAssets, house: House, stage: u8) -> Result<MissionSimulation> {
    let world = World::from_assets(assets, house, stage)?;
    let mut simulation = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    simulation.enable_sound(Preferences::default());
    Ok(simulation)
}

/// Destination selected by the startup screens.
pub enum Destination {
    /// End the game session.
    Exit,
    /// Load a mission by its creation timestamp.
    Load(u64),
    /// The choose house alternative for destination.
    ChooseHouse {
        /// The outgoing stored for this choose house.
        outgoing: Raster,
        /// The color palette used for selection or rendering.
        palette: [u16; 64],
    },
    /// The mission alternative for destination.
    Mission(House, u8),
}

/// Begin house selection or the briefing for a named mission.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `simulation` The simulation to update.
/// - `destination` The destination used by this operation.
///
/// Returns the house chooser or mission briefing in its respective tuple slot.
pub fn route_destination(
    assets: &GameAssets,
    simulation: &mut MissionSimulation,
    destination: Destination,
) -> Result<(Option<HouseChooser>, Option<BriefingFlow>)> {
    Ok(match destination {
        Destination::Load(_) | Destination::Exit => (None, None),
        Destination::ChooseHouse { outgoing, palette } => (
            // The game-bank handoff resets the previous controller sample.
            Some(HouseChooser::begin(0, Some((outgoing, palette)))),
            None,
        ),
        Destination::Mission(house, stage) => (
            None,
            Some(BriefingFlow::begin_campaign(
                assets, simulation, house, stage,
            )?),
        ),
    })
}

/// The boot logo used by the startup module.
#[derive(Debug, Clone)]
pub struct BootLogo {
    /// The color palette used for selection or rendering.
    pub palette: [u16; 64],
    /// The number of logical ticks.
    pub ticks: u16,
}
impl BootLogo {
    /// Duration used by boot logo.
    pub const DURATION: u16 = 198;
    /// Construct the boot logo with the supplied initial state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the constructed boot logo.
    pub fn new(assets: &ScreenAssets) -> Self {
        Self {
            palette: assets
                .logo
                .palette
                .as_slice()
                .try_into()
                .expect("validated palette"),
            ticks: 0,
        }
    }
    /// Step the boot logo.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns whether the step test or action succeeded.
    pub fn step(&mut self, assets: &ScreenAssets) -> bool {
        if self.ticks < Self::DURATION {
            self.ticks += 1;
            if self.ticks.is_multiple_of(3) {
                let group = usize::from((self.ticks / 3 - 1) % 22);
                if group < 21 {
                    self.palette[2..13].copy_from_slice(&assets.logo.sweep[20 - group..31 - group]);
                }
            }
        }
        self.ticks == Self::DURATION
    }

    /// Main observes one more display boundary after the logo stops.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    ///
    /// Returns whether the before title test or action succeeded.
    pub fn observe_before_title(
        &mut self,
        assets: &ScreenAssets,
        simulation: &mut MissionSimulation,
    ) -> bool {
        simulation.observe_startup_display();
        if self.ticks == Self::DURATION {
            return true;
        }
        self.step(assets);
        false
    }
}

/// The title fades the caller's screen before taking over the audio bank.
#[derive(Debug, Clone)]
pub struct TitleOpening {
    /// The fade stored for this title opening.
    fade: RasterFade,
    /// The before pending palette associated with this title opening, when present.
    before_pending_palette: Option<Raster>,
}
impl TitleOpening {
    /// Construct the title opening with the supplied initial state.
    ///
    /// - `outgoing` The outgoing used by this operation.
    /// - `palette` The color palette used for selection or rendering.
    /// - `cold` Whether cold applies to this operation.
    ///
    /// Returns the constructed title opening.
    pub fn new(outgoing: Raster, palette: Palette, cold: bool) -> Self {
        Self {
            fade: RasterFade::with_delay(
                outgoing,
                palette,
                FadeDirection::Black,
                if cold { 4 } else { 1 },
            ),
            before_pending_palette: None,
        }
    }
    /// Obtain the after tutorial for the title opening.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `film` The film used by this operation.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn after_tutorial(assets: &TutorialAssets, mut film: Player<'_>) -> Result<Self> {
        let outgoing = crate::presentation::startup::tutorial(assets, &film)?;
        if film.palette() == film.display_palette() {
            return Ok(Self::new(outgoing, *film.display_palette(), false));
        }
        // Start can interrupt a wait before a standalone palette upload
        // publishes. The title's initial drain consumes it before capture.
        film.publish_pending_palette();
        let loaded = crate::presentation::startup::tutorial(assets, &film)?;
        let mut opening = Self::new(loaded, *film.display_palette(), false);
        opening.before_pending_palette = Some(outgoing);
        Ok(opening)
    }
    /// Check the observe condition for the title opening.
    ///
    /// - `simulation` The simulation to update.
    ///
    /// Returns whether the observe test or action succeeded.
    pub fn observe(&mut self, simulation: &mut MissionSimulation) -> bool {
        simulation.observe_startup_display();
        if self.before_pending_palette.take().is_some() {
            false
        } else {
            self.fade.observe()
        }
    }
    /// Obtain the pixel buffer for the title opening.
    ///
    /// Returns the pixel buffer.
    pub fn raster(&self) -> Raster {
        self.before_pending_palette
            .clone()
            .or_else(|| self.fade.raster())
            .expect("title opening retains its authored picture")
    }
}

/// The possible choice values used by startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// End the game session.
    Exit,
    /// Resume the newest saved mission.
    Continue,
    /// The start alternative for choice.
    Start,
    /// Open multiplayer from the title menu.
    Multiplayer,
    /// The options alternative for choice.
    Options,
    /// The tutorial alternative for choice.
    Tutorial,
    /// The timeout alternative for choice.
    Timeout,
}
/// Stages of the phase sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The background loading stage of the sequence.
    BackgroundLoading,
    /// The logo fade stage of the sequence.
    LogoFade,
    /// The logo scroll stage of the sequence.
    LogoScroll,
    /// The foreground loading stage of the sequence.
    ForegroundLoading,
    /// The reveal stage of the sequence.
    Reveal,
    /// The logo hold stage of the sequence.
    LogoHold,
    /// The logo black stage of the sequence.
    LogoBlack,
    /// The present clear stage of the sequence.
    PresentClear,
    /// The present fade stage of the sequence.
    PresentFade,
    /// The present hold stage of the sequence.
    PresentHold,
    /// The present black stage of the sequence.
    PresentBlack,
    /// The present erase stage of the sequence.
    PresentErase,
    /// The scroll end stage of the sequence.
    ScrollEnd,
    /// The choreography setup stage of the sequence.
    ChoreographySetup,
    /// The choreography stage of the sequence.
    Choreography,
    /// The choreography hold stage of the sequence.
    ChoreographyHold,
    /// The menu loading stage of the sequence.
    MenuLoading,
    /// The menu fade stage of the sequence.
    MenuFade,
    /// The menu reveal stage of the sequence.
    MenuReveal,
    /// The menu hold stage of the sequence.
    MenuHold,
    /// The menu text stage of the sequence.
    MenuText,
    /// The menu stage of the sequence.
    Menu,
    /// The cursor cleanup stage of the sequence.
    CursorCleanup,
    /// The exit fade stage of the sequence.
    ExitFade,
    /// The exit stage of the sequence.
    Exit,
    /// The returned stage of the sequence.
    Returned,
}

/// Horizontal animation in pixels. Binary fractions are exactly representable
/// here; the original acceleration is 1/32 pixel per observation.
#[derive(Debug, Clone, Copy)]
struct Scroll {
    /// The position at which to perform the operation.
    position: f64,
    /// The speed stored for this scroll.
    speed: f64,
    /// Whether wrapping applies to this scroll.
    wrapping: bool,
    /// Whether wrap enabled applies to this scroll.
    wrap_enabled: bool,
}
impl Scroll {
    /// Construct the scroll with the supplied initial state.
    ///
    /// Returns the constructed scroll.
    fn new() -> Self {
        Self {
            position: -1.0 / 65536.0,
            speed: 0.5,
            wrapping: true,
            wrap_enabled: true,
        }
    }
    /// Obtain the tick for the scroll.
    ///
    /// Returns the tick.
    fn tick(&mut self) -> i16 {
        if self.wrapping && self.position.floor() < -320.0 {
            if self.wrap_enabled {
                self.position = -1.0 / 65536.0;
            } else {
                self.wrapping = false;
                self.speed = 5.53125;
            }
        }
        let published = self.position.floor() as i16;
        if self.wrapping {
            self.speed += 1.0 / 32.0;
            self.position -= self.speed.min(3.0);
        } else {
            self.speed -= 1.0 / 32.0;
            self.position -= self.speed.clamp(0.5, 3.0);
            if self.position <= -704.0 {
                self.position = -704.0;
                self.speed = 0.5;
            }
        }
        published
    }
}

/// The title used by the startup module.
#[derive(Debug, Clone)]
pub struct Title {
    /// Whether to offer the latest save above Start Game.
    pub can_continue: bool,
    /// The phase stored for this title.
    pub phase: Phase,
    /// The remaining stored for this title.
    pub remaining: u16,
    /// The color palette used for selection or rendering.
    pub palette: [u16; 64],
    /// The foreground stored for this title.
    pub foreground: Vec<u16>,
    /// The scroll horizontal coordinate stored for this title.
    pub scroll_x: [i16; 2],
    /// The option stored for this title.
    pub option: u8,
    /// The idle polls stored for this title.
    pub idle_polls: u16,
    /// Whether cursor visible applies to this title.
    pub cursor_visible: bool,
    /// The scene sprite associated with this title, when present.
    pub scene_sprite: Option<(usize, TitlePosition)>,
    /// Whether choreography loaded applies to this title.
    pub choreography_loaded: bool,
    /// Whether cold applies to this title.
    cold: bool,
    /// Whether skipped applies to this title.
    skipped: bool,
    /// The scroll associated with this title, when present.
    scroll: Option<Scroll>,
    /// The selected entity, cell, or other target.
    target: [u16; 64],
    /// The displayed fade palette associated with this title, when present.
    displayed_fade_palette: Option<[u16; 64]>,
    /// Whether fade equal applies to this title.
    fade_equal: bool,
    /// Fade delay on the clock that advances this title.
    fade_delay: u16,
    /// The exit fade associated with this title, when present.
    exit_fade: Option<PaletteFade>,
    /// The scene stored for this title.
    scene: usize,
    /// The position at which to perform the operation.
    position: usize,
    /// The blink stored for this title.
    blink: u8,
    /// Whether bright applies to this title.
    bright: bool,
    /// The menu wait stored for this title.
    menu_wait: u8,
    /// The controller stored for this title.
    controller: Controller,
    /// The choice associated with this title, when present.
    choice: Option<Choice>,
    /// The preferences stored for this title.
    preferences: Preferences,
    /// The sounds stored for this title.
    sounds: Vec<Command>,
}
/// Vertical position of the main menu.
pub(crate) const MENU_Y: i16 = 152;

impl Title {
    /// Construct the title with the supplied initial state.
    ///
    /// - `_assets` The loaded game assets and tables used for this operation.
    /// - `cold` Whether cold applies to this operation.
    /// - `preferences` The preferences used by this operation.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the constructed title.
    pub fn new(_assets: &ScreenAssets, cold: bool, preferences: Preferences, held: u8) -> Self {
        let palette = [0; 64];
        Self {
            phase: Phase::BackgroundLoading,
            remaining: 7 + 2 + 1,
            palette,
            foreground: vec![0; 4096],
            scroll_x: [0; 2],
            can_continue: false,
            option: 0,
            idle_polls: 900,
            cursor_visible: false,
            scene_sprite: None,
            choreography_loaded: false,
            cold,
            skipped: false,
            scroll: None,
            target: palette,
            displayed_fade_palette: None,
            fade_equal: true,
            fade_delay: 3,
            exit_fade: None,
            scene: 0,
            position: 0,
            blink: 0,
            bright: true,
            menu_wait: 0,
            controller: Controller::new(held),
            choice: None,
            preferences,
            sounds: Vec::new(),
        }
    }
    /// Take the sounds.
    ///
    /// Returns the collection of sounds.
    pub fn take_sounds(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.sounds)
    }
    /// Scroll the position.
    ///
    /// Returns the position if it is available.
    pub fn scroll_position(&self) -> Option<f64> {
        self.scroll.map(|s| s.position)
    }
    /// Display the hidden.
    ///
    /// Returns whether the hidden test or action succeeded.
    pub fn display_hidden(&self) -> bool {
        self.phase == Phase::BackgroundLoading || self.phase == Phase::MenuLoading && !self.cold
    }
    /// Display the palette.
    ///
    /// Returns the palette.
    pub fn display_palette(&self) -> &[u16; 64] {
        self.displayed_fade_palette
            .as_ref()
            .unwrap_or(&self.palette)
    }
    /// Apply the hold operation to the title.
    ///
    /// - `phase` Current stage of the state machine.
    /// - `n` The number of items to process.
    fn hold(&mut self, phase: Phase, n: u16) {
        self.phase = phase;
        self.remaining = n;
    }
    /// Apply the fade operation to the title.
    ///
    /// - `phase` Current stage of the state machine.
    /// - `target` The selected entity, cell, or other target.
    /// - `delay` The delay used by this operation.
    fn fade(&mut self, phase: Phase, target: [u16; 64], delay: u16) {
        // A ranged fade changes the shadow before the next display
        // observation consumes that pass. Keep the previously shown colors.
        self.displayed_fade_palette =
            matches!(phase, Phase::Reveal | Phase::LogoBlack | Phase::MenuReveal)
                .then_some(self.palette);
        self.target = target;
        self.fade_delay = delay;
        self.pass(phase);
    }
    /// Apply the pass operation to the title.
    ///
    /// - `phase` Current stage of the state machine.
    fn pass(&mut self, phase: Phase) {
        self.fade_equal =
            crate::presentation::palette::palette_pass(&mut self.palette, &self.target);
        self.hold(phase, self.fade_delay);
    }
    /// Apply the reveal operation to the title.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `phase` Current stage of the state machine.
    /// - `delay` The delay used by this operation.
    fn reveal(&mut self, assets: &ScreenAssets, phase: Phase, delay: u16) {
        let mut target = self.palette;
        target[16..].copy_from_slice(&assets.title.reveal_colors);
        self.fade(phase, target, delay);
    }
    /// Prepare the menu.
    fn prepare_menu(&mut self) {
        self.scroll = None;
        if self.skipped || !self.cold {
            self.scroll_x[1] = -704;
        }
        self.scroll_x[0] = -512;
        self.scene_sprite = None;
        self.hold(Phase::MenuLoading, 7 + 2 + 1 + 1);
    }
    /// Apply the text operation to the title.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `label` The name used in diagnostics or output.
    /// - `row` The row to read or update.
    /// - `col` The col used by this operation.
    fn text(&mut self, assets: &ScreenAssets, label: usize, row: usize, col: usize) {
        for (i, c) in assets.title.labels[label].bytes().enumerate() {
            self.foreground[row * 128 + col + i] = 0x6480 | u16::from(c & 127);
        }
    }
    /// Apply the menu text operation to the title.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    fn menu_text(&mut self, assets: &ScreenAssets) {
        for (row, &choice) in self.choices().iter().enumerate() {
            for (i, c) in Self::label(assets, choice).bytes().enumerate() {
                self.foreground[(MENU_Y as usize / 8 + row) * 128 + 80 + i] =
                    0x6480 | u16::from(c & 127);
            }
        }
        self.palette[61] = 0;
        self.palette[62] = 0;
        self.hold(Phase::MenuText, 0);
    }
    /// Apply the color pair operation to the title.
    ///
    /// - `phase` Current stage of the state machine.
    fn color_pair(&mut self, phase: Phase) {
        let bright = phase != Phase::PresentBlack;
        let (a, b) = if bright { (0xeee, 0x666) } else { (0, 0) };
        self.palette[61] = color_step(self.palette[61], a);
        if self.palette[61] == a {
            match phase {
                Phase::PresentFade => self.hold(Phase::PresentHold, 200),
                Phase::PresentBlack => self.hold(Phase::PresentErase, 1),
                _ => {
                    self.palette[45] = 0x666;
                    self.palette[47] = 0x666;
                    self.option = 0;
                    self.idle_polls = 900;
                    self.hold(Phase::Menu, 0);
                }
            }
        } else {
            self.palette[62] = color_step(self.palette[62], b);
            self.hold(phase, 3);
        }
    }
    /// Start the scene.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    fn start_scene(&mut self, assets: &ScreenAssets) {
        if self.preferences.music {
            self.sounds.push(Command::Start(10));
        }
        self.position = 0;
        self.scene_sprite = Some((self.scene, assets.title.scenes[self.scene].positions[0]));
        self.hold(Phase::Choreography, 3);
    }
    /// Apply the skip operation to the title.
    ///
    /// - `scene` Whether scene applies to this operation.
    fn skip(&mut self, scene: bool) {
        self.skipped = true;
        if scene {
            self.sounds.push(Command::Stop(10));
            self.palette[16..].fill(0);
        }
        self.prepare_menu();
    }
    /// Tick the scroll.
    fn tick_scroll(&mut self) {
        if let Some(s) = self.scroll.as_mut() {
            self.scroll_x[1] = s.tick();
        }
    }
    /// Finish the choice.
    fn finish_choice(&mut self) {
        if self.preferences.effects {
            self.sounds.push(Command::Start(12));
        }
        self.cursor_visible = false;
        self.hold(Phase::CursorCleanup, 1);
    }

    /// A color ramp starts with an immediate write, before its first wait.
    ///
    /// Returns whether the waits for display test or action succeeded.
    pub fn waits_for_display(&self) -> bool {
        match self.phase {
            Phase::PresentFade | Phase::PresentBlack | Phase::MenuText => self.remaining != 0,
            Phase::Returned => false,
            _ => true,
        }
    }

    /// Returns the title actions in display order.
    fn choices(&self) -> &'static [Choice] {
        use Choice::*;
        let entries: &[Choice] = if option_env!("BURSEG_DISABLE_NETWORK").is_some() {
            &[Continue, Start, Options, Tutorial, Exit]
        } else {
            &[Continue, Start, Options, Tutorial, Multiplayer, Exit]
        };
        &entries[usize::from(!self.can_continue)..]
    }

    /// Returns the title text used for drawing and pointer hit testing.
    /// - `assets` Loaded resources for this session.
    /// - `choice` Action being displayed.
    fn label(assets: &ScreenAssets, choice: Choice) -> &str {
        match choice {
            Choice::Continue => "CONTINUE GAME",
            Choice::Exit => "EXIT GAME",
            Choice::Multiplayer => "MULTIPLAYER",
            Choice::Start => &assets.title.labels[1],
            Choice::Options => &assets.title.labels[2],
            Choice::Tutorial => &assets.title.labels[3],
            Choice::Timeout => "",
        }
    }

    /// Highlight the title menu label under the pointer and reset the idle timer.
    /// - `assets` Title labels used to measure each option.
    /// - `point` The pointer in logical screen coordinates.
    pub fn point_at(&mut self, assets: &ScreenAssets, point: (i32, i32)) {
        let (x, y) = point;
        let y = y.saturating_sub(i32::from(MENU_Y));
        if self.phase != Phase::Menu
            || self.choice.is_some()
            || !(0..self.choices().len() as i32 * 8).contains(&y)
        {
            return;
        }
        let option = (y / 8) as u8;
        let label_width = Self::label(assets, self.choices()[usize::from(option)]).len() as i32 * 8;
        if !(120..128 + label_width).contains(&x) {
            return;
        }
        self.idle_polls = 900;
        if self.option != option {
            self.option = option;
            self.sounds.push(Command::Start(11));
        }
    }

    /// Title controls are sampled only at the original wait/poll boundaries.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the step if it is available.
    pub fn step(&mut self, assets: &ScreenAssets, held: u8) -> Option<Choice> {
        use Phase::*;
        if self.phase == Returned {
            return self.choice;
        }
        if let Some(fade) = self.exit_fade.as_mut() {
            self.palette = *fade.colors();
            if fade.observe() {
                self.exit_fade = None;
                // 004352 restores the display while the palette is black.
                self.hold(Exit, 15);
            }
            return None;
        }
        if matches!(
            self.phase,
            LogoFade | Reveal | LogoBlack | MenuFade | MenuReveal
        ) {
            if let Some(displayed) = &mut self.displayed_fade_palette {
                *displayed = self.palette;
            }
            self.tick_scroll();
            self.remaining -= 1;
            if self.remaining != 0 {
                return None;
            }
            if !self.fade_equal {
                self.pass(self.phase);
                return None;
            }
            self.displayed_fade_palette = None;
            match self.phase {
                LogoFade => {
                    self.scroll = Some(Scroll::new());
                    self.hold(LogoScroll, 200);
                }
                Reveal => self.hold(LogoHold, 300),
                LogoBlack => self.hold(PresentClear, 1),
                MenuFade => self.reveal(assets, MenuReveal, 1),
                MenuReveal => {
                    if self.cold && !self.skipped {
                        self.hold(MenuHold, 200)
                    } else {
                        self.menu_text(assets)
                    }
                }
                _ => unreachable!(), // coverage-exclude: This match follows the fade-phase guard and covers all phases allowed by it.
            }
            return None;
        }
        match self.phase {
            PresentFade | PresentBlack | MenuText => {
                if self.remaining != 0 {
                    self.tick_scroll();
                    self.remaining -= 1;
                    if self.remaining != 0 {
                        return None;
                    }
                }
                self.color_pair(self.phase);
            }
            Menu => {
                if self.menu_wait == 0 {
                    let key = self.controller.sample(held, 0x7f);
                    if matches!(key, Key::Up | Key::Down) {
                        self.idle_polls = 900;
                    }
                    self.idle_polls -= 1;
                    if self.idle_polls == 0 {
                        self.choice = Some(Choice::Timeout);
                    } else {
                        match key {
                            Key::Up | Key::Down => {
                                let count = self.choices().len() as u8;
                                let delta = if key == Key::Up { count - 1 } else { 1 };
                                self.option = (self.option + delta) % count;
                                self.sounds.push(Command::Start(11));
                            }
                            Key::Accept | Key::Start => {
                                self.choice = Some(self.choices()[usize::from(self.option)])
                            }
                            _ => {}
                        }
                    }
                    self.cursor_visible = true;
                    self.menu_wait = 2;
                }
                self.menu_wait -= 1;
                if self.menu_wait == 0 {
                    if self.blink > 2 {
                        self.blink = 0;
                        let goal = if self.bright { 0xeee } else { 0x666 };
                        self.palette[45] = color_step(self.palette[45], goal);
                        if self.palette[45] == goal {
                            self.bright = !self.bright;
                        }
                    }
                    self.blink += 1;
                    if self.choice.is_some() {
                        self.finish_choice();
                    }
                }
            }
            ScrollEnd => {
                self.tick_scroll();
                if self.controller.sample_buttons(held, 0xe0) & 0xf0 != 0 {
                    self.skip(false);
                } else if self.scroll.is_some_and(|s| s.position <= -704.0) {
                    self.scroll = None;
                    self.palette[16..].copy_from_slice(&assets.title.steady_colors);
                    self.hold(ChoreographySetup, 61);
                }
            }
            Choreography | ChoreographyHold | PresentHold => {
                self.tick_scroll();
                let scene = self.phase == Choreography;
                let pressed = self.controller.sample_buttons(held, 0xe0) & 0xf0 != 0;
                if !scene {
                    self.controller = Controller::default();
                }
                if pressed {
                    self.skip(scene);
                } else {
                    self.remaining -= 1;
                    if self.remaining == 0 {
                        match self.phase {
                            Choreography => {
                                self.position += 1;
                                if self.position < assets.title.scenes[self.scene].positions.len() {
                                    self.scene_sprite = Some((
                                        self.scene,
                                        assets.title.scenes[self.scene].positions[self.position],
                                    ));
                                    self.hold(Choreography, 3);
                                } else if self.scene < 2 {
                                    self.scene += 1;
                                    self.start_scene(assets);
                                } else {
                                    // The script releases its slot, but the
                                    // last published list survives the palette
                                    // blackout until the menu reloads it.
                                    self.palette[16..].fill(0);
                                    self.hold(ChoreographyHold, 180);
                                }
                            }
                            ChoreographyHold => self.prepare_menu(),
                            _ => self.hold(PresentBlack, 0),
                        }
                    }
                }
            }
            BackgroundLoading => {
                self.remaining -= 1;
                if self.remaining == 0 {
                    self.palette.copy_from_slice(&assets.palettes[&12]);
                    if self.preferences.music {
                        self.sounds.push(Command::Start(0));
                    }
                    if self.cold {
                        self.fade(LogoFade, self.palette, 3);
                    } else {
                        self.prepare_menu();
                    }
                }
            }
            ForegroundLoading | MenuLoading => {
                let menu = self.phase == MenuLoading;
                self.tick_scroll();
                self.remaining -= 1;
                match (self.remaining, menu) {
                    (3 | 2, true) | (2 | 1, false) => {
                        let map = &assets.maps[&13].words;
                        let half = map.len() / 2;
                        let start = if self.remaining == 2 + u16::from(menu) {
                            0
                        } else {
                            half
                        };
                        self.foreground[start..start + half]
                            .copy_from_slice(&map[start..start + half]);
                    }
                    (1, true) => self.palette.copy_from_slice(&assets.palettes[&12]),
                    (0, true) if self.cold => self.reveal(assets, MenuReveal, 1),
                    (0, true) => self.fade(MenuFade, self.palette, 3),
                    (0, false) => {
                        self.palette.copy_from_slice(&assets.palettes[&12]);
                        self.reveal(assets, Reveal, 3);
                    }
                    _ => {}
                }
            }
            _ => {
                self.tick_scroll();
                self.remaining -= 1;
                if self.remaining != 0 {
                    return None;
                }
                match self.phase {
                    LogoScroll => {
                        self.scroll_x[0] = 0;
                        self.hold(ForegroundLoading, 7 + 2 + 1);
                    }
                    LogoHold => {
                        let mut target = self.palette;
                        target[16..].fill(0);
                        self.fade(LogoBlack, target, 3);
                    }
                    PresentClear => {
                        self.foreground.fill(0);
                        self.text(assets, 0, 14, 16);
                        self.hold(PresentFade, 0);
                    }
                    PresentErase => {
                        self.foreground.fill(0);
                        if let Some(s) = self.scroll.as_mut() {
                            s.wrap_enabled = false;
                        }
                        self.hold(ScrollEnd, 0);
                    }
                    ChoreographySetup => {
                        self.choreography_loaded = true;
                        self.start_scene(assets);
                    }
                    MenuHold => self.menu_text(assets),
                    CursorCleanup => {
                        if self.cold || self.choice != Some(Choice::Start) {
                            self.sounds.push(Command::Start(41));
                        }
                        self.sounds.push(Command::Stop(0));
                        // 0179B4 captures the first 33 displayed colors and
                        // leaves the upper shadow untouched. Menu flashing and
                        // the label ramp modify only the published colors.
                        let mut shadow = self.palette;
                        shadow[45] = 0x666;
                        shadow[61..=62].fill(0);
                        self.exit_fade = Some(PaletteFade::new(shadow, [0; 64], self.fade_delay));
                        self.hold(ExitFade, self.fade_delay);
                    }
                    Exit => {
                        self.phase = Returned;
                        return self.choice;
                    }
                    _ => unreachable!(), // coverage-exclude: The preceding phase dispatch and the fade guard handle all other phases.
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests;
