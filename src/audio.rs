//! File-only game audio catalog: samples, scores and instruments.
//! The catalog supplies typed resources to independent score and waveform renderers.
use crate::assets::{read, text, AssetError, AssetSource, FileAssets, Result};
use std::path::Path;

pub mod dispatch;
mod maps;
pub mod playback;
pub mod score;
pub mod sequence;
pub mod synth;
pub use maps::{Delivery, MusicChoice, Preview, SoundMaps, Tuning};
pub use sequence::{Token, Track};

/// Obtain the invalid for the audio.
///
/// - `reason` Cause recorded in the error or status report.
///
/// Returns the invalid.
pub(crate) fn invalid(reason: &str) -> AssetError {
    AssetError::invalid(format!("invalid audio asset: {reason}"))
}

/// The possible bank values used by audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bank {
    /// The title alternative for bank.
    Title,
    /// The game alternative for bank.
    Game,
}
impl Bank {
    /// Obtain the folder for the bank.
    ///
    /// Returns the folder.
    fn folder(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Game => "game",
        }
    }
    /// Obtain the counts for the bank.
    ///
    /// Returns the counts values in the order shown by the signature.
    fn counts(self) -> [usize; 4] {
        match self {
            Self::Title => [6, 13, 46, 6],
            Self::Game => [25, 84, 105, 10],
        }
    }
}
/// The PCM sample used by the audio module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmSample {
    /// The flags that control the operation.
    flags: u8,
    /// The data to process.
    data: Vec<u8>,
}
impl PcmSample {
    /// Decode the PCM sample.
    ///
    /// - `flags` The flags that control the operation.
    /// - `data` The data to process.
    ///
    /// Returns the PCM sample on success, or the error that prevented it from being created.
    pub fn decode(flags: u8, data: Vec<u8>) -> Result<Self> {
        // The two stock banks use one-shot samples and nonzero low-nibble timer divisors.
        if flags & 0xf0 != 0x40
            || !(1..=10).contains(&(flags & 15))
            || data.is_empty()
            || data.len() > 65535
        {
            return Err(invalid("PCM flags or size"));
        }
        Ok(Self { flags, data })
    }
    /// Read the flags recorded in the PCM sample.
    ///
    /// Returns the flags.
    pub fn flags(&self) -> u8 {
        self.flags
    }
    /// Obtain the timer divisor for the PCM sample.
    ///
    /// Returns the timer divisor.
    pub fn timer_divisor(&self) -> u8 {
        self.flags & 15
    }
    /// Obtain the data for the PCM sample.
    ///
    /// Returns the data.
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    /// Nominal rate for a caller-chosen timer clock and the stored divisor.
    /// This is not a measurement of the original hardware's effective rate.
    /// The driver scheduling and sample playback timing are not modeled here.
    ///
    /// - `timer_clock_hz` The timer clock hz used by this operation.
    ///
    /// Returns the resulting 32-bit value, or an error if the operation cannot complete.
    pub fn nominal_sample_rate(&self, timer_clock_hz: u32) -> Result<u32> {
        let rate = timer_clock_hz / u32::from(self.timer_divisor());
        if rate == 0 {
            return Err(invalid("PCM timer clock"));
        }
        Ok(rate)
    }
    /// Unsigned 8-bit mono PCM WAV, with caller-supplied sample rate.
    ///
    /// - `sample_rate_hz` The sample rate hz used by this operation.
    ///
    /// Returns the resulting byte buffer, or an error if the operation cannot complete.
    pub fn wav(&self, sample_rate_hz: u32) -> Result<Vec<u8>> {
        if sample_rate_hz == 0 {
            return Err(invalid("PCM sample rate"));
        }
        let n = self.data.len() as u32;
        let pad = n & 1;
        let mut out = b"RIFF".to_vec();
        out.extend_from_slice(&(36 + n + pad).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&sample_rate_hz.to_le_bytes());
        out.extend_from_slice(&sample_rate_hz.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&8u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&self.data);
        if pad != 0 {
            out.push(0);
        }
        Ok(out)
    }
}

/// Source DAC note mapping, before any future sequencer interpretation.
///
/// - `note` The note used by this operation.
///
/// Returns the PCM slot for note if it is available.
pub fn pcm_slot_for_note(note: u8) -> Option<u8> {
    (note < 96).then(|| (i16::from(note) - 48).rem_euclid(96) as u8)
}

/// The possible instrument values used by audio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instrument {
    /// The FM alternative for instrument.
    Fm {
        /// The parameters stored for this FM.
        parameters: [u8; 38] },
    /// The PCM alternative for instrument.
    Pcm {
        /// The rate selector stored for this PCM.
        rate_selector: u8 },
    /// The PSG tone alternative for instrument.
    PsgTone {
        /// The parameters stored for this PSG tone.
        parameters: [u8; 6] },
    /// The PSG noise alternative for instrument.
    PsgNoise {
        /// The parameters stored for this PSG noise.
        parameters: [u8; 6] },
    /// The unused alternative for instrument.
    Unused,
}
impl Instrument {
    /// Decode the instrument.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    ///
    /// Returns the instrument on success, or the error that prevented it from being created.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        match bytes {
            [0, params @ ..] if params.len() == 38 => Ok(Self::Fm {
                parameters: params.try_into().unwrap(),
            }),
            [1, selector] if *selector == 4 => Ok(Self::Pcm {
                rate_selector: *selector,
            }),
            [2, params @ ..] if params.len() == 6 => Ok(Self::PsgTone {
                parameters: params.try_into().unwrap(),
            }),
            [3, params @ ..] if params.len() == 6 => Ok(Self::PsgNoise {
                parameters: params.try_into().unwrap(),
            }),
            [0x63] => Ok(Self::Unused),
            _ => Err(invalid("instrument record")),
        }
    }
    /// Obtain the encode for the instrument.
    ///
    /// Returns the collection of encode.
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Fm { parameters } => [vec![0], parameters.to_vec()].concat(),
            Self::Pcm { rate_selector } => vec![1, *rate_selector],
            Self::PsgTone { parameters } => [vec![2], parameters.to_vec()].concat(),
            Self::PsgNoise { parameters } => [vec![3], parameters.to_vec()].concat(),
            Self::Unused => vec![0x63],
        }
    }
}

/// The pitch step used by the audio module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PitchStep {
    /// The duration stored for this pitch step.
    pub duration: u8,
    /// The change stored for this pitch step.
    pub delta: i16,
}
/// The pitch envelope used by the audio module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchEnvelope {
    /// The initial stored for this pitch envelope.
    pub initial: i16,
    /// The steps stored for this pitch envelope.
    pub steps: Vec<PitchStep>,
}
impl PitchEnvelope {
    /// Decode the pitch envelope.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    ///
    /// Returns the pitch envelope on success, or the error that prevented it from being created.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 3
            || bytes.len() > 255
            || !bytes.len().is_multiple_of(3)
            || bytes.last() != Some(&0)
        {
            return Err(invalid("pitch envelope size or terminator"));
        }
        let initial = i16::from_le_bytes([bytes[0], bytes[1]]);
        let mut steps = Vec::new();
        for step in bytes[2..bytes.len() - 1].chunks_exact(3) {
            if step[0] == 0 {
                return Err(invalid("premature pitch envelope terminator"));
            }
            steps.push(PitchStep {
                duration: step[0],
                delta: i16::from_le_bytes([step[1], step[2]]),
            });
        }
        Ok(Self { initial, steps })
    }
    /// Obtain the encode for the pitch envelope.
    ///
    /// Returns the collection of encode.
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = self.initial.to_le_bytes().to_vec();
        for step in &self.steps {
            bytes.push(step.duration);
            bytes.extend_from_slice(&step.delta.to_le_bytes());
        }
        bytes.push(0);
        bytes
    }
}
/// The sequence used by the audio module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sequence {
    /// The tracks stored for this sequence.
    pub tracks: Vec<Track>,
}
/// The audio bank used by the audio module.
#[derive(Debug, Clone)]
pub struct AudioBank {
    /// The samples stored for this audio bank.
    pub samples: Vec<Option<PcmSample>>,
    /// The sequences stored for this audio bank.
    pub sequences: Vec<Sequence>,
    /// The instruments stored for this audio bank.
    pub instruments: Vec<Instrument>,
    /// The envelopes stored for this audio bank.
    pub envelopes: Vec<PitchEnvelope>,
}

/// Obtain the row for the audio.
///
/// - `lines` The lines to update.
/// - `count` The number of records or iterations to process.
///
/// Returns the computed value, or an error if the operation cannot complete.
fn row<'a>(lines: &mut std::str::Lines<'a>, count: usize) -> Result<Vec<&'a str>> {
    let fields: Vec<_> = lines
        .next()
        .ok_or_else(|| invalid("missing bank index row"))?
        .split_ascii_whitespace()
        .collect();
    if fields.len() != count {
        return Err(invalid("bank index row width"));
    }
    Ok(fields)
}
/// Obtain the number for the audio.
///
/// - `s` Text supplied to the number operation.
///
/// Returns the computed value, or an error if the operation cannot complete.
fn number<T: std::str::FromStr>(s: &str) -> Result<T> {
    s.parse().map_err(|_| invalid("bank index number"))
}
/// Obtain the count for the audio.
///
/// - `lines` The lines to update.
/// - `key` The key or lookup key to resolve.
/// - `expected` The expected used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn count(lines: &mut std::str::Lines<'_>, key: &str, expected: usize) -> Result<()> {
    let r = row(lines, 2)?;
    if r[0] != key || number::<usize>(r[1])? != expected {
        return Err(invalid("bank index count"));
    }
    Ok(())
}
impl AudioBank {
    /// Load the audio bank.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the audio bank on success, or the error that prevented it from being created.
    pub fn load(root: &Path, bank: Bank) -> Result<Self> {
        Self::load_from(&FileAssets(root), bank)
    }
    /// Load the from.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the audio bank on success, or the error that prevented it from being created.
    pub fn load_from(root: &dyn AssetSource, bank: Bank) -> Result<Self> {
        let base = format!("audio/{}", bank.folder());
        let load = |name: &str| read(root, &format!("{base}/{name}"));
        let index = text(root, &format!("{base}/index.txt"))?;
        let mut lines = index.lines();
        if lines.next() != Some("DUNE2-AUDIO-BANK 1") {
            return Err(invalid("bank index version"));
        }
        let [ns, nq, ni, ne] = bank.counts();
        count(&mut lines, "samples", ns)?;
        let mut samples = Vec::with_capacity(ns);
        for id in 0..ns {
            let r = row(&mut lines, 3)?;
            if number::<usize>(r[0])? != id {
                return Err(invalid("sample ID order"));
            }
            let flags: u8 = number(r[1])?;
            let size: usize = number(r[2])?;
            if size == 0 {
                if flags != 0 || bank != Bank::Title || id != 4 {
                    return Err(invalid("absent sample"));
                }
                samples.push(None);
            } else {
                if bank == Bank::Title && id == 4 {
                    return Err(invalid("unexpected title sample"));
                }
                let data = load(&format!("samples/{id:02}.u8"))?;
                if data.len() != size {
                    return Err(invalid("sample length"));
                }
                samples.push(Some(PcmSample::decode(flags, data)?));
            }
        }
        count(&mut lines, "sequences", nq)?;
        let mut sequences = Vec::with_capacity(nq);
        for id in 0..nq {
            let r = row(&mut lines, 2)?;
            let n: usize = number(r[1])?;
            let present = match bank {
                Bank::Title => matches!(id, 0 | 10..=12),
                Bank::Game => matches!(id, 0..=18 | 20..=44 | 64..=83),
            };
            if number::<usize>(r[0])? != id || n > 16 || (n != 0) != present {
                return Err(invalid("sequence ID or track count"));
            }
            let tracks = (0..n)
                .map(|track| Track::decode(load(&format!("tracks/{id:02}-{track:02}.seq"))?))
                .collect::<Result<Vec<_>>>()?;
            sequences.push(Sequence { tracks });
        }
        let expected_tracks = match bank {
            Bank::Title => 9,
            Bank::Game => 134,
        };
        if sequences.iter().map(|s| s.tracks.len()).sum::<usize>() != expected_tracks {
            return Err(invalid("total bank track count"));
        }
        count(&mut lines, "instruments", ni)?;
        count(&mut lines, "envelopes", ne)?;
        if lines.next().is_some() {
            return Err(invalid("extra bank index rows"));
        }
        let instruments = (0..ni)
            .map(|id| Instrument::decode(&load(&format!("instruments/{id:03}.bin"))?))
            .collect::<Result<Vec<_>>>()?;
        let envelopes = (0..ne)
            .map(|id| PitchEnvelope::decode(&load(&format!("envelopes/{id:02}.bin"))?))
            .collect::<Result<Vec<_>>>()?;
        for seq in &sequences {
            for track in &seq.tracks {
                track.validate(&instruments, ne, &samples)?;
            }
        }
        Ok(Self {
            samples,
            sequences,
            instruments,
            envelopes,
        })
    }
    /// Obtain the sequence for the audio bank.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the sequence if it is available.
    pub fn sequence(&self, id: u8) -> Option<&Sequence> {
        self.sequences
            .get(usize::from(id))
            .filter(|s| !s.tracks.is_empty())
    }
    /// Obtain the sample for the audio bank.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the sample if it is available.
    pub fn sample(&self, id: u8) -> Option<&PcmSample> {
        self.samples.get(usize::from(id)).and_then(Option::as_ref)
    }
    /// Sample the for note.
    ///
    /// - `note` The note used by this operation.
    ///
    /// Returns the for note if it is available.
    pub fn sample_for_note(&self, note: u8) -> Option<&PcmSample> {
        self.sample(pcm_slot_for_note(note)?)
    }
}
/// Loaded audio resources used by this subsystem.
#[derive(Debug)]
pub struct AudioAssets {
    /// The title stored for this audio assets.
    pub title: AudioBank,
    /// The game stored for this audio assets.
    pub game: AudioBank,
    /// The maps stored for this audio assets.
    pub maps: SoundMaps,
    /// The tuning stored for this audio assets.
    pub tuning: Tuning,
}
impl AudioAssets {
    /// Load the audio assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the audio assets on success, or the error that prevented it from being created.
    pub fn load(root: &Path) -> Result<Self> {
        Self::load_from(&FileAssets(root))
    }
    /// Load the from.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the audio assets on success, or the error that prevented it from being created.
    pub fn load_from(root: &dyn AssetSource) -> Result<Self> {
        let title = AudioBank::load_from(root, Bank::Title)?;
        let game = AudioBank::load_from(root, Bank::Game)?;
        let maps = SoundMaps::load(root, &game)?;
        Ok(Self {
            title,
            game,
            maps,
            tuning: Tuning::load(root)?,
        })
    }
    /// Obtain the bank for the audio assets.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the bank.
    pub fn bank(&self, bank: Bank) -> &AudioBank {
        match bank {
            Bank::Title => &self.title,
            Bank::Game => &self.game,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pcm_wav_preserves_samples_and_explicit_rate() {
        let p = PcmSample::decode(0x45, vec![0, 128, 255]).unwrap();
        assert_eq!(p.timer_divisor(), 5);
        assert_eq!(p.nominal_sample_rate(50000).unwrap(), 10000);
        let w = p.wav(10000).unwrap();
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()), 40);
        assert_eq!(&w[8..16], b"WAVEfmt ");
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), 10000);
        assert_eq!(&w[36..44], b"data\x03\0\0\0");
        assert_eq!(&w[44..], &[0, 128, 255, 0]);
        assert!(p.wav(0).is_err());
        assert!(PcmSample::decode(0x40, vec![1]).is_err());
        assert_eq!(pcm_slot_for_note(48), Some(0));
        assert_eq!(pcm_slot_for_note(0), Some(48));
        assert_eq!(pcm_slot_for_note(96), None);
    }
    #[test]
    fn typed_instruments_and_pitch_records_are_lossless() {
        for bytes in [vec![0; 39], vec![1, 4], vec![2; 7], vec![3; 7], vec![0x63]] {
            assert_eq!(Instrument::decode(&bytes).unwrap().encode(), bytes);
        }
        assert!(Instrument::decode(&[0, 1]).is_err());
        let source = [0x70, 0xfe, 10, 40, 0, 0];
        let e = PitchEnvelope::decode(&source).unwrap();
        assert_eq!(e.initial, -400);
        assert_eq!(
            e.steps,
            [PitchStep {
                duration: 10,
                delta: 40
            }]
        );
        assert_eq!(e.encode(), source);
        assert!(PitchEnvelope::decode(&[0; 6]).is_err());
    }
}
