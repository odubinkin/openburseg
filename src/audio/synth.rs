//! Render score commands in stereo using audio banks from the local asset pack.
//! Device callbacks and offline tests use the same deterministic mixer.
mod fm;
mod output;
use super::dispatch::SoundMode;
mod psg;
pub use fm::{carrier_level, FmPatch, OperatorPatch};
pub use psg::PsgPatch;

use super::{
    dispatch::Command,
    playback::{
        note_pitch, pal_pcm_period, AudioSink, PcmCue, ScoreScheduler, SynthCue, PAL_MASTER_HZ,
    },
    AudioBank, Instrument, Tuning,
};
use fm::FmVoice;
use psg::PsgVoice;
use std::{sync::Arc, time::Duration};

/// Sample rate used by synth.
pub const SAMPLE_RATE: u32 = 48_000;
/// Frames per display used by synth.
const FRAMES_PER_DISPLAY: usize = SAMPLE_RATE as usize / 50;
/// Pal sound clock used by synth.
const PAL_SOUND_CLOCK: f64 = PAL_MASTER_HZ as f64 / 7.0;

/// The FM pitch used by the synth module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FmPitch {
    /// The block stored for this FM pitch.
    pub block: u8,
    /// The f number stored for this FM pitch.
    pub f_number: u16,
}
impl FmPitch {
    /// Construct the FM pitch from the supplied word.
    ///
    /// - `word` The encoded 16-bit word.
    ///
    /// Returns the constructed FM pitch.
    pub fn from_word(word: u16) -> Self {
        Self {
            block: ((word >> 11) & 7) as u8,
            f_number: word & 0x7ff,
        }
    }
    /// Obtain the hz for the FM pitch.
    ///
    /// Returns the hz.
    pub fn hz(self) -> f32 {
        (PAL_SOUND_CLOCK / 144.0
            * f64::from(self.f_number)
            * 2.0f64.powi(i32::from(self.block) - 1)
            / 1_048_576.0) as f32
    }
    /// Obtain the key code for the FM pitch.
    ///
    /// Returns the key code.
    fn key_code(self) -> u8 {
        /// Note used by FM pitch.
        // provenance: FM synthesis maps the oscillator frequency band to the low key-code bits.
        const NOTE: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 3, 3, 3, 3, 3, 3];
        self.block * 4 + NOTE[usize::from((self.f_number >> 7).min(15))]
    }
}

/// Obtain the interpolate for the synth.
///
/// - `table` The table used by this operation.
/// - `index` The zero-based index into the relevant sequence.
/// - `fraction` The fraction used by this operation.
///
/// Returns the interpolate.
fn interpolate(table: &[u16], index: usize, fraction: i32) -> u16 {
    let a = i32::from(table[index]);
    let b = i32::from(table[index + 1]);
    (a + ((b - a) * fraction).div_euclid(256)) as u16
}

/// Interpolate between adjacent FM tuning entries for a fractional semitone.
///
/// - `tuning` Frequency data loaded from the local `audio/tuning.bin` resource.
/// - `pitch` Note position in units of 1/256 of a semitone.
///
/// Returns the octave block and interpolated frequency number.
pub fn fm_pitch(tuning: &Tuning, pitch: i32) -> FmPitch {
    let pitch = pitch.clamp(0, 96 * 256 - 1);
    let note = pitch / 256;
    FmPitch {
        block: (note / 12) as u8,
        f_number: interpolate(&tuning.fm_frequencies, (note % 12) as usize, pitch % 256),
    }
}
/// Obtain the PSG period for the synth.
///
/// - `tuning` The tuning used by this operation.
/// - `pitch` The pitch used by this operation.
///
/// Returns the PSG period.
pub fn psg_period(tuning: &Tuning, pitch: i32) -> u16 {
    let pitch = pitch.clamp(33 * 256, 96 * 256 - 1) - 33 * 256;
    interpolate(&tuning.psg_periods, (pitch / 256) as usize, pitch % 256)
}

/// The wave tables used by the synth module.
struct WaveTables {
    /// Current oversampling step.
    substep: usize,
    /// The sine stored for this wave tables.
    sine: [f32; 4096],
    /// The attenuation stored for this wave tables.
    attenuation: [f32; 1024],
    /// The PSG gain stored for this wave tables.
    psg_gain: [f32; 16],
}
impl WaveTables {
    /// Construct the wave tables with the supplied initial state.
    ///
    /// Returns the constructed wave tables.
    fn new() -> Self {
        Self {
            substep: 0,
            sine: std::array::from_fn(|i| (i as f32 * std::f32::consts::TAU / 4096.0).sin()),
            attenuation: std::array::from_fn(|i| 10.0f32.powf(-(i as f32) * 0.09375 / 20.0)),
            psg_gain: std::array::from_fn(|i| 10.0f32.powf(-(i as f32) * 2.0 / 20.0)),
        }
    }
    /// Obtain the sine for the wave tables.
    ///
    /// - `phase` Current stage of the state machine.
    ///
    /// Returns the sine.
    fn sine(&self, phase: f32) -> f32 {
        let position = phase.rem_euclid(1.0) * 4096.0;
        let i = position as usize & 4095;
        self.sine[i] + position.fract() * (self.sine[(i + 1) & 4095] - self.sine[i])
    }
    /// Obtain the amplitude for the wave tables.
    ///
    /// - `level` The level used by this operation.
    ///
    /// Returns the amplitude.
    fn amplitude(&self, level: f32) -> f32 {
        if level >= 1023.0 {
            0.0
        } else {
            let i = level.max(0.0) as usize;
            let a = self.attenuation[i];
            a + level.max(0.0).fract() * (self.attenuation[i + 1] - a)
        }
    }
}

/// The PCM voice used by the synth module.
struct PcmVoice {
    /// The cue stored for this PCM voice.
    cue: PcmCue,
    // Both values are expressed in master ticks scaled by the output rate.
    /// The phase stored for this PCM voice.
    phase: u64,
    /// The sample period stored for this PCM voice.
    sample_period: u64,
}

/// Choose the channel.
///
/// - `channels` The channels used by this operation.
/// - `allowed` The allowed used by this operation.
/// - `state` The state used by this operation.
/// - `reuse` The reuse used by this operation.
/// - `cue` The cue used by this operation.
///
/// Returns the channel if it is available.
fn choose_channel<T>(
    channels: &[Option<T>],
    allowed: impl Fn(usize) -> bool,
    state: impl Fn(&T) -> (SynthCue, Option<u8>),
    reuse: impl Fn(SynthCue, Option<u8>) -> bool,
    cue: SynthCue,
) -> Option<usize> {
    // Reuse a matching owner, then the channel with the smallest release
    // counter. A never-used channel starts at zero. Equal counters keep
    // source traversal order. Only keyed voices require a priority check.
    let mut released: Option<(usize, u8)> = None;
    let mut weakest: Option<(usize, u8)> = None;
    for (index, voice) in channels.iter().enumerate().filter(|(i, _)| allowed(*i)) {
        let Some(voice) = voice else {
            if released.is_none_or(|(_, ticks)| ticks != 0) {
                released = Some((index, 0));
            }
            continue;
        };
        let (old, release_ticks) = state(voice);
        if reuse(old, release_ticks) {
            return Some(index);
        }
        if let Some(ticks) = release_ticks {
            if released.is_none_or(|(_, previous)| ticks < previous) {
                released = Some((index, ticks));
            }
        } else if old.priority <= cue.priority
            && weakest.is_none_or(|(_, priority)| old.priority < priority)
        {
            weakest = Some((index, old.priority));
        }
    }
    released.or(weakest).map(|(index, _)| index)
}

/// Diagnostics for deterministic tests, not gameplay or device state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    /// The FM notes stored for this render stats.
    pub fm_notes: u64,
    /// The tone notes stored for this render stats.
    pub tone_notes: u64,
    /// The noise notes stored for this render stats.
    pub noise_notes: u64,
    /// The PCM notes stored for this render stats.
    pub pcm_notes: u64,
    /// The refused notes stored for this render stats.
    pub refused_notes: u64,
}

/// The mixer used by the synth module.
struct Mixer {
    /// The resource or memory bank to use.
    bank: Arc<AudioBank>,
    /// The tuning stored for this mixer.
    tuning: Tuning,
    /// The tables stored for this mixer.
    tables: WaveTables,
    /// Fractional sample lookup for PCM playback.
    reconstruction: output::Reconstruction,
    /// Final stereo filtering and voicing.
    output: output::Output,
    /// FM voices in allocation order (channels 1, 2, 4, 5, 6, 3).
    /// Channel 6 shares its slot with PCM. Channel 3 supports per-operator pitch.
    fm: [Option<FmVoice>; 6],
    /// The tones stored for this mixer.
    tones: [Option<PsgVoice>; 3],
    /// The noise associated with this mixer, when present.
    noise: Option<PsgVoice>,
    /// The PCM associated with this mixer, when present.
    pcm: Option<PcmVoice>,
    /// The lfo phase stored for this mixer.
    lfo_phase: f32,
    /// The lfo step stored for this mixer.
    lfo_step: f32,
    /// The stats stored for this mixer.
    stats: RenderStats,
}
impl Mixer {
    /// Construct the mixer with the supplied initial state.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `tuning` The tuning used by this operation.
    ///
    /// Returns the constructed mixer.
    fn new(bank: Arc<AudioBank>, tuning: Tuning) -> Self {
        Self {
            bank,
            tuning,
            tables: WaveTables::new(),
            reconstruction: output::Reconstruction::new(),
            output: output::Output::new(),
            fm: std::array::from_fn(|_| None),
            tones: std::array::from_fn(|_| None),
            noise: None,
            pcm: None,
            lfo_phase: 0.0,
            lfo_step: 0.0,
            stats: RenderStats::default(),
        }
    }

    /// Obtain the frame for the mixer.
    ///
    /// Returns the frame values in the order shown by the signature.
    fn frame(&mut self) -> [f32; 2] {
        let mut fm = [[0.0; 2]; 4];
        self.lfo_phase = (self.lfo_phase + self.lfo_step).fract();
        let lfo = (self.lfo_step != 0.0).then_some(1.0 - 4.0 * (self.lfo_phase - 0.5).abs());
        // Even a silent envelope can retain its logical channel age.
        for voice in self
            .fm
            .iter_mut()
            .flatten()
            .filter(|voice| !voice.finished())
        {
            for (step, bus) in fm.iter_mut().enumerate() {
                self.tables.substep = step;
                let stereo = voice.sample(lfo, &self.tables);
                bus[0] += stereo[0];
                bus[1] += stereo[1];
            }
        }
        let mut psg = 0.0;
        for slot in self
            .tones
            .iter_mut()
            .chain(std::iter::once(&mut self.noise))
        {
            if let Some(voice) = slot {
                psg += voice.sample(&self.tables);
                if voice.finished() {
                    *slot = None;
                }
            }
        }
        let mut pcm = 0.0;
        let mut music_pcm = false;
        if let Some(voice) = &mut self.pcm {
            if let Some(sample) = self.bank.sample(voice.cue.sample) {
                let data = sample.data();
                let index = (voice.phase / voice.sample_period) as usize;
                if index < data.len() {
                    // Stock game scores 0..=17 and title score 0 carry percussion.
                    // Speech and gameplay effects use later game sequences.
                    music_pcm = voice.cue.sequence <= 17;
                    pcm = self.reconstruction.sample(
                        data,
                        index,
                        voice.phase % voice.sample_period,
                        voice.sample_period,
                    );
                    voice.phase += PAL_MASTER_HZ;
                }
                if voice.phase >= data.len() as u64 * voice.sample_period {
                    self.pcm = None;
                }
            } else {
                // coverage-exclude: Mixer::start verifies the sample against the immutable audio bank before storing a voice.
                self.pcm = None; // coverage-exclude: An active PCM voice always has a sample in the retained bank.
            } // coverage-exclude: The missing-sample path cannot return for a voice admitted by Mixer::start.
        }
        // Output headroom; the analogue relative gains are not a source
        // waveform measurement. Both stereo channels share PCM and PSG.
        let shared = psg * 0.07 + pcm * 0.30;
        self.output
            .mix(fm, shared, if music_pcm { pcm * 0.30 } else { 0.0 })
    }

    /// Release the PSG owner.
    ///
    /// - `slot` The slot index to inspect or use.
    fn release_psg_owner(&mut self, slot: u8) {
        for voice in self
            .tones
            .iter_mut()
            .chain(std::iter::once(&mut self.noise))
            .flatten()
        {
            if voice.cue.slot == slot {
                voice.release();
            }
        }
    }
}
impl AudioSink for Mixer {
    /// Start the mixer.
    ///
    /// - `cue` The cue used by this operation.
    fn start(&mut self, cue: PcmCue) {
        if let Some(sample) = self.bank.sample(cue.sample) {
            // PCM replaces the shared sixth FM voice.
            self.fm[4] = None;
            self.pcm = Some(PcmVoice {
                cue,
                phase: 0,
                sample_period: pal_pcm_period(sample) * u64::from(SAMPLE_RATE),
            });
            self.stats.pcm_notes += 1;
        }
    }
    /// Apply the stop operation to the mixer.
    fn stop(&mut self) {
        self.pcm = None;
    }
    /// Apply the synth start operation to the mixer.
    ///
    /// - `cue` The cue used by this operation.
    fn synth_start(&mut self, cue: SynthCue) {
        let Some(instrument) = self
            .bank
            .instruments
            .get(usize::from(cue.instrument))
            .cloned()
        else {
            return;
        };
        match instrument {
            Instrument::Fm { parameters } => {
                let patch = FmPatch::decode(&parameters);
                let channel = choose_channel(
                    &self.fm,
                    |i| {
                        if patch.special_pitch.is_some() {
                            i == 5
                        } else {
                            i != 4 || self.pcm.is_none()
                        }
                    },
                    |v| (v.cue, v.released.then_some(v.release_ticks)),
                    |old, released| {
                        patch.special_pitch.is_none() && released.is_some() && old.slot == cue.slot
                    },
                    cue,
                );
                if let Some(channel) = channel {
                    // FM gates belong to individual channels. A new note
                    // from the same score slot can sound beside the old one.
                    self.release_psg_owner(cue.slot);
                    if let Some(rate) = patch.lfo {
                        self.lfo_step = fm::lfo_step(rate);
                    }
                    self.fm[channel] = Some(FmVoice::new(cue, patch, &self.tuning));
                    self.stats.fm_notes += 1;
                } else {
                    self.stats.refused_notes += 1;
                }
            }
            Instrument::PsgTone { parameters } => {
                let tone_three = !self.noise.as_ref().is_some_and(PsgVoice::uses_tone_three);
                let channel = choose_channel(
                    &self.tones,
                    |i| i != 2 || tone_three,
                    |v| (v.cue, v.released.then_some(1)),
                    |old, _| old.slot == cue.slot && old.sequence == cue.sequence,
                    cue,
                );
                if let Some(channel) = channel {
                    self.release_psg_owner(cue.slot);
                    let previous = self.tones[channel].take();
                    self.tones[channel] = Some(PsgVoice::start(
                        cue,
                        PsgPatch::decode(&parameters, false),
                        &self.tuning,
                        previous,
                    ));
                    self.stats.tone_notes += 1;
                } else {
                    self.stats.refused_notes += 1;
                }
            }
            Instrument::PsgNoise { parameters } => {
                if self.noise.as_ref().is_some_and(|v| {
                    !v.released && v.cue.slot != cue.slot && v.cue.priority > cue.priority
                }) {
                    self.stats.refused_notes += 1;
                    return;
                }
                self.release_psg_owner(cue.slot);
                let previous = self.noise.take();
                let voice = PsgVoice::start(
                    cue,
                    PsgPatch::decode(&parameters, true),
                    &self.tuning,
                    previous,
                );
                if let Some(tone) = self.tones[2].as_mut().filter(|_| voice.uses_tone_three()) {
                    // The noise note writes the shared pitch now, but
                    // the previous tone's volume clears on the next pulse.
                    tone.set_pitch(cue.pitch, &self.tuning);
                    tone.stop_at_display();
                }
                self.noise = Some(voice);
                self.stats.noise_notes += 1;
            }
            _ => {}
        }
    }
    /// Apply the synth release operation to the mixer.
    ///
    /// - `slot` The slot index to inspect or use.
    fn synth_release(&mut self, slot: u8) {
        self.release_psg_owner(slot);
    }
    /// Apply the synth retune operation to the mixer.
    ///
    /// - `slot` The slot index to inspect or use.
    /// - `note` The note used by this operation.
    /// - `adjustment` The adjustment used by this operation.
    fn synth_retune(&mut self, slot: u8, note: u8, adjustment: i32) {
        for voice in self.fm.iter_mut().flatten() {
            if voice.cue.slot == slot {
                voice.retune(adjustment, &self.tuning);
            }
        }
        let pitch = note_pitch(note, adjustment);
        for voice in self.tones.iter_mut().flatten() {
            if voice.cue.slot == slot && !voice.released {
                voice.set_pitch(pitch, &self.tuning);
            }
        }
        if let Some(noise) = self
            .noise
            .as_mut()
            .filter(|voice| voice.cue.slot == slot && !voice.released)
        {
            noise.set_pitch(pitch, &self.tuning);
            if let Some(tone) = self.tones[2].as_mut().filter(|_| noise.uses_tone_three()) {
                tone.set_pitch(pitch, &self.tuning);
            }
        }
    }
    /// Apply the synth stop unowned operation to the mixer.
    ///
    /// - `active_slots` The active slots used by this operation.
    fn synth_stop_unowned(&mut self, active_slots: u16) {
        let unowned = |cue: SynthCue| active_slots & (1 << cue.slot) == 0;
        // Explicit Stop mutes FM carriers before key-off. A normal note
        // gate only releases the envelope and can leave an audible tail.
        for slot in &mut self.fm {
            if slot.as_ref().is_some_and(|voice| unowned(voice.cue)) {
                *slot = None;
            }
        }
        for voice in self
            .tones
            .iter_mut()
            .chain(std::iter::once(&mut self.noise))
            .flatten()
        {
            if unowned(voice.cue) {
                voice.stop_at_display();
            }
        }
    }
    /// Apply the synth pulse operation to the mixer.
    ///
    /// - `display` Whether to display.
    /// - `tempo` Whether tempo applies to this operation.
    fn synth_pulse(&mut self, display: bool, tempo: bool) {
        for voice in self.fm.iter_mut().flatten() {
            voice.pulse(display, tempo);
        }
        if display {
            for voice in self
                .tones
                .iter_mut()
                .chain(std::iter::once(&mut self.noise))
                .flatten()
            {
                voice.tick();
            }
        }
    }
    /// Apply the synth reset operation to the mixer.
    fn synth_reset(&mut self) {
        self.output.clear();
        self.fm = std::array::from_fn(|_| None);
        self.tones = std::array::from_fn(|_| None);
        self.noise = None;
        self.pcm = None;
        self.lfo_phase = 0.0;
        self.lfo_step = 0.0;
    }
}

/// The score clock is driven by rendered audio frames, not GUI frames.
/// The renderer is safe Rust and does not know the output platform.
pub struct AudioEngine {
    /// The scheduler stored for this audio engine.
    scheduler: ScoreScheduler,
    /// The mixer stored for this audio engine.
    mixer: Mixer,
    /// The until pulse stored for this audio engine.
    until_pulse: usize,
}
impl AudioEngine {
    /// Construct the audio engine with the supplied initial state.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `tuning` The tuning used by this operation.
    ///
    /// Returns the constructed audio engine.
    pub fn new(bank: &AudioBank, tuning: &Tuning) -> Self {
        let bank = Arc::new(bank.clone());
        Self {
            scheduler: ScoreScheduler::from_bank(Arc::clone(&bank)),
            mixer: Mixer::new(bank, tuning.clone()),
            until_pulse: FRAMES_PER_DISPLAY,
        }
    }
    /// Check the accept condition for the audio engine.
    ///
    /// - `command` The command to execute or queue.
    ///
    /// Returns whether the accept test or action succeeded.
    pub fn accept(&mut self, command: Command) -> bool {
        if let Command::SetMode(mode) = command {
            self.mixer.output.switch_mode(mode);
            return true;
        }
        self.scheduler.accept(command, &mut self.mixer)
    }
    /// Reset the audio engine.
    pub fn reset(&mut self) {
        self.scheduler.reset(&mut self.mixer);
        self.until_pulse = FRAMES_PER_DISPLAY;
    }
    /// Obtain the stats for the audio engine.
    ///
    /// Returns the stats.
    pub fn stats(&self) -> RenderStats {
        self.mixer.stats
    }
    /// Render the audio engine.
    ///
    /// - `output` The output to update.
    pub fn render(&mut self, output: &mut [f32]) {
        assert!(output.len().is_multiple_of(2), "stereo interleaved buffer");
        for frame in output.chunks_exact_mut(2) {
            if self.until_pulse == 0 {
                self.scheduler
                    .advance(Duration::from_millis(20), &mut self.mixer);
                self.until_pulse = FRAMES_PER_DISPLAY;
            }
            frame.copy_from_slice(&self.mixer.frame());
            self.until_pulse -= 1;
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
use crate::audio;
#[cfg(any(test, feature = "test-support"))]
mod test_fixtures;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use test_fixtures::audio_fixture;
#[cfg(test)]
use test_fixtures::synthetic_tuning;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn stock_fm_retune_preserves_the_previous_channels_note() {
        use crate::audio::AudioAssets;
        use std::path::Path;

        let assets =
            AudioAssets::load(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"))).unwrap();
        let mut bank = assets.game;
        let track = bank.sequences[9].tracks[2].clone();
        bank.sequences[9].tracks = vec![track];
        let mut engine = AudioEngine::new(&bank, &assets.tuning);
        assert!(engine.accept(Command::Start(9)));

        let mut samples = [0.0; 2 * FRAMES_PER_DISPLAY];
        let mut channels = None;
        let mut released = false;
        let mut retunes = 0;
        let mut checked_words = 0;
        let mut audible = 0;
        for display in 0..3000 {
            engine.render(&mut samples);
            let fm = &engine.mixer.fm;
            if channels.is_none() {
                let keyed = |note| {
                    fm.iter().position(|slot| {
                        slot.as_ref().is_some_and(|voice| {
                            voice.cue.instrument == 32 && voice.cue.note == note && !voice.released
                        })
                    })
                };
                if let (Some(older), Some(newer)) = (keyed(70), keyed(69)) {
                    assert_eq!(display, 2110);
                    channels = Some((older, newer));
                    eprintln!("game sequence 9 observes both notes on display {display}");
                }
            } else if let Some((older, newer)) = channels {
                let old = fm[older].as_ref().unwrap();
                let new = fm[newer].as_ref().unwrap();
                if new.released {
                    break;
                }
                if old.released && !released {
                    assert_eq!(display, 2111);
                    released = true;
                }
                if old.released && new.cue.pitch % 256 != 0 {
                    assert_eq!(
                        old.cue.pitch - new.cue.pitch,
                        256,
                        "release-tail retune at display {display}"
                    );
                    if new.cue.pitch % 256 == 10 {
                        let word = |voice: &FmVoice| {
                            let pitch = fm_pitch(&assets.tuning, voice.cue.pitch);
                            (u16::from(pitch.block) << 11) | pitch.f_number
                        };
                        assert_eq!([word(old), word(new)], [0x2c7d, 0x2c3d]);
                        checked_words += 1;
                    }
                    retunes += 1;
                    assert!(samples.chunks_exact(2).all(|frame| frame[1] == 0.0));
                    audible +=
                        usize::from(samples.chunks_exact(2).any(|frame| frame[0].abs() > 0.001));
                }
            } // coverage-exclude: The preceding is_none branch already handled an absent channel pair.
        }
        assert!(retunes > 0);
        assert!(checked_words > 0);
        assert!(audible > 0);
        eprintln!("game sequence 9: {retunes} retained-pitch display blocks, {audible} audible");
    }

    #[test]
    fn switching_changes_output_without_restarting_the_score() {
        let (bank, tuning) = audio_fixture();
        let mut engine = AudioEngine::new(&bank, &tuning);
        let mut reference = AudioEngine::new(&bank, &tuning);
        assert_eq!(engine.mixer.output.mode(), SoundMode::Balanced);
        let mut a = [0.0; 2 * FRAMES_PER_DISPLAY * 3];
        let mut b = a;
        assert!(engine.accept(Command::Start(0)));
        assert!(reference.accept(Command::Start(0)));
        engine.render(&mut a);
        reference.render(&mut b);
        assert_eq!(a, b);
        for mode in [SoundMode::Warm, SoundMode::Clear, SoundMode::Balanced] {
            let phase = engine.mixer.pcm.as_ref().unwrap().phase;
            assert!(engine.accept(Command::SetMode(mode)));
            assert_eq!(phase, engine.mixer.pcm.as_ref().unwrap().phase);
            engine.render(&mut a);
            reference.render(&mut b);
            assert_eq!(engine.stats(), reference.stats());
            assert!(a.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            assert!(a.iter().any(|v| v.abs() > 0.001));
            if mode == SoundMode::Balanced {
                assert_eq!(&a[1920..], &b[1920..]);
            } else {
                assert_ne!(a, b);
            }
        }
        engine.accept(Command::SetMode(SoundMode::Warm));
        engine.reset();
        engine.render(&mut a);
        assert_eq!(engine.mixer.output.mode(), SoundMode::Warm);
        assert!(a.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn render_is_deterministic_and_independent_of_callback_size() {
        let (bank, tuning) = audio_fixture();
        let mut a = AudioEngine::new(&bank, &tuning);
        let mut b = AudioEngine::new(&bank, &tuning);
        assert!(a.accept(Command::Start(0)));
        assert!(b.accept(Command::Start(0)));
        let mut x = vec![0.0; SAMPLE_RATE as usize * 2];
        let mut y = x.clone();
        a.render(&mut x);
        for part in y.chunks_mut(734) {
            b.render(part);
        }
        assert_eq!(x, y);
        assert_eq!(a.stats(), b.stats());
        assert_eq!(
            a.stats(),
            RenderStats {
                fm_notes: 1,
                tone_notes: 1,
                noise_notes: 1,
                pcm_notes: 1,
                refused_notes: 0
            }
        );
        assert!(x.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        assert!(x.iter().any(|s| s.abs() > 0.02));
        a.reset();
        a.render(&mut x);
        assert!(x.iter().all(|&s| s == 0.0));
    }

    #[test]
    fn stop_all_cuts_live_voices_and_restarts_the_bank_clock() {
        let (bank, tuning) = audio_fixture();
        let mut engine = AudioEngine::new(&bank, &tuning);
        let mut fresh = AudioEngine::new(&bank, &tuning);
        assert!(engine.accept(Command::Start(0)));
        let mut outgoing = vec![0.0; FRAMES_PER_DISPLAY * 2 * 6];
        engine.render(&mut outgoing);
        assert!(outgoing.iter().any(|sample| sample.abs() > 0.02));
        assert!(engine.mixer.fm.iter().any(Option::is_some));
        assert!(engine.mixer.tones.iter().any(Option::is_some));
        assert!(engine.mixer.noise.is_some());
        assert!(engine.mixer.pcm.is_some());

        engine.reset();
        let mut expected = outgoing.clone();
        engine.render(&mut outgoing);
        fresh.render(&mut expected);
        assert_eq!(outgoing, expected);
        assert!(outgoing.iter().all(|&sample| sample == 0.0));
        assert!(engine.accept(Command::Start(0)));
        assert!(fresh.accept(Command::Start(0)));
        engine.render(&mut outgoing);
        fresh.render(&mut expected);
        assert_eq!(outgoing, expected);
        assert!(outgoing.iter().any(|sample| sample.abs() > 0.02));
    }

    #[test]
    fn fm_reuses_the_oldest_released_channel_under_pressure() {
        let (bank, tuning) = audio_fixture();
        let mut mix = Mixer::new(Arc::new(bank), tuning);
        let cue = |slot, priority| SynthCue {
            slot,
            sequence: 0,
            instrument: 0,
            priority,
            tempo_clock: slot == 4,
            gate: match slot {
                4 => 1,
                1 | 2 => 2,
                _ => 0,
            },
            note: 48,
            pitch: 48 * 256,
            attenuation: 0,
        };
        for slot in 0..6 {
            mix.synth_start(cue(slot, 20));
        }
        mix.synth_pulse(false, true);
        mix.synth_pulse(true, false);
        assert_eq!(mix.fm[4].as_ref().unwrap().release_ticks, 254);
        mix.synth_pulse(true, true);
        assert_eq!(mix.fm[4].as_ref().unwrap().release_ticks, 253);
        mix.synth_start(cue(6, 0));
        // Source 17E2 selects the smallest remaining release counter,
        // ahead of priority or traversal order.
        assert_eq!(mix.fm[4].as_ref().unwrap().cue.slot, 6);
        assert!(mix.fm[1].as_ref().unwrap().released);
        mix.synth_start(cue(7, 0));
        assert_eq!(mix.fm[1].as_ref().unwrap().cue.slot, 7);
        assert!(mix.fm[2].as_ref().unwrap().released);
        assert!(
            (0..4 * FRAMES_PER_DISPLAY).any(|_| { mix.frame().iter().any(|v| v.abs() > 0.001) })
        );
    }

    #[test]
    fn allocation_preserves_priority_and_shared_channels() {
        let (bank, tuning) = audio_fixture();
        let mut mix = Mixer::new(Arc::new(bank), tuning);
        let cue = |slot, priority| SynthCue {
            slot,
            sequence: 0,
            instrument: 0,
            priority,
            tempo_clock: false,
            gate: 0,
            note: 48,
            pitch: 48 * 256,
            attenuation: 0,
        };
        for slot in 0..6 {
            mix.synth_start(cue(slot, 20));
        }
        assert_eq!(mix.stats.fm_notes, 6);
        mix.synth_start(cue(7, 10));
        assert_eq!(mix.stats.refused_notes, 1);
        mix.start(PcmCue {
            sequence: 0,
            sample: 0,
            rate_hz: 10_556,
        });
        assert!(mix.fm[4].is_none());
        mix.synth_start(cue(8, 20));
        assert!(mix.fm[4].is_none());
        assert!(mix.fm.iter().flatten().any(|v| v.cue.slot == 8));
        mix.synth_stop_unowned(1 << 8);
        let mut remaining = mix.fm.iter().flatten();
        assert_eq!(remaining.next().unwrap().cue.slot, 8);
        assert!(remaining.next().is_none());
        assert!(mix.pcm.is_some());
    }

    #[test]
    fn tone_clock_allocation_and_retuning_respect_noise_ownership() {
        let (mut bank, tuning) = audio_fixture();
        bank.instruments[2] = Instrument::PsgNoise {
            parameters: [7, 217, 2, 3, 29, 197],
        };
        let mut mix = Mixer::new(Arc::new(bank), tuning);
        let cue = |slot, instrument, priority| SynthCue {
            slot,
            sequence: 0,
            instrument,
            priority,
            tempo_clock: false,
            gate: 0,
            note: 47,
            pitch: 47 * 256,
            attenuation: 0,
        };
        for slot in 0..3 {
            mix.synth_start(cue(slot, 1, 20));
        }
        assert_eq!(mix.stats.tone_notes, 3);
        mix.synth_start(cue(4, 1, 10));
        assert_eq!(mix.stats.refused_notes, 1);
        mix.synth_start(cue(5, 2, 22));
        assert_eq!(mix.stats.noise_notes, 1);
        assert!(mix.noise.as_ref().unwrap().uses_tone_three());
        assert!(mix.tones[2].as_ref().unwrap().released);
        assert!(!mix.tones[2].as_ref().unwrap().finished());

        mix.synth_start(cue(6, 2, 14));
        assert_eq!(mix.noise.as_ref().unwrap().cue.slot, 5);
        assert_eq!(mix.stats.refused_notes, 2);
        mix.synth_retune(0, 52, 37);
        assert_eq!(mix.tones[0].as_ref().unwrap().cue.pitch, note_pitch(52, 37));
        mix.synth_retune(5, 55, -12);
        let pitch = note_pitch(55, -12);
        assert_eq!(mix.noise.as_ref().unwrap().cue.pitch, pitch);
        assert_eq!(mix.tones[2].as_ref().unwrap().cue.pitch, pitch);
        mix.synth_stop_unowned(1 << 5);
        assert!(mix.tones.iter().flatten().all(|tone| tone.released));
        assert!(!mix.noise.as_ref().unwrap().released);
        mix.synth_pulse(true, false);
        mix.frame();
        assert!(mix.tones.iter().all(Option::is_none));
    }

    #[test]
    fn special_pitch_fm_claims_its_dedicated_channel_and_keeps_priority() {
        let (mut bank, tuning) = audio_fixture();
        let Instrument::Fm { parameters } = &mut bank.instruments[0] else {
            panic!("authored mixer patch must be FM"); // coverage-exclude: The diagnostic runs only when the test fixture fails.
        };
        parameters[1] = 0x40;
        let mut mix = Mixer::new(Arc::new(bank), tuning);
        let cue = |slot, instrument, priority| SynthCue {
            slot,
            sequence: 0,
            instrument,
            priority,
            tempo_clock: false,
            gate: 0,
            note: 49,
            pitch: 49 * 256,
            attenuation: 0,
        };
        mix.synth_start(cue(0, 97, 22));
        mix.synth_start(cue(1, 3, 22));
        assert_eq!(mix.stats.fm_notes, 0);
        assert!(mix.pcm.is_none());
        mix.synth_start(cue(2, 0, 22));
        assert!(mix.fm[..5].iter().all(Option::is_none));
        assert_eq!(mix.fm[5].as_ref().unwrap().cue.slot, 2);
        mix.synth_start(cue(3, 0, 11));
        assert_eq!(mix.fm[5].as_ref().unwrap().cue.slot, 2);
        assert_eq!(mix.stats.refused_notes, 1);
    }
}
