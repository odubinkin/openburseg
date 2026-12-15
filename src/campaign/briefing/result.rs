//! Result-message timing and transitions after a mission.

use super::*;

/// The outcome text has no yes/no choice or deployment. Its return
/// opens a separate acknowledgement loop; that tick's input cannot also
/// acknowledge the completed message.
#[derive(Debug, Clone)]
pub struct ResultMessage {
    /// The logical game view and its projection into the host window.
    pub view: BriefingFlow,
    /// Whether awaiting ack applies to this result message.
    pub awaiting_ack: bool,
    /// The phase stored for this result message.
    phase: ResultMessagePhase,
}

/// Stages of the result message sequence.
#[derive(Debug, Clone)]
pub(super) enum ResultMessagePhase {
    /// The entry black stage of the sequence.
    EntryBlack(u16),
    /// The loading stage of the sequence.
    Loading(MentatLoad),
    /// The text stage of the sequence.
    Text,
    /// The exit stage of the sequence.
    Exit(PaletteFade),
    /// The cleared stage of the sequence.
    Cleared,
}

/// The possible result message step values used by result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultMessageStep {
    /// The operation is active.
    Active,
    /// The stop entry sound alternative for result message step.
    StopEntrySound,
    /// The cleared alternative for result message step.
    Cleared,
}

impl ResultMessage {
    /// Obtain the begin for the result message.
    ///
    /// - `data` The data to process.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `won` Whether won applies to this operation.
    /// - `now` The current tick on this operation's clock.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn begin(
        data: &BriefingAssets,
        house: House,
        stage: u8,
        won: bool,
        now: u32,
    ) -> Result<Self> {
        let kind = if won {
            TextKind::Victory
        } else {
            TextKind::Defeat
        };
        let mut view = BriefingFlow::with_kind(data, house, stage, kind, now, 0)?;
        view.colors.fill(0);
        Ok(Self {
            view,
            awaiting_ack: false,
            phase: ResultMessagePhase::EntryBlack(MISSION_FADE_DELAY),
        })
    }

    /// Check the observes ceremony clock condition for the result message.
    ///
    /// Returns whether the observes ceremony clock test or action succeeded.
    pub(in crate::campaign) fn observes_ceremony_clock(&self) -> bool {
        matches!(self.phase, ResultMessagePhase::EntryBlack(_))
            || matches!(self.phase, ResultMessagePhase::Loading(MentatLoad::Blanked(remaining))
                if remaining > MENTAT_UPLOAD_OBSERVATIONS)
    }

    /// Step the result message.
    ///
    /// - `data` The data to process.
    /// - `rng` The random number generator from which to draw.
    /// - `ack` Whether ack applies to this operation.
    ///
    /// Returns the resulting `ResultMessageStep`, or an error if the operation cannot complete.
    pub fn step(
        &mut self,
        data: &BriefingAssets,
        rng: &mut GameRandom,
        ack: bool,
    ) -> Result<ResultMessageStep> {
        use ResultMessagePhase::*;
        let view = &mut self.view;
        let mut event = ResultMessageStep::Active;
        match &mut self.phase {
            EntryBlack(remaining) => {
                view.now = view.now.wrapping_add(1);
                *remaining -= 1;
                if *remaining == 0 {
                    self.phase = Loading(MentatLoad::begin(view));
                    event = ResultMessageStep::StopEntrySound;
                }
            }
            Loading(load) => {
                if load.observe(view, data)? {
                    self.phase = Text;
                }
            }
            Text => {
                view.tick_palette(data);
                if self.awaiting_ack {
                    view.now = view.now.wrapping_add(1);
                    if ack {
                        self.awaiting_ack = false;
                        self.phase = Exit(view.begin_black_fade(data)?);
                    }
                } else {
                    self.awaiting_ack = view.text.step(
                        view.house,
                        data.house(view.house)?.oscillation_count,
                        view.now,
                        ack,
                        rng,
                    );
                    view.now = view.now.wrapping_add(1);
                }
            }
            Exit(fade) => {
                if view.observe_black_fade(data, fade) {
                    view.colors.fill(0);
                    self.phase = Cleared;
                    event = ResultMessageStep::Cleared;
                }
            }
            Cleared => event = ResultMessageStep::Cleared,
        }
        Ok(event)
    }
}
