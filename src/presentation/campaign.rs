//! Render the result banner and statistics using the 64-column maps
//! and indexed 8×8 tiles loaded from the local asset pack.
use super::{bad, sample, top, Raster};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{color_rgb, TileRef},
    campaign::{
        BannerState, BannerTransition, CampaignEnding, ResultPhase, StatisticsScreen, MAP_HEIGHT,
        MAP_WIDTH,
    },
};

/// Obtain the result pixel for the campaign.
///
/// - `tiles` The tiles used by this operation.
/// - `font` The font used by this operation.
/// - `word` The encoded 16-bit word.
/// - `x` The horizontal coordinate.
/// - `y` The vertical coordinate.
///
/// Returns the result pixel if available, or an error if the operation fails.
fn result_pixel(
    tiles: &[u8],
    font: &[u8],
    word: u16,
    x: usize,
    y: usize,
) -> Result<Option<(bool, usize)>> {
    let tile = TileRef(word);
    if (0x500..0x580).contains(&tile.id()) {
        sample(font, TileRef(word - 0x500), x, y)
    } else {
        sample(tiles, tile, x, y)
    }
}

/// Obtain the statistics for the campaign.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `screen` The screen used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn statistics(assets: &GameAssets, screen: &StatisticsScreen) -> Result<Raster> {
    statistics_with_palette(assets, screen, &assets.campaign.statistics_palette)
}

/// Obtain the statistics with palette for the campaign.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `screen` The screen used by this operation.
/// - `colors` The colors used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
fn statistics_with_palette(
    assets: &GameAssets,
    screen: &StatisticsScreen,
    colors: &super::palette::Palette,
) -> Result<Raster> {
    statistics_planes(
        assets,
        colors,
        &screen.background,
        &screen.foreground,
        &screen.window,
        screen.scroll_y,
    )
}

/// Reveal the campaign statistics window, then animate each comparison at 50 Hz.
/// - `assets` Campaign graphics and labels.
/// - `view` Filtered observation containing match totals.
/// - `elapsed` Presentation ticks since match completion.
/// Returns the composed report or an error for missing results or invalid graphics.
pub fn match_statistics(
    assets: &GameAssets,
    view: &crate::network::PlayerWorldView,
    elapsed: u32,
) -> Result<Raster> {
    /// Vertical scroll samples used to reveal the report.
    static REVEAL: std::sync::LazyLock<Vec<u16>> =
        std::sync::LazyLock::new(crate::campaign::scroll_samples);
    let ticks = elapsed.saturating_sub(REVEAL.len() as u32);
    let map = crate::campaign::match_window(&assets.campaign, view, ticks)
        .ok_or_else(|| bad("match still in progress"))?;
    let mut colors = assets.campaign.statistics_palette;
    // Keep the red and blue ramp tiles, and tint the third ramp green for Ordos.
    colors[45] = 0x06ea;
    colors[46] = 0x02a2;
    let blank = [0; MAP_WIDTH * MAP_HEIGHT];
    let scroll = REVEAL.get(elapsed as usize).copied();
    statistics_planes(
        assets,
        &colors,
        &assets.campaign.statistics_backgrounds[view.house() as usize],
        if scroll.is_some() { &blank } else { &map },
        &map,
        scroll.unwrap_or(0),
    )
}

/// Composite campaign and network reports with the same indexed tile renderer.
/// - `assets` Tiles and menu font.
/// - `colors` Palette for the composed image.
/// - `background_map` Tile map behind the report.
/// - `foreground` Scrolling front plane.
/// - `window` Report tiles revealed below the front plane.
/// - `scroll_y` Vertical foreground offset in pixels.
/// Returns the rendered statistics image or a graphics error.
fn statistics_planes(
    assets: &GameAssets,
    colors: &super::palette::Palette,
    background_map: &[u16],
    foreground: &[u16],
    window: &[u16],
    scroll_y: u16,
) -> Result<Raster> {
    let a = &assets.campaign;
    let font = &assets.screens.menu.settings_font;
    let tiles = &a.statistics_tiles;
    let mut image = Raster::new(320, 224);
    if let Some(list) = image.record(colors) {
        for front in [false, true] {
            let scroll = if front { scroll_y as usize } else { 0 };
            for y in (-(scroll as i32 % 8)..224).step_by(8) {
                let fy = (y + scroll as i32) as usize;
                for x in 0..40 {
                    let i = fy / 8 % MAP_HEIGHT * MAP_WIDTH + x;
                    let word = if !front {
                        background_map[i]
                    } else if fy < 224 {
                        foreground[i]
                    } else {
                        window[i]
                    };
                    if front && word == 0 {
                        continue;
                    }
                    let at = (x as i32 * 8, y);
                    if (0x500..0x580).contains(&TileRef(word).id()) {
                        list.plane(at, TileRef(word - 0x500), font)?;
                    } else {
                        list.plane(at, TileRef(word), tiles)?;
                    }
                }
            }
        }
        return Ok(image);
    }
    for y in 0..224usize {
        let fy = y + usize::from(scroll_y);
        for x in 0..320usize {
            let index = (fy / 8) % MAP_HEIGHT * MAP_WIDTH + x / 8;
            let first = if fy < 224 {
                foreground[index]
            } else {
                window[index]
            };
            let second = background_map[y / 8 * MAP_WIDTH + x / 8];
            let foreground = if first == 0 {
                None
            } else {
                result_pixel(tiles, font, first, x % 8, fy % 8)?
            };
            let background = result_pixel(tiles, font, second, x % 8, y % 8)?;
            image.put(x, y, color_rgb(colors[top(foreground, background)]));
        }
    }
    Ok(image)
}

/// Obtain the banner for the campaign.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `won` Whether won applies to this operation.
/// - `state` The state used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn banner(assets: &GameAssets, won: bool, state: BannerState) -> Result<Raster> {
    let art = &assets.campaign.banners[usize::from(won)];
    let mut palette = art.background_palette(&assets.screens)?;
    if state.frame != 0 {
        palette[48..].copy_from_slice(&art.sprite_palette);
    }
    banner_with_palette(assets, won, state, &palette)
}

/// Obtain the banner with palette for the campaign.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `won` Whether won applies to this operation.
/// - `state` The state used by this operation.
/// - `palette` The color palette used for selection or rendering.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
fn banner_with_palette(
    assets: &GameAssets,
    won: bool,
    state: BannerState,
    palette: &super::palette::Palette,
) -> Result<Raster> {
    let a = &assets.campaign.banners[usize::from(won)];
    let selector = assets.screens.screens[usize::from(a.screen_selector)];
    let tiles = &assets.screens.tiles[&selector.tile_bank].bytes;
    let map = &a.maps[usize::from(state.background)];
    let mut image = Raster::new(320, 224);
    if let Some(list) = image.record(palette) {
        for y in 0..28 {
            for x in 0..40 {
                list.plane(
                    (x as i32 * 8, y as i32 * 8),
                    TileRef(map[y * MAP_WIDTH + x]),
                    tiles,
                )?;
            }
        }
        for p in a.frame.pieces.iter().rev() {
            list.piece(*p, (128 + p.x as i32, state.y as i32 + p.y as i32), |id| {
                super::retained::Picture::source(&a.sprite_tiles, id.checked_sub(1408)?).ok()
            });
        }
        return Ok(image);
    }
    let mut priority = vec![false; 320 * 224];
    for y in 0..224usize {
        for x in 0..320usize {
            let pixel = sample(tiles, TileRef(map[y / 8 * MAP_WIDTH + x / 8]), x % 8, y % 8)?;
            priority[y * 320 + x] = pixel.is_some_and(|(p, _)| p);
            image.put(x, y, color_rgb(palette[pixel.map_or(0, |(_, c)| c)]));
        }
    }
    // Source absolute screen descriptor (128, Y), not map coordinates.
    // Piece tiles are column-major; preserve the stock flips and palette.
    for p in a.frame.pieces.iter().rev() {
        let w = p.columns() * 8;
        let h = p.rows() * 8;
        for y in 0..h {
            for x in 0..w {
                let dx = 128 + i32::from(p.x) + x as i32;
                let dy = i32::from(state.y) + i32::from(p.y) + y as i32;
                if !(0..320).contains(&dx) || !(0..224).contains(&dy) {
                    continue;
                }
                let sx = if p.tile.flip_x() { w - 1 - x } else { x };
                let sy = if p.tile.flip_y() { h - 1 - y } else { y };
                let id = p.tile.id() - 1408 + (sx / 8 * p.rows() + sy / 8) as u16;
                let word = (p.tile.0 & 0xe000) | id;
                if let Some((high, c)) = sample(&a.sprite_tiles, TileRef(word), sx % 8, sy % 8)? {
                    if high || !priority[dy as usize * 320 + dx as usize] {
                        image.put(dx as usize, dy as usize, color_rgb(palette[c]));
                    }
                }
            }
        }
    }
    Ok(image)
}

/// Obtain the result for the campaign.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `ending` The ending used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn result(assets: &GameAssets, ending: &CampaignEnding) -> Result<Raster> {
    match &ending.phase {
        ResultPhase::Ceremony(_) => Err(bad("ceremony needs the live battlefield")),
        ResultPhase::Banner(b) => match ending.banner_transition() {
            Some(
                BannerTransition::BattlefieldFade { .. }
                | BannerTransition::Blanking { .. }
                | BannerTransition::Loading(_),
            ) => Ok(Raster::new(320, 224)),
            Some(BannerTransition::BannerFade { displayed, .. }) => {
                banner_with_palette(assets, ending.report.won, *b, displayed)
            }
            Some(BannerTransition::Reveal(_)) | None => banner(assets, ending.report.won, *b),
        },
        ResultPhase::Message(message) => super::briefing::briefing(assets, &message.view),
        ResultPhase::Statistics(s) => statistics_with_palette(
            assets,
            s,
            ending
                .statistics_palette()
                .unwrap_or(&assets.campaign.statistics_palette),
        ),
        ResultPhase::Returned(_) => Err(bad("result already acknowledged")),
    }
}

/// Selector-eight scene on a stationary background, with the original
/// 32-row rolling foreground credit plane and a shared live palette.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `state` The state used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn finale(assets: &GameAssets, state: &crate::campaign::finale::Finale) -> Result<Raster> {
    let mut image = Raster::new(320, 224);
    if !state.scene_visible {
        return Ok(image);
    }
    let selector = &assets.screens.screens[8];
    let tiles = &assets.screens.tiles[&selector.tile_bank].bytes;
    let map = &assets.screens.maps[&8].words;
    let font = &assets.screens.title.font;
    let colors = state.display_palette();
    if let Some(list) = image.record(colors) {
        for y in 0..28 {
            for x in 0..40 {
                list.plane(
                    (x as i32 * 8, y as i32 * 8),
                    TileRef(map[y * MAP_WIDTH + x]),
                    tiles,
                )?;
            }
        }
        if let Some(c) = &state.credits {
            for y in (-(c.scroll as i32 % 8)..224).step_by(8) {
                let row = (y + c.scroll as i32).rem_euclid(256) as usize / 8;
                for x in 0..40 {
                    let word = c.rows[row][x];
                    if word != 0 {
                        list.plane((x as i32 * 8, y), TileRef(word - 0x480), font)?;
                    }
                }
            }
        }
        return Ok(image);
    }
    for y in 0..224usize {
        let fy = state
            .credits
            .as_ref()
            .map_or(y, |c| (y + usize::from(c.scroll)) % 256);
        for x in 0..320usize {
            let background = sample(tiles, TileRef(map[y / 8 * MAP_WIDTH + x / 8]), x % 8, y % 8)?;
            let foreground = match &state.credits {
                Some(c) => {
                    let word = c.rows[fy / 8][x / 8];
                    if word == 0 {
                        None
                    } else {
                        sample(font, TileRef(word - 0x480), x % 8, fy % 8)?
                    }
                }
                None => None,
            };
            image.put(x, y, color_rgb(colors[top(foreground, background)]));
        }
    }
    Ok(image)
}
