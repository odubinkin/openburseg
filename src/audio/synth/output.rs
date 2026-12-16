//! Fixed-cost reconstruction filters. Allocate coefficients only at engine creation.
use super::{SoundMode, SAMPLE_RATE};
use std::f64::consts::PI;

/// Fractional delays per input sample.
const PHASES: usize = 1024;
/// Reconstruction kernel width.
const TAPS: usize = 32;

/// Returns the normalized sinc function at the given offset.
/// - `x` Offset in sample periods.
fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        1.0
    } else {
        (PI * x).sin() / (PI * x)
    }
}

/// Returns coefficients scaled to unity gain.
/// - `weights` Unscaled filter coefficients.
fn normalized<const N: usize>(mut weights: [f32; N]) -> [f32; N] {
    let sum = weights.iter().sum::<f32>();
    for w in &mut weights {
        *w /= sum;
    }
    weights
}

/// Precomputed fractional-delay kernels.
pub(super) struct Reconstruction(Vec<[f32; TAPS]>);

impl Reconstruction {
    /// Returns an initialized filter with precomputed coefficients.
    pub fn new() -> Self {
        Self(
            (0..=PHASES)
                .map(|phase| {
                    normalized(std::array::from_fn(|i| {
                        let x = i as f64 - 15.0 - phase as f64 / PHASES as f64;
                        (sinc(x) * sinc(x / 16.0)) as f32
                    }))
                })
                .collect(),
        )
    }

    /// Returns a reconstructed signed sample at a fractional position.
    /// - `data` Unsigned PCM input.
    /// - `index` Integral sample position.
    /// - `period` Denominator of the fractional delay.
    /// - `remainder` Numerator of the fractional delay.
    pub fn sample(&self, data: &[u8], index: usize, remainder: u64, period: u64) -> f32 {
        let phase = ((remainder * PHASES as u64 + period / 2) / period) as usize;
        // Zero-extend one-shots around both ends, in signed sample space.
        let start = 15usize.saturating_sub(index);
        let end = TAPS.min(data.len() - index + 15);
        self.0[phase][start..end]
            .iter()
            .zip(&data[index.saturating_sub(15)..])
            .map(|(&w, &v)| w * (f32::from(v) - 128.0))
            .sum::<f32>()
            / 128.0
    }
}

/// Length of the stereo decimation filter.
const FIR: usize = 49;
// Twenty milliseconds, with continuous filter histories even during fast A/B changes.
/// Number of output frames in a profile crossfade.
const TRANSITION: u32 = SAMPLE_RATE / 50;

/// Returns the target blend for a sound profile.
/// - `mode` Requested sound profile.
fn weights(mode: SoundMode) -> [f32; 3] {
    match mode {
        SoundMode::Clear => [1.0, 0.0, 0.0],
        SoundMode::Balanced => [0.0, 1.0, 0.0],
        SoundMode::Warm => [0.0, 0.0, 1.0],
    }
}

/// Returns the next low-pass sample and updates filter memory.
/// - `alpha` Smoothing coefficient.
/// - `input` Incoming sample.
/// - `state` Previous filter value.
fn smooth(state: &mut f32, input: f32, alpha: f32) -> f32 {
    *state += alpha * (input - *state);
    if state.abs() < 1e-12 {
        *state = 0.0;
    }
    *state
}

/// Stereo decimator and profile crossfade state.
pub(super) struct Output {
    /// Low-pass coefficients for decimation.
    weights: [f32; FIR],
    /// Recent oversampled stereo frames.
    history: [[f32; 2]; FIR],
    /// Smoothed percussion sample.
    drum: f32,
    /// Stereo filter history for the balanced profile.
    balanced: [f32; 2],
    /// Stereo filter history for the warm profile.
    warm: [f32; 2],
    /// Selected output profile.
    mode: SoundMode,
    /// Current profile gains.
    blend: [f32; 3],
    /// Output frames left in the crossfade.
    remaining: u32,
}

impl Output {
    /// Returns an initialized filter with precomputed coefficients.
    pub fn new() -> Self {
        Self {
            // Blackman-windowed low pass at 21 kHz for the 192 kHz FM bus.
            weights: normalized(std::array::from_fn(|i| {
                let x = i as f64 - 24.0;
                let a = PI * x / 24.0;
                (sinc(x * 42000.0 / (4.0 * SAMPLE_RATE as f64))
                    * (0.42 + 0.5 * a.cos() + 0.08 * (2.0 * a).cos())) as f32
            })),
            history: [[0.0; 2]; FIR],
            drum: 0.0,
            balanced: [0.0; 2],
            warm: [0.0; 2],
            mode: SoundMode::default(),
            blend: weights(SoundMode::default()),
            remaining: 0,
        }
    }

    #[cfg(test)]
    pub fn mode(&self) -> SoundMode {
        self.mode
    }

    /// Reset the filters while preserving the selected profile.
    pub fn clear(&mut self) {
        self.history.fill([0.0; 2]);
        self.drum = 0.0;
        self.balanced = [0.0; 2];
        self.warm = [0.0; 2];
        self.remaining = 0;
        self.blend = weights(self.mode);
    }

    /// Begin a crossfade to a new profile.
    /// - `mode` Requested sound profile.
    pub fn switch_mode(&mut self, mode: SoundMode) {
        if self.mode != mode {
            self.mode = mode;
            self.remaining = TRANSITION;
        }
    }

    /// Returns one stereo frame after filtering and blending.
    /// - `drums` Percussion contribution.
    /// - `fm` Oversampled stereo input.
    /// - `shared` Shared mono contribution.
    pub fn mix(&mut self, fm: [[f32; 2]; 4], shared: f32, drums: f32) -> [f32; 2] {
        self.history.copy_within(4.., 0);
        self.history[FIR - 4..].copy_from_slice(&fm);
        let mut out = [0.0; 2];
        for (frame, w) in self.history.iter().zip(self.weights.iter()) {
            out[0] += frame[0] * w;
            out[1] += frame[1] * w;
        }

        // Interpolate from the current blend, even if the previous fade is unfinished.
        if self.remaining > 0 {
            let target = weights(self.mode);
            for (weight, end) in self.blend.iter_mut().zip(target) {
                *weight += (end - *weight) / self.remaining as f32;
            }
            self.remaining -= 1;
        }

        // Isolate the grain of low-rate music samples without dulling speech.
        // Replace just the drum contribution with a ~2.9 kHz low-pass version.
        let correction = smooth(&mut self.drum, drums, 0.31) - drums;
        for (channel, value) in out.iter_mut().enumerate() {
            let clear = *value * 0.12 + shared;
            let treated = clear + correction;
            // Gentle roll-off for synth brightness vs. stronger full-mix softening.
            let balanced = smooth(&mut self.balanced[channel], treated, 0.65);
            let warm = smooth(&mut self.warm[channel], treated, 0.36);
            let [a, b, c] = self.blend;
            *value = (clear * a + balanced * b + warm * c).clamp(-1.0, 1.0);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sinc_preserves_dc_and_interpolates_between_samples() {
        let table = Reconstruction::new();
        for phase in 0..=1023 {
            assert!((table.sample(&[192; 32], 15, phase, 1024) - 0.5).abs() < 1e-6);
        }
        let mut impulse = [128; 32];
        impulse[15] = 192;
        assert_eq!(table.sample(&impulse, 15, 0, 2), 0.5);
        assert!((0.31..0.33).contains(&table.sample(&impulse, 15, 1, 2)));
        assert_eq!(table.sample(&[128], 0, 1, 2), 0.0);
    }

    #[test]
    fn decimation_suppresses_ultrasonic_tone_and_switch_has_no_step() {
        let mut output = Output::new();
        output.switch_mode(SoundMode::Clear);
        output.clear();
        let fm = [[1.0, 1.0], [1.0, 0.0], [1.0, -1.0], [1.0, 0.0]];
        let mut previous = [0.0; 2];
        for _ in 0..16 {
            previous = output.mix(fm, 0.0, 0.0);
        }
        assert!((previous[0] - 0.12).abs() < 1e-6);
        assert!(previous[1].abs() < 0.0001);
        output.switch_mode(SoundMode::Warm);
        let first = output.mix(fm, 0.0, 0.0);
        assert!((first[0] - previous[0]).abs() < 1e-6);
        output.switch_mode(SoundMode::Balanced);
        for _ in 0..TRANSITION {
            output.mix(fm, 0.0, 0.0);
        }
        assert_eq!(output.blend, weights(SoundMode::Balanced));
    }

    #[test]
    fn profiles_tame_percussion_more_than_dialogue_and_retain_bass() {
        fn power(mode: SoundMode, hz: f32, drums: bool) -> f32 {
            let mut output = Output::new();
            output.switch_mode(mode);
            output.clear();
            (0..1440)
                .map(|n| {
                    let input =
                        0.2 * (std::f32::consts::TAU * hz * n as f32 / SAMPLE_RATE as f32).sin();
                    output.mix([[0.0; 2]; 4], input, if drums { input } else { 0.0 })[0].powi(2)
                })
                .skip(480)
                .sum()
        }
        let clear = power(SoundMode::Clear, 4000.0, true);
        let balanced = power(SoundMode::Balanced, 4000.0, true);
        let warm = power(SoundMode::Warm, 4000.0, true);
        assert!(warm < balanced && balanced < clear * 0.4);
        assert!(power(SoundMode::Balanced, 4000.0, false) > clear * 0.8);
        assert!(power(SoundMode::Warm, 100.0, true) > power(SoundMode::Clear, 100.0, true) * 0.99);
    }
}
