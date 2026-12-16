//! Four-operator FM synthesis.
//! Audio resources supply patch routing, pitch and carrier levels. The DSP
//! model approximates the chip waveform with continuous envelopes and
//! phase modulation.
use super::{fm_pitch, FmPitch, PAL_SOUND_CLOCK, SAMPLE_RATE};
use crate::audio::{playback::{note_pitch, SynthCue}, Tuning};

/// The operator patch used by the FM module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorPatch {
    /// The detune stored for this operator patch.
    pub detune: u8,
    /// The multiple stored for this operator patch.
    pub multiple: u8,
    /// The total level stored for this operator patch.
    pub total_level: u8,
    /// The rate scale stored for this operator patch.
    pub rate_scale: u8,
    /// The attack stored for this operator patch.
    pub attack: u8,
    /// Whether amplitude modulation applies to this operator patch.
    pub amplitude_modulation: bool,
    /// The decay stored for this operator patch.
    pub decay: u8,
    /// The sustain rate stored for this operator patch.
    pub sustain_rate: u8,
    /// The sustain level stored for this operator patch.
    pub sustain_level: u8,
    /// The release stored for this operator patch.
    pub release: u8,
}
impl OperatorPatch {
    /// Decode the operator patch.
    ///
    /// - `p` The resulting buffer or table supplied to the operator patch operation.
    ///
    /// Returns the constructed operator patch.
    fn decode(p: &[u8]) -> Self {
        Self {
            detune: (p[0] >> 4) & 7,
            multiple: p[0] & 15,
            total_level: p[1] & 127,
            rate_scale: p[2] >> 6,
            attack: p[2] & 31,
            amplitude_modulation: p[3] & 128 != 0,
            decay: p[3] & 31,
            sustain_rate: p[4] & 31,
            sustain_level: p[5] >> 4,
            release: p[5] & 15,
        }
    }
}

/// The FM patch used by the FM module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FmPatch {
    /// The algorithm stored for this FM patch.
    pub algorithm: u8,
    /// The feedback stored for this FM patch.
    pub feedback: u8,
    /// The lfo associated with this FM patch, when present.
    pub lfo: Option<u8>,
    /// Whether left applies to this FM patch.
    pub left: bool,
    /// Whether right applies to this FM patch.
    pub right: bool,
    /// The amplitude sensitivity stored for this FM patch.
    pub amplitude_sensitivity: u8,
    /// The pitch sensitivity stored for this FM patch.
    pub pitch_sensitivity: u8,
    /// The key mask stored for this FM patch.
    pub key_mask: u8,
    /// Logical operator order (1, 2, 3, 4), not register address order.
    pub operators: [OperatorPatch; 4],
    /// The special pitch associated with this FM patch, when present.
    pub special_pitch: Option<[FmPitch; 4]>,
}
impl FmPatch {
    /// Decode the FM patch.
    ///
    /// - `p` The resulting buffer or table supplied to the FM patch operation.
    ///
    /// Returns the constructed FM patch.
    pub fn decode(p: &[u8; 38]) -> Self {
        let word = |i: usize| FmPitch::from_word(u16::from_be_bytes([p[i], p[i + 1]]));
        Self {
            algorithm: p[2] & 7,
            feedback: (p[2] >> 3) & 7,
            lfo: (p[0] & 8 != 0).then_some(p[0] & 7),
            left: p[3] & 128 != 0,
            right: p[3] & 64 != 0,
            amplitude_sensitivity: (p[3] >> 4) & 3,
            pitch_sensitivity: p[3] & 7,
            key_mask: p[36] & 15,
            operators: [4, 16, 10, 22].map(|i| OperatorPatch::decode(&p[i..i + 6])),
            // Channel 3 uses four pitches in operator order. Retuning the
            // note changes only the last one.
            special_pitch: (p[1] & 64 != 0).then(|| [word(32), word(34), word(30), word(28)]),
        }
    }
}

/// Scale the remaining distance from the carrier's level to maximum attenuation.
///
/// - `total_level` Base attenuation from the instrument patch.
/// - `attenuation` Fraction of the remaining range in units of 1/128.
///
/// Returns the adjusted carrier level after limiting both inputs to 127.
pub fn carrier_level(total_level: u8, attenuation: u8) -> u8 {
    let tl = total_level.min(127);
    tl + ((u16::from(127 - tl) * u16::from(attenuation.min(127))) / 128) as u8
}

/// The possible stage values used by FM.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// The attack alternative for stage.
    Attack,
    /// The decay alternative for stage.
    Decay,
    /// The sustain alternative for stage.
    Sustain,
    /// The release alternative for stage.
    Release,
    /// The silent alternative for stage.
    Silent,
}
/// The operator used by the FM module.
#[derive(Clone, Copy)]
struct Operator {
    /// The patch stored for this operator.
    patch: OperatorPatch,
    /// The level stored for this operator.
    level: u8,
    /// The phase stored for this operator.
    phase: f32,
    /// The phase step stored for this operator.
    phase_step: f32,
    /// The attenuation stored for this operator.
    attenuation: f32,
    /// The campaign mission number.
    stage: Stage,
    /// The attack step stored for this operator.
    attack_step: f32,
    /// The decay step stored for this operator.
    decay_step: f32,
    /// The sustain step stored for this operator.
    sustain_step: f32,
    /// The release step stored for this operator.
    release_step: f32,
}
impl Operator {
    /// Construct the operator with the supplied initial state.
    ///
    /// - `patch` The patch used by this operation.
    /// - `level` The level used by this operation.
    /// - `keyed` Whether keyed applies to this operation.
    ///
    /// Returns the constructed operator.
    fn new(patch: OperatorPatch, level: u8, keyed: bool) -> Self {
        let immediate = patch.attack == 31;
        Self {
            patch,
            level,
            phase: 0.0,
            phase_step: 0.0,
            attenuation: if keyed && immediate { 0.0 } else { 1023.0 },
            stage: if !keyed {
                Stage::Silent
            } else if immediate {
                Stage::Decay
            } else {
                Stage::Attack
            },
            attack_step: 0.0,
            decay_step: 0.0,
            sustain_step: 0.0,
            release_step: 0.0,
        }
    }

    // Continuous rate model: preserve the original rate hierarchy, zero
    // rates, key scaling, and exponential attack. Exact device envelope
    // counter phase and quantization remain a fidelity boundary.
    /// Obtain the increment for the operator.
    ///
    /// - `rate` The rate used by this operation.
    /// - `key_scale` The key scale used by this operation.
    /// - `release` Whether to release.
    ///
    /// Returns the increment.
    fn increment(rate: u8, key_scale: u8, release: bool) -> f32 {
        if rate == 0 && !release {
            return 0.0;
        }
        let raw = if release { rate * 4 + 2 } else { rate * 2 };
        let effective = raw.saturating_add(key_scale).min(63);
        let group = effective / 4;
        let fraction = f32::from(effective % 4) * 0.25 + 1.0;
        let envelope_clock = PAL_SOUND_CLOCK as f32 / (144.0 * 3.0 * SAMPLE_RATE as f32);
        2.0f32.powi(i32::from(group) - 11) * fraction * envelope_clock
    }

    /// Apply the tune operation to the operator.
    ///
    /// - `pitch` The pitch used by this operation.
    fn tune(&mut self, pitch: FmPitch) {
        let key = pitch.key_code();
        let scaling = key >> (3 - self.patch.rate_scale);
        self.attack_step = Self::increment(self.patch.attack, scaling, false);
        self.decay_step = Self::increment(self.patch.decay, scaling, false);
        self.sustain_step = Self::increment(self.patch.sustain_rate, scaling, false);
        self.release_step = Self::increment(self.patch.release, scaling, true);
        let multiple = if self.patch.multiple == 0 {
            0.5
        } else {
            f32::from(self.patch.multiple)
        };
        // Detune magnitude is key-dependent. The continuous approximation
        // retains sign and the zero modes; the chip lookup is not yet audited.
        let magnitude = f32::from(self.patch.detune & 3);
        let sign = if self.patch.detune & 4 == 0 {
            1.0
        } else {
            -1.0
        };
        let detune_hz = sign * magnitude * (f32::from(key) + 1.0) / 32.0;
        let hz = (pitch.hz() * multiple + detune_hz).max(0.0);
        self.phase_step = hz / SAMPLE_RATE as f32;
    }

    /// Release the operator.
    fn release(&mut self) {
        if self.stage != Stage::Silent {
            self.stage = Stage::Release;
        }
    }

    /// Apply the envelope operation to the operator.
    fn envelope(&mut self) {
        let sustain = if self.patch.sustain_level == 15 {
            31.0 * 32.0
        } else {
            f32::from(self.patch.sustain_level) * 32.0
        };
        match self.stage {
            Stage::Attack => {
                self.attenuation -= (self.attenuation + 1.0) * self.attack_step / 16.0;
                if self.attenuation <= 0.0 {
                    self.attenuation = 0.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.attenuation += self.decay_step;
                if self.attenuation >= sustain {
                    self.attenuation = sustain;
                    self.stage = Stage::Sustain;
                }
            }
            Stage::Sustain => self.attenuation += self.sustain_step,
            Stage::Release => self.attenuation += self.release_step,
            Stage::Silent => {} // coverage-exclude: Operator::sample returns before calling envelope for a silent operator.
        }
        if self.attenuation >= 1023.0 && matches!(self.stage, Stage::Sustain | Stage::Release) {
            self.stage = Stage::Silent;
        }
    }

    /// Obtain the sample for the operator.
    ///
    /// - `modulation` The modulation used by this operation.
    /// - `pitch_lfo` The pitch lfo used by this operation.
    /// - `amplitude_lfo` The amplitude lfo used by this operation.
    /// - `tables` The tables used by this operation.
    ///
    /// Returns the sample.
    fn sample(
        &mut self,
        modulation: f32,
        pitch_lfo: f32,
        amplitude_lfo: f32,
        tables: &super::WaveTables,
    ) -> f32 {
        if self.stage == Stage::Silent {
            return 0.0;
        }
        // Envelope and feedback clocks remain at the output frame rate.
        if tables.substep == 0 {
            self.envelope();
        }
        let scale = if tables.mode == super::SoundMode::Enhanced { 0.25 } else { 1.0 };
        self.phase = (self.phase + self.phase_step * pitch_lfo * scale).fract();
        let attenuation = self.attenuation
            + 8.0 * f32::from(self.level)
            + if self.patch.amplitude_modulation {
                amplitude_lfo
            } else {
                0.0
            };
        let phase = self.phase + modulation * 4.0;
        let value = tables.sine(phase) * tables.amplitude(attenuation);
        match tables.mode {
            super::SoundMode::Classic => (value * 8192.0).round() / 8192.0,
            super::SoundMode::Enhanced => value,
        }
    }
}

/// The FM voice used by the FM module.
pub(super) struct FmVoice {
    /// The cue stored for this FM voice.
    pub(super) cue: SynthCue,
    /// The patch stored for this FM voice.
    patch: FmPatch,
    /// The operators stored for this FM voice.
    operators: [Operator; 4],
    /// The previous stored for this FM voice.
    previous: [f32; 2],
    /// Whether released applies to this FM voice.
    pub(super) released: bool,
    /// Gate ticks on the clock that advances this FM voice.
    gate_ticks: u16,
    /// Release ticks on the clock that advances this FM voice.
    pub(super) release_ticks: u8,
}
impl FmVoice {
    /// Construct the FM voice with the supplied initial state.
    ///
    /// - `cue` The cue used by this operation.
    /// - `patch` The patch used by this operation.
    /// - `tuning` The tuning used by this operation.
    ///
    /// Returns the constructed FM voice.
    pub(super) fn new(cue: SynthCue, patch: FmPatch, tuning: &Tuning) -> Self {
        let mask = tuning.fm_carrier_masks[usize::from(patch.algorithm)];
        let mut voice = Self {
            cue,
            patch,
            operators: std::array::from_fn(|i| {
                let op = patch.operators[i];
                let level = if mask & (1 << i) != 0 {
                    carrier_level(op.total_level, cue.attenuation)
                } else {
                    op.total_level
                };
                Operator::new(op, level, patch.key_mask & (1 << i) != 0)
            }),
            previous: [0.0; 2],
            released: false,
            gate_ticks: cue.gate,
            release_ticks: 254,
        };
        let pitch = fm_pitch(tuning, cue.pitch);
        for (op, pitch) in voice.operators.iter_mut().zip(patch.special_pitch.unwrap_or([pitch; 4])) {
            op.tune(pitch);
        }
        voice
    }
    /// Apply the retune operation to the FM voice.
    ///
    /// - `adjustment` The adjustment used by this operation.
    /// - `tuning` The tuning used by this operation.
    pub(super) fn retune(&mut self, adjustment: i32, tuning: &Tuning) {
        // 0FC8 retains the channel's admitted note, including during release.
        self.cue.pitch = note_pitch(self.cue.note, adjustment);
        let pitch = fm_pitch(tuning, self.cue.pitch);
        // Channel-three retunes write A6/A2, leaving the other three
        // operator frequencies at the values from the special patch.
        let first = if self.patch.special_pitch.is_some() { 3 } else { 0 };
        for op in &mut self.operators[first..] {
            op.tune(pitch);
        }
    }
    /// Release the FM voice.
    fn release(&mut self) {
        self.released = true;
        for op in &mut self.operators {
            op.release();
        }
    }
    /// Check the finished condition for the FM voice.
    ///
    /// Returns whether the finished test or action succeeded.
    pub(super) fn finished(&self) -> bool {
        self.operators.iter().all(|op| op.stage == Stage::Silent)
    }

    /// Apply the pulse operation to the FM voice.
    ///
    /// - `display` Whether to display.
    /// - `tempo` Whether tempo applies to this operation.
    pub(super) fn pulse(&mut self, display: bool, tempo: bool) {
        let eligible = if self.cue.tempo_clock { tempo } else { display };
        if !eligible {
            return;
        }
        if self.released {
            self.release_ticks = self.release_ticks.saturating_sub(1);
        } else if self.gate_ticks != 0 {
            self.gate_ticks -= 1;
            if self.gate_ticks == 0 {
                self.release();
            }
        }
    }
    /// Obtain the sample for the FM voice.
    ///
    /// - `lfo` The lfo, if supplied.
    /// - `tables` The tables used by this operation.
    ///
    /// Returns the sample values in the order shown by the signature.
    pub(super) fn sample(&mut self, lfo: Option<f32>, tables: &super::WaveTables) -> [f32; 2] {
        // The source enables a shared LFO and selects per-channel pitch and
        // amplitude sensitivity. These continuous depths are not a chip trace.
        /// Pms cents used by FM voice.
        const PMS_CENTS: [f32; 8] = [0.0, 3.4, 6.7, 10.0, 14.0, 20.0, 40.0, 80.0];
        /// Ams db used by FM voice.
        const AMS_DB: [f32; 4] = [0.0, 1.4, 5.9, 11.8];
        let pitch_lfo = lfo.map_or(1.0, |v| {
            2.0f32.powf(v * PMS_CENTS[usize::from(self.patch.pitch_sensitivity)] / 1200.0)
        });
        let amplitude_lfo = lfo.map_or(0.0, |v| {
            (v + 1.0) * 0.5 * AMS_DB[usize::from(self.patch.amplitude_sensitivity)] / 0.09375
        });
        let feedback = if self.patch.feedback == 0 {
            0.0
        } else {
            (self.previous[0] + self.previous[1])
                * 0.5
                * 2.0f32.powi(i32::from(self.patch.feedback) - 7)
        };
        let [a, b, c, d] = &mut self.operators;
        let op = |operator: &mut Operator, modulation| {
            operator.sample(modulation, pitch_lfo, amplitude_lfo, tables)
        };
        let x = op(a, feedback);
        if tables.mode == super::SoundMode::Classic || tables.substep == 3 {
            self.previous = [self.previous[1], x];
        }
        let mono = match self.patch.algorithm {
            0 => {
                let y = op(b, x);
                let z = op(c, y);
                op(d, z)
            }
            1 => {
                let y = op(b, 0.0);
                let z = op(c, x + y);
                op(d, z)
            }
            2 => {
                let y = op(b, 0.0);
                let z = op(c, y);
                op(d, x + z)
            }
            3 => {
                let y = op(b, x);
                let z = op(c, 0.0);
                op(d, y + z)
            }
            4 => {
                let y = op(b, x);
                let z = op(c, 0.0);
                y + op(d, z)
            }
            5 => op(b, x) + op(c, x) + op(d, x),
            6 => op(b, x) + op(c, 0.0) + op(d, 0.0),
            _ => x + op(b, 0.0) + op(c, 0.0) + op(d, 0.0),
        };
        // Approximate the signed nine-bit FM output before summing channels.
        let mono = match tables.mode {
            super::SoundMode::Classic => (mono * 256.0).round().clamp(-256.0, 255.0) / 256.0,
            super::SoundMode::Enhanced => mono,
        };
        [
            if self.patch.left { mono } else { 0.0 },
            if self.patch.right { mono } else { 0.0 },
        ]
    }
}

/// Obtain the lfo step for the FM.
///
/// - `rate` The rate used by this operation.
///
/// Returns the lfo step.
pub(super) fn lfo_step(rate: u8) -> f32 {
    // OPN-family nominal LFO frequencies scaled to the PAL sound clock.
    /// Ntsc hz used by lfo step.
    const NTSC_HZ: [f32; 8] = [3.98, 5.56, 6.02, 6.37, 6.88, 9.63, 48.1, 72.2];
    NTSC_HZ[usize::from(rate & 7)] * (PAL_SOUND_CLOCK as f32 / 7_670_454.0) / SAMPLE_RATE as f32
}

#[cfg(test)]
#[test]
fn special_channel_retune_changes_only_its_normal_operator_frequency() {
    let mut parameters = [0; 38];
    parameters[1] = 64;
    parameters[36] = 15;
    for slot in [4, 10, 16, 22] {
        parameters[slot] = 1;
    }
    // provenance: Invented instrument fields expose each packed operator parameter.
    parameters[28..36].copy_from_slice(&[0x15, 0x7f, 0x0b, 0x13, 0x17, 0x24, 0x1a, 0x40]);
    let patch = FmPatch::decode(&parameters);
    let tuning = super::synthetic_tuning();
    let cue = SynthCue {
        slot: 0,
        sequence: 0,
        instrument: 0,
        priority: 0,
        tempo_clock: true,
        gate: 1,
        note: 70,
        pitch: 70 * 256,
        attenuation: 0,
    };
    let mut voice = FmVoice::new(cue, patch, &tuning);
    let fixed = patch.special_pitch.unwrap();
    assert_eq!(voice.operators.map(|op| op.phase_step), fixed.map(|pitch| pitch.hz() / SAMPLE_RATE as f32));
    voice.pulse(true, true);
    assert!(voice.released);
    voice.retune(10, &tuning);
    // Note 70 is step 10 in block 5. The extra 10/256 of a step adds one.
    let retuned = FmPitch { block: 5, f_number: 833 };
    let expected = [fixed[0], fixed[1], fixed[2], retuned];
    assert_eq!(voice.operators.map(|op| op.phase_step), expected.map(|pitch| pitch.hz() / SAMPLE_RATE as f32));
}

#[cfg(test)]
#[test]
fn fm_algorithms_one_and_six_route_the_same_patch_to_distinct_mono_signals() {
    let (bank, tuning) = super::audio_fixture();
    let crate::audio::Instrument::Fm { parameters } = &bank.instruments[0] else {
        panic!("the authored instrument is FM"); // coverage-exclude: This diagnostic runs only when the test fixture fails.
    };
    let mut patch = FmPatch::decode(parameters);
    patch.right = false;
    let cue = SynthCue {
        slot: 2,
        sequence: 7,
        instrument: 0,
        priority: 41,
        tempo_clock: true,
        gate: 0,
        note: 56,
        pitch: 56 * 256,
        attenuation: 0,
    };
    let tables = super::WaveTables::new();
    let [serial_sum, parallel_carriers] = [1, 6].map(|algorithm| {
        patch.algorithm = algorithm;
        let mut voice = FmVoice::new(cue, patch, &tuning);
        let frames: Vec<_> = (0..256).map(|_| voice.sample(None, &tables)).collect();
        assert!(frames.iter().all(|[left, right]| left.is_finite() && *right == 0.0));
        assert!(frames.iter().any(|[left, _]| left.abs() >= 0.01));
        frames
    });
    assert_ne!(serial_sum, parallel_carriers);
}
