//! Typed game-side sound requests and source logical command ordering.
//! The command transport is deliberately independent of the audio device.
use super::{Delivery, SoundMaps};
use crate::world::scripts::GameRandom;

/// The possible cue values used by dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Cue {
    /// The effect alternative for cue.
    Effect(u16),
    /// The voice alternative for cue.
    Voice(i16),
    /// The direct alternative for cue.
    Direct(u8),
    /// The direct ungated alternative for cue.
    DirectUngated(u8),
    /// The stop alternative for cue.
    Stop(u8),
    /// The mute track alternative for cue.
    MuteTrack {
        /// The ordered sequence to process.
        sequence: u8,
        /// The track stored for this mute track.
        track: u8,
    },
}

/// Output voicing, independent of score timing and channel allocation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub enum SoundMode {
    /// Uncolored output.
    Clear,
    /// Default mix with moderate filtering.
    #[default]
    Balanced,
    /// More strongly filtered output.
    Warm,
}

impl SoundMode {
    /// Returns the adjacent sound profile, wrapping at either end.
    /// - `backwards` Select the preceding profile when true.
    pub fn cycle(self, backwards: bool) -> Self {
        match (self, backwards) {
            (Self::Warm, false) | (Self::Balanced, true) => Self::Clear,
            (Self::Clear, false) | (Self::Warm, true) => Self::Balanced,
            (Self::Balanced, false) | (Self::Clear, true) => Self::Warm,
        }
    }
}

/// The possible command values used by dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Command {
    /// Select an output profile without interrupting playback.
    SetMode(SoundMode),
    /// The start alternative for command.
    Start(u8),
    /// The stop alternative for command.
    Stop(u8),
    /// The mute track alternative for command.
    MuteTrack {
        /// The ordered sequence to process.
        sequence: u8,
        /// The track stored for this mute track.
        track: u8,
    },
}

/// The preferences used by the dispatch module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct Preferences {
    /// Selected output profile.
    pub mode: SoundMode,
    /// Whether music applies to this preferences.
    pub music: bool,
    /// Whether effects applies to this preferences.
    pub effects: bool,
}

impl Default for Preferences {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed preferences.
    fn default() -> Self {
        Self {
            mode: SoundMode::default(),
            music: true,
            effects: true,
        }
    }
}

/// Logical state of the gameplay audio selectors, not device or CPU state.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct Dispatcher {
    /// The preferences stored for this dispatcher.
    pub preferences: Preferences,
    /// The current voice stored for this dispatcher.
    pub current_voice: u16,
    /// The current music stored for this dispatcher.
    pub current_music: u16,
    /// The last random music stored for this dispatcher.
    pub last_random_music: u16,
    /// Music deadline on the clock that advances this dispatcher.
    pub music_deadline: u16,
    /// The published music stored for this dispatcher.
    pub published_music: u16,
    /// The pending associated with this dispatcher, when present.
    pending: Option<u8>,
    /// The commands stored for this dispatcher.
    commands: Vec<Command>,
}

impl Default for Dispatcher {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed dispatcher.
    fn default() -> Self {
        Self {
            preferences: Preferences::default(),
            current_voice: 0,
            current_music: 0,
            last_random_music: u16::MAX,
            music_deadline: u16::MAX,
            published_music: 0,
            pending: None,
            commands: Vec::new(),
        }
    }
}

impl Dispatcher {
    /// Read the pending recorded in the dispatcher.
    ///
    /// Returns the pending if it is available.
    pub fn pending(&self) -> Option<u8> {
        self.pending
    }

    /// Apply the current audio settings to the dispatcher.
    /// - `preferences` New playback preferences.
    pub(crate) fn update_preferences(&mut self, preferences: Preferences) {
        if self.preferences.mode != preferences.mode {
            self.commands.push(Command::SetMode(preferences.mode));
        }
        self.preferences = preferences;
    }

    /// Take the commands.
    ///
    /// Returns the collection of commands.
    pub fn take_commands(&mut self) -> Vec<Command> {
        std::mem::take(&mut self.commands)
    }

    /// Source classifier: a deferred request can occupy exactly one
    /// slot. Later deferred requests are discarded until the interrupt.
    ///
    /// - `maps` The maps used by this operation.
    /// - `id` The identifier of the object to find or update.
    pub fn classified(&mut self, maps: &SoundMaps, id: u8) {
        match maps.delivery(id) {
            Some(Delivery::Direct) => self.commands.push(Command::Start(id)),
            Some(Delivery::Deferred) if self.pending.is_none() => self.pending = Some(id),
            _ => {}
        }
    }

    /// The stock interrupt forwards only IDs 20..=60, then clears the slot.
    pub fn interrupt(&mut self) {
        if let Some(id @ 20..=60) = self.pending.take() {
            self.commands.push(Command::Start(id));
        }
    }

    /// Dispatch only logical source-domain cues; unknown IDs have no
    /// invented sound. Voice -2 is the silent stock palace selector.
    ///
    /// - `maps` The maps used by this operation.
    /// - `cue` The cue used by this operation.
    pub fn cue(&mut self, maps: &SoundMaps, cue: Cue) {
        match cue {
            Cue::Effect(id) if self.preferences.effects => {
                if let Some(id) = maps.event(id) {
                    self.classified(maps, id);
                }
            }
            Cue::Voice(id) if self.preferences.effects => {
                if let Some(id) = u16::try_from(id).ok().and_then(|id| maps.voice(id)) {
                    if self.current_voice != u16::from(id) {
                        self.commands.push(Command::Stop(self.current_voice as u8));
                        self.current_voice = u16::from(id);
                    }
                    self.classified(maps, id);
                }
            }
            Cue::Direct(id) if self.preferences.effects => self.commands.push(Command::Start(id)),
            Cue::DirectUngated(id) => self.commands.push(Command::Start(id)),
            Cue::Stop(id) => self.commands.push(Command::Stop(id)),
            Cue::MuteTrack { sequence, track } => {
                self.commands.push(Command::MuteTrack { sequence, track });
            }
            _ => {}
        }
    }

    /// Source music control. Returns false on degenerate random state;
    /// retry is bounded and does not commit partial selection.
    ///
    /// - `maps` The maps used by this operation.
    /// - `selector` The selector used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the music test or action succeeded.
    pub fn music(&mut self, maps: &SoundMaps, mut selector: u16, rng: &mut GameRandom) -> bool {
        if selector == 0 {
            self.commands.push(Command::Stop(self.current_music as u8));
            self.current_music = 0;
        } else if self.preferences.music {
            if (8..=12).contains(&selector) {
                let mut trial = *rng;
                let mut attempts = 0;
                while selector == self.last_random_music {
                    if attempts == 4096 {
                        return false;
                    }
                    selector = u16::from(trial.range(0, 4)) + 8;
                    attempts += 1;
                }
                *rng = trial;
                self.last_random_music = selector;
            }
            if let Some(choice) = maps.music_choice(selector) {
                if let Some(id) = choice.sequence {
                    self.commands.push(Command::Stop(self.current_music as u8));
                    self.current_music = u16::from(id);
                    self.music_deadline = choice.deadline.unwrap_or(u16::MAX);
                    self.classified(maps, id);
                    self.published_music = u16::from(id);
                }
            }
        } else if (self.music_deadline as i16) >= 0 {
            self.commands.push(Command::Stop(self.current_music as u8));
            self.current_music = 0;
            self.music_deadline = u16::MAX;
        }
        true
    }

    /// Advance the local playlist without consuming simulation randomness.
    /// - `maps` Campaign music mappings.
    /// - `rng` Local cosmetic stream.
    /// - `options` Whether the settings screen owns playback.
    pub fn multiplayer_music(&mut self, maps: &SoundMaps, rng: &mut GameRandom, options: bool) {
        if options || !self.preferences.music {
            if self.current_music != 0 || self.music_deadline != u16::MAX {
                self.music(maps, 0, rng);
            }
            self.music_deadline = u16::MAX;
        } else {
            self.mission_prefix(maps, rng, 1);
        }
    }

    /// Source mission prefix checks the signed deadline before the elapsed
    /// clock subtracts its word-sized delta. The same RNG serves gameplay.
    ///
    /// - `maps` The maps used by this operation.
    /// - `rng` The random number generator from which to draw.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    ///
    /// Returns whether the mission prefix test or action succeeded.
    pub fn mission_prefix(&mut self, maps: &SoundMaps, rng: &mut GameRandom, elapsed: u16) -> bool {
        if (self.music_deadline as i16) < 0 {
            let mut trial = *rng;
            let selector = u16::from(trial.range(0, 4)) + 8;
            if !self.music(maps, selector, &mut trial) {
                return false;
            }
            *rng = trial;
        }
        self.music_deadline = self.music_deadline.wrapping_sub(elapsed);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio::MusicChoice, test_fixtures};

    #[test]
    fn music_redraw_commits_only_if_it_changes_by_the_last_allowed_byte() {
        let mut assets = test_fixtures::assets();
        assets.audio.maps.music[9] = MusicChoice {
            sequence: Some(23),
            deadline: Some(67),
        };
        let mut audio = Dispatcher::default();
        audio.last_random_music = 8;
        let saved = audio.clone();
        let mut repeated = GameRandom::controlled(0, 4096, 1);
        let seed = repeated;
        assert!(!audio.music(&assets.audio.maps, 8, &mut repeated));
        assert_eq!(repeated, seed);
        assert_eq!(audio, saved);

        let mut last = GameRandom::controlled(0, 4095, 1);
        assert!(audio.music(&assets.audio.maps, 8, &mut last));
        assert_eq!(last.controlled_draws(), 4096);
        assert_eq!(audio.last_random_music, 9);
        assert_eq!(audio.music_deadline, 67);
        assert_eq!(
            audio.take_commands(),
            [Command::Stop(0), Command::Start(23)]
        );
    }

    #[test]
    fn multiplayer_uses_campaign_deadlines_and_respects_music_and_options() {
        let mut assets = test_fixtures::assets();
        assets.audio.maps.music = vec![
            MusicChoice {
                sequence: Some(23),
                deadline: Some(1),
            };
            13
        ];
        let mut audio = Dispatcher::default();
        let mut random = GameRandom::cold_start();
        let maps = &assets.audio.maps;
        audio.multiplayer_music(maps, &mut random, false);
        assert_eq!(
            audio.take_commands(),
            [Command::Stop(0), Command::Start(23)]
        );
        assert_eq!(audio.music_deadline, 0);
        for options in [false, true] {
            audio.preferences.music = options;
            let before = random;
            for _ in 0..3 {
                audio.multiplayer_music(maps, &mut random, options);
            }
            assert_eq!(audio.take_commands(), [Command::Stop(23)]);
            assert_eq!(before, random);
            audio.preferences.music = true;
            audio.multiplayer_music(maps, &mut random, false);
            assert_eq!(
                audio.take_commands(),
                [Command::Stop(0), Command::Start(23)]
            );
        }
    }

    #[test]
    fn disabling_music_stops_a_playing_sequence_once_without_drawing_randomness() {
        let mut assets = test_fixtures::assets();
        assets.audio.maps.music[4] = MusicChoice {
            sequence: Some(23),
            deadline: Some(61),
        };
        let mut audio = Dispatcher::default();
        let mut random = GameRandom::new([61, 123, 181]);
        let seed = random;
        assert!(audio.music(&assets.audio.maps, 4, &mut random));
        assert_eq!(
            audio.take_commands(),
            [Command::Stop(0), Command::Start(23)]
        );
        assert_eq!(audio.music_deadline, 61);
        audio.preferences.music = false;
        assert!(audio.music(&assets.audio.maps, 4, &mut random));
        assert_eq!(audio.take_commands(), [Command::Stop(23)]);
        assert_eq!(audio.current_music, 0);
        assert_eq!(audio.music_deadline, u16::MAX);
        assert!(audio.music(&assets.audio.maps, 4, &mut random));
        assert!(audio.take_commands().is_empty());
        assert_eq!(random, seed);
    }
}
