use super::*;
use crate::{
    audio::MusicChoice,
    campaign::finale::{Finale, Origin, Phase as FinalePhase},
};

#[test]
fn final_victory_message_starts_its_music_and_voice_in_order() {
    let mut assets = crate::test_fixtures::assets();
    assets.audio.maps.music.resize(
        39,
        MusicChoice {
            sequence: None,
            deadline: None,
        },
    );
    assets.audio.maps.music[38] = MusicChoice {
        sequence: Some(52),
        deadline: Some(69),
    };
    let world = World::from_assets(&assets, House::Atreides, 9).unwrap();
    let seed = GameRandom::new([49, 183, 63]);
    let mut simulation = MissionSimulation::new(world, seed, 0, u64::MAX);
    simulation.enable_sound(Preferences::default());
    simulation.begin_result_message_music(&assets, true);
    assert_eq!(
        simulation.take_sound_commands(),
        [Command::Stop(0), Command::Start(52), Command::Start(41)]
    );
    assert_eq!(simulation.sound().unwrap().music_deadline, 69);
    assert_eq!(simulation.random(), seed);
}

#[test]
fn blocked_result_music_preserves_the_dispatcher_and_random_stream() {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 2).unwrap();
    // Both states in this orbit produce byte zero on every draw.
    let seed = GameRandom::new([0x55; 3]);
    let mut simulation = MissionSimulation::new(world, seed, 0, u64::MAX);
    simulation.enable_sound(Preferences::default());
    let audio = simulation.audio.as_mut().unwrap();
    audio.last_random_music = 8;
    let prior_audio = audio.clone();
    let error = simulation.resume_result_music(&assets, 14).unwrap_err();
    assert!(error
        .to_string()
        .contains("result return music selection blocked"));
    assert_eq!(simulation.sound(), Some(&prior_audio));
    assert_eq!(simulation.random(), seed);
}

#[test]
fn terminal_finale_preserves_display_time_and_dispatcher() {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Ordos, 4).unwrap();
    let mut simulation = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    simulation.enable_sound(Preferences::default());
    let prior_audio = simulation.sound().unwrap().clone();
    let tick = simulation.session_display_tick();
    let mut finale = Finale::begin(House::Ordos, Origin::Password, 0).unwrap();
    finale.phase = FinalePhase::ResetRequested;
    simulation
        .advance_finale(&assets, &mut finale, 128)
        .unwrap();
    assert_eq!(finale.phase, FinalePhase::ResetRequested);
    assert_eq!(simulation.session_display_tick(), tick);
    assert_eq!(simulation.sound(), Some(&prior_audio));
}
