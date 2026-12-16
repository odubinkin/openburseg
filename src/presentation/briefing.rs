//! Compose the 320×224 Mentat briefing screen from the two territory banks,
//! sprite layout, portrait frames and bitmap font in the local asset pack.
use super::{bad, sample, top, Raster};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{color_rgb, TileRef},
    campaign::briefing::{BriefingFlow, Deployment, DeploymentPhase, MentatPiece, Phase, TextKind},
};

/// Obtain the piece for the briefing.
///
/// - `image` The image to update.
/// - `sprite` Sprite descriptor containing the graphics and placement.
/// - `tiles` The tiles used by this operation.
/// - `first` The first item in the operation.
/// - `colors` The colors used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn piece(
    image: &mut Raster,
    sprite: MentatPiece,
    tiles: &[u8],
    first: u16,
    colors: &[u16; 64],
) -> Result<()> {
    if let Some(list) = image.record(colors) {
        for x in 0..sprite.columns {
            for y in 0..sprite.rows {
                let sx = if sprite.tile.flip_x() {
                    sprite.columns - 1 - x
                } else {
                    x
                };
                let sy = if sprite.tile.flip_y() {
                    sprite.rows - 1 - y
                } else {
                    y
                };
                let id = sprite
                    .tile
                    .id()
                    .checked_sub(first)
                    .ok_or_else(|| bad("Mentat sprite range"))?
                    + u16::from(sx) * u16::from(sprite.rows)
                    + u16::from(sy);
                list.sprites.push(super::retained::Stamp {
                    at: (
                        sprite.x as i32 + x as i32 * 8,
                        sprite.y as i32 + y as i32 * 8,
                    ),
                    tile: TileRef(sprite.tile.0 | 0x8000),
                    pixels: *super::retained::Picture::source(tiles, id)?,
                });
            }
        }
        return Ok(());
    }
    let w = usize::from(sprite.columns) * 8;
    let h = usize::from(sprite.rows) * 8;
    for y in 0..h {
        for x in 0..w {
            let px = i32::from(sprite.x) + x as i32;
            let py = i32::from(sprite.y) + y as i32;
            if !(0..320).contains(&px) || !(0..224).contains(&py) {
                continue;
            }
            let sx = if sprite.tile.flip_x() { w - 1 - x } else { x };
            let sy = if sprite.tile.flip_y() { h - 1 - y } else { y };
            let id = sprite
                .tile
                .id()
                .checked_sub(first)
                .ok_or_else(|| bad("Mentat sprite range"))?
                + (sx / 8 * usize::from(sprite.rows) + sy / 8) as u16;
            let tile = TileRef((sprite.tile.0 & 0xe000) | id);
            if let Some((_, index)) = sample(tiles, tile, sx % 8, sy % 8)? {
                image.put(px as usize, py as usize, color_rgb(colors[index]));
            }
        }
    }
    Ok(())
}

/// Visible phrase glyphs at the source text position. CR returns to the
/// first column; the next phrase replaces this complete text region.
///
/// - `image` The image to update.
/// - `font` The font used by this operation.
/// - `text` The text used by this operation.
/// - `colors` The colors used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn phrase(image: &mut Raster, font: &[u8], text: &[u8], colors: &[u16; 64]) -> Result<()> {
    let (mut x, mut y) = (16usize, 16usize);
    for &c in text {
        if c == b'\r' {
            x = 16;
            y += 8;
            continue;
        }
        if let Some(list) = image.record(colors) {
            list.sprites.push(super::retained::Stamp {
                at: (x as i32, y as i32),
                tile: TileRef(0xc000),
                pixels: *super::retained::Picture::source(font, c.into())?,
            });
            x += 8;
            continue;
        }
        for dy in 0..8 {
            for dx in 0..8 {
                if x + dx < 320 && y + dy < 224 {
                    if let Some((_, index)) = sample(font, TileRef(0xc000 | u16::from(c)), dx, dy)?
                    {
                        image.put(x + dx, y + dy, color_rgb(colors[index]));
                    }
                }
            }
        }
        x += 8;
    }
    Ok(())
}

/// Obtain the territory pixel buffer for the briefing.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `state` The state used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
fn territory_raster(assets: &GameAssets, state: &Deployment) -> Result<Raster> {
    let art = &assets.campaign.briefing.territory;
    let colors = &state.colors;
    let mut image = Raster::new(320, 224);
    let mut map_coverage = vec![false; 320 * 224];
    let (origin, tiles, second) = if let Some(zoom) = &state.zoom {
        (
            [48 + state.scroll[0], 72 - state.scroll[1]],
            zoom.displayed_tiles(),
            None,
        )
    } else {
        (
            [48 - i16::from(state.dismissal_ticks), 48],
            state.banks.tiles[0].as_slice(),
            Some(state.banks.tiles[1].as_slice()),
        )
    };
    if let Some(list) = image.record(colors) {
        for y in 0..14 {
            for x in 0..33 {
                let at = (origin[0] as i32 + x * 8, origin[1] as i32 + y * 8);
                let id = (y * 33 + x) as u16;
                if let Some(other) = second {
                    list.plane(at, TileRef(0xa000 | id), other)?;
                }
                list.plane(at, TileRef(0x8000 | id), tiles)?;
            }
        }
    } else {
        for y in 0..224usize {
            for x in 0..320usize {
                let dx = x as i32 - i32::from(origin[0]);
                let dy = y as i32 - i32::from(origin[1]);
                let index = if (0..264).contains(&dx) && (0..112).contains(&dy) {
                    let (dx, dy) = (dx as usize, dy as usize);
                    let id = (dy / 8 * 33 + dx / 8) as u16;
                    let a = sample(tiles, TileRef(0x8000 | id), dx % 8, dy % 8)?;
                    let b = if let Some(tiles) = second {
                        sample(tiles, TileRef(0xa000 | id), dx % 8, dy % 8)?
                    } else {
                        None
                    };
                    top(a, b)
                } else {
                    0
                };
                map_coverage[y * 320 + x] = index != 0;
                image.put(x, y, color_rgb(colors[index]));
            }
        }
    }
    // Paint the moving low-priority pieces behind opaque map pixels.
    for moving in state.published.iter().flatten() {
        for p in art
            .region_pieces(
                moving.region,
                state.record.owners[usize::from(moving.region)],
            )
            .into_iter()
            .rev()
        {
            let sprite = MentatPiece {
                x: p.x,
                y: p.y + moving.offset_y(),
                columns: p.columns,
                rows: p.rows,
                tile: TileRef(u16::from(p.palette) << 13),
            };
            if let Some(list) = image.record(colors) {
                for x in 0..sprite.columns {
                    for y in 0..sprite.rows {
                        let id = u16::from(x) * u16::from(sprite.rows) + u16::from(y);
                        list.plane(
                            (
                                sprite.x as i32 + x as i32 * 8,
                                sprite.y as i32 + y as i32 * 8,
                            ),
                            TileRef(sprite.tile.0 | id),
                            p.tiles,
                        )?;
                    }
                }
                continue;
            }
            for y in 0..usize::from(sprite.rows) * 8 {
                for x in 0..usize::from(sprite.columns) * 8 {
                    let (px, py) = (
                        i32::from(sprite.x) + x as i32,
                        i32::from(sprite.y) + y as i32,
                    );
                    if !(0..320).contains(&px) || !(0..224).contains(&py) {
                        continue;
                    }
                    if map_coverage[py as usize * 320 + px as usize] {
                        continue;
                    }
                    let id = (x / 8 * usize::from(sprite.rows) + y / 8) as u16;
                    if let Some((_, index)) =
                        sample(p.tiles, TileRef(sprite.tile.0 | id), x % 8, y % 8)?
                    {
                        image.put(px as usize, py as usize, color_rgb(colors[index]));
                    }
                }
            }
        }
    }
    if state.indicator_visible {
        let indicator = MentatPiece {
            x: state.record.scroll[0],
            y: state.record.scroll[1],
            columns: 3,
            rows: 3,
            tile: TileRef(0xc700),
        };
        piece(
            &mut image,
            indicator,
            &art.indicators[usize::from(state.record.indicator)],
            1792,
            colors,
        )?;
    }
    Ok(image)
}

/// Obtain the briefing for the briefing.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `state` The state used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn briefing(assets: &GameAssets, state: &BriefingFlow) -> Result<Raster> {
    if let Some(closing) = state.closing_raster() {
        return Ok(closing);
    }
    let data = &assets.campaign.briefing;
    let art = data.house(state.house)?;
    let dismissal = state.deployment.as_ref().filter(|d| {
        matches!(
            d.phase,
            DeploymentPhase::Dismiss { .. } | DeploymentPhase::MapEntry
        )
    });
    if let Some(deployment) = &state.deployment {
        if dismissal.is_none() {
            return territory_raster(assets, deployment);
        }
    }
    let colors = dismissal.map_or(&state.colors, |d| &d.colors);
    let mut image = Raster::new(320, 224);
    let map_left = 48 - dismissal.map_or(0, |d| usize::from(d.dismissal_ticks));
    // Both map grids begin at (48,72), with the retained 24-pixel
    // vertical scroll. Each has 33 columns and fourteen rows.
    if let Some(list) = image.record(colors) {
        for y in 0..14 {
            for x in 0..33 {
                let at = (map_left as i32 + x * 8, 48 + y * 8);
                let id = (y * 33 + x) as u16;
                list.plane(at, TileRef(0xa000 | id), &state.banks.tiles[1])?;
                list.plane(at, TileRef(0x8000 | id), &state.banks.tiles[0])?;
            }
        }
    } else {
        for y in 0..224usize {
            for x in 0..320usize {
                let index = if (map_left..map_left + 264).contains(&x) && (48..160).contains(&y) {
                    let (dx, dy) = (x - map_left, y - 48);
                    let id = (dy / 8 * 33 + dx / 8) as u16;
                    let a = sample(&state.banks.tiles[0], TileRef(0x8000 | id), dx % 8, dy % 8)?;
                    let b = sample(&state.banks.tiles[1], TileRef(0xa000 | id), dx % 8, dy % 8)?;
                    top(a, b)
                } else {
                    0
                };
                image.put(x, y, color_rgb(colors[index]));
            }
        }
    }
    if dismissal.is_none() {
        phrase(
            &mut image,
            &assets.screens.title.font,
            state.visible_phrase(),
            colors,
        )?;
    }

    // The source first-sprite priority is preserved by reverse painting.
    // Named tile ranges select independent local assets, not a VRAM image.
    let choice = matches!(state.phase, Phase::Choice(_));
    for (index, mut p) in art.pieces.iter().copied().enumerate().rev() {
        if let Some(d) = dismissal {
            if (9..40).contains(&index) {
                p.x -= 4 * i16::from(d.dismissal_sprite_ticks);
            }
        }
        if index < 9 {
            if !choice {
                continue;
            }
            p = p.on_choice_screen();
            if index < 3 {
                p.y = 168 + state.choice_published_offset;
                piece(&mut image, p, &data.marker, 1417, colors)?;
            } else {
                let buttons = if state.kind == TextKind::Introduction {
                    &data.house_buttons
                } else {
                    &data.mission_buttons
                };
                piece(&mut image, p, buttons, 1437, colors)?;
            }
        } else if index < 15 {
            if choice
                || matches!(
                    state.phase,
                    Phase::ChoiceLoading { remaining: 1 | 2 }
                        | Phase::IntroductionFade
                        | Phase::ChooserReturn
                )
            {
                // Confirmation clears the shared marker and portrait
                // overlay tiles before the fade starts.
                continue;
            }
            let (first, frame) = if index < 11 {
                (
                    1417,
                    state
                        .text
                        .portrait
                        .primary_frame
                        .map(|i| &art.primary[usize::from(i)]),
                )
            } else {
                (
                    1435,
                    state
                        .text
                        .portrait
                        .speech_frame
                        .map(|i| &art.speech[usize::from(i)]),
                )
            };
            if let Some(frame) = frame {
                piece(&mut image, p, frame, first, colors)?;
            }
        } else if index == 40 {
            if matches!(state.kind, TextKind::Briefing | TextKind::Details) {
                let record = data.record(state.house, state.stage)?;
                p.x = record.scroll[0] + 23;
                if let Some(d) = dismissal {
                    p.x -= i16::from(d.dismissal_sprite_ticks);
                }
                p.y = record.scroll[1];
                piece(
                    &mut image,
                    p,
                    &data.territory.indicators[usize::from(record.indicator)],
                    1792,
                    colors,
                )?;
            }
        } else {
            let (bank, first) = match p.tile.id() {
                1345..=1416 => (&art.base[2], 1345),
                1664..=1789 => (&art.base[0], 1664),
                1920..=2045 => (&art.base[1], 1920),
                _ => return Err(bad("Mentat base sprite range")),
            };
            piece(&mut image, p, bank, first, colors)?;
        }
    }
    Ok(image)
}
