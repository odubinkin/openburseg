//! Deterministic audio inputs for the mixer and desktop host tests.
use super::audio::{AudioBank, Instrument, PcmSample, Sequence, Track, Tuning};

/// Build oscillator tables from authored steps.
///
/// Returns compatible FM and PSG tuning for mixer tests.
pub(crate) fn synthetic_tuning() -> Tuning {
    Tuning {
        // Uniform steps make fractional pitch changes easy to check by hand.
        fm_frequencies: std::array::from_fn(|i| 512 + 32 * i as u16),
        psg_periods: std::array::from_fn(|i| {
            (1017.0 * 2.0f64.powf(-(i as f64) / 12.0)).round() as u16
        }),
        fm_carrier_masks: [0b1111; 8],
    }
}

/// Compose a score that exercises FM, PSG, and PCM.
///
/// Returns the score bank and its fixture oscillator tuning.
pub(crate) fn audio_fixture() -> (AudioBank, Tuning) {
    let mut fm = [0; 38];
    fm[2] = 7;
    fm[3] = 0xc0;
    fm[36] = 15;
    for i in [4, 10, 16, 22] {
        fm[i] = 1;
        fm[i + 1] = 25;
        fm[i + 2] = 31;
        fm[i + 3] = 10;
        fm[i + 5] = 0x4f;
    }
    let track = |instrument, note| {
        Track::decode(vec![
            0xc0, 0x61, instrument, 0x6a, 50, 0x8c, 0xd8, note, 0x60,
        ])
        .unwrap()
    };
    let bank = AudioBank {
        samples: vec![Some(PcmSample::decode(0x45, vec![200; 3000]).unwrap())],
        sequences: vec![Sequence {
            tracks: vec![track(0, 48), track(1, 40), track(2, 48), track(3, 48)],
        }],
        instruments: vec![
            Instrument::Fm { parameters: fm },
            Instrument::PsgTone {
                parameters: [0, 255, 0, 0, 5, 255],
            },
            Instrument::PsgNoise {
                parameters: [4, 255, 0, 0, 5, 255],
            },
            Instrument::Pcm { rate_selector: 4 },
        ],
        envelopes: vec![],
    };
    let tuning = synthetic_tuning();
    (bank, tuning)
}
