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
    let assets = crate::test_fixtures::assets();
    let screens = &assets.screens;
    let mut boot = BootLogo::new(screens);
    let opening = logo(screens, &boot).unwrap();
    let mut changed = false;
    for _ in 0..22 {
        for _ in 0..3 {
            boot.step(screens);
        }
        if logo(screens, &boot).unwrap() != opening {
            changed = true;
            break;
        }
    }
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
    state.cursor_visible = false;
    assert_ne!(title(screens, &state).unwrap(), selected);
}

#[test]
fn tutorial_renders_cursor_and_caption_overlays() {
    let assets = crate::test_fixtures::assets();
    let assets = &assets.tutorial;
    let mut player = Player::new(assets, true, [0; 64]).unwrap();
    let mut cursor = false;
    let mut caption = false;

    for _ in 0..40_000 {
        if player.step(Some(0)).unwrap() == Wait::Complete {
            break;
        }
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
        if cursor && caption {
            break;
        }
    }
    assert!(
        cursor && caption,
        "both kinds of tutorial overlays should become visible"
    );
}
