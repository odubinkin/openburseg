//! Source-sized settings, confirmation, password and house selection screens.
//! Dynamic glyph slots and sprite pieces are composed from named exported art.
use super::{bad, sample, Raster};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{color_rgb, sprites::SpriteFrame, TileRef},
    pause::{HouseChooser, PauseMenu, Screen},
    screens::PaletteSource,
    world::scheduler::MissionSimulation,
};

/// Write the text.
///
/// - `tiles` The tiles to update.
/// - `font` The font used by this operation.
/// - `first` The first item in the operation.
/// - `text` The text used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn write_text(tiles: &mut [u8], font: &[u8], first: usize, text: &[u8]) -> Result<()> {
    for (i, &c) in text.iter().take_while(|&&c| c != 0).enumerate() {
        let source = usize::from(c & 0x7f) * 32;
        let destination = (first + i) * 32;
        let glyph = font
            .get(source..source + 32)
            .ok_or_else(|| bad("menu font glyph"))?;
        tiles
            .get_mut(destination..destination + 32)
            .ok_or_else(|| bad("menu glyph slot"))?
            .copy_from_slice(glyph);
    }
    Ok(())
}

/// The source's 144 local glyph tiles, independent of device memory.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `menu` The menu used by this operation.
/// - `simulation` The simulation used by this operation.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
pub fn dynamic_tiles(
    assets: &GameAssets,
    menu: &PauseMenu,
    simulation: &MissionSimulation,
) -> Result<Vec<u8>> {
    let art = &assets.screens.menu;
    let mut tiles = vec![0; 144 * 32];
    let font = &art.settings_font;
    if menu.screen == Screen::Password {
        let password = &menu.password;
        let cursor = usize::from(password.cursor);
        let text = if password.version_visible {
            art.version_label.as_bytes()
        } else {
            &password.buffer
        };
        write_text(&mut tiles, font, 0, text)?;
        // The label replaces the text but leaves the last slot as the
        // preceding edit set it: cursor at the end, or an erased cursor.
        if cursor < password.buffer.len() && password.buffer[password.buffer.len() - 1] != 0 {
            write_text(&mut tiles, font, password.buffer.len(), b" ")?;
        }
        if !password.version_visible || cursor == password.buffer.len() {
            write_text(&mut tiles, font, cursor, b"_")?;
        }
        return Ok(tiles);
    }
    let preferences = simulation.sound_preferences();
    for (index, enabled) in [
        preferences.music,
        preferences.effects,
        simulation.world().radar_enabled,
    ]
    .into_iter()
    .enumerate()
    {
        write_text(
            &mut tiles,
            font,
            index * 3,
            art.settings_labels[index * 2 + usize::from(!enabled)].as_bytes(),
        )?;
    }
    write_text(
        &mut tiles,
        font,
        9,
        assets.audio.maps.music_previews[menu.music_index]
            .label
            .as_bytes(),
    )?;
    write_text(
        &mut tiles,
        font,
        24,
        assets.audio.maps.effect_previews[menu.effect_index]
            .label
            .as_bytes(),
    )?;
    if !menu.startup {
        write_text(&mut tiles, font, 39, art.settings_labels[6].as_bytes())?;
        write_text(&mut tiles, font, 54, art.settings_labels[7].as_bytes())?;
    }
    if matches!(menu.screen, Screen::Confirmation(_)) {
        for (i, source) in [0, 2, 1, 1, 1, 1].into_iter().enumerate() {
            let target = (72 + i) * 32;
            tiles[target..target + 32]
                .copy_from_slice(&art.confirmation_tiles[source * 32..source * 32 + 32]);
        }
        for (slot, label) in [78, 91, 104].into_iter().zip(&art.confirmation_labels) {
            write_text(&mut tiles, &art.confirmation_font, slot, label.as_bytes())?;
        }
    }
    Ok(tiles)
}

/// Obtain the background for the pause.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `selector` The selector used by this operation.
/// - `colors` The colors used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
fn background(assets: &GameAssets, selector: usize, colors: &[u16]) -> Result<Raster> {
    let screen = &assets.screens.screens[selector];
    let tiles = &assets.screens.tiles[&screen.tile_bank].bytes;
    let map = &assets.screens.maps[&screen.map.ok_or_else(|| bad("menu map"))?.0].words;
    let mut image = Raster::new(320, 224);
    for y in 0..224 {
        for x in 0..320 {
            let tile = TileRef(map[y / 8 * 64 + x / 8]);
            let index = sample(tiles, tile, x % 8, y % 8)?.map_or(0, |(_, index)| index);
            image.put(x, y, color_rgb(colors[index]));
        }
    }
    Ok(image)
}

/// Obtain the sprite for the pause.
///
/// - `image` The image to update.
/// - `frame` The frame to render, decode, or advance.
/// - `origin` The origin relative to which coordinates are interpreted.
/// - `colors` The colors used by this operation.
/// - `glyphs` The glyphs used by this operation.
/// - `cursor` The current pointer position or cursor state.
/// - `cursor_first` The cursor first used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn sprite(
    image: &mut Raster,
    frame: &SpriteFrame,
    origin: (i16, i16),
    colors: &[u16],
    glyphs: &[u8],
    cursor: &[u8],
    cursor_first: u16,
) -> Result<()> {
    for piece in frame.pieces.iter().rev() {
        let width = piece.columns() * 8;
        let height = piece.rows() * 8;
        for y in 0..height {
            for x in 0..width {
                let px = i32::from(origin.0) + i32::from(piece.x) + x as i32;
                let py = i32::from(origin.1) + i32::from(piece.y) + y as i32;
                if !(0..320).contains(&px) || !(0..224).contains(&py) {
                    continue;
                }
                let sx = if piece.tile.flip_x() {
                    width - 1 - x
                } else {
                    x
                };
                let sy = if piece.tile.flip_y() {
                    height - 1 - y
                } else {
                    y
                };
                let id = piece.tile.id() + (sx / 8 * piece.rows() + sy / 8) as u16;
                let (bank, local) = if (0x400..0x490).contains(&id) {
                    (glyphs, id - 0x400)
                } else if id >= cursor_first {
                    (cursor, id - cursor_first)
                } else {
                    return Err(bad("menu sprite references unknown tile"));
                };
                let tile = TileRef((piece.tile.0 & 0xe000) | local);
                if let Some((_, index)) = sample(bank, tile, sx % 8, sy % 8)? {
                    image.put(px as usize, py as usize, color_rgb(colors[index]));
                }
            }
        }
    }
    Ok(())
}

/// Obtain the pause for the pause.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `menu` The menu used by this operation.
/// - `simulation` The simulation used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn pause(
    assets: &GameAssets,
    menu: &PauseMenu,
    simulation: &MissionSimulation,
) -> Result<Raster> {
    let art = &assets.screens.menu;
    let glyphs = dynamic_tiles(assets, menu, simulation)?;
    let slots = &assets.battlefield.sprites.slots;
    let small = slots[8]
        .graphic
        .as_ref()
        .ok_or_else(|| bad("settings cursor"))?;
    let large = slots[27]
        .graphic
        .as_ref()
        .ok_or_else(|| bad("password cursor"))?;
    let colors = &menu.colors;
    let mut image = background(
        assets,
        if menu.screen == Screen::Password {
            10
        } else {
            14
        },
        colors,
    )?;
    match menu.screen {
        Screen::Password => {
            sprite(
                &mut image,
                &art.password_frame,
                (0, 0),
                colors,
                &glyphs,
                &large.bytes,
                1980,
            )?;
            let cursor = if menu.password.submit_selected() {
                &art.password_cursor
            } else {
                &art.password_small_cursor
            };
            let origin = (
                84 + i16::from(menu.password.column) * 16,
                52 + i16::from(menu.password.row) * 16,
            );
            sprite(
                &mut image,
                cursor,
                origin,
                colors,
                &glyphs,
                &large.bytes,
                1980,
            )?;
        }
        Screen::Options | Screen::Confirmation(_) => {
            // The original backdrop includes fixed text. Cover the list area
            // before composing the active page from the loaded font.
            for y in 30..200 {
                for x in 8..312 {
                    image.put(x, y, color_rgb(colors[0]));
                }
            }
            use crate::pause::Item::*;
            let preferences = simulation.sound_preferences();
            let mode = match preferences.mode {
                crate::audio::dispatch::SoundMode::Clear => "CLEAR",
                crate::audio::dispatch::SoundMode::Balanced => "BALANCED",
                crate::audio::dispatch::SoundMode::Warm => "WARM",
            };
            let mut draw = |left: usize, top: usize, text: &str, palette| -> Result<()> {
                for (i, ch) in text.bytes().take((320-left)/8).enumerate() {
                    let tile = TileRef(palette | u16::from(ch & 127));
                    for y in 0..8 {
                        for x in 0..8 {
                            if let Some((_, index)) = sample(&art.settings_font, tile, x, y)? {
                                image.put(left + i * 8 + x, top + y, color_rgb(colors[index]));
                            }
                        }
                    }
                }
                Ok(())
            };
            let toggle = |on| if on { "ON" } else { "OFF" };
            for (i, item) in menu.items().iter().enumerate() {
                let entry;
                let (label, value) = match item {
                    Slot => {
                        let offset = menu.load_page.unwrap() * PauseMenu::PAGE_SIZE;
                        entry = menu.saves[offset + i].label();
                        (entry.as_str(), "")
                    }
                    NextPage => ("NEXT PAGE", ""),
                    PreviousPage => ("PREVIOUS PAGE", ""),
                    Sound => ("SOUND", ""),
                    Radar => ("RADAR", toggle(simulation.world().radar_enabled)),
                    Save => ("SAVE GAME", ""),
                    Exit => ("EXIT GAME", ""),
                    Load => ("LOAD GAME", ""),
                    Password => ("PASSWORD", ""),
                    Restart => ("RESTART MISSION", ""),
                    House => ("CHOOSE HOUSE", ""),
                    Music => ("MUSIC", toggle(preferences.music)),
                    Effects => ("SOUND EFFECTS", toggle(preferences.effects)),
                    MusicTest => ("MUSIC TEST", assets.audio.maps.music_previews[menu.music_index].label.as_str()),
                    EffectTest => ("EFFECT TEST", assets.audio.maps.effect_previews[menu.effect_index].label.as_str()),
                    Mix => ("SOUND MIX", mode),
                    Back => ("BACK", ""),
                };
                let y = PauseMenu::option_rows(assets)[i] as usize + 4;
                draw(32, y, label, 0x6000)?;
                draw(176, y, value, 0x4000)?;
            }
            if let Some(message) = menu.message {
                draw(32, 184, message, 0x4000)?;
            } else if let Some(page) = menu.load_page {
                let footer = format!("LOAD GAME   {}/{}   UTC", page + 1, menu.pages());
                draw(32, 184, &footer, 0x4000)?;
            }
            if matches!(menu.screen, Screen::Confirmation(_)) {
                if !menu.closing() {
                    sprite(
                        &mut image,
                        &art.confirmation_frame,
                        (100, 112),
                        colors,
                        &glyphs,
                        &large.bytes,
                        1980,
                    )?;
                    sprite(
                        &mut image,
                        &art.password_cursor,
                        (menu.confirmation_x, 131),
                        colors,
                        &glyphs,
                        &large.bytes,
                        1980,
                    )?;
                }
            } else {
                sprite(
                    &mut image,
                    &art.settings_cursor,
                    (12, menu.cursor_y),
                    colors,
                    &glyphs,
                    &small.bytes,
                    1980,
                )?;
            }
        }
    }
    Ok(image)
}

/// Obtain the house choice palette for the pause.
///
/// - `assets` The loaded game assets and tables used for this operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub(crate) fn house_choice_palette(assets: &GameAssets) -> Result<&[u16; 64]> {
    let PaletteSource::Fixed(palette) = assets.screens.screens[0].palette else {
        return Err(bad("house palette"));
    };
    assets.screens.palettes[&palette].as_slice().try_into().map_err(|_| bad("house colors"))
}

/// Obtain the house choice for the pause.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `chooser` The chooser used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn house_choice(assets: &GameAssets, chooser: &HouseChooser) -> Result<Raster> {
    use crate::pause::HouseChooserEntry;
    match &chooser.entry {
        Some(HouseChooserEntry::Fading(fade)) => return Ok(fade.raster()),
        Some(HouseChooserEntry::Reveal(_)) | None => {}
        _ => return Ok(Raster::new(320, 224)),
    }
    let colors = house_choice_palette(assets)?;
    let mut image = background(assets, 0, colors)?;
    if !chooser.cursor_visible() {
        // Selector zero clears the sprite publication after allocation.
        // The first chooser poll makes its resident cursor visible.
        return Ok(image);
    }
    let slot = &assets.battlefield.sprites.slots[27];
    let frame = slot
        .frame
        .as_ref()
        .ok_or_else(|| bad("house cursor frame"))?;
    let graphic = slot
        .graphic
        .as_ref()
        .ok_or_else(|| bad("house cursor art"))?;
    let cursor: Vec<u8> = graphic
        .bytes
        .iter()
        .map(|&b| if b == 0 { 0 } else { chooser.cursor_color() })
        .collect();
    sprite(
        &mut image,
        frame,
        (chooser.x, 136),
        colors,
        &[],
        &cursor,
        1980,
    )?;
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::House,
        pause::Confirmation,
        screens::MenuAssets,
        test_fixtures,
        world::{scripts::GameRandom, World},
    };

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
        let point = (y * 320 + x) * 4;
        assert_eq!(&display.rgba[point..point + 3], &color_rgb(palette[4]));
    }
}
