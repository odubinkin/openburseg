use super::*;
use crate::{
    battlefield::sprites::SpriteFrame,
    screens::{FinaleAssets, LogoAssets, MapBank, MenuAssets, TileBank, TitleAssets, TitleScene},
};

fn screens() -> ScreenAssets {
    let tiles = TileBank {
        bytes: vec![],
        chunks: vec![],
    };
    let frame = SpriteFrame {
        source_header: 0,
        pieces: vec![],
    };
    ScreenAssets {
        screens: vec![],
        tiles: Default::default(),
        maps: [(
            13,
            MapBank {
                words: vec![0; 4096],
                declared_words: 4096,
            },
        )]
        .into(),
        palettes: [(12, vec![0x222; 64])].into(),
        shared_font: vec![],
        logo: LogoAssets {
            tiles: tiles.clone(),
            map: vec![],
            palette: vec![0; 64],
            sweep: (0..31).collect(),
        },
        title: TitleAssets {
            scenes: (0..3)
                .map(|_| TitleScene {
                    frames: vec![frame.clone()],
                    positions: vec![TitlePosition {
                        frame: 0,
                        x: 0,
                        y: 0,
                    }],
                })
                .collect(),
            cursor: frame.clone(),
            font: vec![],
            choreography: tiles,
            labels: ["Fixture", "Alpha", "Beta", "Gamma"]
                .map(String::from)
                .into(),
            reveal_colors: vec![0x444; 48],
            steady_colors: vec![0x666; 48],
        },
        menu: MenuAssets {
            settings_font: vec![],
            confirmation_font: vec![],
            settings_palette: vec![],
            confirmation_colors: vec![],
            confirmation_tiles: vec![],
            settings_labels: vec![],
            confirmation_labels: vec![],
            keyboard_labels: vec![],
            version_label: String::new(),
            settings_frame: frame.clone(),
            settings_cursor: frame.clone(),
            confirmation_frame: frame.clone(),
            password_frame: frame.clone(),
            password_cursor: frame.clone(),
            password_small_cursor: frame,
            scroll: [0; 7],
            keyboard: [0; 30],
        },
        finale: FinaleAssets {
            credits: vec![],
            repeat_offset: 0,
            palette_ramps: vec![],
        },
    }
}

fn reach_phase(title: &mut Title, assets: &ScreenAssets, phase: Phase, held: u8) {
    for _ in 0..2000 {
        if title.phase == phase {
            return;
        }
        assert_eq!(title.step(assets, held), None);
    }
    panic!("expected {phase:?}, reached {:?}", title.phase); // coverage-exclude: This diagnostic runs only when the test fails.
}

fn finish_choice(title: &mut Title, assets: &ScreenAssets) -> Choice {
    (0..200)
        .find_map(|_| title.step(assets, 0))
        .expect("title should return after cleanup")
}

#[test]
fn hover_title_labels_changes_selection_without_accepting() {
    let assets = screens();
    let mut title = Title::new(&assets, false, Preferences::default(), 0);
    reach_phase(&mut title, &assets, Phase::Menu, 0);

    title.point_at(&assets, (136, 171));
    assert_eq!(title.option, 1);
    assert_eq!(title.choice, None);
    title.point_at(&assets, (280, 180));
    assert_eq!(title.option, 1);
    title.step(&assets, 2);
    assert_eq!(title.option, 2);
    title.step(&assets, 0);
    title.point_at(&assets, (136, 161));
    assert_eq!(title.option, 0);
    title.step(&assets, 64);
    assert_eq!(finish_choice(&mut title, &assets), Choice::Start);
}

#[test]
fn boot_logo_holds_between_palette_updates_and_stops_on_the_last_tick() {
    let assets = screens();
    let mut logo = BootLogo::new(&assets);
    assert!(!logo.step(&assets));
    assert!(!logo.step(&assets));
    assert_eq!(logo.palette, [0; 64]);
    assert!(!logo.step(&assets));
    assert_eq!(&logo.palette[2..13], &assets.logo.sweep[20..31]);

    for _ in 3..65 {
        assert!(!logo.step(&assets));
    }
    let before_hold = logo.palette;
    for _ in 65..68 {
        assert!(!logo.step(&assets));
        assert_eq!(logo.palette, before_hold);
    }
    assert!(!logo.step(&assets));
    assert_eq!(&logo.palette[2..13], &assets.logo.sweep[20..31]);
    assert_eq!(logo.palette[1], 0);
    assert_eq!(logo.palette[13], 0);

    for _ in 69..BootLogo::DURATION - 1 {
        assert!(!logo.step(&assets));
    }
    assert!(logo.step(&assets));
    let final_palette = logo.palette;
    assert!(logo.step(&assets));
    assert_eq!(logo.ticks, BootLogo::DURATION);
    assert_eq!(logo.palette, final_palette);
}

#[test]
fn warm_menu_requires_an_accept_edge_and_returns_each_selected_option() {
    const ACCEPT: u8 = 16;
    let assets = screens();
    for (direction, option, choice) in [
        (0, 0, Choice::Start),
        (2, 1, Choice::Options),
        (
            1,
            3 + u8::from(option_env!("BURSEG_DISABLE_NETWORK").is_none()),
            Choice::Exit,
        ),
    ] {
        let mut title = Title::new(&assets, false, Preferences::default(), ACCEPT);
        reach_phase(&mut title, &assets, Phase::Menu, ACCEPT);
        for _ in 0..4 {
            assert_eq!(title.step(&assets, ACCEPT), None);
            assert_eq!(title.phase, Phase::Menu);
        }
        // One new direction moves once, even if it is held for both menu polls.
        for _ in 0..4 {
            assert_eq!(title.step(&assets, direction), None);
        }
        assert_eq!(title.option, option);
        assert_eq!(title.step(&assets, ACCEPT), None);
        assert_eq!(title.step(&assets, ACCEPT), None);
        assert_eq!(title.phase, Phase::CursorCleanup);
        assert!(!title.cursor_visible);
        assert_eq!(finish_choice(&mut title, &assets), choice);
        assert!(!title.waits_for_display());
        assert_eq!(title.step(&assets, ACCEPT), Some(choice));
    }
}

#[test]
fn skipping_the_end_of_the_title_scroll_opens_the_menu_without_the_choreography() {
    let assets = screens();
    let mut title = Title::new(&assets, true, Preferences::default(), 0);
    assert_eq!(title.scroll_position(), None);
    reach_phase(&mut title, &assets, Phase::ScrollEnd, 0);
    assert!(title
        .scroll_position()
        .is_some_and(|position| position > -704.0));
    assert_eq!(title.step(&assets, 64), None);
    assert_eq!(title.phase, Phase::MenuLoading);
    assert!(title.skipped);
    assert!(!title.choreography_loaded);
    assert!(!title.take_sounds().contains(&Command::Start(10)));
}

#[test]
fn menu_times_out_after_the_last_poll_and_navigation_resets_the_timer() {
    let assets = screens();
    let mut title = Title::new(&assets, false, Preferences::default(), 0);
    reach_phase(&mut title, &assets, Phase::Menu, 0);
    for _ in 0..898 * 2 {
        assert_eq!(title.step(&assets, 0), None);
    }
    assert_eq!(title.idle_polls, 2);
    assert_eq!(title.step(&assets, 2), None);
    assert_eq!(title.step(&assets, 0), None);
    assert_eq!(title.idle_polls, 899);
    for _ in 0..898 * 2 {
        assert_eq!(title.step(&assets, 0), None);
    }
    assert_eq!(title.idle_polls, 1);
    assert_eq!(title.phase, Phase::Menu);
    assert_eq!(title.step(&assets, 0), None);
    assert_eq!(title.step(&assets, 0), None);
    assert_eq!(title.phase, Phase::CursorCleanup);
    assert_eq!(finish_choice(&mut title, &assets), Choice::Timeout);
}

#[test]
fn skipping_cold_choreography_stops_its_music_and_enters_the_menu() {
    let assets = screens();
    let mut title = Title::new(&assets, true, Preferences::default(), 0);
    reach_phase(&mut title, &assets, Phase::Choreography, 0);
    assert!(title.choreography_loaded);
    assert!(title.scene_sprite.is_some());
    assert!(title.take_sounds().contains(&Command::Start(10)));

    assert_eq!(title.step(&assets, 64), None);
    assert_eq!(title.phase, Phase::MenuLoading);
    assert!(title.scene_sprite.is_none());
    assert_eq!(title.take_sounds(), [Command::Stop(10)]);
    reach_phase(&mut title, &assets, Phase::Menu, 0);
    assert_eq!(title.option, 0);
}

#[test]
fn cold_title_visits_every_choreography_position_before_opening_its_menu() {
    let mut assets = screens();
    for (i, scene) in assets.title.scenes.iter_mut().enumerate() {
        scene.positions.push(TitlePosition {
            frame: 0,
            x: 33 + 29 * i as i16,
            y: 61 + 13 * i as i16,
        });
    }
    let mut title = Title::new(&assets, true, Preferences::default(), 0);
    reach_phase(&mut title, &assets, Phase::Choreography, 0);
    let mut visited = Vec::new();
    for _ in 0..80 {
        if title.phase == Phase::ChoreographyHold {
            break;
        }
        let position = title.scene_sprite.unwrap();
        if visited.last() != Some(&position) {
            visited.push(position);
        }
        assert_eq!(title.step(&assets, 0), None);
    }
    let expected: Vec<_> = assets
        .title
        .scenes
        .iter()
        .enumerate()
        .flat_map(|(scene, data)| {
            data.positions
                .iter()
                .map(move |&position| (scene, position))
        })
        .collect();
    assert_eq!(visited, expected);
    assert_eq!(title.phase, Phase::ChoreographyHold);
    assert_eq!(title.palette[16..], [0; 48]);
    assert_eq!(title.scene_sprite, visited.last().copied());
    reach_phase(&mut title, &assets, Phase::Menu, 0);
    assert!(title.scene_sprite.is_none());
    assert!(!title.skipped);
    assert_eq!(title.step(&assets, 64), None);
    assert_eq!(finish_choice(&mut title, &assets), Choice::Start);
    assert!(title.take_sounds().contains(&Command::Start(41)));
}

#[test]
fn tutorial_return_publishes_an_outstanding_palette_before_fading_to_the_title() {
    use crate::tutorial::{Command as FilmCommand, Wait};

    let mut assets = crate::test_fixtures::assets();
    assets.tutorial.palettes[0] = [0x02e; 64];
    assets.tutorial.scenes[0].commands = vec![
        FilmCommand::Palette(0),
        FilmCommand::Cursor(96, 72, 0),
        FilmCommand::Wait(3),
        FilmCommand::End,
    ];
    let mut film = Player::new(&assets.tutorial, true, [0; 64]).unwrap();
    for _ in 0..64 {
        if film.wait() == Wait::Input(3) {
            break;
        }
        film.step(None).unwrap();
    }
    assert_eq!(film.wait(), Wait::Input(3));
    assert_ne!(film.palette(), film.display_palette());
    assert_eq!(film.step(Some(128)).unwrap(), Wait::Aborted);
    let before = crate::presentation::startup::tutorial(&assets.tutorial, &film).unwrap();
    let mut opening = TitleOpening::after_tutorial(&assets.tutorial, film).unwrap();
    let mut sim = new_session(&assets, House::Atreides, 1).unwrap();
    assert_eq!(opening.raster(), before);
    let tick = sim.session_display_tick();
    assert!(!opening.observe(&mut sim));
    assert_eq!(sim.session_display_tick(), tick + 1);
    assert_ne!(opening.raster(), before);
    assert_eq!(sim.tick(), 0);
}

#[test]
fn new_session_keeps_the_mission_still_through_the_last_boot_observation() {
    let assets = crate::test_fixtures::assets();
    let mut session = new_session(&assets, House::Harkonnen, 1).unwrap();
    assert_eq!(session.world().mission.house, House::Harkonnen);
    assert_eq!(session.world().mission.stage, 1);
    let mut logo = BootLogo::new(&assets.screens);
    for _ in 0..BootLogo::DURATION {
        assert!(!logo.observe_before_title(&assets.screens, &mut session));
    }
    assert!(logo.observe_before_title(&assets.screens, &mut session));
    assert_eq!(
        session.session_display_tick(),
        u32::from(BootLogo::DURATION) + 1
    );
    assert_eq!(session.tick(), 0);
    assert_eq!(session.random().state(), GameRandom::cold_start().state());
}

#[test]
fn session_random_stream_continues_through_menu_direct_entry_and_reload() {
    use crate::{audio::dispatch::Preferences, resources::ScenarioRecord};

    let mut assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let kind = 9;
    assets.catalog.fields[kind].movement_class = 1;
    for stage in [2, 3] {
        let name = crate::assets::scenario_name('A', stage).unwrap();
        assets
            .scenarios
            .get_mut(&name)
            .unwrap()
            .records
            .push(ScenarioRecord {
                key: 0x0a07,
                values: vec![owner.id() as u16, kind as u16, 3, 27 << 8],
            });
    }

    for music in [false, true] {
        let preferences = Preferences {
            mode: Default::default(),
            music,
            effects: true,
        };
        let mut expected = GameRandom::cold_start();
        let mut menu = new_session(&assets, owner, 2).unwrap();
        menu.enable_sound(preferences);
        assert_eq!(menu.random(), expected);

        let mut direct =
            MissionSimulation::load_scenario(&assets, owner, 2, menu.random()).unwrap();
        expected.next_byte(); // The authored ground reinforcement's birth trait.
        assert_eq!(direct.random(), expected);
        direct.enable_sound(preferences);
        direct.finish_mission_entry(&assets, true).unwrap();
        assert_eq!(direct.random(), expected);

        direct.world_mut().unwrap().camera_effects.request_shake(5);
        expected.range(0, 4); // The expired music selector is dispatched before input.
        let before_camera = expected;
        let expected_camera = (
            i32::from(expected.range(0, 4)),
            i32::from(expected.range(0, 4)),
        );
        let observed = direct.observe_gameplay_tick(&assets, |simulation| {
            let before = simulation.random();
            let delta = simulation.camera_displacement((80, 64), false);
            (before, delta)
        });
        assert_eq!(observed, Some((before_camera, Some(expected_camera))));
        assert_eq!(direct.random(), expected);

        let mut reload = direct.reload_scenario(&assets, owner, 3).unwrap();
        expected.next_byte(); // The new scenario constructor continues the previous stream.
        assert_eq!(reload.random(), expected);
        let mut audio = reload.sound().unwrap().clone();
        let selector = u16::from(expected.range(0, 4)) + 8;
        assert!(audio.music(&assets.audio.maps, selector, &mut expected));
        reload.finish_mission_entry(&assets, false).unwrap();
        assert_eq!(reload.random(), expected);
        assert_eq!(reload.sound(), Some(&audio));
    }
}

#[test]
fn startup_routes_to_house_selection_or_the_requested_mission_briefing() {
    let assets = crate::test_fixtures::assets();
    let mut simulation = new_session(&assets, House::Atreides, 1).unwrap();
    let (chooser, briefing) = route_destination(
        &assets,
        &mut simulation,
        Destination::ChooseHouse {
            outgoing: Raster {
                width: 1,
                height: 1,
                picture: None,
                fade: 0,
                rgba: vec![0, 0, 0, 255],
            },
            palette: [0; 64],
        },
    )
    .unwrap();
    assert_eq!(chooser.unwrap().x, HouseChooser::FIRST_X);
    assert!(briefing.is_none());

    let (chooser, briefing) = route_destination(
        &assets,
        &mut simulation,
        Destination::Mission(House::Ordos, 3),
    )
    .unwrap();
    assert!(chooser.is_none());
    let briefing = briefing.unwrap();
    assert_eq!((briefing.house, briefing.stage), (House::Ordos, 3));
    assert!(route_destination(
        &assets,
        &mut simulation,
        Destination::Mission(House::Ordos, 10)
    )
    .is_err());
}

#[test]
fn continue_precedes_start_only_with_a_save() {
    let assets = screens();
    for available in [false, true] {
        let mut title = Title::new(&assets, false, Preferences::default(), 0);
        title.can_continue = available;
        reach_phase(&mut title, &assets, Phase::Menu, 0);
        assert_eq!(title.option, 0);
        title.step(&assets, 64);
        let choice = if available {
            Choice::Continue
        } else {
            Choice::Start
        };
        assert_eq!(finish_choice(&mut title, &assets), choice);
    }
}

#[test]
fn title_pointer_selects_tutorial_and_exit_with_or_without_continue() {
    let assets = screens();
    for available in [false, true] {
        let mut choices = vec![Choice::Tutorial];
        if option_env!("BURSEG_DISABLE_NETWORK").is_none() {
            choices.push(Choice::Multiplayer);
        }
        choices.push(Choice::Exit);
        for (index, expected) in choices.into_iter().enumerate() {
            let row = 2 + index as i32;
            let mut title = Title::new(&assets, false, Preferences::default(), 0);
            title.can_continue = available;
            reach_phase(&mut title, &assets, Phase::Menu, 0);
            title.point_at(&assets, (136, 161 + (row + i32::from(available)) * 8));
            title.step(&assets, 64);
            assert_eq!(finish_choice(&mut title, &assets), expected);
        }
    }
}
