use super::*;
use crate::{
    mission::House,
    pause::Confirmation,
    screens::MenuAssets,
    test_fixtures,
    world::{scripts::GameRandom, World},
};

#[test]
fn password_back_cursor_uses_the_keyboard_cursor_pulse() {
    let mut settings = [0; 64];
    settings[24] = 0xeee;
    let mut password = [0; 64];
    password[8] = 0xaaa;
    assert_eq!(password_back_palette(&settings, &password)[24], 0);
    password[49] = 0x666;
    let dim = password_back_palette(&settings, &password);
    assert_eq!(dim[24], 0x666);
    assert_eq!(dim[8], password[8]);
    password[49] = 0xeee;
    assert_eq!(password_back_palette(&settings, &password)[24], 0xeee);
}

#[test]
fn settings_backdrop_replaces_only_the_baked_glyph_and_its_shadow() {
    let mut assets = test_fixtures::assets();
    let screen = &assets.screens.screens[14];
    let tile_bank = screen.tile_bank;
    let map_bank = screen.map.unwrap().0;
    let tiles = &mut assets.screens.tiles.get_mut(&tile_bank).unwrap().bytes;
    let picture_tile = tiles.len() / 32;
    tiles.extend([0x22; 32]);
    let letter_tile = tiles.len() / 32;
    let mut letter = [0x22; 32];
    letter[8] = (LABEL_INK << 4) | LABEL_SHADOW;
    letter[10] = (LABEL_SHADOW << 4) | 2; // The same shadow color, used for scenery.
    tiles.extend(letter);
    let hint_tile = tiles.len() / 32;
    letter[8] = (HINT_INK << 4) | LABEL_SHADOW;
    tiles.extend(letter);
    let mut glyph = [0; 32];
    glyph[8] = (LABEL_INK << 4) | FONT_SHADOW;
    assets.screens.menu.settings_font[32..64].copy_from_slice(&glyph);
    let map = &mut assets.screens.maps.get_mut(&map_bank).unwrap().words;
    map.fill(picture_tile as u16);
    map[5 * 64 + 4] = letter_tile as u16;
    map[2 * 64 + 4] = letter_tile as u16;
    map[24 * 64 + 4] = hint_tile as u16;

    let colors = test_fixtures::palette();
    let image = background(&assets, 14, &colors, false).unwrap();
    let picture = image.picture.unwrap();
    for (x, y) in [(32, 42), (33, 42), (32, 194)] {
        assert!(picture.patches.contains(&(x, y, color_rgb(colors[2]))));
    }
    assert!(!picture
        .patches
        .iter()
        .any(|&(x, y, _)| (x, y) == (32, 18) || (x, y) == (36, 42)));
    let replaced = background(&assets, 14, &colors, true)
        .unwrap()
        .picture
        .unwrap();
    assert!(replaced.patches.contains(&(32, 18, color_rgb(colors[2]))));
}

#[test]
fn pause_reports_preview_text_errors_and_each_invalid_overlay() {
    let mut assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([53, 111, 223]), 0, u64::MAX);
    let mut menu = PauseMenu::open(&assets, &mut sim, 0).unwrap();
    let font = &mut assets.screens.menu.settings_font;
    font.truncate(127 * 32);
    for effects in [false, true] {
        let preview = if effects {
            &mut assets.audio.maps.effect_previews[menu.effect_index]
        } else {
            &mut assets.audio.maps.music_previews[menu.music_index]
        };
        let valid = std::mem::replace(&mut preview.label, "\u{7f}".into());
        assert!(dynamic_tiles(&assets, &menu, &sim)
            .unwrap_err()
            .to_string()
            .contains("menu font glyph"));
        let preview = if effects {
            &mut assets.audio.maps.effect_previews[menu.effect_index]
        } else {
            &mut assets.audio.maps.music_previews[menu.music_index]
        };
        preview.label = valid;
    }

    let map = assets.screens.screens[14].map.take();
    assert!(pause(&assets, &menu, &sim)
        .unwrap_err()
        .to_string()
        .contains("menu map"));
    assets.screens.screens[14].map = map;

    type Overlay = fn(&mut MenuAssets) -> &mut SpriteFrame;
    let confirmation = Screen::Confirmation(Confirmation::Restart);
    let overlays: [(Screen, Overlay); 5] = [
        (Screen::Options, |art| &mut art.settings_cursor),
        (confirmation, |art| &mut art.confirmation_frame),
        (confirmation, |art| &mut art.password_cursor),
        (Screen::Password, |art| &mut art.password_frame),
        (Screen::Password, |art| &mut art.password_small_cursor),
    ];
    for (screen, overlay) in overlays {
        menu.screen = screen;
        assert!(pause(&assets, &menu, &sim).is_ok());
        let frame = overlay(&mut assets.screens.menu);
        let valid = std::mem::replace(&mut frame.pieces[0].tile, TileRef(379));
        assert!(pause(&assets, &menu, &sim)
            .unwrap_err()
            .to_string()
            .contains("menu sprite references unknown tile"));
        overlay(&mut assets.screens.menu).pieces[0].tile = valid;
    }
}

#[test]
fn house_chooser_draws_its_outgoing_fade_and_reports_bad_cursor_art() {
    let mut assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([157, 93, 61]), 0, u64::MAX);
    let mut chooser = HouseChooser::new(0);
    let outgoing = house_choice(&assets, &chooser).unwrap();
    let palette = *house_choice_palette(&assets).unwrap();
    let fading = HouseChooser::begin(0, Some((outgoing.clone(), palette)));
    assert!(house_choice(&assets, &fading).unwrap() == outgoing);

    assets.screens.screens[0].palette = PaletteSource::Caller;
    assert!(house_choice_palette(&assets)
        .unwrap_err()
        .to_string()
        .contains("house palette"));
    assets.screens.screens[0].palette = PaletteSource::Fixed(0);
    assert_eq!(chooser.step(&assets, &mut sim, 0), None);
    assert!(house_choice(&assets, &chooser).unwrap() != outgoing);
    let frame = assets.battlefield.sprites.slots[27].frame.as_mut().unwrap();
    frame.pieces[0].tile = TileRef(379);
    assert!(house_choice(&assets, &chooser)
        .unwrap_err()
        .to_string()
        .contains("menu sprite references unknown tile"));
}

#[test]
fn pause_glyphs_keep_startup_labels_and_password_version_cursor_independent() {
    let assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([53, 111, 223]), 0, u64::MAX);
    let mut menu = PauseMenu::open_startup(&assets, &mut sim, 0);
    let art = &assets.screens.menu;
    let slot = |i: usize| i * 32..(i + 1) * 32;
    let glyph = |key| &art.settings_font[slot(usize::from(key))];
    let startup = dynamic_tiles(&assets, &menu, &sim).unwrap();
    assert_eq!(&startup[slot(39)], &[0; 32]);
    assert_eq!(&startup[slot(54)], &[0; 32]);
    menu.startup = false;
    menu.screen = Screen::Confirmation(Confirmation::Restart);
    let confirmation = dynamic_tiles(&assets, &menu, &sim).unwrap();
    assert_eq!(
        &confirmation[slot(39)],
        glyph(art.settings_labels[6].as_bytes()[0])
    );
    assert_eq!(
        &confirmation[slot(54)],
        glyph(art.settings_labels[7].as_bytes()[0])
    );
    assert_eq!(&confirmation[slot(73)], &art.confirmation_tiles[slot(2)]);

    menu.screen = Screen::Password;
    menu.password.buffer = *b"PRACTICEQZ";
    menu.password.version_visible = true;
    menu.password.cursor = 4;
    let shifted = dynamic_tiles(&assets, &menu, &sim).unwrap();
    assert_eq!(&shifted[slot(0)], glyph(art.version_label.as_bytes()[0]));
    assert_eq!(&shifted[slot(10)], glyph(b' '));
    menu.password.cursor = 10;
    let end = dynamic_tiles(&assets, &menu, &sim).unwrap();
    assert_eq!(&end[slot(10)], glyph(b'_'));
    menu.password.version_visible = false;
    let entered = dynamic_tiles(&assets, &menu, &sim).unwrap();
    assert_eq!(&entered[slot(0)], glyph(b'P'));
    assert_eq!(&entered[slot(9)], glyph(b'Z'));
}

#[test]
fn pause_art_reports_missing_glyph_slots_and_rejects_unknown_sprite_tiles() {
    let mut tiles = [0; 32];
    let font = vec![0x31; 128 * 32];
    assert!(write_text(&mut tiles, &font, 1, b"Q")
        .unwrap_err()
        .to_string()
        .contains("menu glyph slot"));
    let mut frame = test_fixtures::sprite_frame(379);
    let palette = test_fixtures::palette();
    let mut display = Raster::new(320, 224);
    assert!(
        sprite(&mut display, &frame, (0, 0), &palette, &tiles, &[], 1980)
            .unwrap_err()
            .to_string()
            .contains("unknown tile")
    );
    assert!(sprite(
        &mut display,
        &frame,
        (-80, -40),
        &palette,
        &tiles,
        &[],
        1980
    )
    .is_ok());

    frame.pieces[0].tile = TileRef(0x400 | 0x1800);
    let mut graphic = [0; 32];
    graphic[31] = 0xa4;
    sprite(&mut display, &frame, (0, 0), &palette, &graphic, &[], 1980).unwrap();
    let x = usize::try_from(frame.pieces[0].x).unwrap();
    let y = usize::try_from(frame.pieces[0].y).unwrap();
    let picture = display.picture.unwrap();
    let stamp = picture
        .sprites
        .iter()
        .find(|p| p.at == (x as i32, y as i32))
        .unwrap();
    assert!(stamp.tile.flip_x() && stamp.tile.flip_y());
    assert_eq!(stamp.pixels, graphic);
}
