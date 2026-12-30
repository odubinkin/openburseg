//! Native score scheduling. Score time and sample time are independent;
//! the game never sees console addresses, driver packets or audio registers.
//! The sink owns the waveform renderer or device; scheduling is deterministic.
use super::{
    dispatch::Command,
    pcm_slot_for_note,
    score::{ScoreAction, ScoreCursor},
    AudioBank, Instrument, PcmSample,
};
use std::{sync::Arc, time::Duration};

/// Track capacity used to bound this operation.
const TRACK_CAPACITY: usize = 16;
/// Frame used by playback.
const FRAME: Duration = Duration::from_millis(20);
/// Initial tempo used by playback.
const INITIAL_TEMPO: u16 = 204;
/// Pal master hz used by playback.
pub(super) const PAL_MASTER_HZ: u64 = 53_203_424;

/// Master-clock ticks per DAC byte, using the stock descriptor rate.
///
/// - `sample` The sample to process.
///
/// Returns the pal PCM period.
pub(super) fn pal_pcm_period(sample: &PcmSample) -> u64 {
    7 * 144 * u64::from(sample.timer_divisor())
}

/// Rounded nominal rate for PCM sinks that use whole-hertz rates.
///
/// - `sample` The sample to process.
///
/// Returns the pal PCM rate.
pub fn pal_pcm_rate(sample: &PcmSample) -> u32 {
    let period = pal_pcm_period(sample);
    ((PAL_MASTER_HZ + period / 2) / period) as u32
}

/// The PCM cue used by the playback module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmCue {
    /// The ordered sequence to process.
    pub sequence: u8,
    /// The sample to process.
    pub sample: u8,
    /// The rate hz stored for this PCM cue.
    pub rate_hz: u32,
}

/// A note request from a score track, with pitch in 1/256 semitone units.
/// Slot is a semantic track identity, not a device channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SynthCue {
    /// The slot index to inspect or use.
    pub slot: u8,
    /// The ordered sequence to process.
    pub sequence: u8,
    /// The instrument stored for this synth cue.
    pub instrument: u8,
    /// The priority stored for this synth cue.
    pub priority: u8,
    /// Whether tempo clock applies to this synth cue.
    pub tempo_clock: bool,
    /// The gate stored for this synth cue.
    pub gate: u16,
    /// The original note retained by the admitted voice before pitch bends.
    pub note: u8,
    /// The pitch stored for this synth cue.
    pub pitch: i32,
    /// The attenuation stored for this synth cue.
    pub attenuation: u8,
}

/// Output port. PCM is a single one-shot voice; synthesized voices retain
/// a note lifetime and can receive pitch updates while sounding. Default
/// synthesized callbacks retain compatibility with PCM-only device hosts.
pub trait AudioSink {
    /// Start the audio sink.
    ///
    /// - `cue` The cue used by this operation.
    fn start(&mut self, cue: PcmCue);
    /// Apply the stop operation to the audio sink.
    fn stop(&mut self);
    /// Apply the synth start operation to the audio sink.
    ///
    /// - `_cue` The cue used by this operation.
    fn synth_start(&mut self, _cue: SynthCue) {}
    /// Apply the synth release operation to the audio sink.
    ///
    /// - `_slot` The slot index to inspect or use.
    fn synth_release(&mut self, _slot: u8) {}
    /// Apply the synth pitch operation to the audio sink.
    ///
    /// - `_slot` The slot index to inspect or use.
    /// - `_pitch` The pitch used by this operation.
    fn synth_pitch(&mut self, _slot: u8, _pitch: i32) {}
    /// Apply the synth retune operation to the audio sink.
    ///
    /// - `slot` The slot index to inspect or use.
    /// - `note` The note used by this operation.
    /// - `adjustment` The adjustment used by this operation.
    fn synth_retune(&mut self, slot: u8, note: u8, adjustment: i32) {
        self.synth_pitch(slot, note_pitch(note, adjustment));
    }
    /// Apply the synth stop unowned operation to the audio sink.
    ///
    /// - `_active_slots` The active slots used by this operation.
    fn synth_stop_unowned(&mut self, _active_slots: u16) {}
    /// Apply the synth display tick operation to the audio sink.
    fn synth_display_tick(&mut self) {}
    /// Apply the synth pulse operation to the audio sink.
    ///
    /// - `display` Whether to display.
    /// - `_tempo` Whether tempo applies to this operation.
    fn synth_pulse(&mut self, display: bool, _tempo: bool) {
        if display {
            self.synth_display_tick();
        }
    }
    /// Apply the synth reset operation to the audio sink.
    fn synth_reset(&mut self) {}
}
pub use AudioSink as PcmSink;

/// Note the pitch.
///
/// - `note` The note used by this operation.
/// - `adjustment` The adjustment used by this operation.
///
/// Returns the pitch.
pub(super) fn note_pitch(note: u8, adjustment: i32) -> i32 {
    (i32::from(note) * 256 + adjustment).clamp(0, 96 * 256 - 1)
}

/// The contour used by the playback module.
#[derive(Clone, Copy)]
struct Contour {
    /// The envelope stored for this contour.
    envelope: u8,
    /// The step stored for this contour.
    step: usize,
    /// The number of elapsed ticks since the last observation.
    elapsed: u8,
    /// The offset from the start of the relevant region or record.
    offset: i32,
}
impl Contour {
    /// Construct the contour with the supplied initial state.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `envelope` The envelope used by this operation.
    ///
    /// Returns the contour if it is available.
    fn new(bank: &AudioBank, envelope: u8) -> Option<Self> {
        let data = bank.envelopes.get(usize::from(envelope))?;
        Some(Self {
            envelope,
            step: 0,
            elapsed: 0,
            offset: i32::from(data.initial),
        })
    }
    /// Apply each signed delta once per eligible pulse; the source removes
    /// the added pitch offset when the zero terminator is reached.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns whether the advance test or action succeeded.
    fn advance(&mut self, bank: &AudioBank) -> bool {
        let Some(step) = bank.envelopes[usize::from(self.envelope)]
            .steps
            .get(self.step)
        else {
            return false;
        };
        self.offset += i32::from(step.delta);
        self.elapsed += 1;
        if self.elapsed == step.duration {
            self.elapsed = 0;
            self.step += 1;
        }
        true
    }
}

/// The sounding note used by the playback module.
struct SoundingNote {
    /// The note stored for this sounding note.
    note: u8,
    /// The release at associated with this sounding note, when present.
    release_at: Option<u64>,
}

/// The track state maintained across observations.
struct TrackState {
    /// The ordered sequence to process.
    sequence: u8,
    /// The ordinal stored for this track state.
    ordinal: usize,
    /// The current pointer position or cursor state.
    cursor: ScoreCursor,
    /// The eligible tick stored for this track state.
    eligible_tick: u64,
    /// Whether tempo clock applies to this track state.
    tempo_clock: bool,
    /// The instrument associated with this track state, when present.
    instrument: Option<u8>,
    /// The priority stored for this track state.
    priority: u8,
    /// The attenuation stored for this track state.
    attenuation: u8,
    /// Pitch offset recorded for this track state.
    pitch_offset: i16,
    /// The envelope stored for this track state.
    envelope: u8,
    /// Whether envelope enabled applies to this track state.
    envelope_enabled: bool,
    /// The contour associated with this track state, when present.
    contour: Option<Contour>,
    /// The sounding associated with this track state, when present.
    sounding: Option<SoundingNote>,
}
impl TrackState {
    /// Obtain the pitch adjustment for the track state.
    ///
    /// Returns the pitch adjustment.
    fn pitch_adjustment(&self) -> i32 {
        i32::from(self.pitch_offset) + self.contour.map_or(0, |c| c.offset)
    }
    /// Release the track state.
    ///
    /// - `slot` The slot index to inspect or use.
    /// - `sink` The sink to update.
    fn release(&mut self, slot: u8, sink: &mut impl AudioSink) {
        if self.sounding.take().is_some() {
            sink.synth_release(slot);
        }
        self.contour = None;
    }
    /// Update the pitch.
    ///
    /// - `slot` The slot index to inspect or use.
    /// - `sink` The sink to update.
    fn update_pitch(&self, slot: u8, sink: &mut impl AudioSink) {
        if let Some(note) = &self.sounding {
            sink.synth_retune(slot, note.note, self.pitch_adjustment());
        }
    }
}

/// The voice used by the playback module.
struct Voice {
    /// The owner slot stored for this voice.
    owner_slot: u8,
    /// The priority stored for this voice.
    priority: u8,
    /// The until stored for this voice.
    until: Duration,
}

/// File-only score scheduler and PCM voice arbitration. Synthesized
/// voice allocation and waveform rendering belong to the output port.
pub struct ScoreScheduler {
    /// The resource or memory bank to use.
    bank: Arc<AudioBank>,
    /// The tracks stored for this score scheduler.
    tracks: [Option<TrackState>; TRACK_CAPACITY],
    /// The current tick on this operation's clock.
    now: Duration,
    /// The frame remaining stored for this score scheduler.
    frame_remaining: Duration,
    /// The tempo stored for this score scheduler.
    tempo: u16,
    /// The fraction stored for this score scheduler.
    fraction: u16,
    /// The pending tempo stored for this score scheduler.
    pending_tempo: u16,
    /// The master attenuation stored for this score scheduler.
    master_attenuation: u8,
    /// The voice associated with this score scheduler, when present.
    voice: Option<Voice>,
}
pub use ScoreScheduler as PcmPlayer;

impl ScoreScheduler {
    /// Construct the score scheduler with the supplied initial state.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the constructed score scheduler.
    pub fn new(bank: &AudioBank) -> Self {
        Self::from_bank(Arc::new(bank.clone()))
    }
    /// Construct the score scheduler from the supplied bank.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the constructed score scheduler.
    pub fn from_bank(bank: Arc<AudioBank>) -> Self {
        Self {
            bank,
            tracks: std::array::from_fn(|_| None),
            now: Duration::ZERO,
            frame_remaining: FRAME,
            tempo: INITIAL_TEMPO,
            fraction: 0,
            pending_tempo: 0,
            master_attenuation: 0,
            voice: None,
        }
    }

    /// Start uses the first available original track slots. Stop retires
    /// matching tracks (all tracks for FF) and sweeps their former channels.
    /// An absent sequence is deliberately silent.
    ///
    /// - `command` The command to execute or queue.
    /// - `sink` The sink to update.
    ///
    /// Returns whether the accept test or action succeeded.
    pub fn accept(&mut self, command: Command, sink: &mut impl PcmSink) -> bool {
        match command {
            Command::SetMode(_) => return true, // Only the renderer changes.
            Command::Start(id) => {
                let Some(sequence) = self.bank.sequence(id) else {
                    return false;
                };
                for (slot, (ordinal, track)) in self
                    .tracks
                    .iter_mut()
                    .filter(|s| s.is_none())
                    .zip(sequence.tracks.iter().enumerate())
                {
                    *slot = Some(TrackState {
                        sequence: id,
                        ordinal,
                        cursor: ScoreCursor::new(track),
                        eligible_tick: 0,
                        tempo_clock: true,
                        instrument: None,
                        priority: 0,
                        attenuation: 0,
                        pitch_offset: 0,
                        envelope: 0,
                        envelope_enabled: false,
                        contour: None,
                        sounding: None,
                    });
                }
            }
            Command::Stop(id) => {
                let mut active_slots = 0u16;
                for (index, slot) in self.tracks.iter_mut().enumerate() {
                    if id == u8::MAX || slot.as_ref().is_some_and(|t| t.sequence == id) {
                        *slot = None;
                    }
                    active_slots |= u16::from(slot.is_some()) << index;
                }
                sink.synth_stop_unowned(active_slots);
                // The DAC retains its track slot during a one-shot, even
                // after the score ends. The stop sweep reads current
                // occupancy, including a later track admitted to that slot.
                if self
                    .voice
                    .as_ref()
                    .is_some_and(|v| self.tracks[usize::from(v.owner_slot)].is_none())
                {
                    self.voice = None;
                    sink.stop();
                }
            }
            Command::MuteTrack { sequence, track } => {
                for state in self.tracks.iter_mut().flatten() {
                    if state.sequence == sequence && state.ordinal == usize::from(track) {
                        state.cursor.mute();
                    }
                }
            }
        }
        true
    }

    /// Reset the score scheduler.
    ///
    /// - `sink` The sink to update.
    pub fn reset(&mut self, sink: &mut impl PcmSink) {
        sink.stop();
        sink.synth_reset();
        *self = Self::from_bank(Arc::clone(&self.bank));
    }

    /// Advance wall-clock time, including modal and result screens. On each
    /// PAL display pulse, the independent fractional tempo accumulator may
    /// emit one or more eligible score pulses. Tracks start on that clock;
    /// setting score flag 3 switches the track to the display pulse.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `sink` The sink to update.
    pub fn advance(&mut self, mut elapsed: Duration, sink: &mut impl PcmSink) {
        while elapsed >= self.frame_remaining {
            elapsed -= self.frame_remaining;
            self.now += self.frame_remaining;
            self.frame_remaining = FRAME;
            self.expire();
            let accumulated = self.fraction + self.tempo;
            self.pending_tempo += accumulated / 256;
            self.fraction = accumulated % 256;
            let tempo_tick = self.pending_tempo != 0;
            if tempo_tick {
                self.pending_tempo -= 1;
            }
            self.pulse(true, tempo_tick, sink);
            while self.pending_tempo != 0 {
                self.pending_tempo -= 1;
                self.pulse(false, true, sink);
            }
        }
        self.now += elapsed;
        self.frame_remaining -= elapsed;
        self.expire();
    }

    /// Apply the expire operation to the score scheduler.
    fn expire(&mut self) {
        if self.voice.as_ref().is_some_and(|v| self.now >= v.until) {
            // The actual one-shot waveform finishes on its own.
            self.voice = None;
        }
    }

    /// Apply the pulse operation to the score scheduler.
    ///
    /// - `display` Whether to display.
    /// - `tempo` Whether tempo applies to this operation.
    /// - `sink` The sink to update.
    fn pulse(&mut self, display: bool, tempo: bool, sink: &mut impl AudioSink) {
        sink.synth_pulse(display, tempo);
        for index in 0..TRACK_CAPACITY {
            let Some(mut track) = self.tracks[index].take() else {
                continue;
            };
            if if track.tempo_clock { tempo } else { display } {
                let slot = index as u8;
                if track
                    .sounding
                    .as_ref()
                    .and_then(|n| n.release_at)
                    .is_some_and(|at| track.eligible_tick >= at)
                {
                    track.release(slot, sink);
                }
                if let Some(contour) = &mut track.contour {
                    if !contour.advance(&self.bank) {
                        track.contour = None;
                    }
                    track.update_pitch(slot, sink);
                }
                // Bound pathological zero-delay loops; stock loops all
                // eventually yield a positive delay or terminate.
                for _ in 0..65536 {
                    if track
                        .cursor
                        .next_tick()
                        .is_none_or(|tick| tick > track.eligible_tick)
                    {
                        break;
                    }
                    let Some(step) = track.cursor.step() else {
                        break; // coverage-exclude: next_tick already excluded the ended cursor, and step returns None only for an ended cursor.
                    };
                    match step.action {
                        ScoreAction::Instrument(id) => track.instrument = Some(id),
                        ScoreAction::VoiceParameter(priority) => track.priority = priority,
                        ScoreAction::SetFlag3 => track.tempo_clock = false,
                        ScoreAction::TempoStep(tempo) => self.tempo = tempo,
                        ScoreAction::MasterAttenuation(value) => {
                            self.master_attenuation = value.min(127)
                        }
                        ScoreAction::TrackAttenuation(value) => track.attenuation = value.min(127),
                        ScoreAction::PitchOffset(value) => {
                            track.pitch_offset = value;
                            track.update_pitch(slot, sink);
                        }
                        ScoreAction::Flag6(enabled) => track.envelope_enabled = enabled,
                        ScoreAction::PitchEnvelope(id) => {
                            track.envelope = id;
                            if track.envelope_enabled && track.sounding.is_some() {
                                track.contour = Contour::new(&self.bank, id);
                                track.update_pitch(slot, sink);
                            }
                        }
                        ScoreAction::Note { note, gate, .. } => {
                            self.note(&mut track, slot, note, gate, sink);
                        }
                        ScoreAction::End => track.release(slot, sink),
                        // Rest is a delay path; note gate and track end
                        // release synthesized voices, not one-shot PCM.
                        // Stock PCM rate requests all retain selector 4.
                        _ => {}
                    }
                }
                track.eligible_tick += 1;
            }
            if track.cursor.next_tick().is_some() {
                self.tracks[index] = Some(track);
            }
        }
    }

    /// Apply the note operation to the score scheduler.
    ///
    /// - `track` The track to update.
    /// - `slot` The slot index to inspect or use.
    /// - `note` The note used by this operation.
    /// - `gate` The gate used by this operation.
    /// - `sink` The sink to update.
    fn note(
        &mut self,
        track: &mut TrackState,
        slot: u8,
        note: u8,
        gate: u16,
        sink: &mut impl AudioSink,
    ) {
        let Some(id) = track.instrument else { return };
        let Some(instrument) = self.bank.instruments.get(usize::from(id)) else {
            return;
        };
        match instrument {
            Instrument::Fm { .. } | Instrument::PsgTone { .. } | Instrument::PsgNoise { .. } => {
                track.sounding = Some(SoundingNote {
                    note,
                    release_at: (gate != 0).then_some(track.eligible_tick + u64::from(gate)),
                });
                track.contour = if track.envelope_enabled {
                    Contour::new(&self.bank, track.envelope)
                } else {
                    None
                };
                sink.synth_start(SynthCue {
                    slot,
                    sequence: track.sequence,
                    instrument: id,
                    priority: track.priority,
                    tempo_clock: track.tempo_clock,
                    gate,
                    note,
                    pitch: note_pitch(note, track.pitch_adjustment()),
                    attenuation: self
                        .master_attenuation
                        .saturating_add(track.attenuation)
                        .min(127),
                });
                return;
            }
            Instrument::Pcm { rate_selector: 4 } => track.release(slot, sink),
            _ => return,
        }
        let Some(id) = pcm_slot_for_note(note) else {
            return; // coverage-exclude: Track decoding only emits note tokens in 0..96, and the cursor passes the note through unchanged.
        };
        let Some(sample) = self.bank.sample(id) else {
            return;
        };
        // Single source PCM channel: equal or higher priority replaces,
        // lower priority cannot interrupt an active waveform.
        if self
            .voice
            .as_ref()
            .is_some_and(|v| v.priority > track.priority)
        {
            return;
        }
        let rate_hz = pal_pcm_rate(sample);
        let cue = PcmCue {
            sequence: track.sequence,
            sample: id,
            rate_hz,
        };
        let duration = Duration::from_nanos(
            (sample.data().len() as u64 * pal_pcm_period(sample) * 1_000_000_000)
                .div_ceil(PAL_MASTER_HZ),
        );
        self.voice = Some(Voice {
            owner_slot: slot,
            priority: track.priority,
            until: self.now + duration,
        });
        sink.start(cue);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{Sequence, Track};

    #[derive(Default)]
    struct Capture(Vec<Option<PcmCue>>);
    impl PcmSink for Capture {
        fn start(&mut self, cue: PcmCue) {
            self.0.push(Some(cue));
        }
        fn stop(&mut self) {
            self.0.push(None);
        }
    }

    fn fixture() -> AudioBank {
        let seq = |priority, flags| Sequence {
            tracks: vec![Track::decode(
                [
                    vec![0xc0, 0x61, 0, 0x6a, priority],
                    flags,
                    vec![0x81, 0xc2, 48, 0x60],
                ]
                .concat(),
            )
            .unwrap()],
        };
        AudioBank {
            samples: vec![Some(PcmSample::decode(0x45, vec![128; 4000]).unwrap())],
            sequences: vec![
                seq(10, vec![]),
                seq(5, vec![]),
                seq(10, vec![]),
                seq(11, vec![0x6d]),
            ],
            instruments: vec![Instrument::Pcm { rate_selector: 4 }],
            envelopes: vec![],
        }
    }

    #[test]
    fn pcm_uses_original_timer_and_waits_for_tempo_pulse() {
        let bank = fixture();
        assert_eq!(pal_pcm_rate(bank.sample(0).unwrap()), 10556);
        let mut player = PcmPlayer::new(&bank);
        let mut capture = Capture::default();
        assert!(!player.accept(Command::Start(84), &mut capture));
        assert!(player.accept(Command::Start(0), &mut capture));
        player.advance(Duration::from_millis(19), &mut capture);
        assert!(capture.0.is_empty());
        player.advance(Duration::from_millis(1), &mut capture);
        assert!(capture.0.is_empty());
        player.advance(FRAME, &mut capture);
        assert_eq!(
            capture.0,
            [Some(PcmCue {
                sequence: 0,
                sample: 0,
                rate_hz: 10556
            })]
        );
        player.advance(Duration::from_millis(40), &mut capture);
        // End and note gate do not cut a one-shot waveform.
        assert_eq!(capture.0.len(), 1);
        assert!(player.voice.is_some());
        player.advance(Duration::from_secs(1), &mut capture);
        assert!(player.voice.is_none());
    }

    #[test]
    fn pcm_priority_replacement_and_active_track_stop() {
        let bank = fixture();
        let mut player = PcmPlayer::new(&bank);
        let mut capture = Capture::default();
        player.accept(Command::Start(0), &mut capture);
        player.advance(FRAME, &mut capture);
        player.accept(Command::Start(1), &mut capture);
        player.advance(FRAME, &mut capture);
        assert_eq!(capture.0.len(), 1);
        player.accept(Command::Start(2), &mut capture);
        player.advance(FRAME, &mut capture);
        assert_eq!(capture.0.last().unwrap().unwrap().sequence, 2);
        player.accept(Command::Stop(0), &mut capture);
        assert_eq!(capture.0.len(), 2);
        player.accept(Command::Stop(2), &mut capture);
        assert_eq!(capture.0.last(), Some(&None));
        player.reset(&mut capture);
        assert!(player.tracks.iter().all(Option::is_none));
    }

    #[test]
    fn synth_gate_pitch_contour_and_attenuation_follow_score_ticks() {
        use crate::audio::{PitchEnvelope, PitchStep};
        #[derive(Debug, PartialEq, Eq)]
        enum Event {
            Note(SynthCue),
            Pitch(u8, i32),
            Release(u8),
        }
        #[derive(Default)]
        struct Events(Vec<Event>);
        impl AudioSink for Events {
            // coverage-exclude-start: This fixture emits only synthesized notes and creates no PCM voice to start or stop.
            fn start(&mut self, _: PcmCue) {}
            fn stop(&mut self) {}
            // coverage-exclude-end
            fn synth_start(&mut self, cue: SynthCue) {
                self.0.push(Event::Note(cue));
            }
            fn synth_release(&mut self, slot: u8) {
                self.0.push(Event::Release(slot));
            }
            fn synth_pitch(&mut self, slot: u8, pitch: i32) {
                self.0.push(Event::Pitch(slot, pitch));
            }
        }
        let mut bank = fixture();
        bank.instruments = vec![Instrument::Fm {
            parameters: [0; 38],
        }];
        bank.envelopes = vec![PitchEnvelope {
            initial: -5,
            steps: vec![PitchStep {
                duration: 2,
                delta: 7,
            }],
        }];
        bank.sequences = vec![Sequence {
            // provenance: Authored score exercises volume, vibrato and pitch transitions.
            tracks: vec![Track::decode(vec![
                0xc0, 0x61, 0, 0x6a, 42, 0x6c, 10, 0, 0x62, 0, 0x66, 1, 0x72, 4, 30, 0x72, 5, 40,
                0x85, 0xc6, 48, 0x60,
            ])
            .unwrap()],
        }];
        let mut scheduler = ScoreScheduler::new(&bank);
        let mut sink = Events::default();
        scheduler.accept(Command::Start(0), &mut sink);
        scheduler.advance(FRAME * 9, &mut sink);
        let base = 48 * 256 + 10;
        assert_eq!(
            sink.0,
            [
                Event::Note(SynthCue {
                    slot: 0,
                    sequence: 0,
                    instrument: 0,
                    priority: 42,
                    tempo_clock: true,
                    gate: 5,
                    note: 48,
                    pitch: base - 5,
                    attenuation: 70
                }),
                Event::Pitch(0, base + 2),
                Event::Pitch(0, base + 9),
                Event::Pitch(0, base),
                Event::Release(0),
            ]
        );

        bank.envelopes.push(PitchEnvelope {
            initial: 37,
            steps: vec![PitchStep {
                duration: 2,
                delta: -9,
            }],
        });
        // provenance: Authored score toggles the envelope and retriggers a voice.
        bank.sequences[0].tracks[0] = Track::decode(vec![
            0xc0, 0x61, 0, 0x62, 0, 0x66, 1, 0x87, 0xc2, 48, 0x62, 1, 0xc5, 0x63, 0x60,
        ])
        .unwrap();
        let mut scheduler = ScoreScheduler::new(&bank);
        let mut sink = Events::default();
        assert!(scheduler.accept(Command::Start(0), &mut sink));
        scheduler.advance(FRAME * 18, &mut sink);
        let [Event::Note(note), remaining @ ..] = sink.0.as_slice() else {
            panic!("retuning requires a sounding note"); // coverage-exclude: The diagnostic is evaluated only if the test fails.
        };
        assert_eq!(note.pitch, 48 * 256 - 5);
        assert!(remaining.contains(&Event::Pitch(0, 48 * 256 + 37)));
        assert_eq!(remaining.last(), Some(&Event::Release(0)));
        assert!(remaining
            .iter()
            .all(|event| !matches!(event, Event::Note(_))));

        let mut speaker = ScoreScheduler::new(&bank);
        let mut pcm_only = Capture::default();
        assert!(speaker.accept(Command::Start(0), &mut pcm_only));
        speaker.advance(FRAME * 18, &mut pcm_only);
        assert!(pcm_only.0.is_empty());
    }

    #[test]
    fn pcm_clock_is_chunk_independent_and_retains_tempo_fraction() {
        let bank = fixture();
        let mut a = PcmPlayer::new(&bank);
        let mut b = PcmPlayer::new(&bank);
        let mut sa = Capture::default();
        let mut sb = Capture::default();
        a.accept(Command::Start(3), &mut sa);
        b.accept(Command::Start(3), &mut sb);
        a.advance(Duration::from_millis(100), &mut sa);
        for _ in 0..100 {
            b.advance(Duration::from_millis(1), &mut sb);
        }
        assert_eq!(sa.0, sb.0);
        assert_eq!(a.fraction, 252);
        assert_eq!(a.fraction, b.fraction);
        assert!(a.tracks.iter().all(Option::is_none));
    }

    #[test]
    fn a_fast_score_emits_extra_tempo_pulses_without_playing_a_muted_track() {
        #[derive(Default)]
        struct Output {
            pulses: Vec<(bool, bool)>,
            notes: Vec<(u8, u8)>,
        }

        impl AudioSink for Output {
            // coverage-exclude-start: This fixture contains only FM instruments, so no PCM waveform can start or stop.
            fn start(&mut self, _: PcmCue) {
                panic!("the authored score uses only synthesized notes");
            }

            fn stop(&mut self) {}
            // coverage-exclude-end

            fn synth_start(&mut self, cue: SynthCue) {
                self.notes.push((cue.slot, cue.note));
            }

            fn synth_pulse(&mut self, display: bool, tempo: bool) {
                self.pulses.push((display, tempo));
            }
        }

        let mut bank = fixture();
        bank.instruments = vec![Instrument::Fm {
            parameters: [0x17; 38],
        }];
        let first = Track::decode(vec![0xc0, 0x61, 0, 0x68, 215, 0xc2, 41, 51, 0x60]).unwrap();
        let second = Track::decode(vec![0xc0, 0x61, 0, 0x6d, 0xc1, 43, 59, 0x60]).unwrap();
        bank.sequences = vec![Sequence {
            tracks: vec![first, second],
        }];
        let mut scheduler = ScoreScheduler::new(&bank);
        let mut output = Output::default();
        assert!(scheduler.accept(Command::Start(0), &mut output));
        assert!(scheduler.accept(
            Command::MuteTrack {
                sequence: 0,
                track: 1
            },
            &mut output
        ));
        scheduler.advance(FRAME * 3, &mut output);
        assert_eq!(
            output.pulses,
            [(true, false), (true, true), (true, true), (false, true)]
        );
        assert_eq!(output.notes, [(0, 41), (0, 51)]);
        assert_eq!(scheduler.pending_tempo, 0);
        scheduler.advance(FRAME * 3, &mut output);
        assert!(scheduler.tracks.iter().all(Option::is_none));
        assert_eq!(output.notes, [(0, 41), (0, 51)]);
    }

    #[test]
    fn absent_pcm_samples_and_unsupported_rates_do_not_replace_an_active_voice() {
        let mut bank = fixture();
        bank.instruments.push(Instrument::Pcm { rate_selector: 7 });
        for (instrument, note) in [(0, 49), (1, 48), (12, 48)] {
            bank.sequences.push(Sequence {
                tracks: vec![Track::decode(vec![
                    0xc0, 0x61, instrument, 0x6a, 77, 0xc3, note, 0x60,
                ])
                .unwrap()],
            });
        }
        let mut player = ScoreScheduler::new(&bank);
        let mut capture = Capture::default();
        assert!(player.accept(Command::Start(0), &mut capture));
        player.advance(FRAME * 2, &mut capture);
        assert_eq!(capture.0.len(), 1);
        let voice = player.voice.as_ref().unwrap().owner_slot;
        for sequence in [4, 5, 6] {
            assert!(player.accept(Command::Start(sequence), &mut capture));
            player.advance(FRAME * 2, &mut capture);
            assert_eq!(capture.0.len(), 1);
            assert_eq!(player.voice.as_ref().unwrap().owner_slot, voice);
        }
    }
}
