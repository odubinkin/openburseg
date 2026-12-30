use super::*;
use crate::tutorial::{GraphicSet, Scene};

fn until(player: &mut Player<'_>, expected: Wait) {
    for _ in 0..240 {
        if player.wait() == expected {
            return;
        }
        player.step(None).unwrap();
    }
    // coverage-exclude-start: The fixture's wait is reached within the test's observation budget.
    assert_eq!(player.wait(), expected);
    // coverage-exclude-end
}

#[test]
fn authored_tutorial_publishes_two_tile_chunks_before_repeating_and_waiting_for_input() {
    let mut assets = crate::test_fixtures::assets();
    let bytes = (0..TILE_PUBLICATION_BYTES + 64)
        .map(|i| ((i * 37 + i / 97 + 83) % 251) as u8)
        .collect::<Vec<_>>();
    assets.tutorial.sets.insert(
        41,
        GraphicSet {
            tiles: Some(bytes.clone()),
            streams: [None, None],
            seed: Default::default(),
        },
    );
    assets.tutorial.cursor_tiles.clear();
    assets.tutorial.scenes = vec![
        Scene {
            id: 73,
            commands: vec![
                Command::Load(41),
                Command::Repeat(2),
                Command::Sound(27),
                Command::EndRepeat,
                Command::Cursor(81, 93, 2),
                Command::MoveCursor(86, 99),
                Command::Caption(0),
                Command::Caption(0),
                Command::Batch(0, 2),
                Command::Tick,
                Command::HideCaption,
                Command::HideCursor,
                Command::Wait(3),
                Command::End,
            ],
        },
        Scene {
            id: 74,
            commands: vec![Command::Wait(1), Command::End],
        },
    ];
    let mut player = Player::new(&assets.tutorial, true, [0; 64]).unwrap();
    until(
        &mut player,
        Wait::Tiles {
            remaining: 2,
            set: Some(41),
        },
    );
    assert_eq!(player.graphic_set(), None);
    assert_eq!(
        player.step(None).unwrap(),
        Wait::Tiles {
            remaining: 1,
            set: Some(41)
        }
    );
    assert!(player.tiles()[..TILE_PUBLICATION_BYTES] == bytes[..TILE_PUBLICATION_BYTES]);
    assert!(player.tiles()[TILE_PUBLICATION_BYTES..bytes.len()]
        .iter()
        .all(|&byte| byte == 0));
    assert_eq!(player.step(None).unwrap(), Wait::Fixed(1));
    assert_eq!(player.graphic_set(), Some(41));
    assert!(player.tiles()[..bytes.len()] == bytes);
    let cursor = Cursor {
        x: 86,
        y: 99,
        kind: 2,
    };
    assert_eq!(player.cursor(), Some(cursor));
    assert_eq!(player.caption().unwrap().text, "Practice");
    assert_eq!(
        player.overlays(),
        [Overlay::Cursor(cursor), Overlay::Caption(0)]
    );
    assert_eq!(
        player.take_sounds(),
        [
            SoundEvent::Music(5),
            SoundEvent::Effect(27),
            SoundEvent::Effect(27)
        ]
    );

    assert_eq!(player.step(None).unwrap(), Wait::Fixed(1));
    assert_eq!(player.cursor(), None);
    assert_eq!(player.caption().map(|caption| &caption.text), None);
    assert_eq!(player.overlays(), [Overlay::Cursor(cursor)]);
    assert_eq!(player.step(None).unwrap(), Wait::Input(3));
    let ticks = player.ticks();
    let instruction = player.instruction();
    assert!(player
        .step(None)
        .unwrap_err()
        .to_string()
        .contains("controller sample"));
    assert_eq!(player.ticks(), ticks);
    assert_eq!(player.instruction(), instruction);
    assert_eq!(player.step(Some(0)).unwrap(), Wait::Input(2));
    assert_eq!(player.step(Some(64)).unwrap(), Wait::Input(1));
    assert_eq!(player.scene(), 74);
    assert_eq!(player.step(Some(128)).unwrap(), Wait::Aborted);
    assert_eq!(player.step(None).unwrap(), Wait::Aborted);
}

#[test]
fn a_muted_slide_keeps_its_cursor_projection_and_ignores_buttons_until_input_resumes() {
    let mut assets = crate::test_fixtures::assets();
    assets.tutorial.sets.insert(
        63,
        GraphicSet {
            tiles: None,
            streams: [None, None],
            seed: Default::default(),
        },
    );
    assets.tutorial.scenes = vec![Scene {
        id: 27,
        commands: vec![
            Command::ResetCursor,
            Command::Load(63),
            Command::Sound(41),
            Command::Cursor(112, 170, 4),
            Command::Slide(-3),
            Command::Wait(2),
            Command::End,
        ],
    }];
    let mut player = Player::with_preferences(
        &assets.tutorial,
        Preferences {
            mode: Default::default(),
            music: false,
            effects: false,
        },
        [0; 64],
    )
    .unwrap();
    until(
        &mut player,
        Wait::Slide {
            remaining: 32,
            delta: -3,
        },
    );
    assert_eq!(player.cursor().unwrap().y, 167);
    assert_eq!(player.set, Some(63));
    assert_eq!(player.graphic_set(), None);
    for remaining in (1..=32).rev() {
        assert_eq!(
            player.wait(),
            Wait::Slide {
                remaining,
                delta: -3
            }
        );
        player.step(Some(128)).unwrap();
    }
    let cursor = Cursor {
        x: 112,
        y: 74,
        kind: 4,
    };
    assert_eq!(player.overlays(), [Overlay::Cursor(cursor)]);
    assert!(player.take_sounds().is_empty());
    assert_eq!(player.wait(), Wait::Input(2));
    assert_eq!(player.step(Some(0)).unwrap(), Wait::Input(1));
    assert_eq!(player.step(Some(0)).unwrap(), Wait::Complete);
    assert_eq!(player.step(Some(128)).unwrap(), Wait::Complete);
}

#[test]
fn malformed_tutorial_loop_does_not_advance_the_clock_or_instruction() {
    let mut assets = crate::test_fixtures::assets();
    assets.tutorial.scenes[0].commands = vec![Command::Wait(1), Command::Until(4), Command::End];
    assert!(Player::new(&assets.tutorial, true, [1; 64])
        .unwrap_err()
        .to_string()
        .contains("initial palette"));
    let mut player = Player::new(&assets.tutorial, false, [0; 64]).unwrap();
    until(&mut player, Wait::Input(1));
    assert!(player.take_sounds().is_empty());
    let clock = player.ticks();
    let pc = player.instruction();
    for _ in 0..2 {
        assert!(player
            .step(Some(0))
            .unwrap_err()
            .to_string()
            .contains("missing frame-loop mark"));
        assert_eq!(player.ticks(), clock);
        assert_eq!(player.instruction(), pc);
        assert_eq!(player.wait(), Wait::Input(1));
    }
}

#[test]
fn tutorial_scene_jumps_past_a_cue_and_rewinds_both_animation_streams() {
    use crate::tutorial::frames::{Delta, Stream};

    let mut assets = crate::test_fixtures::assets();
    let stream = |value| {
        Some(Stream {
            frames: vec![Delta {
                changes: vec![(0, value)],
            }],
        })
    };
    assets.tutorial.sets.insert(
        81,
        GraphicSet {
            tiles: None,
            streams: [stream(127), stream(231)],
            seed: Default::default(),
        },
    );
    assets.tutorial.scenes[0].commands = vec![
        Command::Load(81),
        Command::Frame(0),
        Command::Frame(1),
        Command::Jump(5),
        Command::Sound(47),
        Command::RewindBoth,
        Command::Frame(0),
        Command::Frame(1),
        Command::Wait(1),
        Command::End,
    ];
    let mut player = Player::new(&assets.tutorial, true, [0; 64]).unwrap();
    until(&mut player, Wait::Input(1));
    assert_eq!(player.frame_count(), 4);
    assert_eq!(player.plane(0).unwrap()[0], 127);
    assert_eq!(player.plane(1).unwrap()[0], 231);
    assert_eq!(player.take_sounds(), [SoundEvent::Music(5)]);
}

#[test]
fn tutorial_rejects_oversized_graphics_and_a_waitless_jump_without_partial_progress() {
    let mut assets = crate::test_fixtures::assets();
    assets.tutorial.sets.insert(
        81,
        GraphicSet {
            tiles: Some(crate::test_fixtures::oversized_tutorial_tiles()),
            streams: [None, None],
            seed: Default::default(),
        },
    );
    for (command, error) in [
        (Command::Load(81), "tutorial graphics exceed plane bank"),
        (Command::Jump(1), "tutorial instruction budget exceeded"),
    ] {
        assets.tutorial.scenes[0].commands = vec![Command::Wait(1), command, Command::End];
        let mut player = Player::new(&assets.tutorial, false, [0; 64]).unwrap();
        until(&mut player, Wait::Input(1));
        let before = (player.ticks(), player.instruction(), player.command_count());
        assert_eq!(player.step(Some(0)).unwrap_err().to_string(), error);
        assert_eq!(
            (player.ticks(), player.instruction(), player.command_count()),
            before
        );
        assert!(player.tiles().iter().all(|&byte| byte == 0));
        assert_eq!(player.wait(), Wait::Input(1));
    }
}
