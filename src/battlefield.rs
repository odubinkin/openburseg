//! Named, file-only battlefield graphics and layout data.
//! Tile IDs describe a logical atlas, not an emulated device.
use crate::assets::{self, AssetError, AssetSource, FileAssets, Result};
use std::path::Path;

pub mod animation;
pub mod sprites;
use animation::Animations;
use sprites::Sprites;

/// Map count used to bound this operation.
pub const MAP_COUNT: usize = 27;
/// Metatile count used to bound this operation.
pub const METATILE_COUNT: usize = 360;
/// Terrain tile count used to bound this operation.
pub const TERRAIN_TILE_COUNT: usize = 922;
/// Tile bytes used by battlefield.
pub const TILE_BYTES: usize = 32;
/// Common chunks used by battlefield.
pub const COMMON_CHUNKS: usize = 36;
/// Periodic chunks used by battlefield.
pub const PERIODIC_CHUNKS: usize = 12;

/// Obtain the invalid for the battlefield.
///
/// - `s` A value implementing the indicated interface supplied to the invalid operation.
///
/// Returns the invalid.
pub(super) fn invalid(s: impl Into<String>) -> AssetError {
    AssetError::invalid(s)
}
/// Read the battlefield.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
///
/// Returns the result of the read operation or its error.
pub(super) fn read<'a>(
    root: &'a dyn AssetSource,
    name: &str,
) -> Result<std::borrow::Cow<'a, [u8]>> {
    assets::read(root, &format!("battlefield/{name}"))
}
/// Obtain the exact for the battlefield.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
/// - `len` The number of elements to read or process.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
pub(super) fn exact(root: &dyn AssetSource, name: &str, len: usize) -> Result<Vec<u8>> {
    let data = read(root, name)?;
    if data.len() != len {
        return Err(invalid(format!("battlefield/{name}: expected {len} bytes")));
    }
    Ok(data.into_owned())
}
/// Obtain the word for the battlefield.
///
/// - `data` The data to process.
/// - `at` The at used by this operation.
///
/// Returns the word.
pub(super) fn word(data: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([data[at], data[at + 1]])
}

/// The map template used by the battlefield module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapTemplate {
    /// The side stored for this map template.
    pub side: usize,
    /// The cells stored for this map template.
    pub cells: Vec<u8>,
}
impl MapTemplate {
    /// Load the map template.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the map template on success, or the error that prevented it from being created.
    fn load(root: &dyn AssetSource, id: usize) -> Result<Self> {
        let side = if matches!(id, 1 | 2 | 10 | 11 | 19 | 20) {
            32
        } else {
            64
        };
        let cells = exact(root, &format!("maps/{id:02}.bin"), side * side)?;
        Ok(Self { side, cells })
    }
    /// Overlay the source template, retaining preexisting cells outside
    /// the centered 32x32 templates, then normalize the two special IDs.
    ///
    /// - `cells` The cells to update.
    pub fn apply(&self, cells: &mut [u8; 4096]) {
        let margin = (64 - self.side) / 2;
        for (y, row) in self.cells.chunks_exact(self.side).enumerate() {
            let start = (y + margin) * 64 + margin;
            cells[start..start + self.side].copy_from_slice(row);
        }
        for cell in cells {
            *cell = match *cell {
                0xb0 => 0x7f,
                0xc0 => 0xbf,
                value => value,
            };
        }
    }
}

/// The tile chunk used by the battlefield module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileChunk {
    /// The first item in the operation.
    pub first: u16,
    /// The byte sequence to read, copy, or interpret.
    pub bytes: Vec<u8>,
}
impl TileChunk {
    /// Obtain the count for the tile chunk.
    ///
    /// Returns the number of elements.
    pub fn count(&self) -> usize {
        self.bytes.len() / TILE_BYTES
    }
    /// Obtain the tile for the tile chunk.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the tile if it is available.
    pub fn tile(&self, id: u16) -> Option<&[u8; TILE_BYTES]> {
        let at = usize::from(id.checked_sub(self.first)?) * TILE_BYTES;
        self.bytes.get(at..at + TILE_BYTES)?.try_into().ok()
    }
    /// Load the tile chunk.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `name` The resource or item name to look up.
    /// - `first` The first item in the operation.
    /// - `count` The number of records or iterations to process.
    ///
    /// Returns the tile chunk on success, or the error that prevented it from being created.
    pub(super) fn load(
        root: &dyn AssetSource,
        name: &str,
        first: u16,
        count: usize,
    ) -> Result<Self> {
        if count == 0 || usize::from(first) + count > 2048 {
            return Err(invalid(format!("invalid tile range for {name}")));
        }
        Ok(Self {
            first,
            bytes: exact(root, name, count * TILE_BYTES)?,
        })
    }
}
/// Obtain the chunks for the battlefield.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `dir` The direction used by this operation.
/// - `count` The number of records or iterations to process.
///
/// Returns the resulting collection of `TileChunk` records, or an error if the operation cannot complete.
fn chunks(root: &dyn AssetSource, dir: &str, count: usize) -> Result<Vec<TileChunk>> {
    let index = exact(root, &format!("{dir}/index.bin"), 4 * count)?;
    index
        .chunks_exact(4)
        .enumerate()
        .map(|(i, row)| {
            TileChunk::load(
                root,
                &format!("{dir}/{i:02}.4bpp"),
                word(row, 0),
                usize::from(word(row, 2)),
            )
        })
        .collect()
}

/// The tile reference used by the battlefield module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRef(pub u16);
impl TileRef {
    /// Obtain the ID for the tile reference.
    ///
    /// Returns the ID.
    pub fn id(self) -> u16 {
        self.0 & 0x7ff
    }
    /// Check the flip horizontal coordinate condition for the tile reference.
    ///
    /// Returns whether the flip horizontal coordinate test or action succeeded.
    pub fn flip_x(self) -> bool {
        self.0 & 0x800 != 0
    }
    /// Check the flip vertical coordinate condition for the tile reference.
    ///
    /// Returns whether the flip vertical coordinate test or action succeeded.
    pub fn flip_y(self) -> bool {
        self.0 & 0x1000 != 0
    }
    /// Obtain the palette for the tile reference.
    ///
    /// Returns the palette.
    pub fn palette(self) -> u8 {
        ((self.0 >> 13) & 3) as u8
    }
    /// Check the priority condition for the tile reference.
    ///
    /// Returns whether the priority test or action succeeded.
    pub fn priority(self) -> bool {
        self.0 & 0x8000 != 0
    }
}
/// Obtain the color RGB for the battlefield.
///
/// - `word` The encoded 16-bit word.
///
/// Returns the color RGB values in the order shown by the signature.
pub fn color_rgb(word: u16) -> [u8; 3] {
    let expand = |v: u16| ((v & 7) * 255 / 7) as u8;
    [expand(word >> 1), expand(word >> 5), expand(word >> 9)]
}
/// Obtain the pixel for the battlefield.
///
/// - `tile` The tile index or descriptor to inspect or draw.
/// - `x` The horizontal coordinate.
/// - `y` The vertical coordinate.
///
/// Returns the pixel.
pub(super) fn pixel(tile: &[u8; TILE_BYTES], x: usize, y: usize) -> u8 {
    let byte = tile[y * 4 + x / 2];
    if x.is_multiple_of(2) {
        byte >> 4
    } else {
        byte & 15
    }
}
/// Eight complete, row-major 2-by-2 images of the house marker.
/// Keep this bank separate from the initial terrain atlas: its four
/// marker patterns need to change together on the display clock.
#[derive(Debug)]
pub struct BuildingMarkerFrames {
    /// The frames to process.
    frames: [[u8; 4 * TILE_BYTES]; 8],
}
impl BuildingMarkerFrames {
    /// First used by building marker frames.
    pub(crate) const FIRST: u16 = 0x2be;
    /// Load the building marker frames.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the building marker frames on success, or the error that prevented it from being
    /// created.
    fn load(root: &dyn AssetSource) -> Result<Self> {
        let bytes = exact(root, "building-marker-frames.4bpp", 8 * 4 * TILE_BYTES)?;
        Ok(Self {
            frames: std::array::from_fn(|i| {
                bytes[i * 4 * TILE_BYTES..(i + 1) * 4 * TILE_BYTES]
                    .try_into()
                    .unwrap()
            }),
        })
    }
    /// Obtain the tile for the building marker frames.
    ///
    /// - `frame` The frame to render, decode, or advance.
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the tile if it is available.
    pub fn tile(&self, frame: usize, id: u16) -> Option<&[u8; TILE_BYTES]> {
        let index = usize::from(id.checked_sub(Self::FIRST)?);
        if index >= 4 {
            return None;
        }
        self.frames.get(frame)?[index * TILE_BYTES..(index + 1) * TILE_BYTES]
            .try_into()
            .ok()
    }
}

/// The atlas used by the battlefield module.
#[derive(Debug)]
pub struct Atlas {
    /// The terrain stored for this atlas.
    pub terrain: TileChunk,
    /// The common stored for this atlas.
    pub common: Vec<TileChunk>,
    /// Three phases, four chunks per phase. These are alternate images,
    /// not writes to mutable video memory.
    pub periodic: Vec<TileChunk>,
    /// The building markers stored for this atlas.
    pub building_markers: BuildingMarkerFrames,
    /// The color palette used for selection or rendering.
    pub palette: [u16; 64],
}
/// The dust animation occupies one tile chunk per phase.
const DUST_TILES: std::ops::Range<u16> = 1785..1791;
/// The second animation clock drives three adjacent tile chunks per phase.
const TERRAIN_ANIMATION_TILES: std::ops::Range<u16> = 1206..1233;

/// Check that equal-sized chunks cover one animation bank exactly in order.
///
/// - `chunks` The chunks assigned to this bank in one phase.
/// - `tiles` The tile range selected by the animation clock.
///
/// Returns whether the chunk positions and lengths match the bank.
fn matches_tile_bank(chunks: &[TileChunk], tiles: std::ops::Range<u16>) -> bool {
    if chunks.is_empty() || !tiles.len().is_multiple_of(chunks.len()) {
        return false;
    }
    let size = tiles.len() / chunks.len();
    chunks.iter().enumerate().all(|(i, chunk)| {
        usize::from(chunk.first) == usize::from(tiles.start) + i * size && chunk.count() == size
    })
}

impl Atlas {
    /// Load the atlas.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the atlas on success, or the error that prevented it from being created.
    fn load(root: &dyn AssetSource) -> Result<Self> {
        let terrain = TileChunk::load(root, "terrain.4bpp", 0, TERRAIN_TILE_COUNT)?;
        let common = chunks(root, "common", COMMON_CHUNKS)?;
        let periodic = chunks(root, "periodic", PERIODIC_CHUNKS)?;
        let mut used = [false; 2048];
        for chunk in std::iter::once(&terrain).chain(&common) {
            for slot in
                &mut used[usize::from(chunk.first)..usize::from(chunk.first) + chunk.count()]
            {
                if *slot {
                    return Err(invalid("overlapping static tile chunks"));
                }
                *slot = true;
            }
        }
        for phase in periodic.chunks_exact(4) {
            let (dust, terrain) = phase.split_at(1);
            if !matches_tile_bank(dust, DUST_TILES)
                || !matches_tile_bank(terrain, TERRAIN_ANIMATION_TILES)
            {
                return Err(invalid("invalid periodic tile layout"));
            }
        }
        let bytes = exact(root, "palette.bin", 128)?;
        let mut palette = [0; 64];
        for (i, value) in palette.iter_mut().enumerate() {
            *value = word(&bytes, i * 2);
            if *value & !0x0eee != 0 {
                return Err(invalid("invalid battlefield palette word"));
            }
        }
        Ok(Self {
            terrain,
            common,
            periodic,
            building_markers: BuildingMarkerFrames::load(root)?,
            palette,
        })
    }
    /// Obtain the tile for the atlas.
    ///
    /// - `id` The identifier of the object to find or update.
    /// - `phase` The phase, if supplied.
    ///
    /// Returns the tile if it is available.
    pub fn tile(&self, id: u16, phase: Option<usize>) -> Option<&[u8; TILE_BYTES]> {
        if let Some(p) = phase {
            if p >= 3 {
                return None;
            }
            if let Some(tile) = self.periodic[p * 4..p * 4 + 4]
                .iter()
                .find_map(|chunk| chunk.tile(id))
            {
                return Some(tile);
            }
        }
        self.terrain
            .tile(id)
            .or_else(|| self.common.iter().find_map(|chunk| chunk.tile(id)))
    }
    /// Resolve the two independently timed source tile-bank groups.
    ///
    /// - `id` The identifier of the object to find or update.
    /// - `phases` The phases used by this operation.
    ///
    /// Returns the animated tile if it is available.
    pub fn animated_tile(&self, id: u16, phases: [Option<usize>; 2]) -> Option<&[u8; TILE_BYTES]> {
        let phase = if DUST_TILES.contains(&id) {
            phases[0]
        } else if TERRAIN_ANIMATION_TILES.contains(&id) {
            phases[1]
        } else {
            None
        };
        self.tile(id, phase)
    }

    /// Map art uses a single complete marker frame, independently of
    /// the two other animated terrain banks. A terrain reload restores
    /// the base marker image until the next periodic publication.
    ///
    /// - `id` The identifier of the object to find or update.
    /// - `phases` The phases used by this operation.
    /// - `marker_frame` The marker frame used by this operation.
    ///
    /// Returns the tile if it is available.
    pub fn map_tile(
        &self,
        id: u16,
        phases: [Option<usize>; 2],
        marker_frame: impl Into<Option<usize>>,
    ) -> Option<&[u8; TILE_BYTES]> {
        if (BuildingMarkerFrames::FIRST..BuildingMarkerFrames::FIRST + 4).contains(&id) {
            if let Some(frame) = marker_frame.into() {
                return self.building_markers.tile(frame, id);
            }
        }
        self.animated_tile(id, phases)
    }

    /// Obtain the color for the atlas.
    ///
    /// - `palette` The color palette used for selection or rendering.
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns the color values in the order shown by the signature.
    pub(super) fn color(&self, palette: u8, index: u8) -> [u8; 3] {
        color_rgb(self.palette[usize::from(palette) * 16 + usize::from(index)])
    }
}

/// Loaded battlefield resources used by this subsystem.
#[derive(Debug)]
pub struct BattlefieldAssets {
    /// The maps stored for this battlefield assets.
    pub maps: Vec<MapTemplate>,
    /// The atlas stored for this battlefield assets.
    pub atlas: Atlas,
    /// The metatiles stored for this battlefield assets.
    pub metatiles: Vec<[TileRef; 16]>,
    /// The classes stored for this battlefield assets.
    pub classes: Vec<i8>,
    /// The sprites stored for this battlefield assets.
    pub sprites: Sprites,
    /// The animations stored for this battlefield assets.
    pub animations: Animations,
}
impl BattlefieldAssets {
    /// Load the battlefield assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the battlefield assets on success, or the error that prevented it from being created.
    pub fn load(root: &Path) -> Result<Self> {
        Self::load_from(&FileAssets(root))
    }
    /// Load the from.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the battlefield assets on success, or the error that prevented it from being created.
    pub fn load_from(root: &dyn AssetSource) -> Result<Self> {
        let maps = (1..=MAP_COUNT)
            .map(|id| MapTemplate::load(root, id))
            .collect::<Result<_>>()?;
        let atlas = Atlas::load(root)?;
        let data = exact(root, "metatiles.bin", METATILE_COUNT * 32)?;
        let metatiles: Vec<_> = data
            .chunks_exact(32)
            .map(|row| std::array::from_fn(|i| TileRef(word(row, i * 2))))
            .collect();
        if metatiles
            .iter()
            .flatten()
            .any(|tile| atlas.terrain.tile(tile.id()).is_none())
        {
            return Err(invalid("metatile refers outside terrain atlas"));
        }
        let classes: Vec<i8> = exact(root, "classes.bin", METATILE_COUNT)?
            .into_iter()
            .map(|b| b as i8)
            .collect();
        if classes.iter().any(|c| !(-1..=14).contains(c)) {
            return Err(invalid("invalid terrain class"));
        }
        let sprites = Sprites::load(root, &atlas)?;
        let animations = Animations::load(root, &sprites)?;
        Ok(Self {
            maps,
            atlas,
            metatiles,
            classes,
            sprites,
            animations,
        })
    }
    /// Obtain the map for the battlefield assets.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the map if it is available.
    pub fn map(&self, id: usize) -> Option<&MapTemplate> {
        self.maps.get(id.checked_sub(1)?)
    }
    /// The original reveal preference suppresses overlay patterns 52..127
    /// (the source compares the doubled pattern index with 0x67). It is
    /// a presentation-only preference, not a change to terrain visibility.
    ///
    /// - `overlay` The overlay used by this operation.
    /// - `hide_shroud` Whether to hide shroud.
    ///
    /// Returns the displayed overlay.
    pub fn displayed_overlay(overlay: u8, hide_shroud: bool) -> u8 {
        if hide_shroud && (52..128).contains(&overlay) {
            0
        } else {
            overlay
        }
    }

    /// Ground and overlay share the same pattern catalog. The caller
    /// chooses whether the overlay is suppressed by the game state.
    ///
    /// - `ground` The ground used by this operation.
    /// - `overlay` The overlay used by this operation.
    ///
    /// Returns the cell patterns if it is available.
    pub fn cell_patterns(
        &self,
        ground: u16,
        overlay: u8,
    ) -> Option<(&[TileRef; 16], &[TileRef; 16])> {
        if overlay >= 128 {
            return None;
        }
        Some((
            self.metatiles.get(usize::from(ground))?,
            self.metatiles.get(usize::from(overlay))?,
        ))
    }
    /// Source terrain classification: class 13 in the overlay wins.
    ///
    /// - `ground` The ground used by this operation.
    /// - `overlay` The overlay used by this operation.
    ///
    /// Returns the terrain class if it is available.
    pub fn terrain_class(&self, ground: u16, overlay: u8) -> Option<i8> {
        if overlay >= 128 {
            return None;
        }
        let base = *self.classes.get(usize::from(ground))?;
        let over = *self.classes.get(usize::from(overlay))?;
        Some(if over == 13 { over } else { base })
    }
    /// A 32x32 RGB ground preview (no fog, entities, or compositing).
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the metatile RGB if it is available.
    pub fn metatile_rgb(&self, id: usize) -> Option<Vec<u8>> {
        let mut rgb = vec![0; 32 * 32 * 3];
        for (n, t) in self.metatiles.get(id)?.iter().copied().enumerate() {
            let tile = self.atlas.tile(t.id(), None)?;
            for y in 0..8 {
                for x in 0..8 {
                    let v = pixel(
                        tile,
                        if t.flip_x() { 7 - x } else { x },
                        if t.flip_y() { 7 - y } else { y },
                    );
                    let at = ((n / 4 * 8 + y) * 32 + n % 4 * 8 + x) * 3;
                    rgb[at..at + 3].copy_from_slice(&self.atlas.color(t.palette(), v));
                }
            }
        }
        Some(rgb)
    }
    /// PPM preview of the template itself, not a simulated mission.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the ppm if it is available.
    pub fn map_ppm(&self, id: usize) -> Option<Vec<u8>> {
        let map = self.map(id)?;
        let width = map.side * 32;
        let mut out = format!("P6\n{width} {width}\n255\n").into_bytes();
        let start = out.len();
        out.resize(start + width * width * 3, 0);
        for (i, cell) in map.cells.iter().copied().enumerate() {
            let cell = match cell {
                0xb0 => 0x7f,
                0xc0 => 0xbf,
                v => v,
            };
            let rgb = self.metatile_rgb(usize::from(cell))?;
            for y in 0..32 {
                let at = start + ((i / map.side * 32 + y) * width + i % map.side * 32) * 3;
                out[at..at + 96].copy_from_slice(&rgb[y * 96..(y + 1) * 96]);
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sprites::SpritePiece;

    #[test]
    fn animation_chunks_must_partition_the_bank_in_order() {
        let chunk = |first, count| TileChunk {
            first,
            bytes: vec![0; TILE_BYTES * count],
        };
        let mut bank = [chunk(40, 3), chunk(43, 3), chunk(46, 3)];
        assert!(matches_tile_bank(&bank, 40..49));
        assert!(!matches_tile_bank(&bank, 40..50));
        bank.swap(1, 2);
        assert!(!matches_tile_bank(&bank, 40..49));
        bank.swap(1, 2);
        bank[0] = chunk(40, 2);
        assert!(!matches_tile_bank(&bank, 40..49));
    }

    #[test]
    fn indexed_pixels_and_column_major_sprite_preview() {
        let mut bytes = Vec::new();
        for color in 1..=4 {
            bytes.extend([color * 17; 32]);
        }
        let atlas = Atlas {
            terrain: TileChunk { first: 0, bytes },
            common: Vec::new(),
            periodic: Vec::new(),
            building_markers: BuildingMarkerFrames {
                frames: [[0; 4 * TILE_BYTES]; 8],
            },
            palette: std::array::from_fn(|i| (i as u16 & 7) << 1),
        };
        let piece = SpritePiece {
            cull_width: 16,
            cull_height: 16,
            x: 0,
            y: 0,
            size: 0x500,
            tile: TileRef(0),
        };
        let image = piece.rgba(&atlas, None, None, None).unwrap();
        let at = |x: usize, y: usize| (y * 16 + x) * 4;
        for (x, y, c) in [(0, 0, 1), (0, 8, 2), (8, 0, 3), (8, 8, 4)] {
            assert_eq!(
                &image[at(x, y)..at(x, y) + 4],
                &[(c * 255u16 / 7) as u8, 0, 0, 255]
            );
        }
        let flipped = SpritePiece {
            tile: TileRef(0x1800),
            ..piece
        };
        let image = flipped.rgba(&atlas, None, None, None).unwrap();
        assert_eq!(&image[..4], &[(4 * 255u16 / 7) as u8, 0, 0, 255]);
    }

    #[test]
    fn centered_templates_keep_and_normalize_outer_cells() {
        let map = MapTemplate {
            side: 32,
            cells: vec![0xc0; 1024],
        };
        let mut cells = [0xb0; 4096];
        map.apply(&mut cells);
        assert_eq!(cells[0], 0x7f);
        assert_eq!(cells[16 * 64 + 16], 0xbf);
        assert_eq!(cells[47 * 64 + 47], 0xbf);
        assert_eq!(cells[48 * 64 + 48], 0x7f);
    }
}

#[cfg(any(test, feature = "test-support"))]
impl BuildingMarkerFrames {
    /// Construct patterned marker frames.
    ///
    /// Returns the marker table used by the fixture atlas.
    pub(crate) fn synthetic() -> Self {
        Self {
            frames: std::array::from_fn(|frame| {
                std::array::from_fn(|i| (0x16 + (i * 11 + frame * 7) % 219) as u8)
            }),
        }
    }
}

#[cfg(test)]
pub(crate) mod format_tests;
