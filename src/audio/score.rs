//! Logical execution of extracted score data, in eligible track ticks.
//! Device arbitration, hardware clock conversion and waveform output are
//! intentionally separate from this file-only cursor.
use super::{Token, Track};

/// The possible score action values used by score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreAction {
    /// The delay alternative for score action.
    Delay(u16),
    /// The gate alternative for score action.
    Gate(u16),
    /// The note alternative for score action.
    Note {
        /// The note stored for this note.
        note: u8,
        /// The gate stored for this note.
        gate: u16,
        /// Whether flag3 applies to this note.
        flag3: bool,
    },
    /// The instrument alternative for score action.
    Instrument(u8),
    /// The pitch envelope alternative for score action.
    PitchEnvelope(u8),
    /// The rest alternative for score action.
    Rest,
    /// The loop start alternative for score action.
    LoopStart(u8),
    /// The loop end alternative for score action.
    LoopEnd {
        /// Whether repeats applies to this loop end.
        repeats: bool,
    },
    /// The flag6 alternative for score action.
    Flag6(bool),
    /// The tempo step alternative for score action.
    TempoStep(u16),
    /// The voice parameter alternative for score action.
    VoiceParameter(u8),
    /// The pitch offset alternative for score action.
    PitchOffset(i16),
    /// The set flag3 alternative for score action.
    SetFlag3,
    /// The PCM rate request alternative for score action.
    PcmRateRequest(u8),
    /// The master attenuation alternative for score action.
    MasterAttenuation(u8),
    /// The track attenuation alternative for score action.
    TrackAttenuation(u8),
    /// The end alternative for score action.
    End,
}

/// The score step used by the score module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreStep {
    /// The logical tick at which to perform the operation.
    pub tick: u64,
    /// The action stored for this score step.
    pub action: ScoreAction,
    /// Delay before the next command, in eligible score ticks.
    pub wait: u16,
}

/// The loop used by the score module.
#[derive(Debug, Clone, Copy)]
struct Loop {
    /// The first position of the range.
    start: usize,
    /// The number of records or iterations to process.
    count: u8,
}

/// The score cursor maintained across observations.
#[derive(Debug, Clone)]
pub struct ScoreCursor {
    /// The track stored for this score cursor.
    track: Track,
    /// The position stored for this score cursor.
    pos: usize,
    /// The logical tick at which to perform the operation.
    tick: u64,
    /// The delay stored for this score cursor.
    delay: u16,
    /// The gate stored for this score cursor.
    gate: u16,
    /// Whether flag3 applies to this score cursor.
    flag3: bool,
    /// Whether muted applies to this score cursor.
    muted: bool,
    /// The loops stored for this score cursor.
    loops: [Loop; 3],
    /// The depth stored for this score cursor.
    depth: usize,
    /// Whether ended applies to this score cursor.
    ended: bool,
}

impl ScoreCursor {
    /// Construct the score cursor with the supplied initial state.
    ///
    /// - `track` The track used by this operation.
    ///
    /// Returns the constructed score cursor.
    pub fn new(track: &Track) -> Self {
        Self {
            track: track.clone(),
            pos: 0,
            tick: 0,
            delay: 0,
            gate: 0,
            flag3: false,
            muted: false,
            loops: [Loop { start: 0, count: 0 }; 3],
            depth: 0,
            ended: false,
        }
    }
    /// Obtain the next tick for the score cursor.
    ///
    /// Returns the next tick if it is available.
    pub fn next_tick(&self) -> Option<u64> {
        (!self.ended).then_some(self.tick)
    }
    /// Apply the mute operation to the score cursor.
    pub(crate) fn mute(&mut self) {
        self.muted = true;
    }
}

impl ScoreCursor {
    /// Execute exactly one logical action. Infinite source loops are not
    /// expanded into unbounded buffers: callers choose their step budget.
    ///
    /// Returns the step if it is available.
    pub fn step(&mut self) -> Option<ScoreStep> {
        if self.ended {
            return None;
        }
        let tick = self.tick;
        let token = self.track.tokens()[self.pos];
        self.pos += 1;
        let mut wait = 0;
        let action = match token {
            // Source: accumulate same-group six-bit digits in DE;
            // negate the 16-bit result before storing the source counter.
            Token::Timing { group, digit } => {
                let mut value = u16::from(digit);
                while let Some(Token::Timing { group: next, digit }) =
                    self.track.tokens().get(self.pos).copied()
                {
                    if next != group {
                        break;
                    }
                    value = (value << 6) | u16::from(digit);
                    self.pos += 1;
                }
                if group == 3 {
                    self.delay = value;
                    ScoreAction::Delay(value)
                } else {
                    self.gate = value;
                    ScoreAction::Gate(value)
                }
            }
            // Source: the delay is persistent, including across
            // instrument, envelope, rest and ordinary control commands.
            Token::Note(_) if self.muted => {
                wait = self.delay;
                ScoreAction::Rest
            }
            Token::Note(note) => {
                wait = self.delay;
                ScoreAction::Note {
                    note,
                    gate: self.gate,
                    flag3: self.flag3,
                }
            }
            Token::Instrument(id) => {
                wait = self.delay;
                ScoreAction::Instrument(id)
            }
            Token::PitchEnvelope(id) => {
                wait = self.delay;
                ScoreAction::PitchEnvelope(id)
            }
            Token::Rest => {
                wait = self.delay;
                ScoreAction::Rest
            }
            // Source: loop commands bypass the delay path. 7F is
            // specifically exempt from decrementing, not 127 repetitions.
            Token::LoopStart(count) => {
                self.loops[self.depth] = Loop {
                    start: self.pos,
                    count,
                };
                self.depth += 1;
                ScoreAction::LoopStart(count)
            }
            Token::LoopEnd => {
                let top = &mut self.loops[self.depth - 1];
                if top.count != 0x7f {
                    top.count -= 1;
                }
                let repeats = top.count != 0;
                if repeats {
                    self.pos = top.start;
                } else {
                    self.depth -= 1;
                }
                ScoreAction::LoopEnd { repeats }
            }
            Token::Control { opcode, args, .. } => {
                wait = self.delay;
                match opcode {
                    0x66 => ScoreAction::Flag6(args[0] != 0),
                    // Source: ADD A,28h, then multiply by DAh,
                    // double the product and keep the upper bits.
                    0x68 => ScoreAction::TempoStep(
                        (u16::from(args[0].wrapping_add(0x28)) * 0x00da) >> 7,
                    ),
                    0x6a => ScoreAction::VoiceParameter(args[0]),
                    0x6c => ScoreAction::PitchOffset(i16::from_le_bytes([args[0], args[1]])),
                    0x6d => {
                        self.flag3 = true;
                        ScoreAction::SetFlag3
                    }
                    // Source: applies only if the current instrument is PCM.
                    0x6e => ScoreAction::PcmRateRequest(args[0]),
                    0x72 if args[0] == 4 => ScoreAction::MasterAttenuation(args[1]),
                    0x72 if args[0] == 5 => ScoreAction::TrackAttenuation(args[1]),
                    // coverage-exclude-start: Track::decode accepts only the controls and operands handled above.
                    _ => unreachable!("validated stock score control"),
                    // coverage-exclude-end
                }
            }
            Token::End => {
                self.ended = true;
                ScoreAction::End
            }
        };
        self.tick += u64::from(wait);
        Some(ScoreStep { tick, action, wait })
    }
}

/// Logical command recipient. Tracks have separate eligible clocks; start
/// replaces a logical session for that ID. Hardware channel allocation,
/// shared tempo arbitration and playback remain outside this state.
#[derive(Debug)]
pub struct ScorePlayer<'a> {
    /// The resource or memory bank to use.
    bank: &'a super::AudioBank,
    /// The active stored for this score player.
    active: std::collections::BTreeMap<u8, Vec<ScoreCursor>>,
}

impl<'a> ScorePlayer<'a> {
    /// Construct the score player with the supplied initial state.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the constructed score player.
    pub fn new(bank: &'a super::AudioBank) -> Self {
        Self {
            bank,
            active: std::collections::BTreeMap::new(),
        }
    }
    /// Returns false for a command referencing an absent sequence.
    ///
    /// - `command` The command to execute or queue.
    pub fn accept(&mut self, command: super::dispatch::Command) -> bool {
        use super::dispatch::Command;
        match command {
            Command::SetMode(_) => return true, // Only the renderer changes.
            Command::Start(id) => {
                let Some(sequence) = self.bank.sequence(id) else {
                    return false;
                };
                self.active
                    .insert(id, sequence.tracks.iter().map(ScoreCursor::new).collect());
            }
            Command::Stop(u8::MAX) => self.active.clear(),
            Command::Stop(id) => {
                self.active.remove(&id);
            }
            Command::MuteTrack { sequence, track } => {
                if let Some(cursor) = self
                    .active
                    .get_mut(&sequence)
                    .and_then(|tracks| tracks.get_mut(usize::from(track)))
                {
                    cursor.mute();
                }
            }
        }
        true
    }
    /// Obtain the tracks for the score player.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the tracks if it is available.
    pub fn tracks(&self, id: u8) -> Option<&[ScoreCursor]> {
        self.active.get(&id).map(Vec::as_slice)
    }
    /// Execute one eligible action on a selected track. The caller supplies
    /// its observed track clock; no timing or waveform is synthesized here.
    ///
    /// - `id` The identifier of the object to find or update.
    /// - `track` The track used by this operation.
    /// - `tick` The logical tick at which to perform the operation.
    ///
    /// Returns the step if it is available.
    pub fn step(&mut self, id: u8, track: usize, tick: u64) -> Option<ScoreStep> {
        let cursor = self.active.get_mut(&id)?.get_mut(track)?;
        if cursor.next_tick()? > tick {
            return None;
        }
        cursor.step()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{dispatch::Command, AudioBank, Sequence};
    use crate::test_fixtures::{SCORE_CONTROLS, SCORE_LOOP};

    #[test]
    fn score_cursor_keeps_delay_gate_and_controls_across_a_finite_loop() {
        use ScoreAction::*;

        let track = Track::decode(SCORE_CONTROLS.to_vec()).unwrap();
        let mut cursor = ScoreCursor::new(&track);
        let mut actual = Vec::new();
        while let Some(step) = cursor.step() {
            actual.push(step);
        }

        let expected = [
            (Gate(69), 0),
            (Delay(7), 0),
            (Instrument(3), 7),
            (PitchEnvelope(4), 7),
            (Flag6(true), 7),
            (TempoStep(27), 7),
            (VoiceParameter(23), 7),
            (PitchOffset(-441), 7),
            (SetFlag3, 7),
            (PcmRateRequest(6), 7),
            (MasterAttenuation(13), 7),
            (TrackAttenuation(19), 7),
            (LoopStart(2), 0),
            (
                Note {
                    note: 49,
                    gate: 69,
                    flag3: true,
                },
                7,
            ),
            (Rest, 7),
            (LoopEnd { repeats: true }, 0),
            (
                Note {
                    note: 49,
                    gate: 69,
                    flag3: true,
                },
                7,
            ),
            (Rest, 7),
            (LoopEnd { repeats: false }, 0),
            (End, 0),
        ];
        let mut tick = 0;
        assert_eq!(actual.len(), expected.len());
        for (step, (action, wait)) in actual.into_iter().zip(expected) {
            assert_eq!(step, ScoreStep { tick, action, wait });
            tick += u64::from(wait);
        }
        assert_eq!(cursor.next_tick(), None);
    }

    #[test]
    fn player_keeps_track_clocks_independent_and_restarts_muted_tracks() {
        let track = Track::decode(SCORE_LOOP.to_vec()).unwrap();
        let bank = AudioBank {
            samples: Vec::new(),
            sequences: vec![Sequence {
                tracks: vec![track.clone(), track],
            }],
            instruments: Vec::new(),
            envelopes: Vec::new(),
        };
        let mut player = ScorePlayer::new(&bank);
        assert!(!player.accept(Command::Start(29)));
        assert!(player.tracks(29).is_none());
        assert!(player.accept(Command::Start(0)));
        assert!(player.accept(Command::MuteTrack {
            sequence: 0,
            track: 1
        }));
        assert!(player.accept(Command::MuteTrack {
            sequence: 0,
            track: 9
        }));
        assert_eq!(player.tracks(0).unwrap().len(), 2);
        assert_eq!(player.step(0, 9, 0), None);

        for track in 0..2 {
            assert_eq!(
                player.step(0, track, 0).unwrap().action,
                ScoreAction::Delay(11)
            );
            assert_eq!(
                player.step(0, track, 0).unwrap().action,
                ScoreAction::LoopStart(127)
            );
        }
        for tick in (0..4).map(|iteration| iteration * 11) {
            assert_eq!(
                player.step(0, 0, tick).unwrap().action,
                ScoreAction::Note {
                    note: 42,
                    gate: 0,
                    flag3: false
                }
            );
            assert_eq!(player.step(0, 0, tick + 10), None);
            assert_eq!(
                player.step(0, 0, tick + 11).unwrap().action,
                ScoreAction::LoopEnd { repeats: true }
            );
        }
        assert_eq!(player.step(0, 1, 0).unwrap().action, ScoreAction::Rest);
        assert!(player.accept(Command::Start(0)));
        assert_eq!(player.step(0, 1, 0).unwrap().action, ScoreAction::Delay(11));
        assert_eq!(
            player.step(0, 1, 0).unwrap().action,
            ScoreAction::LoopStart(127)
        );
        assert!(matches!(
            player.step(0, 1, 0).unwrap().action,
            ScoreAction::Note { .. }
        ));
        assert!(player.accept(Command::Stop(0)));
        assert_eq!(player.step(0, 0, 0), None);
        assert!(player.accept(Command::Start(0)));
        assert!(player.accept(Command::Stop(u8::MAX)));
        assert!(player.tracks(0).is_none());
    }
}
