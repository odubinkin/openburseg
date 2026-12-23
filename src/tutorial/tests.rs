use super::*;
use crate::assets::Result;

#[test]
fn caption_frame_requires_complete_bounded_pieces() {
    use crate::assets::MemoryAssets;
    use crate::battlefield::TileRef;

    let path = "tutorial/caption.frame";
    let missing = load_caption_pieces(&MemoryAssets::default())
        .unwrap_err()
        .to_string();
    assert!(missing.contains(path) && missing.contains("openburseg-extractor"));

    let piece = SpritePiece {
        cull_width: 8,
        cull_height: 8,
        x: 8,
        y: 8,
        size: 0,
        tile: TileRef(0x2801),
    };
    let check = |bytes: Vec<u8>| {
        let mut pack = MemoryAssets::default();
        pack.insert(path.into(), bytes).unwrap();
        load_caption_pieces(&pack)
    };
    let mut frame = SpriteFrame {
        source_header: 35,
        pieces: vec![piece; 36],
    };
    assert_eq!(check(frame.encode()).unwrap(), frame.pieces);
    let mut truncated = frame.encode();
    truncated.pop();
    assert!(check(truncated).is_err());
    frame.pieces[0].tile = TileRef(CAPTION_TILES as u16);
    assert!(check(frame.encode()).is_err());
    frame.pieces[0] = SpritePiece { x: -1, ..piece };
    assert!(check(frame.encode()).is_err());
    frame.pieces[0] = SpritePiece {
        size: 0x400,
        ..piece
    };
    assert!(check(frame.encode()).is_err());
    frame.source_header -= 1;
    frame.pieces.remove(0);
    assert!(check(frame.encode()).is_err());
}

fn assets(commands: Vec<Command>) -> TutorialAssets {
    let delta = Delta {
        changes: vec![(0, 0x1234), (64, 0xabcd)],
    };
    TutorialAssets {
        scenes: vec![Scene { id: 0, commands }],
        sets: BTreeMap::from([(
            0,
            GraphicSet {
                tiles: Some(vec![0; 32]),
                seed: FrameSeed::default(),
                streams: [
                    Some(Stream {
                        frames: vec![delta],
                    }),
                    None,
                ],
            },
        )]),
        palettes: vec![[0; 64]],
        captions: vec![],
        caption_pieces: vec![],
        cursor_tiles: vec![0; 32],
        cursor_seed: FrameSeed::default(),
        cursor_shapes: vec![],
        glyph_tiles: vec![0; 32],
    }
}
fn advance_to_input(player: &mut Player) -> Result<()> {
    for _ in 0..16 {
        if matches!(player.step(None)?, Wait::Input(_)) {
            return Ok(());
        }
    }
    panic!("Tutorial did not reach its first input wait"); // coverage-exclude: This diagnostic runs only when the test fails.
}
#[test]
fn input_wait_and_abort_are_distinct_and_atomic() {
    let a = assets(vec![Command::Wait(3), Command::Wait(3), Command::End]);
    let mut p = Player::new(&a, true, [0; 64]).unwrap();
    advance_to_input(&mut p).unwrap();
    assert_eq!(p.take_sounds(), vec![SoundEvent::Music(5)]);
    assert_eq!(p.wait(), Wait::Input(3));
    let before = (p.ticks(), p.instruction(), p.wait());
    assert!(p.step(None).is_err());
    assert_eq!((p.ticks(), p.instruction(), p.wait()), before);
    assert_eq!(p.step(Some(64)).unwrap(), Wait::Input(3));
    assert_eq!(p.ticks(), 6);
    assert_eq!(p.step(Some(64)).unwrap(), Wait::Input(2));
    assert_eq!(p.step(Some(128)).unwrap(), Wait::Aborted);
    assert_eq!(p.ticks(), 7);
}
#[test]
fn silent_batch_changes_scratch_until_published() {
    let a = assets(vec![
        Command::Load(0),
        Command::Batch(0, 1),
        Command::Wait(1),
        Command::Rewind(0),
        Command::Frame(0),
        Command::End,
    ]);
    let mut p = Player::new(&a, false, [0; 64]).unwrap();
    advance_to_input(&mut p).unwrap();
    assert_eq!(p.scratch(0).unwrap()[0], 0x1234);
    assert_eq!(p.plane(0).unwrap()[0], 0);
    assert_eq!(p.step(Some(64)).unwrap(), Wait::Complete);
    assert_eq!(p.plane(0).unwrap()[64], 0xabcd);
    assert_eq!(p.frame_count(), 2);
}
#[test]
fn scene_grammar_rejects_unsupported_and_trailing_commands() {
    assert!(parse_scene(0, "DUNE2-TUTORIAL-SCENE 1\nend\n").is_ok());
    for text in [
        "end",
        "DUNE2-TUTORIAL-SCENE 1\nend\nwait 1\n",
        "DUNE2-TUTORIAL-SCENE 1\ncall 100\nend\n",
        "DUNE2-TUTORIAL-SCENE 1\nwait 1\n",
    ] {
        assert!(parse_scene(0, text).is_err());
    }
}
#[test]
fn differential_stream_preserves_64_word_stride() {
    // provenance: Invented differential packets cross a row using the tested stride.
    let bytes = [
        0, 12, 0x80, 39, 2, 0x12, 0x34, 0x82, 0x56, 0x78, 0x9a, 0xbc, 0x80, 2, 255, 255,
    ];
    let stream = Stream::decode(&bytes).unwrap();
    let mut frame = [0xaaaa; FRAME_WORDS];
    stream.frames[0].apply(&mut frame);
    assert_eq!(
        (frame[39], frame[64], frame[65], frame[66]),
        (0x1234, 0x1234, 0x5678, 0x9abc)
    );
    assert_eq!(&frame[40..64], &[0xaaaa; 24]);
    for bad in [
        &bytes[..bytes.len() - 1],
        &[0, 2, 0x80, 1][..],
        &[255, 255, 0][..],
        &[
            0, 10, 128, 255, 128, 255, 128, 255, 128, 255, 128, 255, 255, 255,
        ][..],
    ] {
        assert!(Stream::decode(bad).is_err());
    }
    assert_eq!(
        Stream::decode(&[0, 0]).unwrap_err().to_string(),
        "invalid frame size"
    );
    let run = [
        0, 9, 0x80, 255, 0x80, 255, 0x80, 255, 0x80, 255, 127, 255, 255,
    ];
    assert_eq!(
        Stream::decode(&run).unwrap_err().to_string(),
        "frame run outside plane"
    );
}

#[test]
fn frame_seeds_preserve_untouched_map_cells() {
    let seed = FrameSeed::decode(&[0, 2, 0x12, 0x34, 0xab, 0xcd, 0, 1, 0x55, 0xaa]).unwrap();
    let mut maps = [[7; FRAME_WORDS]; 2];
    seed.apply(&mut maps);
    assert_eq!(&maps[0][..3], &[0x1234, 0xabcd, 7]);
    assert_eq!(&maps[1][..2], &[0x55aa, 7]);
    for malformed in [&[0, 1, 0][..], &[0xff, 0xff][..], &[0, 0, 0, 0, 1][..]] {
        assert!(FrameSeed::decode(malformed).is_err());
    }
}

#[test]
fn authored_tutorial_pack_loads_streams_captions_and_scene_operands() {
    let mut source = crate::assets::MemoryAssets::default();
    for (path, bytes) in crate::test_fixtures::tutorial_resources() {
        source.insert(path, bytes).unwrap();
    }
    let tutorial = TutorialAssets::load(&source).unwrap();
    assert_eq!(
        tutorial
            .scenes()
            .iter()
            .map(|scene| scene.id)
            .collect::<Vec<_>>(),
        SCENE_IDS
    );
    assert_eq!(
        tutorial.scenes()[0].commands,
        [
            Command::Load(0),
            Command::Frame(0),
            Command::Caption(0),
            Command::Wait(37),
            Command::End
        ]
    );
    assert_eq!(tutorial.palettes(), &[crate::test_fixtures::palette()]);
    let caption = &tutorial.captions()[0];
    assert_eq!(caption.text, "Practice geometry\nReview the marker");
    assert_eq!(
        caption.glyphs.iter().filter(|glyph| glyph.row == 1).count(),
        17
    );
    let set = &tutorial.sets()[&0];
    assert_eq!(set.tiles.as_ref().unwrap().len(), 12 * 32);
    let changes = &set.streams[0].as_ref().unwrap().frames[0].changes;
    assert_eq!(changes.len(), 41);
    assert_eq!(changes[40], (64, 7));
    assert!(set.streams[1].is_none());
}

#[test]
fn authored_tutorial_pack_reports_the_first_bad_resource_and_operand() {
    use crate::assets::MemoryAssets;

    let files = crate::test_fixtures::tutorial_resources();
    for (bad_path, replacement, message) in crate::test_fixtures::bad_tutorial_resources(&files) {
        let mut source = MemoryAssets::default();
        for (path, original) in &files {
            let bytes = if path == bad_path {
                &replacement
            } else {
                original
            };
            source.insert(path.clone(), bytes.clone()).unwrap();
        }
        let error = TutorialAssets::load(&source).unwrap_err().to_string();
        assert!(error.contains(message), "{bad_path}: {error}");
    }
}
