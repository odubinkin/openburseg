//! Briefing text wrapping, portrait animation, and prompt selection.

use super::*;

/// Supported types of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKind {
    /// The introduction alternative for text kind.
    Introduction,
    /// The briefing alternative for text kind.
    Briefing,
    /// The details alternative for text kind.
    Details,
    /// The victory alternative for text kind.
    Victory,
    /// The defeat alternative for text kind.
    Defeat,
}

/// Check the delimiter condition for the text.
///
/// - `b` The second operand.
///
/// Returns whether the delimiter test or action succeeded.
pub(super) fn delimiter(b: u8) -> bool {
    matches!(b, b'.' | b'!' | b'?' | b'\r')
}

/// Sentence boundaries and word wrapping are distinct. A width-induced
/// carriage return stays in the same phrase, whereas source punctuation
/// or an explicit carriage return terminates a phrase.
///
/// - `input` The input to interpret or dispatch.
/// - `width` The width of the requested area.
///
/// Returns the computed value, or an error if the operation cannot complete.
pub fn wrap_text(input: &[u8], width: usize) -> Result<Vec<Vec<u8>>> {
    if input.is_empty()
        || input.len() >= 4096
        || width == 0
        || width > 80
        || !delimiter(*input.last().unwrap())
        || input
            .iter()
            .any(|b| !(b.is_ascii_graphic() || matches!(b, b' ' | b'\r' | b'\n')))
    {
        return Err(bad("invalid briefing text"));
    }
    let mut phrases = Vec::new();
    let mut phrase = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let start = i;
        let out = phrase.len();
        let mut count = 0;
        while i < input.len() && !delimiter(input[i]) && count < width {
            phrase.push(input[i]);
            i += 1;
            count += 1;
            if input.get(i).is_some_and(|b| matches!(b, b'\n' | b'\r')) {
                count = 0;
            }
        }
        if count >= width {
            while input.get(i) != Some(&b' ') {
                if i == start || phrase.len() == out {
                    return Err(bad("briefing word exceeds line width"));
                }
                i -= 1;
                phrase.pop();
            }
            i += 1;
            phrase.push(b'\r');
        }
        if i < input.len() && delimiter(input[i]) {
            phrase.push(input[i]);
            i += 1;
            phrases.push(std::mem::take(&mut phrase));
        }
    }
    if !phrase.is_empty() || phrases.is_empty() {
        return Err(bad("briefing phrase boundary")); // coverage-exclude: Validated input ends in a delimiter. Each delimiter pushes the phrase and empties the buffer.
    }
    Ok(phrases)
}

/// The possible speech values used by text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speech {
    /// No operation is active.
    Idle,
    /// The speaking alternative for speech.
    Speaking,
    /// The reading alternative for speech.
    Reading,
}
/// Stages of the text sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextPhase {
    /// The delay stage of the sequence.
    Delay,
    /// The start phrase stage of the sequence.
    StartPhrase,
    /// The reading stage of the sequence.
    Reading,
    /// The finish stage of the sequence.
    Finish,
    /// The return stage of the sequence.
    Return,
    /// The returned stage of the sequence.
    Returned,
}

/// Pose indices, transition poses and three independent logical deadlines.
/// The optional drawn frame records whether the source has published art.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Portrait {
    /// The primary stored for this portrait.
    pub primary: u8,
    /// The pending stored for this portrait.
    pub pending: u8,
    /// The secondary stored for this portrait.
    pub secondary: u8,
    /// The oscillation stored for this portrait.
    pub oscillation: i16,
    /// The primary frame associated with this portrait, when present.
    pub primary_frame: Option<u8>,
    /// The speech frame associated with this portrait, when present.
    pub speech_frame: Option<u8>,
    /// Primary deadline on the clock that advances this portrait.
    primary_deadline: u32,
    /// Speech deadline on the clock that advances this portrait.
    speech_deadline: u32,
    /// Oscillation deadline on the clock that advances this portrait.
    oscillation_deadline: u32,
}
impl Portrait {
    /// Step the portrait.
    ///
    /// - `house` The house selected for this operation.
    /// - `oscillation_count` The oscillation count used to locate, size, or bound the operation.
    /// - `speech` The speech used by this operation.
    /// - `now` The current tick on this operation's clock.
    /// - `rng` The random number generator from which to draw.
    pub fn step(
        &mut self,
        house: House,
        oscillation_count: u8,
        speech: Speech,
        now: u32,
        rng: &mut GameRandom,
    ) {
        if now > self.oscillation_deadline {
            if self.oscillation_deadline != 0 {
                let index = self.oscillation.unsigned_abs() + 1;
                self.oscillation = if index + 1 <= u16::from(oscillation_count) {
                    self.oscillation + 1
                } else {
                    1 - self.oscillation
                };
            }
            let delay = match house {
                House::Harkonnen => 18000,
                House::Atreides => u32::from(rng.range(1, 3)) * 60,
                House::Ordos if self.oscillation != 0 => 6,
                House::Ordos => u32::from(rng.range(10, 25)) * 60,
                _ => unreachable!("validated campaign house"), // coverage-exclude: The briefing asset lookup rejects houses outside the three campaign factions.
            };
            self.oscillation_deadline = now.wrapping_add(delay);
        }
        if speech == Speech::Speaking {
            if now > self.speech_deadline {
                self.secondary = rng.range(0, 4);
                self.speech_frame = Some(self.secondary);
                let (lo, hi) = match self.secondary {
                    0 => (7, 30),
                    1..=3 => (6, 10),
                    _ => (5, 6),
                };
                self.speech_deadline = now.wrapping_add(u32::from(rng.range(lo, hi)));
            }
        } else if self.secondary != 0 {
            self.secondary = 0;
            self.speech_deadline = 0;
            self.speech_frame = Some(0);
        }
        if now > self.primary_deadline {
            let old = self.primary;
            if self.pending != 0 {
                self.primary = self.pending;
                self.pending = 0;
                let (lo, hi) = if self.primary == 4 {
                    (12, 30)
                } else {
                    (20, 180)
                };
                self.primary_deadline = now.wrapping_add(u32::from(rng.range(lo, hi)));
            } else {
                let next = if speech == Speech::Speaking && old != 0 {
                    0
                } else {
                    let n = match speech {
                        Speech::Idle => rng.range(0, 7),
                        Speech::Speaking => rng.range(0, 17),
                        Speech::Reading => rng.range(0, 15),
                    };
                    match speech {
                        Speech::Idle if n > 5 => 1,
                        Speech::Idle if n == 5 => 4,
                        Speech::Speaking if n > 9 => 0,
                        Speech::Speaking if n >= 5 => 4,
                        Speech::Reading if n > 10 => 2,
                        Speech::Reading if n >= 5 => 4,
                        _ => n,
                    }
                };
                if matches!((old, next), (1, 2) | (2, 1)) {
                    self.pending = next;
                    self.primary = 0;
                    self.primary_deadline = now.wrapping_add(u32::from(rng.range(1, 5)));
                } else if old != next && (old == 4 || next == 4) {
                    self.pending = next;
                    self.primary = 3;
                    self.primary_deadline = now;
                } else {
                    self.primary = next;
                    let (lo, hi) = if next == 4 { (6, 60) } else { (15, 180) };
                    self.primary_deadline = now.wrapping_add(u32::from(rng.range(lo, hi)));
                }
            }
            self.primary_frame = Some(self.primary);
        }
    }
}

/// The mentat text used by the text module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentatText {
    /// The phrases stored for this mentat text.
    phrases: Vec<Vec<u8>>,
    /// The phase stored for this mentat text.
    pub phase: TextPhase,
    /// The speech stored for this mentat text.
    pub speech: Speech,
    /// The shown stored for this mentat text.
    pub shown: usize,
    /// The number of records or iterations to process.
    count: usize,
    /// Initial deadline on the clock that advances this mentat text.
    pub(super) initial_deadline: u32,
    /// Speech deadline on the clock that advances this mentat text.
    speech_deadline: u32,
    /// The speech duration stored for this mentat text.
    speech_duration: u32,
    /// The portrait stored for this mentat text.
    pub portrait: Portrait,
}
impl MentatText {
    /// Construct the mentat text with the supplied initial state.
    ///
    /// - `phrases` The phrases used by this operation.
    /// - `now` The current tick on this operation's clock.
    ///
    /// Returns the mentat text on success, or the error that prevented it from being created.
    pub fn new(phrases: Vec<Vec<u8>>, now: u32) -> Result<Self> {
        if phrases.is_empty() || phrases.iter().any(Vec::is_empty) {
            return Err(bad("empty briefing phrases"));
        }
        Ok(Self {
            phrases,
            phase: TextPhase::Delay,
            speech: Speech::Reading,
            shown: 0,
            count: 0,
            initial_deadline: now.wrapping_add(30),
            speech_deadline: 0,
            speech_duration: 0,
            portrait: Portrait::default(),
        })
    }
    /// Obtain the phrases for the mentat text.
    ///
    /// Returns the phrases.
    pub fn phrases(&self) -> &[Vec<u8>] {
        &self.phrases
    }
    /// Obtain the phrase for the mentat text.
    ///
    /// Returns the phrase.
    pub fn phrase(&self) -> &[u8] {
        self.shown
            .checked_sub(1)
            .map_or(&[], |i| self.phrases[i].as_slice())
    }
    /// Step the mentat text.
    ///
    /// - `house` The house selected for this operation.
    /// - `oscillation_count` The oscillation count used to locate, size, or bound the operation.
    /// - `now` The current tick on this operation's clock.
    /// - `pressed` The newly pressed buttons or the flag selecting input edges.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the step test or action succeeded.
    pub fn step(
        &mut self,
        house: House,
        oscillation_count: u8,
        now: u32,
        pressed: bool,
        rng: &mut GameRandom,
    ) -> bool {
        let last = self.shown == self.phrases.len();
        match self.phase {
            TextPhase::Delay => {
                if pressed {
                    self.count = self.phrases.len();
                } else if now > self.initial_deadline {
                    self.initial_deadline = now.wrapping_add(15);
                    self.count += 1;
                }
                if self.count >= self.phrases.len() {
                    self.phase = TextPhase::StartPhrase;
                }
            }
            TextPhase::StartPhrase | TextPhase::Reading => {
                let advance = self.phase == TextPhase::StartPhrase
                    || pressed
                    || (self.speech == Speech::Reading && now > self.speech_deadline);
                self.phase = TextPhase::Reading;
                if advance && last {
                    self.phase = TextPhase::Finish;
                    self.speech = Speech::Idle;
                } else if advance {
                    self.shown += 1;
                    self.speech = Speech::Speaking;
                    self.speech_duration = self.phrase().len() as u32 * 4;
                    self.speech_deadline = now.wrapping_add(self.speech_duration);
                } else if self.speech == Speech::Speaking && now > self.speech_deadline {
                    self.speech = Speech::Reading;
                    if !last {
                        self.speech_deadline = self
                            .speech_deadline
                            .wrapping_add(self.speech_duration + self.speech_duration / 2);
                    }
                }
            }
            TextPhase::Finish => self.phase = TextPhase::Return,
            TextPhase::Return => self.phase = TextPhase::Returned,
            TextPhase::Returned => return true,
        }
        self.portrait
            .step(house, oscillation_count, self.speech, now, rng);
        self.phase == TextPhase::Returned
    }
}

/// The choice used by the text module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Choice {
    /// The option stored for this choice.
    pub option: u8,
    /// The motion left stored for this choice.
    pub motion_left: u8,
    /// Marker offset recorded for this choice.
    pub marker_offset: i16,
    /// The destination stored for this choice.
    destination: u8,
}
/// The possible choice event values used by text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoiceEvent {
    /// No value has been selected.
    None,
    /// The arrived alternative for choice event.
    Arrived,
    /// The accepted alternative for choice event.
    Accepted(u8),
}
impl Choice {
    /// Move the briefing marker directly to a pointed-at option.
    /// - `option` The upper or lower choice index.
    /// Returns whether the marker moved.
    pub(super) fn point_at(&mut self, option: u8) -> bool {
        let moved = self.option != option || self.motion_left != 0;
        self.option = option;
        self.marker_offset = i16::from(option) * 24;
        self.motion_left = 0;
        moved
    }

    /// During the twelve observed waits the source does not sample another
    /// controller input. The first two-pixel move precedes the first wait.
    ///
    /// - `buttons` The packed controller button state.
    ///
    /// Returns the step.
    pub fn step(&mut self, buttons: u8) -> ChoiceEvent {
        if self.motion_left != 0 {
            self.motion_left -= 1;
            if self.motion_left == 0 {
                self.option = self.destination;
                return ChoiceEvent::Arrived;
            }
            self.marker_offset += if self.destination == 0 { -2 } else { 2 };
            return ChoiceEvent::None;
        }
        if buttons & 0x70 != 0 {
            return ChoiceEvent::Accepted(self.option);
        }
        let destination = if buttons & 1 != 0 && self.option != 0 {
            Some(0)
        } else if buttons & 2 != 0 && self.option != 1 {
            Some(1)
        } else {
            None
        };
        if let Some(d) = destination {
            self.destination = d;
            self.motion_left = 12;
            self.marker_offset += if d == 0 { -2 } else { 2 };
        }
        ChoiceEvent::None
    }
}
