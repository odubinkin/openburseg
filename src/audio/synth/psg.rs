//! High-level tone/noise voices driven by the stock six-byte instruments.
//! The source volume envelope runs on display pulses, not note tempo.
use super::{psg_period, PAL_MASTER_HZ, SAMPLE_RATE};
use crate::audio::{playback::SynthCue, Tuning};

/// The PSG patch used by the PSG module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsgPatch {
    /// The noise mode associated with this PSG patch, when present.
    pub noise_mode: Option<u8>,
    /// The attack step stored for this PSG patch.
    pub attack_step: u8,
    /// The sustain level stored for this PSG patch.
    pub sustain_level: u8,
    /// The attack target stored for this PSG patch.
    pub attack_target: u8,
    /// The decay step stored for this PSG patch.
    pub decay_step: u8,
    /// The release step stored for this PSG patch.
    pub release_step: u8,
}
impl PsgPatch {
    /// Decode the PSG patch.
    ///
    /// - `p` The resulting buffer or table supplied to the PSG patch operation.
    /// - `noise` Whether noise applies to this operation.
    ///
    /// Returns the constructed PSG patch.
    pub fn decode(p: &[u8; 6], noise: bool) -> Self {
        Self {
            noise_mode: noise.then_some(p[0] & 7),
            attack_step: p[1],
            sustain_level: (p[2] & 15) << 4,
            attack_target: (p[3] & 15) << 4,
            decay_step: p[4],
            release_step: p[5],
        }
    }
}

/// The possible stage values used by PSG.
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
    /// The stop at display alternative for stage.
    StopAtDisplay,
    /// The silent alternative for stage.
    Silent,
}

/// The PSG voice used by the PSG module.
pub(super) struct PsgVoice {
    /// The cue stored for this PSG voice.
    pub(super) cue: SynthCue,
    /// The patch stored for this PSG voice.
    patch: PsgPatch,
    /// The campaign mission number.
    stage: Stage,
    /// The attenuation stored for this PSG voice.
    attenuation: u8,
    /// The phase stored for this PSG voice.
    phase: f64,
    /// The step stored for this PSG voice.
    step: f64,
    /// The step at display associated with this PSG voice, when present.
    step_at_display: Option<f64>,
    /// The noise stored for this PSG voice.
    noise: u16,
    /// Whether released applies to this PSG voice.
    pub(super) released: bool,
}
impl PsgVoice {
    /// Start the PSG voice.
    ///
    /// - `cue` The cue used by this operation.
    /// - `patch` The patch used by this operation.
    /// - `tuning` The tuning used by this operation.
    /// - `previous` The previous, if supplied.
    ///
    /// Returns the constructed PSG voice.
    pub(super) fn start(
        cue: SynthCue,
        patch: PsgPatch,
        tuning: &Tuning,
        previous: Option<Self>,
    ) -> Self {
        let mut voice = Self {
            cue,
            patch,
            stage: Stage::Attack,
            attenuation: previous.as_ref().map_or(255, |voice| voice.attenuation),
            phase: 0.0,
            step: 0.0,
            step_at_display: None,
            noise: 0x8000,
            released: false,
        };
        voice.set_pitch(cue.pitch, tuning);
        // Both note types retain the published volume until the next
        // display pulse. Only tone also holds its old divider and phase.
        voice.step_at_display = Some(voice.step);
        if patch.noise_mode.is_none() {
            (voice.step, voice.phase) = previous.map_or((0.0, 0.0), |voice| (voice.step, voice.phase));
        }
        voice
    }

    /// Set the pitch.
    ///
    /// - `pitch` The pitch used by this operation.
    /// - `tuning` The tuning used by this operation.
    pub(super) fn set_pitch(&mut self, pitch: i32, tuning: &Tuning) {
        self.cue.pitch = pitch;
        let clock = PAL_MASTER_HZ as f64 / 15.0;
        let tone_hz = clock / (32.0 * f64::from(psg_period(tuning, pitch).max(1)));
        let hz = match self.patch.noise_mode.map(|n| n & 3) {
            Some(0) => clock / 512.0,
            Some(1) => clock / 1024.0,
            Some(2) => clock / 2048.0,
            _ => tone_hz,
        };
        self.step = hz / f64::from(SAMPLE_RATE);
        if let Some(pending) = &mut self.step_at_display {
            *pending = self.step;
        }
    }
    /// Check the uses tone three condition for the PSG voice.
    ///
    /// Returns whether the uses tone three test or action succeeded.
    pub(super) fn uses_tone_three(&self) -> bool {
        self.patch.noise_mode.is_some_and(|mode| mode & 3 == 3)
    }
    /// Release the PSG voice.
    pub(super) fn release(&mut self) {
        if !matches!(self.stage, Stage::Silent | Stage::StopAtDisplay) {
            self.stage = Stage::Release;
        }
        self.released = true;
    }
    /// Stop the at display.
    pub(super) fn stop_at_display(&mut self) {
        self.step_at_display = None;
        self.stage = Stage::StopAtDisplay;
        self.released = true;
    }
    /// Check the finished condition for the PSG voice.
    ///
    /// Returns whether the finished test or action succeeded.
    pub(super) fn finished(&self) -> bool {
        self.stage == Stage::Silent
    }
    /// Apply the tick operation to the PSG voice.
    pub(super) fn tick(&mut self) {
        if let Some(step) = self.step_at_display.take() {
            self.step = step;
            self.attenuation = 255;
        }
        let p = self.patch;
        match self.stage {
            Stage::Attack => {
                self.attenuation = self
                    .attenuation
                    .saturating_sub(p.attack_step)
                    .max(p.attack_target);
                if self.attenuation == p.attack_target {
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                // The source permits both ascending and descending
                // attenuation, depending on the two instrument levels.
                self.attenuation = if self.attenuation > p.sustain_level {
                    self.attenuation
                        .saturating_sub(p.decay_step)
                        .max(p.sustain_level)
                } else {
                    self.attenuation
                        .saturating_add(p.decay_step)
                        .min(p.sustain_level)
                };
                if self.attenuation == p.sustain_level {
                    self.stage = Stage::Sustain;
                }
            }
            Stage::Release => {
                let (next, overflow) = self.attenuation.overflowing_add(p.release_step);
                if overflow {
                    self.attenuation = 255;
                    self.stage = Stage::Silent;
                } else {
                    self.attenuation = next;
                }
            }
            Stage::StopAtDisplay => {
                self.attenuation = 255;
                self.stage = Stage::Silent;
            }
            Stage::Sustain | Stage::Silent => {}
        }
    }
    /// Obtain the sample for the PSG voice.
    ///
    /// - `tables` The tables used by this operation.
    ///
    /// Returns the sample.
    pub(super) fn sample(&mut self, tables: &super::WaveTables) -> f32 {
        if self.finished() {
            return 0.0;
        }
        self.phase += self.step;
        if let Some(mode) = self.patch.noise_mode {
            while self.phase >= 1.0 {
                self.phase -= 1.0;
                // Sega-style periodic or white-noise shift sequence.
                let low = self.noise & 1;
                let feedback = if mode & 4 != 0 {
                    low ^ ((self.noise >> 3) & 1)
                } else {
                    low
                };
                self.noise = (self.noise >> 1) | (feedback << 15);
            }
        } else {
            self.phase = self.phase.fract();
        }
        let high = if self.patch.noise_mode.is_some() {
            self.noise & 1 != 0
        } else {
            self.phase < 0.5
        };
        let level = self.attenuation >> 4;
        let gain = if level == 15 {
            0.0
        } else {
            tables.psg_gain[usize::from(level)]
        };
        let square = if high { 1.0 } else { -1.0 };
        if tables.mode == super::SoundMode::Classic || self.patch.noise_mode.is_some() {
            return gain * square;
        }
        if self.step >= 0.5 {
            return 0.0;
        }
        // PolyBLEP corrects both discontinuities of the square wave.
        let edge = |phase: f64| {
            if phase < self.step {
                -(phase / self.step - 1.0).powi(2)
            } else if phase > 1.0 - self.step {
                ((phase - 1.0) / self.step + 1.0).powi(2)
            } else {
                0.0
            }
        };
        gain * (square + (edge(self.phase) - edge((self.phase + 0.5).fract())) as f32)
    }
}

#[cfg(test)]
#[test]
fn fixed_noise_modes_keep_their_dividers_and_decay_down_to_sustain() {
    let tuning = super::synthetic_tuning();
    let tables = super::WaveTables::new();
    let cue = SynthCue {
        slot: 2,
        sequence: 7,
        instrument: 3,
        priority: 41,
        tempo_clock: false,
        gate: 0,
        note: 54,
        pitch: 54 * 256,
        attenuation: 0,
    };
    let mut modes = Vec::new();
    for (mode, divider) in [(1, 1024.0), (2, 2048.0)] {
        let patch = PsgPatch {
            noise_mode: Some(mode),
            attack_step: 240,
            sustain_level: 32,
            attack_target: 80,
            decay_step: 17,
            release_step: 63,
        };
        let mut voice = PsgVoice::start(cue, patch, &tuning, None);
        let expected_step = (PAL_MASTER_HZ as f64 / 15.0) / divider / f64::from(SAMPLE_RATE);
        assert_eq!(voice.step, expected_step);
        voice.set_pitch(67 * 256, &tuning);
        assert_eq!(voice.step, expected_step);
        for attenuation in [80, 63, 46, 32, 32] {
            voice.tick();
            assert_eq!(voice.attenuation, attenuation);
        }
        let samples: Vec<_> = (0..1024).map(|_| voice.sample(&tables)).collect();
        assert!(samples.iter().any(|&sample| sample > 0.0));
        assert!(samples.iter().any(|&sample| sample < 0.0));
        modes.push(samples);
    }
    assert_ne!(modes[0], modes[1]);
}
