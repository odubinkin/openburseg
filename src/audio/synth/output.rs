//! Fixed-cost reconstruction filters. Allocate coefficients only at engine creation.
use super::{SoundMode, SAMPLE_RATE};
use std::f64::consts::PI;

const PHASES: usize = 1024;
const TAPS: usize = 32;

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        1.0
    } else {
        (PI * x).sin() / (PI * x)
    }
}

fn normalized<const N: usize>(mut weights: [f32; N]) -> [f32; N] {
    let sum = weights.iter().sum::<f32>();
    for w in &mut weights {
        *w /= sum;
    }
    weights
}

pub(super) struct Reconstruction(Vec<[f32; TAPS]>);

impl Reconstruction {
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

const FIR: usize = 49;
const TRANSITION: u32 = SAMPLE_RATE / 500;

pub(super) struct Output {
    weights: [f32; FIR],
    history: [[f32; 2]; FIR],
    low: [f32; 2],
    last: [f32; 2],
    from: [f32; 2],
    remaining: u32,
}

impl Output {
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
            low: [0.0; 2],
            last: [0.0; 2],
            from: [0.0; 2],
            remaining: 0,
        }
    }

    pub fn clear(&mut self) {
        self.history.fill([0.0; 2]);
        self.low = [0.0; 2];
        self.remaining = 0;
        self.last = [0.0; 2];
    }

    pub fn switch_mode(&mut self) {
        // Bridge the filter restart over two milliseconds during live playback.
        self.from = self.last;
        self.clear();
        self.remaining = TRANSITION;
    }

    pub fn mix(&mut self, mode: SoundMode, fm: [[f32; 2]; 4], shared: f32) -> [f32; 2] {
        let mut out = [0.0; 2];
        match mode {
            SoundMode::Enhanced => {
                self.history.copy_within(4.., 0);
                self.history[FIR - 4..].copy_from_slice(&fm);
                for (frame, w) in self.history.iter().zip(self.weights.iter()) {
                    out[0] += frame[0] * w;
                    out[1] += frame[1] * w;
                }
                out = out.map(|v| v * 0.12 + shared);
            }
            SoundMode::Classic => {
                // Approximate the bandwidth of a console output stage.
                // One pole near 3.4 kHz, not a calibration to a specific board.
                for (low, v) in self.low.iter_mut().zip(fm[0]) {
                    *low += 0.36 * (v * 0.12 + shared - *low);
                    if low.abs() < 1e-12 {
                        *low = 0.0;
                    }
                }
                out = self.low;
            }
        }
        if self.remaining > 0 {
            let weight = self.remaining as f32 / TRANSITION as f32;
            for (value, start) in out.iter_mut().zip(self.from) {
                *value += weight * (start - *value);
            }
            self.remaining -= 1;
        }
        self.last = out.map(|v| v.clamp(-1.0, 1.0));
        self.last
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
        for _ in 0..16 {
            output.mix(
                SoundMode::Enhanced,
                [[1.0, 1.0], [1.0, 0.0], [1.0, -1.0], [1.0, 0.0]],
                0.0,
            );
        }
        let previous = output.last;
        assert!((previous[0] - 0.12).abs() < 1e-6);
        assert!(previous[1].abs() < 0.0001);
        output.switch_mode();
        assert_eq!(output.mix(SoundMode::Classic, [[0.0; 2]; 4], 0.0), previous);
    }
}
