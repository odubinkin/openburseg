use super::*;

fn finish_exit_fade(
    assets: &GameAssets,
    menu: &mut PauseMenu,
    simulation: &mut MissionSimulation,
) -> Outcome {
    assert!(menu.moving());
    for _ in 0..72 {
        let outcome = menu.step(assets, simulation, 0).unwrap();
        if !menu.moving() {
            return outcome;
        }
    }
    panic!("menu fade did not complete");
}

#[test]
fn controller_priority_and_masks() {
    let mut c = Controller::default();
    assert_eq!(c.sample(128 | 64 | 2, 0xff), Key::Start);
    assert_eq!(c.sample(128 | 64 | 2, 0xff), Key::Idle);
    assert_eq!(c.sample(2, 0xf0), Key::Down);
    assert_eq!(c.sample(2, 0xf0), Key::Down);
    assert_eq!(c.sample(64 | 2, 0xf0), Key::Accept);
    assert_eq!(c.sample(64 | 2, 0xf0), Key::Down);
}

#[test]
fn password_keyboard_wrap_and_edit() {
    let mut p = PasswordEditor::default();
    assert!(p.move_cursor(Key::Left));
    assert_eq!((p.column, p.row), (8, 2));
    assert!(p.move_cursor(Key::Right));
    assert_eq!((p.column, p.row), (0, 0));
    for letter in *b"ABCDEFGHIJ" {
        assert!(p.edit(letter));
    }
    assert_eq!(p.buffer, *b"ABCDEFGHIJ");
    assert_eq!((p.column, p.row, p.cursor), (8, 2, 10));
    assert!(p.edit(b'<'));
    assert!(p.edit(b'X'));
    assert_eq!(p.buffer, *b"ABCDEFGHIX");
    assert!(!p.edit(b'Y'));
}
#[test]
fn pause_preserves_mission_and_reloads() {
    use crate::{
        audio::dispatch::{Command, Preferences},
        presentation::pause as render,
        world::{scripts::GameRandom, World},
    };
    let assets = crate::test_fixtures::assets();
    let mut simulation = MissionSimulation::new(
        World::from_assets(&assets, House::Atreides, 1).unwrap(),
        GameRandom::new([0, 6, 0]),
        0,
        u64::MAX,
    );
    simulation.enable_sound(Preferences::default());
    let mut menu = PauseMenu::open(&assets, &mut simulation, 0).unwrap();
    let initial = render::pause(&assets, &menu, &simulation).unwrap();
    let press = |menu: &mut PauseMenu, sim: &mut MissionSimulation, buttons| {
        let result = menu.step(&assets, sim, buttons).unwrap();
        if result == Outcome::Active {
            for _ in 0..18 {
                assert_eq!(menu.step(&assets, sim, 0).unwrap(), Outcome::Active);
            }
        }
        result
    };
    for _ in 0..3 {
        press(&mut menu, &mut simulation, 2);
    }
    assert_eq!(menu.option, 3);
    simulation.take_sound_commands();
    press(&mut menu, &mut simulation, 64);
    assert!(simulation.take_sound_commands().contains(&Command::Start(
        assets.audio.maps.music_previews[0].sequence
    )));
    press(&mut menu, &mut simulation, 2);
    press(&mut menu, &mut simulation, 64);
    press(&mut menu, &mut simulation, 2);
    press(&mut menu, &mut simulation, 64);
    while menu.moving() {
        assert_eq!(
            menu.step(&assets, &mut simulation, 0).unwrap(),
            Outcome::Active
        );
    }
    menu.step(&assets, &mut simulation, 0).unwrap();
    assert_eq!(menu.screen, Screen::Password);
    assert_ne!(render::pause(&assets, &menu, &simulation).unwrap(), initial);
    let code = assets.campaign.password(House::Ordos, 5).unwrap();
    for c in code {
        assert!(menu.password.edit(c));
    }
    assert_eq!(menu.password.cursor, 10);
    assert_eq!(
        menu.step(&assets, &mut simulation, 64).unwrap(),
        Outcome::Active
    );
    assert_eq!(menu.password.accepted_wait, 50);
    for _ in 0..50 {
        assert_eq!(
            menu.step(&assets, &mut simulation, 0).unwrap(),
            Outcome::Active
        );
    }
    assert_eq!(
        finish_exit_fade(&assets, &mut menu, &mut simulation),
        Outcome::Reload {
            house: House::Ordos,
            stage: 5
        }
    );
    assert_eq!(simulation.tick(), 0);
    let rng = simulation.random().state();
    let next = simulation
        .reload_scenario(&assets, House::Ordos, 5)
        .unwrap();
    assert_eq!(next.world().mission.house, House::Ordos);
    assert_eq!(next.world().mission.stage, 5);
    assert_eq!(next.random().state(), rng);
    assert_eq!(next.sound_preferences(), simulation.sound_preferences());
    let mut chooser = HouseChooser::new(0);
    assert_eq!(chooser.step(&assets, &mut simulation, 8), None);
    for _ in 0..21 {
        assert_eq!(chooser.step(&assets, &mut simulation, 0), None);
    }
    assert_eq!(chooser.x, 120);
    assert_eq!(
        chooser.step(&assets, &mut simulation, 64),
        Some(House::Ordos)
    );
    assert_eq!(render::house_choice(&assets, &chooser).unwrap().width, 320);
}
#[test]
fn native_startup_settings_wrap_and_password_without_owner() {
    use crate::{
        audio::dispatch::Preferences,
        world::{scripts::GameRandom, World},
    };
    let assets = crate::test_fixtures::assets();
    let mut simulation = MissionSimulation::new(
        World::from_assets(&assets, House::Atreides, 1).unwrap(),
        GameRandom::new([0, 6, 0]),
        0,
        u64::MAX,
    );
    simulation.enable_sound(Preferences::default());
    let mut menu = PauseMenu::open_startup(&assets, &mut simulation, 0);
    assert_eq!(
        menu.step(&assets, &mut simulation, 64).unwrap(),
        Outcome::Active
    );
    assert!(!simulation.sound_preferences().music);
    menu.step(&assets, &mut simulation, 1).unwrap();
    assert_eq!((menu.option, menu.cursor_y), (5, 132));
    menu.step(&assets, &mut simulation, 2).unwrap();
    assert_eq!((menu.option, menu.cursor_y), (0, 36));
    menu.step(&assets, &mut simulation, 1).unwrap();
    menu.step(&assets, &mut simulation, 64).unwrap();
    while menu.moving() {
        menu.step(&assets, &mut simulation, 0).unwrap();
    }
    assert_eq!(menu.screen, Screen::Password);
    for c in *b"ENDTRIALZZ" {
        assert!(menu.password.edit(c));
    }
    menu.step(&assets, &mut simulation, 0).unwrap();
    assert_eq!(
        menu.step(&assets, &mut simulation, 64).unwrap(),
        Outcome::Active
    );
    assert_eq!(menu.password.accepted_wait, 0);
    menu.step(&assets, &mut simulation, 128).unwrap();
    assert_eq!(
        finish_exit_fade(&assets, &mut menu, &mut simulation),
        Outcome::Active
    );
    assert!(menu.startup);
    assert_eq!((menu.screen, menu.option), (Screen::Options, 0));
    menu.step(&assets, &mut simulation, 0).unwrap();
    menu.step(&assets, &mut simulation, 1).unwrap();
    menu.step(&assets, &mut simulation, 64).unwrap();
    while menu.moving() {
        menu.step(&assets, &mut simulation, 0).unwrap();
    }
    menu.step(&assets, &mut simulation, 0).unwrap();
    let code = assets.campaign.password(House::Ordos, 5).unwrap();
    for c in code {
        assert!(menu.password.edit(c));
    }
    menu.step(&assets, &mut simulation, 0).unwrap();
    assert_eq!(
        menu.step(&assets, &mut simulation, 64).unwrap(),
        Outcome::Active
    );
    assert_eq!(menu.password.accepted_wait, 50);
    for _ in 0..50 {
        assert_eq!(
            menu.step(&assets, &mut simulation, 0).unwrap(),
            Outcome::Active
        );
    }
    assert_eq!(
        finish_exit_fade(&assets, &mut menu, &mut simulation),
        Outcome::Reload {
            house: House::Ordos,
            stage: 5
        }
    );
    assert_eq!(simulation.tick(), 0);
    assert!(!simulation.sound_preferences().music);
}
#[test]
fn native_finale_password_uses_accepted_wait_and_never_loads_mission_ten() {
    use crate::world::{scripts::GameRandom, World};
    let assets = crate::test_fixtures::assets();
    let mut simulation = MissionSimulation::new(
        World::from_assets(&assets, House::Ordos, 3).unwrap(),
        GameRandom::new([0, 6, 0]),
        0,
        u64::MAX,
    );
    simulation.enable_sound(Default::default());
    let mut menu = PauseMenu::open(&assets, &mut simulation, 0).unwrap();
    menu.screen = Screen::Password;
    for c in *b"ENDTRIALZZ" {
        assert!(menu.password.edit(c));
    }
    assert_eq!(
        menu.step(&assets, &mut simulation, 64).unwrap(),
        Outcome::Active
    );
    assert_eq!(menu.password.accepted_wait, 50);
    for _ in 0..50 {
        assert_eq!(
            menu.step(&assets, &mut simulation, 128).unwrap(),
            Outcome::Active
        );
    }
    for tick in 1..=24 {
        let outcome = menu.step(&assets, &mut simulation, 128).unwrap();
        assert_eq!(
            outcome,
            if tick == 24 {
                Outcome::EnterFinale
            } else {
                Outcome::Active
            }
        );
    }
    assert_eq!(menu.last_polled_buttons(), 64);
    assert_eq!(simulation.tick(), 0);
    assert_eq!(simulation.world().mission.stage, 3);
    assert_eq!(simulation.world().mission.house, House::Ordos);
    use crate::campaign::finale::{Fade, Finale, Origin, Phase};
    let mut scene =
        Finale::begin(House::Ordos, Origin::Password, menu.last_polled_buttons()).unwrap();
    let mut commands = vec![];
    for _ in 0..512 {
        if scene.phase == Phase::Credits {
            break;
        }
        simulation.advance_finale(&assets, &mut scene, 0).unwrap();
        commands.extend(simulation.take_sound_commands());
    }
    assert_eq!(scene.phase, Phase::Credits);
    assert!(commands.contains(&crate::audio::dispatch::Command::Start(24)));
    for _ in 0..231 * 24 {
        simulation.advance_finale(&assets, &mut scene, 128).unwrap();
        assert_eq!(scene.phase, Phase::Credits);
    }
    assert!(scene.credits.as_ref().unwrap().can_exit);
    simulation.advance_finale(&assets, &mut scene, 128).unwrap();
    assert!(matches!(
        scene.phase,
        Phase::Fade {
            phase: Fade::BlackAfterCredits,
            ..
        }
    ));
    assert_eq!(simulation.tick(), 0);
}
