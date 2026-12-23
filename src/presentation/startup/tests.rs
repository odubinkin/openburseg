use super::*;
use crate::{audio::dispatch::Preferences, startup::Phase, tutorial::Wait};

fn pixel_at(image: &Raster, x: usize, y: usize) -> &[u8] {
    let index = (y * usize::from(image.width) + x) * 4;
    &image.rgba[index..index + 4]
}

#[test]
fn clipped_startup_sprite_flips_and_respects_background_priority() {
    let mut image = Raster::new(320, 224);
    let mut priority = vec![false; 320 * 224];
    priority[0] = true;
    let mut colors = [0; 64];
    colors[1] = 0x00e;
    colors[2] = 0x0e0;
    let mut sprite = SpriteFrame {
        source_header: 0,
        pieces: vec![SpritePiece {
            x: 0,
            y: 0,
            size: 0,
            tile: TileRef(0x0800),
            cull_width: 8,
            cull_height: 8,
        }],
    };
    let tiles = [0x12; 32];
    blit_frame(&mut image, &priority, &sprite, (-1, -1), &colors, &tiles, 0).unwrap();
    assert_eq!(pixel_at(&image, 0, 0), &[0, 0, 0, 255]);
    assert_eq!(pixel_at(&image, 1, 0), &[0, 255, 0, 255]);
    assert_eq!(pixel_at(&image, 7, 0), &[0, 0, 0, 255]);

    sprite.pieces[0].tile = TileRef(0x9800);
    blit_frame(&mut image, &priority, &sprite, (-1, -1), &colors, &tiles, 0).unwrap();
    assert_eq!(pixel_at(&image, 0, 0), &[255, 0, 0, 255]);
    assert!(
        blit_frame(&mut image, &priority, &sprite, (0, 0), &colors, &tiles, 1)
            .unwrap_err()
            .to_string()
            .contains("cinematic sprite tile range")
    );
}

#[test]
fn logo_sweep_and_title_cursor_are_visible_in_native_raster() {
    let mut assets = crate::test_fixtures::assets();
    let screens = &mut assets.screens;
    let mut boot = BootLogo::new(screens);
    let opening = logo(screens, &boot).unwrap();
    let changed = (0..22).any(|_| {
        for _ in 0..3 {
            boot.step(screens);
        }
        logo(screens, &boot).unwrap() != opening
    });
    assert!(changed, "the test logo never showed its palette sweep");

    let mut state = Title::new(screens, true, Preferences::default(), 0);
    let blank = Raster::new(320, 224);
    assert_eq!(title(screens, &state).unwrap(), blank);
    for _ in 0..2_000 {
        if state.phase == Phase::Choreography {
            break;
        }
        assert!(state.step(screens, 0).is_none());
    }
    assert_eq!(state.phase, Phase::Choreography);
    assert!(state.scene_sprite.is_some());
    assert_ne!(title(screens, &state).unwrap(), blank);
    let (scene, position) = state.scene_sprite.unwrap();
    let frame = &mut screens.title.scenes[scene].frames[position.frame];
    let valid = std::mem::replace(&mut frame.pieces[0].tile, TileRef(713));
    assert!(title(screens, &state)
        .unwrap_err()
        .to_string()
        .contains("cinematic sprite tile range"));
    screens.title.scenes[scene].frames[position.frame].pieces[0].tile = valid;
    assert!(state.step(screens, 64).is_none());
    for _ in 0..400 {
        if state.phase == Phase::Menu {
            break;
        }
        assert!(state.step(screens, 0).is_none());
    }
    assert_eq!(state.phase, Phase::Menu);
    state.step(screens, 0);
    assert!(state.cursor_visible);
    let selected = title(screens, &state).unwrap();
    let valid = std::mem::replace(&mut screens.title.cursor.pieces[0].tile, TileRef(713));
    assert!(title(screens, &state)
        .unwrap_err()
        .to_string()
        .contains("cinematic sprite tile range"));
    screens.title.cursor.pieces[0].tile = valid;
    state.cursor_visible = false;
    assert_ne!(title(screens, &state).unwrap(), selected);
}

#[test]
fn tutorial_composites_shared_plane_tiles_and_clipped_overlapping_sprites() {
    let assets = crate::test_fixtures::tutorial_compositor_assets();
    let mut player = Player::new(&assets, true, [0; 64]).unwrap();
    for _ in 0..24 {
        player.step(Some(0)).unwrap();
        if !player.overlays().is_empty() {
            break;
        }
    }
    player.publish_pending_palette();
    let pieces = tutorial_pieces(&assets, &player).unwrap();
    assert_eq!(
        pieces
            .iter()
            .filter(|p| p.bank == TutorialBank::Cursor)
            .count(),
        3
    );
    let image = tutorial(&assets, &player).unwrap();
    assert_eq!(pixel_at(&image, 0, 0), &[255, 255, 0, 255]);
    assert_eq!(pixel_at(&image, 9, 0), &[0, 255, 0, 255]);
    assert_eq!(pixel_at(&image, 10, 0), &[0, 0, 255, 255]);
    assert_eq!(pixel_at(&image, 13, 0), &[0, 0, 0, 255]);
}

#[test]
fn tutorial_renders_cursor_and_caption_overlays() {
    let assets = crate::test_fixtures::assets();
    let assets = &assets.tutorial;
    let mut player = Player::new(assets, true, [0; 64]).unwrap();
    let mut cursor = false;
    let mut caption = false;

    let mut remaining = 40_000;
    while remaining != 0 && !(cursor && caption) && player.step(Some(0)).unwrap() != Wait::Complete
    {
        remaining -= 1;
        let need_frame = player.overlays().iter().any(|overlay| match overlay {
            Overlay::Cursor(_) => !cursor,
            Overlay::Caption(_) => !caption,
        });
        if !need_frame {
            continue;
        }
        let pieces = tutorial_pieces(assets, &player).unwrap();
        cursor |= pieces
            .iter()
            .any(|piece| piece.bank == TutorialBank::Cursor);
        caption |= pieces
            .iter()
            .any(|piece| matches!(piece.bank, TutorialBank::Caption(_)));
        let image = tutorial(assets, &player).unwrap();
        assert_eq!((image.width, image.height), (320, 224));
    }
    assert!(
        cursor && caption,
        "both kinds of tutorial overlays should become visible" // coverage-exclude: The message is evaluated only if the overlay test fails.
    );
}
