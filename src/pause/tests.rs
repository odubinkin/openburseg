use super::*;

#[test]
fn hover_selects_password_keys_and_both_halves_of_submit() {
    use crate::world::{scripts::GameRandom, World};

    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let mut menu = PauseMenu::open_startup(&assets, &mut sim, 0);
    menu.screen = Screen::Password;

    menu.step_with_pointer(&assets, &mut sim, 0, Some((116, 68)))
        .unwrap();
    assert_eq!((menu.password.row, menu.password.column), (1, 2));
    assert_eq!(menu.password.buffer, [0; 10]);
    menu.step(&assets, &mut sim, 8).unwrap();
    assert_eq!(menu.password.column, 3);
    menu.step_with_pointer(&assets, &mut sim, 64, Some((116, 68)))
        .unwrap();
    assert_eq!(menu.password.buffer[0], b'D');
    for x in [212, 228] {
        menu.step_with_pointer(&assets, &mut sim, 0, Some((x, 84)))
            .unwrap();
        assert!(menu.password.submit_selected());
        assert_eq!(menu.password.column, 8);
    }
    menu.step_with_pointer(&assets, &mut sim, 0, Some((236, 84)))
        .unwrap();
    assert!(menu.password.submit_selected());
    assert_eq!(menu.password.cursor, 1);
    let back = Some((164, 140));
    menu.step_with_pointer(&assets, &mut sim, 0, back).unwrap();
    assert!(menu.password.back_selected);
    menu.step_with_pointer(&assets, &mut sim, 64, back).unwrap();
    assert!(menu.closing());
}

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
    panic!("menu fade did not complete"); // coverage-exclude: This diagnostic runs only when the test fails.
}

#[test]
fn settings_toggle_effects_and_radar_and_wrap_the_two_preview_lists_independently() {
    use crate::{
        audio::{dispatch::Preferences, Preview},
        world::{scripts::GameRandom, World},
    };

    let mut assets = crate::test_fixtures::assets();
    assets.audio.maps.music_previews.push(Preview {
        sequence: 13,
        label: "SECOND TEST MIX".into(),
    });
    assets.audio.maps.effect_previews.push(Preview {
        sequence: 17,
        label: "SECOND TEST FX".into(),
    });
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([47, 92, 183]), 0, u64::MAX);
    sim.enable_sound(Preferences::default());
    let effects = sim.sound_preferences().effects;
    let radar = sim.world().radar_enabled;
    let mut menu = PauseMenu::open(&assets, &mut sim, 0).unwrap();
    let press = |menu: &mut PauseMenu, sim: &mut MissionSimulation, mask| {
        assert_eq!(menu.step(&assets, sim, 0).unwrap(), Outcome::Active);
        assert_eq!(menu.step(&assets, sim, mask).unwrap(), Outcome::Active);
        for _ in 0..32 {
            if !menu.moving() {
                break;
            }
            assert_eq!(menu.step(&assets, sim, 0).unwrap(), Outcome::Active);
        }
        assert!(!menu.moving());
    };
    let rows = PauseMenu::option_rows(&assets);
    menu.step_with_pointer(&assets, &mut sim, 64, Some((40, i32::from(rows[6]) + 4)))
        .unwrap();
    assert!(menu.graphics_menu);
    let radar_row = menu.items().position(|item| item == Item::Radar).unwrap();
    menu.step_with_pointer(
        &assets,
        &mut sim,
        0,
        Some((40, i32::from(rows[radar_row]) + 4)),
    )
    .unwrap();
    press(&mut menu, &mut sim, 4);
    assert_eq!(sim.world().radar_enabled, !radar);
    press(&mut menu, &mut sim, 128);
    menu.step_with_pointer(&assets, &mut sim, 64, Some((40, i32::from(rows[7]) + 4)))
        .unwrap();
    assert!(menu.sound_menu);
    assert_eq!(menu.items().next(), Some(Item::Back));
    assert_eq!(menu.option, 1);
    press(&mut menu, &mut sim, 2);
    press(&mut menu, &mut sim, 8);
    assert_eq!(sim.sound_preferences().effects, !effects);
    press(&mut menu, &mut sim, 64);
    assert_eq!(sim.sound_preferences().effects, effects);
    press(&mut menu, &mut sim, 2);
    press(&mut menu, &mut sim, 4);
    assert_eq!((menu.music_index, menu.effect_index), (1, 0));
    press(&mut menu, &mut sim, 64);
    assert_eq!(menu.preview, Some(13));
    press(&mut menu, &mut sim, 8);
    assert_eq!(menu.music_index, 0);

    press(&mut menu, &mut sim, 2);
    press(&mut menu, &mut sim, 8);
    assert_eq!((menu.music_index, menu.effect_index), (0, 1));
    press(&mut menu, &mut sim, 64);
    assert_eq!(menu.preview, None);
    assert_eq!(menu.feedback, Some(17));

    use crate::audio::dispatch::{Command, SoundMode};
    assert_eq!(sim.sound_preferences().mode, SoundMode::Balanced);
    press(&mut menu, &mut sim, 2);
    assert_eq!(menu.option, 5);
    press(&mut menu, &mut sim, 4);
    assert_eq!(sim.sound_preferences().mode, SoundMode::Clear);
    assert!(sim
        .take_sound_commands()
        .contains(&Command::SetMode(SoundMode::Clear)));
    press(&mut menu, &mut sim, 2);
    assert_eq!(menu.option, 0);
    let y = i32::from(PauseMenu::option_rows(&assets)[5]);
    menu.step_with_pointer(&assets, &mut sim, 64, Some((180, y)))
        .unwrap();
    assert_eq!(menu.option, 5);
    assert_eq!(sim.sound_preferences().mode, SoundMode::Balanced);
    assert!(sim
        .take_sound_commands()
        .contains(&Command::SetMode(SoundMode::Balanced)));
    for mode in [SoundMode::Warm, SoundMode::Clear, SoundMode::Balanced] {
        press(&mut menu, &mut sim, 8);
        assert_eq!(sim.sound_preferences().mode, mode);
        assert_eq!(sim.take_sound_commands(), [Command::SetMode(mode)]);
    }
    assert_eq!(sim.tick(), 0);
}

#[test]
fn settings_opening_waits_for_the_initial_clear_and_palette() {
    use crate::world::{scripts::GameRandom, World};
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);

    for startup in [true, false] {
        assert!(PauseOpening::new(&assets, 64, startup)
            .finish(&assets, &mut sim)
            .is_none());
        let delay = if startup { 1 } else { MISSION_FADE_DELAY };
        let mut opening = PauseOpening::new(&assets, 64, startup);
        assert_eq!(opening.menu().colors, [0; 64]);
        assert!(!opening.observe(&mut sim));
        assert_eq!(opening.menu().colors, [0; 64]);
        for observation in 1..=8 * delay {
            assert_eq!(opening.observe(&mut sim), observation == 8 * delay);
        }
        assert!(opening.observe(&mut sim));
        let menu = opening.finish(&assets, &mut sim).unwrap();
        assert_eq!(menu.colors, settings_colors(&assets));
        assert_eq!(menu.last_polled_buttons(), 64);
        assert_eq!(menu.startup, startup);
    }
    assert_eq!(sim.tick(), 0);
}

#[test]
fn confirmations_wait_to_open_release_and_restore_the_palette() {
    use crate::world::{scripts::GameRandom, World};
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Ordos, 3).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
    let mut menu = PauseMenu::open(&assets, &mut sim, 0).unwrap();
    let step = |menu: &mut PauseMenu, sim: &mut MissionSimulation, held| {
        assert_eq!(menu.step(&assets, sim, held).unwrap(), Outcome::Active);
    };
    for _ in 0..4 {
        step(&mut menu, &mut sim, 2);
        step(&mut menu, &mut sim, 0);
        while menu.moving() {
            step(&mut menu, &mut sim, 0);
        }
    }
    assert_eq!((menu.option, menu.cursor_y), (5, 116));
    step(&mut menu, &mut sim, 64);
    assert_eq!(menu.screen, Screen::Options);
    step(&mut menu, &mut sim, 0);
    assert_eq!(
        menu.screen,
        Screen::Confirmation(Confirmation::AnotherHouse)
    );
    // Back must decline even while the affirmative choice is selected.
    step(&mut menu, &mut sim, 128);
    step(&mut menu, &mut sim, 0);
    assert_eq!(menu.screen, Screen::Options);
    step(&mut menu, &mut sim, 0);
    step(&mut menu, &mut sim, 64);
    step(&mut menu, &mut sim, 0);
    assert_eq!(
        menu.screen,
        Screen::Confirmation(Confirmation::AnotherHouse)
    );
    let prompt_colors = menu.colors;
    step(&mut menu, &mut sim, 8);
    assert!(menu.moving());
    for _ in 1..17 {
        step(&mut menu, &mut sim, 0);
    }
    assert_eq!(menu.confirmation_x, 180);
    step(&mut menu, &mut sim, 4);
    for _ in 1..17 {
        step(&mut menu, &mut sim, 0);
    }
    assert_eq!(menu.confirmation_x, 112);
    step(&mut menu, &mut sim, 8);
    for _ in 1..17 {
        step(&mut menu, &mut sim, 0);
    }
    step(&mut menu, &mut sim, 64);
    step(&mut menu, &mut sim, 0);
    assert_eq!(menu.screen, Screen::Options);
    assert_eq!(&menu.colors[24..32], &prompt_colors[24..32]);
    let mut expected = settings_colors(&assets);
    if menu.saved_phase & 8 != 0 {
        expected[24..30].rotate_left(1);
    }
    step(&mut menu, &mut sim, 0);
    assert_eq!(&menu.colors[24..32], &expected[24..32]);

    step(&mut menu, &mut sim, 1);
    for _ in 0..32 {
        if !menu.moving() {
            break;
        }
        step(&mut menu, &mut sim, 0);
    }
    assert_eq!(menu.option, 4);
    step(&mut menu, &mut sim, 64);
    step(&mut menu, &mut sim, 0);
    assert_eq!(menu.screen, Screen::Confirmation(Confirmation::Restart));
    step(&mut menu, &mut sim, 0);
    step(&mut menu, &mut sim, 64);
    assert!(menu.moving());
    step(&mut menu, &mut sim, 0);
    step(&mut menu, &mut sim, 0);
    assert!(menu.closing());
    assert_eq!(
        finish_exit_fade(&assets, &mut menu, &mut sim),
        Outcome::Reload {
            house: House::Ordos,
            stage: 3
        }
    );
    assert_eq!(sim.tick(), 0);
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
        assert_eq!(menu.step(&assets, sim, buttons).unwrap(), Outcome::Active);
        assert!((0..18).all(|_| menu.step(&assets, sim, 0).unwrap() == Outcome::Active));
    };
    for _ in 0..4 {
        press(&mut menu, &mut simulation, 1);
    }
    press(&mut menu, &mut simulation, 64);
    for _ in 0..2 {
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
    press(&mut menu, &mut simulation, 128);
    for _ in 0..2 {
        press(&mut menu, &mut simulation, 2);
    }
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
    chooser.step(&assets, &mut simulation, 4);
    assert_eq!(chooser.x, 116);
    assert_eq!(chooser.step(&assets, &mut simulation, 64), None);
    for _ in 0..20 {
        chooser.step(&assets, &mut simulation, 0);
    }
    assert_eq!(chooser.x, 32);
    for stop in [120, 208] {
        chooser.step(&assets, &mut simulation, 8);
        for _ in 0..21 {
            chooser.step(&assets, &mut simulation, 0);
        }
        assert_eq!(chooser.x, stop);
    }
    assert_eq!(
        chooser.step(&assets, &mut simulation, 64),
        Some(House::Harkonnen)
    );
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
        menu.step_with_pointer(&assets, &mut simulation, 64, Some((40, 104)))
            .unwrap(),
        Outcome::Active
    );
    assert!(menu.sound_menu);
    menu.step(&assets, &mut simulation, 0).unwrap();
    menu.step(&assets, &mut simulation, 64).unwrap();
    assert!(!simulation.sound_preferences().music);
    menu.step(&assets, &mut simulation, 128).unwrap();
    assert!(!menu.sound_menu);
    assert_eq!((menu.option, menu.cursor_y), (1, 52));
    menu.step_with_pointer(&assets, &mut simulation, 0, Some((40, 40)))
        .unwrap();
    menu.step(&assets, &mut simulation, 1).unwrap();
    assert_eq!((menu.option, menu.cursor_y), (5, 116));
    menu.step(&assets, &mut simulation, 2).unwrap();
    assert_eq!((menu.option, menu.cursor_y), (0, 36));
    menu.step_with_pointer(&assets, &mut simulation, 64, Some((40, 72)))
        .unwrap();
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
    assert_eq!((menu.screen, menu.option), (Screen::Options, 1));
    menu.step(&assets, &mut simulation, 0).unwrap();
    menu.step_with_pointer(&assets, &mut simulation, 64, Some((40, 72)))
        .unwrap();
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

#[test]
fn saving_and_loading_are_the_first_available_actions() {
    use crate::world::{scripts::GameRandom, World};
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Ordos, 3).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    for startup in [false, true] {
        let mut menu = PauseMenu::options(&assets, Controller::new(0), startup);
        let items: Vec<_> = menu.items().collect();
        assert_eq!(items.contains(&Item::Save), !startup);
        assert!(!items.contains(&Item::Radar));
        let end = items.len() - usize::from(!startup);
        assert!(items[..end].ends_with(&[Item::Graphics, Item::Sound, Item::Controls]));
        if !startup {
            assert_eq!(items.last(), Some(&Item::Exit));
        }
        if !startup {
            assert_eq!(&items[..3], &[Item::Back, Item::Save, Item::Load]);
            assert_eq!(menu.step(&assets, &mut sim, 64).unwrap(), Outcome::Save);
            menu.step(&assets, &mut sim, 0).unwrap();
        } else {
            assert_eq!(&items[..2], &[Item::Back, Item::Load]);
        }
        let point = Some((40, if startup { 56 } else { 72 }));
        assert_eq!(
            menu.step_with_pointer(&assets, &mut sim, 64, point)
                .unwrap(),
            Outcome::Active
        );
        assert_eq!(menu.message, Some("NO SAVED GAMES"));
        menu.saves.push(crate::save::Entry {
            local_time: Default::default(),
            millis: 123,
            house: House::Ordos,
            stage: 3,
        });
        menu.step(&assets, &mut sim, 0).unwrap();
        assert_eq!(menu.step(&assets, &mut sim, 64).unwrap(), Outcome::Active);
        assert_eq!(menu.load_page, Some(0));
        assert_eq!(menu.items().next(), Some(Item::Back));
        assert_eq!(menu.option, 1);
        menu.step(&assets, &mut sim, 0).unwrap();
        assert_eq!(
            menu.step(&assets, &mut sim, 64).unwrap(),
            Outcome::Load(123)
        );
    }
}

#[test]
fn save_picker_pages_by_mouse_and_keyboard_and_loads_the_selected_record() {
    use crate::world::{scripts::GameRandom, World};
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Ordos, 3).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    let mut menu = PauseMenu::open(&assets, &mut sim, 0).unwrap();
    menu.saves = (1..=8)
        .rev()
        .map(|millis| crate::save::Entry {
            local_time: Default::default(),
            millis,
            house: House::Ordos,
            stage: 3,
        })
        .collect();
    let mut press = |menu: &mut PauseMenu, key, y| {
        menu.step(&assets, &mut sim, 0).unwrap();
        menu.step_with_pointer(&assets, &mut sim, key, Some((60, y)))
            .unwrap()
    };
    assert_eq!(press(&mut menu, 64, 72), Outcome::Active);
    assert_eq!(menu.load_page, Some(0));
    assert_eq!(press(&mut menu, 64, 152), Outcome::Active);
    assert_eq!(menu.load_page, Some(1));
    assert_eq!(press(&mut menu, 64, 72), Outcome::Load(1));
    assert_eq!(press(&mut menu, 4, 56), Outcome::Active);
    assert_eq!(menu.load_page, Some(0));
    assert_eq!(press(&mut menu, 64, 56), Outcome::Load(8));
    assert_eq!(press(&mut menu, 64, 40), Outcome::Active);
    assert_eq!(menu.load_page, None);
}

#[test]
fn back_and_escape_close_both_main_settings_pages() {
    use crate::world::{scripts::GameRandom, World};
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Ordos, 3).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    for startup in [false, true] {
        for (button, pointer) in [(64, Some((40, 40))), (128, None)] {
            let mut menu = PauseMenu::options(&assets, Controller::new(0), startup);
            assert_eq!(menu.option, 1);
            assert_eq!(
                menu.step_with_pointer(&assets, &mut sim, button, pointer)
                    .unwrap(),
                Outcome::Active
            );
            assert_eq!(
                finish_exit_fade(&assets, &mut menu, &mut sim),
                Outcome::Resume
            );
        }
    }
}

#[test]
fn graphics_uses_the_options_cursor_and_returns_without_resuming() {
    let assets = crate::test_fixtures::assets();
    let mut sim = crate::startup::new_session(&assets, House::Atreides, 1).unwrap();
    let mut menu = PauseMenu::options(&assets, Controller::new(0), false);
    let preferences = sim.sound_preferences();
    let rows = PauseMenu::option_rows(&assets);
    let choose = |menu: &mut PauseMenu, sim: &mut MissionSimulation, index: usize| {
        menu.step(&assets, sim, 0).unwrap();
        let point = Some((42, i32::from(rows[index]) + 5));
        assert_eq!(
            menu.step_with_pointer(&assets, sim, 64, point).unwrap(),
            Outcome::Active
        );
    };
    choose(&mut menu, &mut sim, 6);
    assert!(menu.graphics_menu);
    assert_eq!((menu.cursor_y, menu.option), (rows[1], 1));
    menu.step(&assets, &mut sim, 64).unwrap();
    assert!(menu.graphics.native && menu.graphics.extended);
    assert_eq!(menu.items().count(), 8);
    choose(&mut menu, &mut sim, 4);
    choose(&mut menu, &mut sim, 4);
    choose(&mut menu, &mut sim, 5);
    choose(&mut menu, &mut sim, 5);
    assert_eq!(
        (menu.graphics.pixel_filter, menu.graphics.display_effect),
        (2, 2)
    );
    assert_eq!(menu.graphics.effect, 0);
    choose(&mut menu, &mut sim, 1);
    assert!(!menu.graphics.extended);
    choose(&mut menu, &mut sim, 1);
    assert!(menu.graphics.extended);
    assert_eq!(
        (menu.graphics.pixel_filter, menu.graphics.display_effect),
        (2, 2)
    );
    choose(&mut menu, &mut sim, 1);
    assert!(!menu.graphics.extended);
    assert_eq!(menu.items().count(), 7);
    choose(&mut menu, &mut sim, 2);
    assert_eq!(menu.graphics.zoom, 100);
    assert_eq!(menu.graphics.label(graphics::Row::Interface).1, "105%");
    for _ in 0..24 {
        menu.graphics.adjust(graphics::Row::Interface, Key::Right);
    }
    assert_eq!(menu.graphics.ui, 150);
    for _ in 0..24 {
        menu.graphics.adjust(graphics::Row::Interface, Key::Left);
    }
    assert_eq!(menu.graphics.ui, 50);
    choose(&mut menu, &mut sim, 4);
    assert_eq!(menu.graphics.effect, 1);
    menu.step(&assets, &mut sim, 4).unwrap();
    assert_eq!(menu.graphics.effect, 0);
    choose(&mut menu, &mut sim, 6);
    assert_eq!(menu.graphics, Graphics::default());
    assert_eq!((menu.option, menu.cursor_y), (7, rows[7]));
    assert_eq!((menu.graphics.zoom, menu.graphics.ui), (100, 100));
    menu.sync_graphics(
        &assets,
        Graphics {
            native: false,
            ..Graphics::default()
        },
    );
    assert_eq!((menu.option, menu.cursor_y), (1, rows[1]));
    assert_eq!(menu.items().count(), 4);
    choose(&mut menu, &mut sim, 1);
    assert!(menu.graphics.linear && !menu.graphics.extended);
    assert_eq!(menu.step(&assets, &mut sim, 128).unwrap(), Outcome::Active);
    assert!(!menu.graphics_menu);
    assert_eq!(sim.sound_preferences(), preferences);
    assert_eq!(menu.items().last(), Some(Item::Exit));
}

#[test]
fn desktop_window_mode_is_available_from_title_and_pause_graphics() {
    let assets = crate::test_fixtures::assets();
    let mut sim = crate::startup::new_session(&assets, House::Atreides, 1).unwrap();
    for (startup, graphics_row) in [(true, 3), (false, 6)] {
        let mut menu = PauseMenu::options(&assets, Controller::new(0), startup);
        menu.fullscreen = Some(false);
        let rows = PauseMenu::option_rows(&assets);
        let pointer = |row: usize| Some((42, i32::from(rows[row]) + 5));
        menu.step(&assets, &mut sim, 0).unwrap();
        menu.step_with_pointer(&assets, &mut sim, 64, pointer(graphics_row))
            .unwrap();
        assert!(menu.graphics_menu);
        assert_eq!(menu.items().last(), Some(Item::WindowMode));
        let window_row = menu.items().count() - 1;
        for fullscreen in [true, false] {
            menu.step(&assets, &mut sim, 0).unwrap();
            menu.step_with_pointer(&assets, &mut sim, 64, pointer(window_row))
                .unwrap();
            assert_eq!(menu.fullscreen, Some(fullscreen));
            crate::presentation::pause::pause(&assets, &menu, &sim).unwrap();
        }
    }
}

#[test]
fn controls_are_shared_by_startup_and_pause_and_exit_is_last() {
    use crate::world::{scripts::GameRandom, World};
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
    for startup in [true, false] {
        let mut menu = PauseMenu::options(&assets, Controller::new(0), startup);
        let choose = |menu: &mut PauseMenu, sim: &mut MissionSimulation, row: i32| {
            menu.step(&assets, sim, 0).unwrap();
            menu.step_with_pointer(&assets, sim, 64, Some((42, 40 + row * 16)))
                .unwrap()
        };
        assert_eq!(
            choose(&mut menu, &mut sim, if startup { 5 } else { 8 }),
            Outcome::Active
        );
        assert!(menu.controls_menu && menu.modern_mouse && !menu.left_hand);
        assert_eq!(
            menu.items().collect::<Vec<_>>(),
            [
                Item::Back,
                Item::MouseMode,
                Item::LeftHand,
                Item::AttackOwnBase,
                Item::AdaptiveCursor,
                Item::Guide(ControlGuide::KeyboardMouse),
                Item::Guide(ControlGuide::Gamepad),
            ]
        );
        let first = crate::presentation::pause::pause(&assets, &menu, &sim).unwrap();
        let mut previous = first.clone();
        for (row, guide) in [(5, ControlGuide::KeyboardMouse), (6, ControlGuide::Gamepad)] {
            assert_eq!(choose(&mut menu, &mut sim, row), Outcome::Active);
            assert_eq!(menu.guide, Some(guide));
            assert_eq!(menu.items().collect::<Vec<_>>(), [Item::Back]);
            assert_eq!(menu.option, 0);
            let image = crate::presentation::pause::pause(&assets, &menu, &sim).unwrap();
            assert_ne!(image, previous);
            previous = image;
            for key in [0, 2, 4, 8, 0] {
                assert_eq!(menu.step(&assets, &mut sim, key).unwrap(), Outcome::Active);
                assert_eq!(menu.option, 0);
                assert_eq!(menu.guide, Some(guide));
            }
            if row == 5 {
                assert_eq!(choose(&mut menu, &mut sim, 0), Outcome::Active);
            } else {
                assert_eq!(menu.step(&assets, &mut sim, 128).unwrap(), Outcome::Active);
            }
            assert_eq!(menu.guide, None);
            assert_eq!(i32::from(menu.option), row);
            assert!(menu.controls_menu && menu.modern_mouse && !menu.left_hand);
        }
        assert!(menu.adaptive_cursor);
        choose(&mut menu, &mut sim, 4);
        assert!(!menu.adaptive_cursor);
        assert!(menu.attack_own_base);
        choose(&mut menu, &mut sim, 3);
        assert!(!menu.attack_own_base);
        assert_ne!(
            first,
            crate::presentation::pause::pause(&assets, &menu, &sim).unwrap()
        );
        choose(&mut menu, &mut sim, 1);
        choose(&mut menu, &mut sim, 2);
        assert!(!menu.modern_mouse && menu.left_hand);
        assert_ne!(
            first,
            crate::presentation::pause::pause(&assets, &menu, &sim).unwrap()
        );
        assert_eq!(choose(&mut menu, &mut sim, 0), Outcome::Active);
        assert!(!menu.controls_menu);
        if !startup {
            assert_eq!(choose(&mut menu, &mut sim, 9), Outcome::Exit);
        }
    }
}

#[test]
fn network_preferences_share_all_settings_without_campaign_actions() {
    let assets = crate::test_fixtures::assets();
    let mut sim = crate::startup::new_session(&assets, House::Atreides, 1).unwrap();
    let mut network = PauseMenu::open_multiplayer(&assets, &mut sim, 0);
    assert_eq!(
        network.items().collect::<Vec<_>>(),
        [Item::Back, Item::Graphics, Item::Sound, Item::Controls]
    );
    let mut title = PauseMenu::open_startup(&assets, &mut sim, 0);
    let mut mission = PauseMenu::options(&assets, Controller::new(0), false);
    for page in [Item::Graphics, Item::Sound, Item::Controls] {
        for menu in [&mut mission, &mut title, &mut network] {
            menu.graphics_menu = page == Item::Graphics;
            menu.controls_menu = page == Item::Controls;
            menu.sound_menu = page == Item::Sound;
            menu.fullscreen = Some(false);
            crate::presentation::pause::pause(&assets, menu, &sim).unwrap();
        }
        assert!(mission.items().eq(title.items()));
        assert!(mission.items().eq(network.items()));
    }
}
