//! Source-sized campaign introduction and briefing state. All art and text
//! enter through the extracted asset interface; display time is independent
//! of the suspended mission clock.
mod text;
pub use text::{wrap_text, Choice, ChoiceEvent, MentatText, Portrait, Speech, TextKind, TextPhase};
mod result;
pub use result::{ResultMessage, ResultMessageStep};

mod art;
#[cfg(test)]
pub(crate) use art::tests::{authored_briefing_resources, invalid_briefing_resources};
mod deployment;
use super::bad;
use crate::{
    assets::{GameAssets, Result},
    audio::dispatch::Cue,
    mission::House,
    pause::{Controller, HouseChooser, Key},
    presentation::{
        live::navigation::{Button, Buttons, MissionEntryInput},
        palette::{FadeDirection, PaletteFade, RasterFade, MISSION_FADE_DELAY},
        Raster,
    },
    world::{scheduler::MissionSimulation, scripts::GameRandom},
};
pub use art::{
    BriefingAssets, MapRecord, MentatArt, MentatPiece, RegionPiece, TerritoryArt, TerritoryBanks,
    ZoomParameters,
};
pub use deployment::{scale_region, Deployment, DeploymentPhase, MovingRegion, Zoom};

/// Stages of the phase sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The closing stage of the sequence.
    Closing,
    /// The loading stage of the sequence.
    Loading,
    /// The text stage of the sequence.
    Text,
    /// The choice loading stage of the sequence.
    ChoiceLoading {
        /// The remaining stored for this choice loading.
        remaining: u8,
    },
    /// The choice stage of the sequence.
    Choice(Choice),
    /// The introduction fade stage of the sequence.
    IntroductionFade,
    /// The chooser return stage of the sequence.
    ChooserReturn,
    /// The deployment wait stage of the sequence.
    DeploymentWait {
        /// The remaining stored for this deployment wait.
        remaining: u16,
        /// Whether second applies to this deployment wait.
        second: bool,
    },
    /// The territory stage of the sequence.
    Territory,
}
/// The possible outcome values used by briefing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The operation is active.
    Active,
    /// The choose house alternative for outcome.
    ChooseHouse,
    /// The begin mission alternative for outcome.
    BeginMission {
        /// The house selected for this operation.
        house: House,
        /// The campaign mission number.
        stage: u8,
    },
}

/// The introduction fade used by the briefing module.
#[derive(Debug, Clone)]
struct IntroductionFade {
    /// The color palette used for selection or rendering.
    palette: PaletteFade,
    /// Whether return to chooser applies to this introduction fade.
    return_to_chooser: bool,
}

/// The possible mentat entry values used by briefing.
#[derive(Debug, Clone)]
enum MentatEntry {
    /// The outgoing alternative for mentat entry.
    Outgoing(RasterFade),
    /// The black alternative for mentat entry.
    Black(u16),
}

/// The possible mentat load values used by briefing.
#[derive(Debug, Clone)]
enum MentatLoad {
    /// The blanked alternative for mentat load.
    Blanked(u16),
    /// The reveal alternative for mentat load.
    Reveal(PaletteFade),
}

/// Mentat upload observations used by briefing.
const MENTAT_UPLOAD_OBSERVATIONS: u16 = 14;

impl MentatLoad {
    /// Obtain the begin for the mentat load.
    ///
    /// - `view` The logical game view and its projection into the host window.
    ///
    /// Returns the constructed mentat load.
    fn begin(view: &mut BriefingFlow) -> Self {
        view.colors.fill(0);
        // Equal black, a screen reset, then the map, indicator, sprite
        // list, portrait and font publications. The screen stays black.
        Self::Blanked(MISSION_FADE_DELAY + MENTAT_UPLOAD_OBSERVATIONS)
    }

    /// Obtain the observe for the mentat load.
    ///
    /// - `view` The logical game view and its projection into the host window.
    /// - `data` The data to process.
    ///
    /// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
    fn observe(&mut self, view: &mut BriefingFlow, data: &BriefingAssets) -> Result<bool> {
        match self {
            Self::Blanked(remaining) => {
                view.now = view.now.wrapping_add(1);
                *remaining -= 1;
                if *remaining == 0 {
                    let target = data.backdrop_colors(view.house, view.backdrop_stage())?;
                    let fade = PaletteFade::new([0; 64], target, MISSION_FADE_DELAY);
                    view.colors = *fade.colors();
                    *self = Self::Reveal(fade);
                }
            }
            Self::Reveal(fade) => {
                if view.observe_fade(data, fade) {
                    view.text.initial_deadline = view.now.wrapping_add(30);
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// House introduction -> confirmation -> mission briefing -> optional
/// details -> source deployment waits -> territory dismissal, focus and zoom.
#[derive(Debug, Clone)]
pub struct BriefingFlow {
    /// The house selected for this operation.
    pub house: House,
    /// The campaign mission number.
    pub stage: u8,
    /// The entity, resource, or operation type.
    pub kind: TextKind,
    /// The phase stored for this briefing flow.
    pub phase: Phase,
    /// The text stored for this briefing flow.
    pub text: MentatText,
    /// The banks stored for this briefing flow.
    pub banks: TerritoryBanks,
    /// The colors stored for this briefing flow.
    pub colors: [u16; 64],
    /// The current tick on this operation's clock.
    pub now: u32,
    /// The deployment associated with this briefing flow, when present.
    pub deployment: Option<Deployment>,
    /// The retained phrase stored for this briefing flow.
    retained_phrase: Vec<u8>,
    /// Palette count recorded for this briefing flow.
    palette_count: u8,
    /// Palette index recorded for this briefing flow.
    palette_index: usize,
    /// Choice published offset recorded for this briefing flow.
    pub(crate) choice_published_offset: i16,
    /// The record to process.
    entry: Option<MentatEntry>,
    /// The load associated with this briefing flow, when present.
    load: Option<MentatLoad>,
    /// The introduction fade associated with this briefing flow, when present.
    introduction_fade: Option<IntroductionFade>,
    /// The controller stored for this briefing flow.
    controller: Controller,
    /// Whether from settings applies to this briefing flow.
    from_settings: bool,
    /// The last text button associated with this briefing flow, when present.
    last_text_button: Option<Button>,
}
impl BriefingFlow {
    /// Starting a campaign from the title or its password screen clears
    /// the previous controller sample before the first Mentat poll.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn begin_campaign(
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        house: House,
        stage: u8,
    ) -> Result<Self> {
        Self::begin(assets, sim, house, stage, false, 0)
    }

    /// Obtain the begin for the briefing flow.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `introduction` Whether introduction applies to this operation.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn begin(
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        house: House,
        stage: u8,
        introduction: bool,
        held: u8,
    ) -> Result<Self> {
        let kind = if introduction {
            TextKind::Introduction
        } else {
            TextKind::Briefing
        };
        let now = sim.session_display_tick();
        let mut state = Self::with_kind(&assets.campaign.briefing, house, stage, kind, now, held)?;
        state.colors.fill(0);
        state.entry = Some(MentatEntry::Black(MISSION_FADE_DELAY));
        state.phase = Phase::Closing;
        sim.pause_cue(assets, Cue::DirectUngated(41));
        Ok(state)
    }

    /// Begin the from settings.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn begin_from_settings(
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        house: House,
        stage: u8,
        held: u8,
    ) -> Result<Self> {
        let mut state = Self::begin(assets, sim, house, stage, false, held)?;
        state.from_settings = true;
        Ok(state)
    }
    /// Begin the after chooser.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `house` The house selected for this operation.
    /// - `chooser` The chooser used by this operation.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn begin_after_chooser(
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        house: House,
        chooser: &HouseChooser,
        held: u8,
    ) -> Result<Self> {
        use crate::presentation::pause::{house_choice, house_choice_palette};
        let picture = house_choice(assets, chooser)?;
        let palette = *house_choice_palette(assets)?;
        let mut state = Self::begin(assets, sim, house, 1, true, held)?;
        state.entry = Some(MentatEntry::Outgoing(RasterFade::new(
            picture,
            palette,
            FadeDirection::Black,
        )));
        Ok(state)
    }
    /// Obtain the closing pixel buffer for the briefing flow.
    ///
    /// Returns the closing pixel buffer if it is available.
    pub(crate) fn closing_raster(&self) -> Option<Raster> {
        match &self.entry {
            Some(MentatEntry::Outgoing(fade)) => fade.raster(),
            _ => None,
        }
    }
    /// Construct or update the briefing flow with the supplied kind.
    ///
    /// - `data` The data to process.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `kind` The entity, resource, or operation type.
    /// - `now` The current tick on this operation's clock.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    fn with_kind(
        data: &BriefingAssets,
        house: House,
        stage: u8,
        kind: TextKind,
        now: u32,
        held: u8,
    ) -> Result<Self> {
        let backdrop_stage = stage + u8::from(kind == TextKind::Victory);
        let owners = data.backdrop_owners(house, backdrop_stage)?;
        Ok(Self {
            house,
            stage,
            kind,
            phase: Phase::Text,
            text: MentatText::new(data.phrases(house, stage, kind)?.to_vec(), now)?,
            banks: data.territory.compose(owners)?,
            colors: data.backdrop_colors(house, backdrop_stage)?,
            now,
            deployment: None,
            retained_phrase: Vec::new(),
            palette_count: 0,
            palette_index: 0,
            choice_published_offset: 0,
            entry: None,
            load: None,
            introduction_fade: None,
            controller: Controller::new(held),
            from_settings: false,
            last_text_button: None,
        })
    }
    /// Obtain the backdrop stage for the briefing flow.
    ///
    /// Returns the backdrop stage.
    pub fn backdrop_stage(&self) -> u8 {
        self.stage + u8::from(self.kind == TextKind::Victory)
    }
    /// Begin the loading.
    fn begin_loading(&mut self) {
        self.load = Some(MentatLoad::begin(self));
        self.phase = Phase::Loading;
    }

    /// Check the retains gameplay callback condition for the briefing flow.
    ///
    /// Returns whether the retains gameplay callback test or action succeeded.
    pub fn retains_gameplay_callback(&self) -> bool {
        self.from_settings
            && (self.phase == Phase::Closing
                || matches!(self.load, Some(MentatLoad::Blanked(remaining))
                    if remaining > MENTAT_UPLOAD_OBSERVATIONS))
    }

    /// The text poll writes the command consumed by the first mission
    /// input pass. The choice screen only updates the held-button sample.
    ///
    /// Returns the mission entry input.
    pub fn mission_entry_input(&self) -> MissionEntryInput {
        MissionEntryInput {
            button: self.last_text_button,
            held: self.controller.last_polled_buttons(),
        }
    }
    /// The details entry retains the previous plane until its first phrase
    /// is published; new house/mission entry starts with a cleared plane.
    ///
    /// Returns the visible phrase.
    pub fn visible_phrase(&self) -> &[u8] {
        if self.text.shown == 0 {
            &self.retained_phrase
        } else {
            self.text.phrase()
        }
    }
    /// Tick the palette.
    ///
    /// - `data` The data to process.
    fn tick_palette(&mut self, data: &BriefingAssets) {
        if self.palette_count == 0 {
            self.palette_count = 7;
            for i in 0..4 {
                self.colors[40 + i] =
                    data.territory.normal_palette[40 + (self.palette_index + i) % 4];
            }
            self.palette_index = (self.palette_index + 1) % 4;
        } else {
            self.palette_count -= 1;
        }
    }
    /// Begin the black fade.
    ///
    /// - `data` The data to process.
    ///
    /// Returns the resulting `PaletteFade`, or an error if the operation cannot complete.
    fn begin_black_fade(&mut self, data: &BriefingAssets) -> Result<PaletteFade> {
        // The source captures only the first 33 displayed colors. The
        // rest of the shadow still holds the backdrop's unrotated colors.
        let shadow = data.backdrop_colors(self.house, self.backdrop_stage())?;
        let mut colors = self.colors;
        colors[33..].copy_from_slice(&shadow[33..]);
        Ok(PaletteFade::new(colors, [0; 64], MISSION_FADE_DELAY))
    }
    /// Observe the black fade.
    ///
    /// - `data` The data to process.
    /// - `fade` The fade to update.
    ///
    /// Returns whether the black fade test or action succeeded.
    fn observe_black_fade(&mut self, data: &BriefingAssets, fade: &mut PaletteFade) -> bool {
        if fade.awaiting_publication() {
            self.colors = *fade.colors();
        }
        // The display callback rotates its live colors after the queue.
        self.tick_palette(data);
        self.now = self.now.wrapping_add(1);
        fade.observe()
    }
    /// Observe the fade.
    ///
    /// - `data` The data to process.
    /// - `fade` The fade to update.
    ///
    /// Returns whether the fade test or action succeeded.
    fn observe_fade(&mut self, data: &BriefingAssets, fade: &mut PaletteFade) -> bool {
        // The territory callback writes its four colors independently
        // between full palette publications.
        self.tick_palette(data);
        self.now = self.now.wrapping_add(1);
        let passes = fade.passes();
        let finished = fade.observe();
        if fade.passes() != passes {
            self.colors = *fade.colors();
        }
        finished
    }
    /// Step the briefing flow.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting `Outcome`, or an error if the operation cannot complete.
    pub fn step(
        &mut self,
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        held: u8,
    ) -> Result<Outcome> {
        self.step_with_pointer(assets, sim, held, None)
    }

    /// Advance the briefing with an optional pointer event on the choices.
    /// - `assets` The loaded game assets, including the button layout.
    /// - `sim` The simulation receiving display ticks and audio cues.
    /// - `held` The controller buttons currently held.
    /// - `pointer` The new pointer position in logical screen coordinates.
    /// Returns the briefing outcome or an error from the campaign flow.
    pub fn step_with_pointer(
        &mut self,
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        held: u8,
        pointer: Option<(i32, i32)>,
    ) -> Result<Outcome> {
        let data = &assets.campaign.briefing;
        let mut outcome = Outcome::Active;
        let retained_gameplay = self.retains_gameplay_callback();
        match self.phase {
            Phase::Closing => {
                self.now = self.now.wrapping_add(1);
                let entry = self
                    .entry
                    .as_mut()
                    .ok_or_else(|| bad("missing Mentat entry"))?;
                let finished = match entry {
                    MentatEntry::Outgoing(fade) => fade.observe(),
                    MentatEntry::Black(remaining) => {
                        *remaining -= 1;
                        *remaining == 0
                    }
                };
                if retained_gameplay {
                    sim.retained_gameplay_display_tick();
                } else {
                    sim.pause_interrupt();
                }
                if finished {
                    self.entry = None;
                    sim.begin_mentat_music(assets, self.house);
                    self.begin_loading();
                }
                return Ok(Outcome::Active);
            }
            Phase::Loading => {
                let mut load = self.load.take().ok_or_else(|| bad("missing Mentat load"))?;
                if load.observe(self, data)? {
                    self.phase = Phase::Text;
                } else {
                    self.load = Some(load);
                }
                if retained_gameplay {
                    sim.retained_gameplay_display_tick();
                    return Ok(Outcome::Active);
                }
            }
            Phase::Text => {
                let buttons = self.controller.sample_buttons(held, 0xf0);
                self.last_text_button = Buttons::action(buttons);
                let pressed = Key::from_buttons(buttons) == Key::Accept;
                if self.text.step(
                    self.house,
                    data.house(self.house)?.oscillation_count,
                    self.now,
                    pressed,
                    sim.campaign_random_mut(),
                ) {
                    self.choice_published_offset = 0;
                    self.phase = Phase::ChoiceLoading { remaining: 3 };
                }
                self.tick_palette(data);
                self.now = self.now.wrapping_add(1);
            }
            Phase::ChoiceLoading { remaining } => {
                // The marker and buttons are uploaded separately. The
                // next display observation publishes the revealed sprites.
                self.phase = if remaining > 1 {
                    Phase::ChoiceLoading {
                        remaining: remaining - 1,
                    }
                } else {
                    Phase::Choice(Choice::default())
                };
                self.tick_palette(data);
                self.now = self.now.wrapping_add(1);
            }
            Phase::Choice(mut choice) => {
                self.tick_palette(data);
                self.now = self.now.wrapping_add(1);
                let pointed = if let Some(point) = pointer {
                    art::choice_button_at(&data.house(self.house)?.pieces, point)
                } else {
                    None
                };
                if pointed.is_some_and(|option| choice.point_at(option)) {
                    sim.pause_cue(assets, Cue::Direct(25));
                }
                self.choice_published_offset = choice.marker_offset;
                sim.pause_interrupt();
                let buttons = if choice.motion_left == 0 {
                    self.controller.sample_buttons(held, 0xf0)
                } else {
                    0
                };
                match choice.step(buttons) {
                    ChoiceEvent::None => self.phase = Phase::Choice(choice),
                    ChoiceEvent::Arrived => {
                        sim.pause_cue(assets, Cue::Direct(25));
                        self.phase = Phase::Choice(choice);
                    }
                    ChoiceEvent::Accepted(option) => {
                        sim.pause_cue(assets, Cue::Direct(40));
                        if self.kind == TextKind::Introduction {
                            sim.pause_cue(assets, Cue::Effect(38));
                            let palette = self.begin_black_fade(data)?;
                            self.introduction_fade = Some(IntroductionFade {
                                palette,
                                return_to_chooser: option == 1,
                            });
                            self.phase = Phase::IntroductionFade;
                            return Ok(Outcome::Active);
                        } else if option == 1 {
                            self.retained_phrase = self.visible_phrase().to_vec();
                            self.kind = TextKind::Details;
                            self.text = MentatText::new(
                                data.phrases(self.house, self.stage, self.kind)?.to_vec(),
                                self.now,
                            )?; // coverage-exclude: Briefing assets accept only nonempty phrase lists containing nonempty phrases.
                            self.colors = data.colors(self.house, self.stage)?;
                            self.load = Some(MentatLoad::Reveal(PaletteFade::new(
                                self.colors,
                                self.colors,
                                MISSION_FADE_DELAY,
                            )));
                            self.phase = Phase::Loading;
                        } else {
                            sim.pause_cue(assets, Cue::DirectUngated(41));
                            sim.pause_cue(assets, Cue::Effect(38));
                            self.text.portrait.primary_frame = None;
                            self.text.portrait.speech_frame = None;
                            self.phase = Phase::DeploymentWait {
                                remaining: 60,
                                second: false,
                            };
                        }
                    }
                }
                return Ok(Outcome::Active);
            }
            Phase::IntroductionFade => {
                let mut transition = self
                    .introduction_fade
                    .take()
                    .ok_or_else(|| bad("missing introduction fade"))?;
                if self.observe_black_fade(data, &mut transition.palette) {
                    if transition.return_to_chooser {
                        self.colors.fill(0);
                        self.phase = Phase::ChooserReturn;
                        outcome = Outcome::ChooseHouse;
                    } else {
                        self.kind = TextKind::Briefing;
                        self.text = MentatText::new(
                            data.phrases(self.house, self.stage, self.kind)?.to_vec(),
                            self.now,
                        )?; // coverage-exclude: Briefing assets accept only nonempty phrase lists containing nonempty phrases.
                        self.retained_phrase.clear();
                        self.palette_count = 0;
                        self.palette_index = 0;
                        self.begin_loading();
                    }
                } else {
                    self.introduction_fade = Some(transition);
                }
            }
            Phase::ChooserReturn => return Ok(Outcome::ChooseHouse),
            Phase::DeploymentWait { remaining, second } => {
                self.tick_palette(data);
                self.now = self.now.wrapping_add(1);
                sim.pause_interrupt();
                if remaining > 1 {
                    self.phase = Phase::DeploymentWait {
                        remaining: remaining - 1,
                        second,
                    };
                } else if !second {
                    sim.briefing_deployment_music(assets);
                    self.phase = Phase::DeploymentWait {
                        remaining: 100,
                        second: true,
                    };
                } else {
                    self.deployment = Some(Deployment::new(
                        *data.record(self.house, self.stage)?,
                        self.banks.clone(),
                        self.colors,
                        data.colors(self.house, self.stage)?,
                        self.palette_count,
                        self.palette_index,
                    ));
                    self.phase = Phase::Territory;
                }
                return Ok(Outcome::Active);
            }
            Phase::Territory => {
                let state = self
                    .deployment
                    .as_mut()
                    .ok_or_else(|| bad("missing territory deployment"))?;
                self.now = self.now.wrapping_add(1);
                let previous = state.phase;
                let done = state.step(&data.territory)?;
                sim.pause_interrupt();
                if done {
                    if previous != DeploymentPhase::Returned {
                        sim.pause_cue(assets, Cue::Stop(7));
                    }
                    outcome = Outcome::BeginMission {
                        house: self.house,
                        stage: self.stage,
                    };
                } else if previous == (DeploymentPhase::Finish { remaining: 1 }) {
                    sim.pause_cue(assets, Cue::DirectUngated(41));
                    sim.pause_cue(
                        assets,
                        Cue::MuteTrack {
                            sequence: 7,
                            track: 2,
                        },
                    );
                }
                return Ok(outcome);
            }
        }
        sim.pause_interrupt();
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests;
