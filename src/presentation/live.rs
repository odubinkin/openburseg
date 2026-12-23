//! Native composition of the stock battlefield and ordinary product screen.
//! All art comes from named extracted tiles and sprite descriptors. Hardware
//! sprite allocation, DMA slots and the VDP register file are not recreated.
mod assets;
#[cfg(test)]
pub(crate) use assets::tests::malformed_hud_resources;
pub use assets::LiveAssets;
mod camera;
pub mod view;
pub use camera::{screen_cursor, Camera, ScrollPolicy};
pub(crate) mod render;
pub use render::{
    battlefield_with_navigation, battlefield_with_navigation_observed, observe_battlefield,
    observe_ceremony, result_ceremony, result_ceremony_observed, terrain_frame,
};
use render::{blit_world_piece, terrain_snapshot_projection};

#[cfg(feature = "test-support")]
pub mod audit;
pub mod cursor;
mod descriptors;
mod frames;
pub mod hud;
pub mod navigation;
pub mod network;
pub mod projection;
pub use frames::scene;
mod images;
mod modal;
mod terrain;
use super::{bad, index, top, Raster};
use crate::{
    assets::{read, text, AssetSource, GameAssets, Result},
    battlefield::{color_rgb, sprites::SpriteFrame, TileRef, TILE_BYTES},
    catalog::{panel::Panel, Family},
    mission::{Cell, Region},
    world::{
        control::{panel_kind, product::ProductModal, Control, PanelKind},
        geometry::Position,
        scripts::Viewport,
        BuildingId, World,
    },
};
use descriptors::{
    mission_descriptors, prepare_mission_order, project, CeremonySprites, WorldDescriptor,
};
pub use frames::{BattlefieldPaint, FramePiece, MissionFrames, SpriteFrameSnapshot};
pub use modal::{modal_piece_trace, DamageMosaic, ModalPiece, ModalProjection};
use projection::{DescriptorOrder, SpritePass, SpriteTimeline};
pub use terrain::TerrainSnapshot;

/// Width used by live.
pub const WIDTH: usize = 320;
/// Height used by live.
pub const HEIGHT: usize = 224;
/// Type alias for the point used by live.
type Point = (i32, i32);

#[cfg(test)]
mod scroll_tests;

/// Ordinary producer artwork uses the palette of its product family, with
/// the source's selector-12 exception. Starport uses the field artwork bank.
///
/// - `panel` The panel used by this operation.
/// - `entry` The record to process.
///
/// Returns the product icon palette.
fn product_icon_palette(panel: Panel, entry: i16) -> u8 {
    match panel {
        Panel::Building => 1,
        Panel::Field if entry == 12 => 1,
        Panel::Field | Panel::Starport => 3,
    }
}

/// The actual composed frame and its logical palette, including the card
/// bank, for a source screen transition. The card uses the settled selection
/// even while the cursor is moving.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `id` The identity of the structure involved in the operation.
/// - `selected` The selected used by this operation.
/// - `credits` The current credit amount.
/// - `animated_cursor` The animated cursor, if supplied.
/// - `modal` The modal, if supplied.
/// - `observation` The observation, if supplied.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
pub fn production_panel_frame_observed(
    assets: &GameAssets,
    world: &World,
    id: BuildingId,
    selected: usize,
    credits: u32,
    animated_cursor: Option<Point>,
    modal: Option<&ProductModal>,
    observation: Option<(&mut ModalProjection, u32)>,
) -> Result<(Raster, super::palette::Palette)> {
    if observation
        .as_ref()
        .is_some_and(|(state, _)| state.producer() != id)
    {
        return Err(bad("stale modal projection"));
    }
    let h = &assets.live;
    let mut fallback;
    let (state, tick) = match observation {
        Some(observation) => observation,
        None => {
            fallback = ModalProjection::new(assets, world, id, &SpriteTimeline::default())?;
            (&mut fallback, 0)
        }
    };
    let b = world
        .building(id)
        .ok_or_else(|| bad("selected producer disappeared"))?;
    let grid = h.product_grid(assets, world, id);
    let v = *grid
        .get(selected)
        .ok_or_else(|| bad("product grid selection"))?;
    let kind = panel_kind(b.kind.id()).ok_or_else(|| bad("unsupported product panel"))?;
    let starport = kind == PanelKind::Starport;
    let background = if starport {
        &assets.production.starport
    } else {
        &assets.production.product
    };
    let detail = if starport {
        None
    } else {
        Some(
            world
                .product_detail(assets, id, v)
                .ok_or_else(|| bad("product card detail"))?,
        )
    };
    let (card_family, card_id) = if let Some(d) = detail {
        (d.family, d.picture)
    } else {
        (Family::Field, v as u16)
    };
    let card = assets.production.card(card_family, card_id);
    let palette = card.map_or(background.palette, |card| {
        background.palette_with_card(card)
    });
    let mut map = background.window_map.clone();
    // The four rows beneath the visible window retain its blank fill.
    map.resize(64 * 32, 0x2420);
    if starport {
        for (i, offset) in [0x842usize / 2, 0x9ausize / 2].into_iter().enumerate() {
            if let Some(frame) = world.starport.animation.map_frames[i] {
                for (j, bytes) in h
                    .starport_map_patch(i, frame)
                    .ok_or_else(|| bad("starport map animation frame"))?
                    .chunks_exact(2)
                    .enumerate()
                {
                    map[offset + j] = u16::from_be_bytes([bytes[0], bytes[1]]);
                }
            }
        }
    }
    if let Some(state) = modal.filter(|_| !starport) {
        for (i, offset) in [0x9eusize, 0x1ac, 0x3c4].into_iter().enumerate() {
            if let Some(frame) = state.map_frames[i] {
                let patch = h
                    .product_map_patch(i, frame)
                    .ok_or_else(|| bad("product map animation frame"))?;
                for (j, pair) in patch.chunks_exact(2).enumerate() {
                    map[offset / 2 + j] = u16::from_be_bytes([pair[0], pair[1]]);
                }
            }
        }
    }
    // The picture and glyphs replace window tiles. Their transparent
    // pixels can expose the retained ground layer, using the modal palette.
    /// Card first tile used by production panel frame observed.
    const CARD_FIRST_TILE: u16 = 0x380;
    /// Font first tile used by production panel frame observed.
    const FONT_FIRST_TILE: u16 = 0x400;
    let card_tiles = if let Some(card) = card {
        let tiles = state.card_tiles(card);
        use crate::catalog::panel::CARD_COLUMNS;
        for (row, tiles) in card.tile_map().chunks_exact(CARD_COLUMNS).enumerate() {
            let start = (5 + row) * 64 + 20;
            for (entry, tile) in map[start..start + CARD_COLUMNS].iter_mut().zip(tiles) {
                *entry = CARD_FIRST_TILE + tile;
            }
        }
        Some(tiles)
    } else {
        None
    };
    let label = if starport {
        crate::world::starport::detail_text(assets, world.starport.row(v as usize), v)
    } else {
        let mut label = [b' '; 36];
        if let Some(detail) = detail {
            label.copy_from_slice(&detail.bytes[..36]);
        }
        label
    };
    for (i, &off) in h.panel_text.iter().enumerate() {
        let t = usize::from(off) / 2;
        let pair = map
            .get_mut(t..t + 2)
            .ok_or_else(|| bad("product label tile range"))?;
        for (tile, &glyph) in pair.iter_mut().zip(&label[2 * i..2 * i + 2]) {
            *tile = 0x2000 | FONT_FIRST_TILE | u16::from(glyph & 0x7f);
        }
    }
    let descriptors = modal::collect(
        assets,
        world,
        id,
        selected,
        credits,
        animated_cursor,
        modal,
        state.damage(),
        true,
    )?;
    let terrain = state.retained_ground();
    let battlefield = &assets.battlefield;
    // Some retained ground tiles refer to the window's own layout range.
    // In that case its current map words are also the tile's pixel data.
    /// Window first tile used by production panel frame observed.
    const WINDOW_FIRST_TILE: u16 = 0x300;
    let window_art: Vec<_> = map.iter().copied().flat_map(u16::to_be_bytes).collect();
    let sample_layer = |tile: TileRef, x, y| {
        let at = usize::from(tile.id()) * TILE_BYTES;
        let sample_tile = |bytes: &[u8]| index(bytes, TileRef(tile.0 & !0x7ff), x, y);
        let local_tile = |first: u16, bytes: &[u8]| {
            let offset = at.checked_sub(usize::from(first) * TILE_BYTES)?;
            bytes.get(offset..offset + TILE_BYTES).and_then(sample_tile)
        };
        let ink = card_tiles
            .as_deref()
            .and_then(|bytes| local_tile(CARD_FIRST_TILE, bytes))
            .or_else(|| local_tile(FONT_FIRST_TILE, &background.font))
            .or_else(|| index(&background.tiles, tile, x, y))
            .or_else(|| local_tile(WINDOW_FIRST_TILE, &window_art))
            // The hidden battlefield still supplies its tile references.
            // Where a transparent card exposes it, artwork loaded by the
            // menu's icons and labels may now occupy those same tiles.
            .or_else(|| {
                descriptors
                    .iter()
                    .rev()
                    .filter_map(|descriptor| descriptor.graphic.as_deref())
                    .find_map(|graphic| graphic.tile(tile.id()))
                    .and_then(|bytes| sample_tile(bytes))
            })
            .or_else(|| {
                terrain.and_then(|terrain| {
                    let bytes = terrain.tile(&battlefield.atlas, tile.id())?;
                    sample_tile(bytes)
                })
            })
            .ok_or_else(|| bad("product window tile"))?;
        Ok((ink != 0).then_some((
            tile.priority(),
            usize::from(tile.palette()) * 16 + usize::from(ink),
        )))
    };
    let mut out = Raster::new(WIDTH as u16, HEIGHT as u16);
    if let Some(list) = out.record(&palette) {
        use super::retained::Stamp;
        let mut append = |at, tile: TileRef| -> Result<()> {
            let local = |first: u16, bank: &[u8]| -> Option<[u8; 32]> {
                let offset = usize::from(tile.id().checked_sub(first)?) * 32;
                bank.get(offset..offset + 32)?.try_into().ok()
            };
            let pixels = card_tiles
                .as_deref()
                .and_then(|b| local(CARD_FIRST_TILE, b))
                .or_else(|| local(FONT_FIRST_TILE, &background.font))
                .or_else(|| local(0, &background.tiles))
                .or_else(|| local(WINDOW_FIRST_TILE, &window_art))
                .or_else(|| {
                    descriptors
                        .iter()
                        .rev()
                        .filter_map(|d| d.graphic.as_deref())
                        .find_map(|g| g.tile(tile.id()).copied())
                })
                .or_else(|| terrain.and_then(|t| t.tile(&battlefield.atlas, tile.id()).copied()))
                .ok_or_else(|| bad("product window tile"))?;
            list.planes.push(Stamp { at, tile, pixels });
            Ok(())
        };
        if let Some(terrain) = terrain {
            let camera = terrain.camera;
            for y in (-(camera.y % 8)..HEIGHT as i32).step_by(8) {
                for x in (-(camera.x % 8)..WIDTH as i32).step_by(8) {
                    let (wx, wy) = ((x + camera.x) as usize, (y + camera.y) as usize);
                    let cell = Cell {
                        x: (wx / 32) as u8,
                        y: (wy / 32) as u8,
                    };
                    let i = (wy % 32 / 8) * 4 + wx % 32 / 8;
                    let tile = if let Some(pattern) =
                        terrain.pattern(cell).filter(|p| p.tile_is_painted(i))
                    {
                        battlefield
                            .metatiles
                            .get(pattern.ground as usize)
                            .ok_or_else(|| bad("unknown ground pattern"))?[i]
                    } else {
                        TileRef(0)
                    };
                    append((x, y), tile)?;
                }
            }
        }
        for row in 0..28 {
            for col in 0..40 {
                append(
                    (col as i32 * 8, row as i32 * 8),
                    TileRef(map[row * 64 + col]),
                )?;
            }
        }
        modal::paint(&descriptors, &mut out, &[], &palette, state, tick);
        return Ok((out, palette));
    }
    let mut priority = vec![false; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let window = sample_layer(TileRef(map[y / 8 * 64 + x / 8]), x % 8, y % 8)?;
            let ground =
                if let Some(terrain) = terrain.filter(|_| !window.is_some_and(|(high, _)| high)) {
                    let (wx, wy) = (terrain.camera.x as usize + x, terrain.camera.y as usize + y);
                    let cell = Cell {
                        x: (wx / 32) as u8,
                        y: (wy / 32) as u8,
                    };
                    let tile_index = (wy % 32 / 8) * 4 + wx % 32 / 8;
                    let tile = if let Some(pattern) = terrain
                        .pattern(cell)
                        .filter(|pattern| pattern.tile_is_painted(tile_index))
                    {
                        let ground = pattern.ground;
                        battlefield
                            .metatiles
                            .get(usize::from(ground))
                            .ok_or_else(|| bad("unknown ground pattern"))?[tile_index]
                    } else {
                        TileRef(0)
                    };
                    sample_layer(tile, wx % 8, wy % 8)?
                } else {
                    None
                };
            out.put(x, y, color_rgb(palette[top(window, ground)]));
            priority[y * WIDTH + x] =
                window.is_some_and(|(high, _)| high) || ground.is_some_and(|(high, _)| high);
        }
    }
    modal::paint(&descriptors, &mut out, &priority, &palette, state, tick);
    Ok((out, palette))
}

#[cfg(test)]
mod product_palette_tests;

#[cfg(any(test, feature = "test-support"))]
mod placement_tests;
#[cfg(feature = "test-support")]
pub use placement_tests::placement_observations;

#[cfg(test)]
mod economy_animation_tests;
