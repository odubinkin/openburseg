//! Logical RGB composition shared by native and browser frontends.
pub mod briefing;
pub mod campaign;
pub mod live;
pub mod palette;
pub mod pause;
pub mod retained;
pub mod startup;
use crate::{
    assets::{AssetError, Result},
    battlefield::{color_rgb, BattlefieldAssets, TileRef},
    screens::ScreenAssets,
};

/// The pixel buffer used by the presentation module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raster {
    /// The width of the requested area.
    pub width: u16,
    /// The height of the requested area.
    pub height: u16,
    /// The RGBA stored for this pixel buffer.
    pub rgba: Vec<u8>,
    /// Retained graphics instead of a CPU framebuffer in device mode.
    pub picture: Option<std::sync::Arc<retained::Picture>>,
    /// Quantized blackening applied to the retained palette.
    pub fade: u8,
}
impl Raster {
    /// Construct the pixel buffer with the supplied initial state.
    ///
    /// - `width` The width of the requested area.
    /// - `height` The height of the requested area.
    ///
    /// Returns the constructed pixel buffer.
    fn new(width: u16, height: u16) -> Self {
        if retained::enabled() && (width, height) == (320, 224) {
            return Self {
                width,
                height,
                rgba: Vec::new(),
                picture: Some(Default::default()),
                fade: 0,
            };
        }
        let mut rgba = vec![0; usize::from(width) * usize::from(height) * 4];
        for pixel in rgba.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
        Self {
            width,
            height,
            rgba,
            picture: None,
            fade: 0,
        }
    }
    /// Apply the put operation to the pixel buffer.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    /// - `rgb` The RGB used by this operation.
    fn put(&mut self, x: usize, y: usize, rgb: [u8; 3]) {
        if let Some(list) = self.picture.as_mut() {
            std::sync::Arc::make_mut(list)
                .patches
                .push((x as u16, y as u16, rgb));
            return;
        }
        let at = (y * usize::from(self.width) + x) * 4;
        self.rgba[at..at + 3].copy_from_slice(&rgb);
    }
}
/// Obtain the bad for the presentation.
///
/// - `s` Text supplied to the bad operation.
///
/// Returns the bad.
fn bad(s: &str) -> AssetError {
    AssetError::invalid(format!("presentation: {s}"))
}

/// Obtain the index for the presentation.
///
/// - `tiles` The tiles used by this operation.
/// - `tile` The tile index or descriptor to inspect or draw.
/// - `x` The horizontal coordinate.
/// - `y` The vertical coordinate.
///
/// Returns the index if it is available.
fn index(tiles: &[u8], tile: TileRef, x: usize, y: usize) -> Option<u8> {
    let x = if tile.flip_x() { 7 - x } else { x };
    let y = if tile.flip_y() { 7 - y } else { y };
    let b = *tiles.get(usize::from(tile.id()) * 32 + y * 4 + x / 2)?;
    Some(if x.is_multiple_of(2) { b >> 4 } else { b & 15 })
}
/// Obtain the sample for the presentation.
///
/// - `tiles` The tiles used by this operation.
/// - `tile` The tile index or descriptor to inspect or draw.
/// - `x` The horizontal coordinate.
/// - `y` The vertical coordinate.
///
/// Returns the sample if available, or an error if the operation fails.
fn sample(tiles: &[u8], tile: TileRef, x: usize, y: usize) -> Result<Option<(bool, usize)>> {
    let n = index(tiles, tile, x, y).ok_or_else(|| bad("missing tile"))?;
    Ok((n != 0).then_some((
        tile.priority(),
        usize::from(tile.palette()) * 16 + usize::from(n),
    )))
}
/// Obtain the top for the presentation.
///
/// - `a` The first operand.
/// - `b` The second operand.
///
/// Returns the top.
fn top(a: Option<(bool, usize)>, b: Option<(bool, usize)>) -> usize {
    match (a, b) {
        (Some((false, _)), Some((true, b))) => b,
        (Some((_, a)), _) => a,
        (None, Some((_, b))) => b,
        _ => 0,
    }
}

/// The static menu phase: original plane selectors 12 and 13, their
/// final horizontal offsets, menu glyphs and the final palette. The
/// preceding timed cinematic, flashing cursor and audio are separate.
///
/// - `assets` The loaded game assets and tables used for this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn title_menu(assets: &ScreenAssets) -> Result<Raster> {
    let tiles = &assets
        .tiles
        .get(&12)
        .ok_or_else(|| bad("title tiles"))?
        .bytes;
    let mut foreground = assets
        .maps
        .get(&13)
        .ok_or_else(|| bad("title foreground"))?
        .words
        .clone();
    let background = &assets
        .maps
        .get(&12)
        .ok_or_else(|| bad("title background"))?
        .words;
    if foreground.len() != 4096 || background.len() != 4096 {
        return Err(bad("title map size"));
    }
    let mut palette = assets
        .palettes
        .get(&12)
        .ok_or_else(|| bad("title palette"))?
        .clone();
    if palette.len() != 64
        || assets.title.reveal_colors.len() != 48
        || assets.title.labels.len() != 4
    {
        return Err(bad("title palette or labels"));
    }
    palette[16..].copy_from_slice(&assets.title.reveal_colors);
    palette[61] = 0xeee;
    palette[62] = 0x666;
    // The menu occupies three rows in the 128x32 logical image.
    // The visible viewport begins at column 64 in this layer.
    for (row, label) in assets.title.labels[1..].iter().enumerate() {
        for (column, c) in label.bytes().enumerate() {
            let entry = foreground
                .get_mut((crate::startup::MENU_Y as usize / 8 + row) * 128 + 80 + column)
                .ok_or_else(|| bad("title label outside image"))?;
            *entry = 0x6000 | 0x0480 | u16::from(c & 0x7f);
        }
    }
    let mut image = Raster::new(320, 224);
    for y in 0..224 {
        for x in 0..320 {
            let a = TileRef(foreground[y / 8 * 128 + (64 + x / 8) % 128]);
            let b = TileRef(background[y / 8 * 128 + (88 + x / 8) % 128]);
            let first = if (0x480..0x500).contains(&a.id()) {
                let glyph = TileRef(a.0 - 0x480);
                sample(&assets.title.font, glyph, x % 8, y % 8)?
            } else {
                sample(tiles, a, x % 8, y % 8)?
            };
            let second = sample(tiles, b, x % 8, y % 8)?;
            image.put(x, y, color_rgb(palette[top(first, second)]));
        }
    }
    Ok(image)
}

/// Ground-only scenario template with source tile normalization and no
/// invented occupancy, fog, terrain generation or simulation state.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `id` The identifier of the object to find or update.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn terrain_preview(assets: &BattlefieldAssets, id: usize) -> Result<Raster> {
    let map = assets.map(id).ok_or_else(|| bad("unknown map"))?;
    let side = map.side * 32;
    let mut image = Raster::new(side as u16, side as u16);
    let mut cache: Vec<Option<Vec<u8>>> = vec![None; 256];
    for (i, raw) in map.cells.iter().copied().enumerate() {
        let cell = match raw {
            0xb0 => 0x7f,
            0xc0 => 0xbf,
            v => v,
        };
        let slot = &mut cache[usize::from(cell)];
        if slot.is_none() {
            *slot = Some(
                assets
                    .metatile_rgb(usize::from(cell))
                    .ok_or_else(|| bad("missing metatile"))?,
            );
        }
        let rgb = slot.as_ref().unwrap();
        let x0 = i % map.side * 32;
        let y0 = i / map.side * 32;
        for y in 0..32 {
            for x in 0..32 {
                let p = (y * 32 + x) * 3;
                image.put(x0 + x, y0 + y, rgb[p..p + 3].try_into().unwrap());
            }
        }
    }
    Ok(image)
}

/// Compose the initialized mission ground and foreground overlay. Building
/// terrain frames and shroud use the original indexed tile assets.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `map` The map used by this operation.
///
/// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
pub fn world_raster(
    assets: &BattlefieldAssets,
    map: &crate::world::map::WorldMap,
) -> Result<Raster> {
    use crate::mission::Cell;
    use std::collections::BTreeMap;
    let side = map.region.side();
    let margin = usize::from(map.region.margin());
    let width = (side * 32) as u16;
    let mut image = Raster::new(width, width);
    let mut cache = BTreeMap::<(u16, u8), Vec<[u8; 3]>>::new();
    for y in 0..side {
        for x in 0..side {
            let t = map.at(Cell {
                x: (x + margin) as u8,
                y: (y + margin) as u8,
            });
            let key = (t.ground, t.overlay);
            let pixels = match cache.entry(key) {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    let (ground, overlay) = assets
                        .cell_patterns(t.ground, t.overlay)
                        .ok_or_else(|| bad("unknown world cell pattern"))?;
                    let mut pixels = Vec::with_capacity(32 * 32);
                    let sample_map = |tile: TileRef, x, y| {
                        let bytes = assets
                            .atlas
                            .map_tile(
                                tile.id(),
                                map.periodic_tile_phases(),
                                map.building_marker_image(),
                            )
                            .ok_or_else(|| bad("missing world map tile"))?;
                        sample(bytes, TileRef(tile.0 & !0x7ff), x, y)
                    };
                    for py in 0..32 {
                        for px in 0..32 {
                            let n = (py / 8) * 4 + px / 8;
                            let a = sample_map(overlay[n], px % 8, py % 8)?;
                            let b = sample_map(ground[n], px % 8, py % 8)?;
                            pixels.push(color_rgb(assets.atlas.palette[top(a, b)]));
                        }
                    }
                    e.insert(pixels)
                }
            };
            for py in 0..32 {
                for px in 0..32 {
                    image.put(x * 32 + px, y * 32 + py, pixels[py * 32 + px]);
                }
            }
        }
    }
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::GameAssets;
    #[test]
    fn indexed_tiles_and_priority() {
        let mut bytes = vec![0; 32];
        bytes[0] = 0x12;
        bytes[31] = 0x34;
        assert_eq!(index(&bytes, TileRef(0), 0, 0), Some(1));
        assert_eq!(index(&bytes, TileRef(0x1800), 0, 0), Some(4));
        assert_eq!(
            sample(&bytes, TileRef(0x4000), 1, 0).unwrap(),
            Some((false, 34))
        );
        assert_eq!(sample(&bytes, TileRef(0), 2, 0).unwrap(), None);
        assert_eq!(top(Some((false, 1)), Some((true, 2))), 2);
        assert_eq!(top(Some((true, 1)), Some((true, 2))), 1);
    }
    #[test]
    #[ignore = "requires locally extracted assets"]
    fn stock_preview_rasters_match_engine_ground_rendering() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let a = GameAssets::load(root).unwrap();
        let title = title_menu(&a.screens).unwrap();
        assert_eq!((title.width, title.height), (320, 224));
        assert!(title.rgba.chunks_exact(4).any(|p| p[0..3] != [0, 0, 0]));
        for id in 1..=27 {
            let r = terrain_preview(&a.battlefield, id).unwrap();
            let ppm = a.battlefield.map_ppm(id).unwrap();
            let start = format!("P6\n{} {}\n255\n", r.width, r.height).len();
            assert_eq!(r.rgba.len() / 4 * 3, ppm.len() - start);
            for (rgba, rgb) in r.rgba.chunks_exact(4).zip(ppm[start..].chunks_exact(3)) {
                assert_eq!(&rgba[..3], rgb);
                assert_eq!(rgba[3], 255);
            }
        }
    }

    #[test]
    fn world_preview_composes_a_generated_overlay_and_rejects_missing_tiles() {
        use crate::{
            mission::{Cell, House},
            world::World,
        };

        let mut assets = crate::test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let margin = world.map.region.margin();
        let start = world.map.at(Cell {
            x: margin,
            y: margin,
        });
        assert_ne!(start.ground, u16::from(start.overlay));
        let battle = &mut assets.battlefield;
        battle.metatiles[usize::from(start.ground)] = [TileRef(1); 16];
        battle.metatiles[usize::from(start.overlay)] = [TileRef(2); 16];
        battle.atlas.terrain.bytes[32..64].fill(0x11);
        battle.atlas.terrain.bytes[64..96].fill(0x20);
        battle.atlas.palette[1] = 0x000e;
        battle.atlas.palette[2] = 0x00e0;

        let raster = world_raster(battle, &world.map).unwrap();
        let expected = (world.map.region.side() * 32) as u16;
        assert_eq!((raster.width, raster.height), (expected, expected));
        assert_eq!(&raster.rgba[..3], &color_rgb(battle.atlas.palette[2]));
        assert_eq!(&raster.rgba[4..7], &color_rgb(battle.atlas.palette[1]));
        assert_eq!(raster.rgba[3], 255);
        assert_eq!(raster.rgba[7], 255);

        battle.atlas.terrain.bytes.truncate(64);
        assert!(world_raster(battle, &world.map)
            .unwrap_err()
            .to_string()
            .contains("missing world map tile"));
        battle.metatiles.clear();
        assert!(world_raster(battle, &world.map)
            .unwrap_err()
            .to_string()
            .contains("unknown world cell pattern"));
    }

    #[test]
    fn title_preview_rejects_short_maps_and_incomplete_reveal_colors() {
        let mut assets = crate::test_fixtures::assets();
        assets.screens.title.reveal_colors.pop();
        assert!(title_menu(&assets.screens)
            .unwrap_err()
            .to_string()
            .contains("title palette or labels"));
        assets.screens.maps.get_mut(&13).unwrap().words.pop();
        assert!(title_menu(&assets.screens)
            .unwrap_err()
            .to_string()
            .contains("title map size"));
    }
}
