//! Source-size boot, title and tutorial compositors. Asset tile indices
//! are resolved in their own graphic banks, not an emulated memory image.
use super::{bad, Raster};
use crate::{
    assets::Result,
    battlefield::{
        sprites::{SpriteFrame, SpritePiece},
        TileRef,
    },
    screens::ScreenAssets,
    startup::{BootLogo, Title},
    tutorial::{Overlay, Player, TutorialAssets, CAPTION_TILES},
};

/// Obtain the logo for the startup.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `logo` The logo used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn logo(assets: &ScreenAssets, logo: &BootLogo) -> Result<Raster> {
    let mut raster = Raster::new(320, 224);
    {
        let list = raster.record(&logo.palette);
        for row in 0..28 {
            for col in 0..40 {
                list.plane(
                    (col as i32 * 8, row as i32 * 8),
                    TileRef(assets.logo.map[row * 64 + col]),
                    &assets.logo.tiles.bytes,
                )?;
            }
        }
    }
    Ok(raster)
}

/// Obtain the blit frame for the startup.
///
/// - `raster` The destination or source pixel buffer.
/// - `frame` The frame to render, decode, or advance.
/// - `origin` The origin relative to which coordinates are interpreted.
/// - `colors` The colors used by this operation.
/// - `bank` The resource or memory bank to use.
/// - `first_tile` The first tile used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn blit_frame(
    raster: &mut Raster,
    frame: &SpriteFrame,
    origin: (i16, i16),
    colors: &[u16; 64],
    bank: &[u8],
    first_tile: u16,
) -> Result<()> {
    for piece in frame.pieces.iter().rev() {
        {
            let list = raster.record(colors);
            let at = (
                origin.0 as i32 + piece.x as i32,
                origin.1 as i32 + piece.y as i32,
            );
            if !list.piece(*piece, at, |id| {
                super::retained::Picture::source(bank, id.checked_sub(first_tile)?).ok()
            }) {
                return Err(bad("cinematic sprite tile range"));
            }
        }
    }
    Ok(())
}

/// Obtain the title for the startup.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `state` The state used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn title(assets: &ScreenAssets, state: &Title) -> Result<Raster> {
    let mut image = Raster::new(320, 224);
    if state.display_hidden() {
        return Ok(image);
    }
    let colors = state.display_palette();
    let tiles = &assets.tiles[&12].bytes;
    let background = &assets.maps[&12].words;
    {
        let list = image.record(colors);
        for plane in [1, 0] {
            let scroll = i32::from(state.scroll_x[plane]);
            for y in (0..224).step_by(8) {
                for x in (scroll.rem_euclid(8) - 8..320).step_by(8) {
                    if x + 8 <= 0 {
                        continue;
                    }
                    let at = y as usize / 8 * 128 + (x - scroll).rem_euclid(1024) as usize / 8;
                    let tile = TileRef(if plane == 0 {
                        state.foreground[at]
                    } else {
                        background[at]
                    });
                    if plane == 0 && (0x480..0x500).contains(&tile.id()) {
                        list.plane((x, y), TileRef(tile.0 - 0x480), &assets.title.font)?;
                    } else {
                        list.plane((x, y), tile, tiles)?;
                    }
                }
            }
        }
    }
    if let Some((scene, position)) = state.scene_sprite {
        blit_frame(
            &mut image,
            &assets.title.scenes[scene].frames[position.frame],
            (position.x, position.y),
            colors,
            &assets.title.choreography.bytes,
            784,
        )?;
    }
    if state.cursor_visible {
        blit_frame(
            &mut image,
            &assets.title.cursor,
            (120, crate::startup::MENU_Y + 8 * i16::from(state.option)),
            colors,
            &assets.title.font,
            0x480,
        )?;
    }
    Ok(image)
}

/// Obtain the caption tiles for the startup.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `caption` The caption used by this operation.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
fn caption_tiles(assets: &TutorialAssets, caption: &crate::tutorial::Caption) -> Result<Vec<u8>> {
    // Six source border tiles followed by the filled 32 x 2 text area.
    let mut tiles = vec![0xff; CAPTION_TILES * 32];
    for (i, glyph) in [9usize, 11, 10, 10, 10, 10].into_iter().enumerate() {
        tiles[i * 32..(i + 1) * 32]
            .copy_from_slice(&assets.glyph_tiles[glyph * 32..(glyph + 1) * 32]);
    }
    for g in &caption.glyphs {
        if g.column >= 32 || g.row >= 2 {
            continue;
        }
        let dest = 6 + usize::from(g.row) * 32 + usize::from(g.column);
        let src = usize::from(g.index) * 32;
        tiles[dest * 32..(dest + 1) * 32].copy_from_slice(
            assets
                .glyph_tiles
                .get(src..src + 32)
                .ok_or_else(|| bad("tutorial glyph"))?,
        );
    }
    Ok(tiles)
}

/// The possible tutorial bank values used by startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TutorialBank {
    /// The cursor alternative for tutorial bank.
    Cursor,
    /// The caption alternative for tutorial bank.
    Caption(usize),
}

/// Screen-space piece with a local graphics-bank index, in front-to-back order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TutorialPiece {
    /// The resource or memory bank to use.
    pub bank: TutorialBank,
    /// The piece stored for this tutorial piece.
    pub piece: SpritePiece,
}

/// Resolve retained overlay roles into clipped, bank-local sprite pieces.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `player` The player used by this operation.
///
/// Returns the resulting collection of `TutorialPiece` records, or an error if the operation cannot complete.
pub fn tutorial_pieces(assets: &TutorialAssets, player: &Player<'_>) -> Result<Vec<TutorialPiece>> {
    let mut out = Vec::new();
    for overlay in player.overlays() {
        let cursor_frame;
        let (bank, origin, base, pieces) = match *overlay {
            Overlay::Cursor(cursor) => {
                cursor_frame =
                    SpriteFrame::decode_menu(&assets.cursor_shapes[usize::from(cursor.kind)])?;
                (
                    TutorialBank::Cursor,
                    (cursor.x as i16, cursor.y as i16),
                    715,
                    &cursor_frame.pieces,
                )
            }
            Overlay::Caption(index) => (
                TutorialBank::Caption(index),
                (28, 32),
                0,
                &assets.caption_pieces,
            ),
        };
        for mut piece in pieces.iter().copied() {
            piece.x = piece.x.wrapping_add(origin.0);
            piece.y = piece.y.wrapping_add(origin.1);
            let Some(mut piece) = piece.project_world((0, 0), 0, 0) else {
                continue;
            };
            let id = piece
                .tile
                .id()
                .checked_sub(base)
                .ok_or_else(|| bad("tutorial sprite tile range"))?;
            piece.tile = TileRef((piece.tile.0 & !0x7ff) | id);
            out.push(TutorialPiece { bank, piece });
        }
    }
    Ok(out)
}

/// Draw the tutorial overlays.
///
/// - `image` The image to update.
/// - `assets` The loaded game assets and tables used for this operation.
/// - `player` The player used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn draw_tutorial_overlays(
    image: &mut Raster,
    assets: &TutorialAssets,
    player: &Player<'_>,
) -> Result<()> {
    let pieces = tutorial_pieces(assets, player)?;
    let caption = player
        .overlays()
        .iter()
        .find_map(|overlay| match *overlay {
            Overlay::Caption(index) => Some(index),
            _ => None,
        })
        .map(|i| caption_tiles(assets, &assets.captions()[i]))
        .transpose()?;
    for TutorialPiece { bank, piece } in pieces {
        let tiles = match bank {
            TutorialBank::Cursor => assets.cursor_tiles.as_slice(),
            TutorialBank::Caption(_) => caption
                .as_deref()
                .ok_or_else(|| bad("missing caption bank"))?,
        };
        {
            let list = image.record(player.display_palette());
            list.piece(piece, (piece.x as i32, piece.y as i32), |id| {
                super::retained::Picture::source(tiles, id).ok()
            });
        }
    }
    Ok(())
}

/// Draw the two published film planes and both source sprite overlays.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `player` The player used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn tutorial(assets: &TutorialAssets, player: &Player<'_>) -> Result<Raster> {
    let mut image = Raster::new(320, 224);
    let a = player.plane(0).ok_or_else(|| bad("tutorial plane"))?;
    let b = player.plane(1).ok_or_else(|| bad("tutorial plane"))?;
    {
        let list = image.record(player.display_palette());
        for plane in [b, a] {
            for row in 0..28 {
                for col in 0..40 {
                    let tile = TileRef(plane[row * 64 + col]);
                    let at = (col as i32 * 8, row as i32 * 8);
                    match tile.id() {
                        0..715 => list.plane(at, tile, player.tiles())?,
                        715..1472 => list.plane(at, TileRef(tile.0 - 715), &assets.cursor_tiles)?,
                        _ => {}
                    }
                }
            }
        }
        draw_tutorial_overlays(&mut image, assets, player)?;
        image
            .picture
            .as_mut()
            .map(std::sync::Arc::make_mut)
            .unwrap()
            .sprites
            .reverse();
    }
    Ok(image)
}

#[cfg(test)]
mod tests;
