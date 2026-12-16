//! Typed faction art and territory records from the extracted resource pack.
//! The loader normalizes geometry into local coordinates.
#[cfg(test)]
pub(crate) mod tests;

use super::{bad, wrap_text, TextKind};
use crate::{
    assets::{read, text, AssetSource, Result},
    battlefield::TileRef,
    mission::House,
};

/// Cols used by art.
const COLS: usize = 33;
/// Rows used by art.
const ROWS: usize = 14;
/// Bank bytes used by art.
pub(super) const BANK_BYTES: usize = COLS * ROWS * 32;
/// Region stride used by art.
pub(super) const REGION_STRIDE: usize = 112;
// Largest stock selected shape and zoom footprint, expressed as a flat
// sample surface rather than a console scratch buffer.
/// Region pixel count used to bound this operation.
pub const REGION_PIXEL_COUNT: usize = 12672;

/// Obtain the exact for the art.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
/// - `len` The number of elements to read or process.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
fn exact(root: &dyn AssetSource, path: &str, len: usize) -> Result<Vec<u8>> {
    let data = read(root, path)?;
    if data.len() != len {
        return Err(bad(path));
    }
    Ok(data.into_owned())
}
/// Obtain the word for the art.
///
/// - `b` The second operand.
/// - `at` The at used by this operation.
///
/// Returns the word.
fn word(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}
/// Obtain the palette for the art.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn palette(root: &dyn AssetSource, path: &str) -> Result<[u16; 64]> {
    let bytes = exact(root, path, 128)?;
    let values = std::array::from_fn(|i| word(&bytes, i * 2));
    if values.iter().any(|v| v & !0xeee != 0) {
        return Err(bad("briefing palette"));
    }
    Ok(values)
}
/// Parse the art.
///
/// - `value` The value supplied for conversion or assignment.
///
/// Returns the art on success, or the error that prevented it from being created.
fn parse<T: std::str::FromStr>(value: &str) -> Result<T> {
    value.parse().map_err(|_| bad("briefing table number"))
}
/// Obtain the table for the art.
///
/// - `data` The data to process.
/// - `header` The header used by this operation.
///
/// Returns an iterator over the matching entries, or an error if the operation cannot complete.
fn table<'a>(data: &'a str, header: &str) -> Result<impl Iterator<Item = &'a str>> {
    let mut lines = data.lines();
    if lines.next() != Some(header) {
        return Err(bad("briefing table header"));
    }
    Ok(lines)
}

/// The mentat piece used by the art module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MentatPiece {
    /// The horizontal coordinate.
    pub x: i16,
    /// The vertical coordinate.
    pub y: i16,
    /// The columns stored for this mentat piece.
    pub columns: u8,
    /// The rows stored for this mentat piece.
    pub rows: u8,
    /// The tile index or descriptor to inspect or draw.
    pub tile: TileRef,
}
impl MentatPiece {
    /// Project a choice overlay piece into screen coordinates.
    /// Returns the piece at the position used by briefing presentation.
    pub(crate) fn on_choice_screen(mut self) -> Self {
        self.x += 320;
        self.y += 128;
        self
    }

    /// Decode the mentat piece.
    ///
    /// - `data` The data to process.
    ///
    /// Returns the mentat piece on success, or the error that prevented it from being created.
    fn decode(data: &[u8]) -> Result<Self> {
        let size = word(data, 2);
        let x = word(data, 6) as i16;
        let y = word(data, 0) as i16;
        if !(0..512).contains(&x) || !(0..512).contains(&y) {
            return Err(bad("briefing sprite position"));
        }
        Ok(Self {
            x: x - 128,
            y: y - 128,
            columns: ((size >> 10) & 3) as u8 + 1,
            rows: ((size >> 8) & 3) as u8 + 1,
            tile: TileRef(word(data, 4)),
        })
    }
}

/// Find the option drawn under the pointer using the two rows of button sprites.
/// - `pieces` The Mentat sprite list, including the marker and both button rows.
/// - `point` The pointer in logical screen coordinates.
/// Returns the upper or lower choice index if a button is hit.
pub(super) fn choice_button_at(pieces: &[MentatPiece], point: (i32, i32)) -> Option<u8> {
    let (x, y) = point;
    let buttons = pieces.get(3..9)?;
    let center = |piece: &MentatPiece| i32::from(piece.y) + i32::from(piece.rows) * 4;
    let split = (buttons.iter().map(center).min()? + buttons.iter().map(center).max()?) / 2;
    buttons.iter().find_map(|piece| {
        let placed = piece.on_choice_screen();
        let left = i32::from(placed.x);
        let top = i32::from(placed.y);
        ((left..left + i32::from(placed.columns) * 8).contains(&x)
            && (top..top + i32::from(placed.rows) * 8).contains(&y))
            .then_some(u8::from(center(piece) > split))
    })
}

/// The mission texts used by the art module.
#[derive(Debug)]
struct MissionTexts {
    /// The briefing stored for this mission texts.
    briefing: Vec<Vec<u8>>,
    /// The details stored for this mission texts.
    details: Vec<Vec<u8>>,
    /// The victory stored for this mission texts.
    victory: Vec<Vec<u8>>,
    /// The defeat stored for this mission texts.
    defeat: Vec<Vec<u8>>,
}
/// The mentat art used by the art module.
#[derive(Debug)]
pub struct MentatArt {
    /// The base stored for this mentat art.
    pub base: [Vec<u8>; 3],
    /// The primary stored for this mentat art.
    pub primary: [Vec<u8>; 5],
    /// The speech stored for this mentat art.
    pub speech: [Vec<u8>; 5],
    /// The pieces stored for this mentat art.
    pub pieces: Vec<MentatPiece>,
    /// The colors stored for this mentat art.
    pub colors: [u16; 64],
    /// Oscillation count recorded for this mentat art.
    pub oscillation_count: u8,
    /// The introduction stored for this mentat art.
    introduction: Vec<Vec<u8>>,
    /// The missions stored for this mentat art.
    missions: Vec<MissionTexts>,
}
impl MentatArt {
    /// Load the mentat art.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `house` The house selected for this operation.
    /// - `template` The template used by this operation.
    /// - `offsets` The offsets used by this operation.
    ///
    /// Returns the mentat art on success, or the error that prevented it from being created.
    fn load(
        root: &dyn AssetSource,
        house: usize,
        template: &[MentatPiece],
        offsets: &[u8],
    ) -> Result<Self> {
        let dir = format!("campaign/mentat/{house}");
        let base = [
            exact(root, &format!("{dir}/base-0.4bpp"), 4032)?,
            exact(root, &format!("{dir}/base-1.4bpp"), 4032)?,
            exact(root, &format!("{dir}/base-2.4bpp"), 2304)?,
        ];
        let frames = |family: &str, len| -> Result<[Vec<u8>; 5]> {
            (0..5)
                .map(|i| exact(root, &format!("{dir}/{family}-{i}.4bpp"), len))
                .collect::<Result<Vec<_>>>()?
                .try_into()
                .map_err(|_| bad("portrait frame count"))
        };
        let counts = exact(root, &format!("{dir}/layout-index.bin"), 3)?;
        if counts[0] != 5 || counts[1] != 5 || counts[2] > 5 {
            return Err(bad("portrait layout count"));
        }
        // The geometry tables describe each frame's logical update area.
        // Retain validation of those source resources even though the
        // sprite composition already identifies the affected frame banks.
        for (family, count) in counts.iter().copied().enumerate() {
            if count != 0 {
                let bytes = exact(
                    root,
                    &format!("{dir}/layout-{family}.bin"),
                    usize::from(count) * 8,
                )?;
                for row in bytes.chunks_exact(8) {
                    let (x, y, w, h) = (word(row, 0), word(row, 2), word(row, 4), word(row, 6));
                    if x >= 64 || y >= 32 || w == 0 || h == 0 || x + w > 64 || y + h > 32 {
                        return Err(bad("portrait update geometry"));
                    }
                }
            }
        }
        let mut pieces = template.to_vec();
        for (group, range) in [9..11, 11..15].into_iter().enumerate() {
            let at = (group * 3 + house) * 4;
            let dx = word(offsets, at) as i16;
            let dy = word(offsets, at + 2) as i16;
            for p in &mut pieces[range] {
                p.x += dx;
                p.y += dy;
            }
        }
        let source = |name: &str| -> Result<Vec<Vec<u8>>> {
            wrap_text(
                &read(root, &format!("campaign/text/{house}/{name}.txt"))?,
                36,
            )
        };
        let missions = (1..=9)
            .map(|stage| {
                Ok(MissionTexts {
                    briefing: source(&format!("{stage:02}-briefing"))?,
                    details: source(&format!("{stage:02}-details"))?,
                    victory: source(&format!("{stage:02}-victory"))?,
                    defeat: source(&format!("{stage:02}-defeat"))?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            base,
            primary: frames("primary", 576)?,
            speech: frames("speech", 1120)?,
            pieces,
            colors: palette(root, &format!("{dir}/palette.bin"))?,
            oscillation_count: counts[2],
            introduction: source("introduction")?,
            missions,
        })
    }
}

/// The shape used by the art module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shape {
    /// The columns stored for this shape.
    columns: usize,
    /// The rows stored for this shape.
    rows: usize,
}
/// The piece used by the art module.
#[derive(Debug, Clone, Copy)]
struct Piece {
    /// The horizontal coordinate.
    x: usize,
    /// The vertical coordinate.
    y: usize,
    /// The shape stored for this piece.
    shape: Shape,
    /// The first tile stored for this piece.
    first_tile: usize,
}
/// The region art used by the art module.
#[derive(Debug)]
struct RegionArt {
    /// The pieces stored for this region art.
    pieces: Vec<Piece>,
    /// The tiles stored for this region art.
    tiles: Vec<u8>,
}
/// The territory banks used by the art module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerritoryBanks {
    /// The tiles stored for this territory banks.
    pub tiles: [Vec<u8>; 2],
}
/// The territory art used by the art module.
#[derive(Debug)]
pub struct TerritoryArt {
    /// The interiors stored for this territory art.
    interiors: Vec<RegionArt>,
    /// The outlines stored for this territory art.
    outlines: Vec<RegionArt>,
    /// The interior modes stored for this territory art.
    interior_modes: [u8; 10],
    /// The remap stored for this territory art.
    remap: [u8; 256],
    /// The bit mask used to select active bits.
    mask: [u8; 256],
    /// The normal palette stored for this territory art.
    pub normal_palette: [u16; 64],
    /// The final palette stored for this territory art.
    pub final_palette: [u16; 64],
    /// The indicators stored for this territory art.
    pub indicators: [Vec<u8>; 4],
    /// The owner colors stored for this territory art.
    owner_colors: [[u16; 6]; 4],
    /// The zoom stored for this territory art.
    zoom: [[ZoomParameters; 21]; 10],
}

/// The zoom parameters used by the art module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ZoomParameters {
    /// The scroll change stored for this zoom parameters.
    pub scroll_delta: [i16; 2],
    /// The scale stored for this zoom parameters.
    pub scale: u32,
    /// The columns stored for this zoom parameters.
    pub columns: usize,
    /// The rows stored for this zoom parameters.
    pub rows: usize,
}

/// The region piece used by the art module.
#[derive(Debug, Clone, Copy)]
pub struct RegionPiece<'a> {
    /// The horizontal coordinate.
    pub x: i16,
    /// The vertical coordinate.
    pub y: i16,
    /// The columns stored for this region piece.
    pub columns: u8,
    /// The rows stored for this region piece.
    pub rows: u8,
    /// The tiles stored for this region piece.
    pub tiles: &'a [u8],
    /// The color palette used for selection or rendering.
    pub palette: u8,
}
impl TerritoryArt {
    /// Load the territory art.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the territory art on success, or the error that prevented it from being created.
    fn load(root: &dyn AssetSource) -> Result<Self> {
        let dir = "campaign/territory";
        let data = text(root, &format!("{dir}/shapes.tsv"))?;
        let mut shapes = Vec::new();
        for line in table(&data, "shape\tcolumns\trows")? {
            let fields: Vec<_> = line.split('\t').collect();
            if fields.len() != 3 || parse::<usize>(fields[0])? != shapes.len() {
                return Err(bad("territory shape ID"));
            }
            let columns = parse::<usize>(fields[1])?;
            let rows = parse::<usize>(fields[2])?;
            if !(1..=4).contains(&columns) || !(1..=4).contains(&rows) {
                return Err(bad("territory shape dimensions"));
            }
            shapes.push(Shape { columns, rows });
        }
        if shapes.len() != 16 {
            return Err(bad("territory shape count"));
        }
        let load_group = |name: &str, total: usize| -> Result<Vec<RegionArt>> {
            let mut groups = Vec::new();
            let mut count = 0;
            for region in 0..10 {
                let path = format!("{dir}/{region:02}/{name}");
                let data = text(root, &format!("{path}.tsv"))?;
                let mut pieces = Vec::new();
                let mut first = 0;
                for line in table(&data, "x\ty\tshape\tfirst_tile")? {
                    let f: Vec<_> = line.split('\t').collect();
                    if f.len() != 4 || parse::<usize>(f[3])? != first {
                        return Err(bad("territory piece tile range"));
                    }
                    let (x, y) = (parse::<usize>(f[0])?, parse::<usize>(f[1])?);
                    let shape = *shapes
                        .get(parse::<usize>(f[2])?)
                        .ok_or_else(|| bad("territory piece shape"))?;
                    if x < 24 || y < 48 || (x - 24) % 8 != 0 || (y - 48) % 8 != 0 {
                        return Err(bad("territory alignment"));
                    }
                    let (x, y) = ((x - 24) / 8, (y - 48) / 8);
                    if x + shape.columns > COLS || y + shape.rows > ROWS {
                        return Err(bad("territory piece bounds"));
                    }
                    pieces.push(Piece {
                        x,
                        y,
                        shape,
                        first_tile: first,
                    });
                    first += shape.columns * shape.rows;
                }
                if first == 0 || count + first > total {
                    return Err(bad("territory group size"));
                }
                groups.push(RegionArt {
                    pieces,
                    tiles: exact(root, &format!("{path}.4bpp"), first * 32)?,
                });
                count += first;
            }
            if count != total {
                return Err(bad("territory tile count"));
            }
            Ok(groups)
        };
        let raw = exact(root, &format!("{dir}/interior-modes.bin"), 20)?;
        let mut interior_modes = [0; 10];
        for (i, mode) in interior_modes.iter_mut().enumerate() {
            let n = word(&raw, i * 2);
            if n > 3 {
                return Err(bad("territory interior mode"));
            }
            *mode = n as u8;
        }
        let raw_colors = exact(root, &format!("{dir}/owner-colors.bin"), 48)?;
        let owner_colors =
            std::array::from_fn(|i| std::array::from_fn(|j| word(&raw_colors, (i * 6 + j) * 2)));
        let mut zoom = [[ZoomParameters::default(); 21]; 10];
        let data = text(root, &format!("{dir}/zoom.tsv"))?;
        let mut count = 0;
        for line in table(&data, "region\tstep\tx\ty\tscale\tcolumns\trows")? {
            let f: Vec<_> = line.split('\t').collect();
            if f.len() != 7
                || count >= 210
                || parse::<usize>(f[0])? != count / 21
                || parse::<usize>(f[1])? != count % 21
            {
                return Err(bad("territory zoom identity"));
            }
            let p = ZoomParameters {
                scroll_delta: [parse::<u16>(f[2])? as i16, parse::<u16>(f[3])? as i16],
                scale: parse(f[4])?,
                columns: parse(f[5])?,
                rows: parse(f[6])?,
            };
            if !(24576..=65536).contains(&p.scale)
                || !(1..=COLS).contains(&p.columns)
                || !(1..=ROWS).contains(&p.rows)
            {
                return Err(bad("territory zoom dimensions"));
            }
            zoom[count / 21][count % 21] = p;
            count += 1;
        }
        if count != 210 || owner_colors.iter().flatten().any(|c| c & !0xeee != 0) {
            return Err(bad("territory zoom or owner palette"));
        }
        Ok(Self {
            interiors: load_group("interior", 286)?,
            outlines: load_group("outline", 578)?,
            interior_modes,
            remap: exact(root, &format!("{dir}/remap.bin"), 256)?
                .try_into()
                .unwrap(),
            mask: exact(root, &format!("{dir}/pixel-mask.bin"), 256)?
                .try_into()
                .unwrap(),
            normal_palette: palette(root, &format!("{dir}/palette-normal.bin"))?,
            final_palette: palette(root, &format!("{dir}/palette-final.bin"))?,
            indicators: (0..4)
                .map(|i| exact(root, &format!("{dir}/indicator-{i}.4bpp"), 288))
                .collect::<Result<Vec<_>>>()?
                .try_into()
                .unwrap(),
            owner_colors,
            zoom,
        })
    }

    /// Compose the two logical 33x14 tile grids in source group order.
    /// Shape tile order is column-major; destination rows are row-major.
    ///
    /// - `owners` The owners used by this operation.
    ///
    /// Returns the resulting `TerritoryBanks`, or an error if the operation cannot complete.
    pub fn compose(&self, owners: [u8; 10]) -> Result<TerritoryBanks> {
        self.compose_mask(owners, 0x3ff)
    }
    /// Compose the mask.
    ///
    /// - `owners` The owners used by this operation.
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the resulting `TerritoryBanks`, or an error if the operation cannot complete.
    pub fn compose_mask(&self, owners: [u8; 10], mask: u16) -> Result<TerritoryBanks> {
        if owners.iter().any(|&m| m > 3) {
            return Err(bad("territory owner mode"));
        }
        let mut banks = TerritoryBanks {
            tiles: std::array::from_fn(|_| vec![0; BANK_BYTES]),
        };
        for (groups, modes) in [
            (&self.interiors, self.interior_modes),
            (&self.outlines, owners),
        ] {
            for (region, (group, mode)) in groups.iter().zip(modes).enumerate() {
                if mask & (1 << (9 - region)) == 0 {
                    continue;
                }
                let bank = &mut banks.tiles[usize::from(mode / 2)];
                for p in &group.pieces {
                    for x in 0..p.shape.columns {
                        for y in 0..p.shape.rows {
                            let src = (p.first_tile + x * p.shape.rows + y) * 32;
                            let dst = ((p.y + y) * COLS + p.x + x) * 32;
                            for i in 0..32 {
                                let raw = group.tiles[src + i];
                                let b = if mode & 1 != 0 {
                                    self.remap[usize::from(raw)]
                                } else {
                                    raw
                                };
                                bank[dst + i] = (bank[dst + i] & self.mask[usize::from(b)]) | b;
                            }
                        }
                    }
                }
            }
        }
        Ok(banks)
    }

    /// Obtain the owner colors for the territory art.
    ///
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns the owner colors values in the order shown by the signature.
    pub fn owner_colors(&self, owner: u8) -> [u16; 6] {
        self.owner_colors[usize::from(owner)]
    }
    /// Obtain the zoom parameters for the territory art.
    ///
    /// - `region` The region used by this operation.
    /// - `step` The step used by this operation.
    ///
    /// Returns the zoom parameters.
    pub fn zoom_parameters(&self, region: u8, step: u8) -> ZoomParameters {
        self.zoom[usize::from(region)][usize::from(step)]
    }
    /// Obtain the region origin for the territory art.
    ///
    /// - `region` The region used by this operation.
    ///
    /// Returns the region origin values in the order shown by the signature.
    pub fn region_origin(&self, region: u8) -> [i16; 2] {
        let p = self.outlines[usize::from(region)].pieces[0];
        [(24 + p.x * 8) as i16, (48 + p.y * 8) as i16]
    }
    /// Obtain the region pieces for the territory art.
    ///
    /// - `region` The region used by this operation.
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns the collection of region pieces.
    pub fn region_pieces(&self, region: u8, owner: u8) -> Vec<RegionPiece<'_>> {
        let i = usize::from(region);
        // The source sprite list gives interior pieces priority over outlines.
        let mut result = Vec::new();
        for (group, palette) in [
            (&self.interiors[i], 0),
            (&self.outlines[i], [0, 2, 1, 3][usize::from(owner)]),
        ] {
            for p in &group.pieces {
                let start = p.first_tile * 32;
                let end = start + p.shape.columns * p.shape.rows * 32;
                result.push(RegionPiece {
                    x: (24 + p.x * 8) as i16,
                    y: (48 + p.y * 8) as i16,
                    columns: p.shape.columns as u8,
                    rows: p.shape.rows as u8,
                    tiles: &group.tiles[start..end],
                    palette,
                });
            }
        }
        result
    }
    /// Unpack the selected outline, followed by the transparent interior,
    /// in the selected region's own coordinate system.
    ///
    /// - `region` The region used by this operation.
    ///
    /// Returns the resulting byte buffer, or an error if the operation cannot complete.
    pub fn region_pixels(&self, region: u8) -> Result<Vec<u8>> {
        let i = usize::from(region);
        let origin = self.outlines[i].pieces[0];
        let mut pixels = vec![0; REGION_PIXEL_COUNT];
        for group in [&self.outlines[i], &self.interiors[i]] {
            for p in &group.pieces {
                let x = (p.x as isize - origin.x as isize) * 8;
                let y = (p.y as isize - origin.y as isize) * 8;
                // Source shape coordinates are aligned and can include a
                // negative X delta, projected onto its 512-pixel canvas.
                let x = x.rem_euclid(512) as usize;
                let y = usize::try_from(y).map_err(|_| bad("region pixel Y"))?;
                for col in 0..p.shape.columns {
                    for row in 0..p.shape.rows {
                        let tile = (p.first_tile + col * p.shape.rows + row) * 32;
                        for dy in 0..8 {
                            for dx in 0..8 {
                                let b = group.tiles[tile + dy * 4 + dx / 2];
                                let c = if dx % 2 == 0 { b >> 4 } else { b & 15 };
                                let at = (y + row * 8 + dy) * REGION_STRIDE + x + col * 8 + dx;
                                let pixel = pixels
                                    .get_mut(at)
                                    .ok_or_else(|| bad("region pixel bounds"))?;
                                if c != 0 {
                                    *pixel = c;
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(pixels)
    }
}

/// The values stored in a map record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapRecord {
    /// The house selected for this operation.
    pub house: House,
    /// The campaign mission number.
    pub stage: u8,
    /// The region stored for this map record.
    pub region: u8,
    /// The scroll stored for this map record.
    pub scroll: [i16; 2],
    /// The indicator stored for this map record.
    pub indicator: u8,
    /// The focus stored for this map record.
    pub focus: [u16; 2],
    /// The owners stored for this map record.
    pub owners: [u8; 10],
}
/// The final victory backdrop is presentation-only: the adjacent source
/// words are not a deployable mission or a region index.
#[derive(Debug)]
pub struct FinalBackdrop {
    /// The house selected for this operation.
    pub house: House,
    /// The raw region stored for this final backdrop.
    pub raw_region: u16,
    /// The scroll stored for this final backdrop.
    pub scroll: [i16; 2],
    /// Raw indicator offset recorded for this final backdrop.
    pub raw_indicator_offset: u16,
    /// The indicator stored for this final backdrop.
    pub indicator: Vec<u8>,
    /// The owners stored for this final backdrop.
    pub owners: [u8; 10],
}
/// Loaded briefing resources used by this subsystem.
#[derive(Debug)]
pub struct BriefingAssets {
    /// The houses stored for this briefing assets.
    houses: Vec<MentatArt>,
    /// The records stored for this briefing assets.
    records: Vec<MapRecord>,
    /// The final backdrops stored for this briefing assets.
    final_backdrops: [FinalBackdrop; 3],
    /// The territory stored for this briefing assets.
    pub territory: TerritoryArt,
    /// The marker stored for this briefing assets.
    pub marker: Vec<u8>,
    /// The mission buttons stored for this briefing assets.
    pub mission_buttons: Vec<u8>,
    /// The house buttons stored for this briefing assets.
    pub house_buttons: Vec<u8>,
}
impl BriefingAssets {
    /// Load the briefing assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the briefing assets on success, or the error that prevented it from being created.
    pub(in crate::campaign) fn load(root: &dyn AssetSource) -> Result<Self> {
        let dir = "campaign/mentat";
        let raw = exact(root, &format!("{dir}/layout.bin"), 328)?;
        let template = raw
            .chunks_exact(8)
            .map(MentatPiece::decode)
            .collect::<Result<Vec<_>>>()?;
        let offsets = exact(root, &format!("{dir}/house-offsets.bin"), 24)?;
        let houses = (0..3)
            .map(|h| MentatArt::load(root, h, &template, &offsets))
            .collect::<Result<Vec<_>>>()?;
        let data = text(root, "campaign/territory/campaign.tsv")?;
        let mut records = Vec::new();
        for line in table(
            &data,
            "house\tstage\tregion\tscroll_x\tscroll_y\tindicator\tfocus_x\tfocus_y\towners",
        )? {
            let f: Vec<_> = line.split('\t').collect();
            if f.len() != 9 {
                return Err(bad("territory campaign row"));
            }
            let house_id = parse::<u16>(f[0])?;
            let stage = parse::<u8>(f[1])?;
            let region = parse::<u8>(f[2])?;
            let indicator = parse::<u8>(f[5])?;
            let owners: [u8; 10] = f[8]
                .split(',')
                .map(parse::<u8>)
                .collect::<Result<Vec<_>>>()?
                .try_into()
                .map_err(|_| bad("territory ownership row"))?;
            if house_id >= 3
                || !(1..=9).contains(&stage)
                || region >= 10
                || indicator >= 4
                || owners.iter().any(|&v| v > 3)
                || records.len() != usize::from(house_id) * 9 + usize::from(stage - 1)
            {
                return Err(bad("territory campaign identity"));
            }
            records.push(MapRecord {
                house: House::from_id(house_id)?,
                stage,
                region,
                scroll: [parse(f[3])?, parse(f[4])?],
                indicator,
                focus: [parse(f[6])?, parse(f[7])?],
                owners,
            });
        }
        if records.len() != 27 {
            return Err(bad("territory campaign count"));
        }
        let final_rows = text(root, "campaign/territory/victory-final.tsv")?;
        let mut final_backdrops = Vec::new();
        for line in table(&final_rows, "house\tstage\traw_region\tscroll_x\tscroll_y\traw_indicator_offset\taligned_indicator_offset\towners")? {
            let f: Vec<_> = line.split('\t').collect();
            if f.len() != 8 || final_backdrops.len() >= 3 || parse::<usize>(f[0])? != final_backdrops.len() || parse::<u8>(f[1])? != 10 {
                return Err(bad("final victory backdrop identity"));
            }
            let house = House::from_id(parse(f[0])?)?;
            let raw_indicator_offset = parse::<u16>(f[5])?;
            let aligned = parse::<usize>(f[6])?;
            let owners: [u8; 10] = f[7].split(',').map(parse::<u8>).collect::<Result<Vec<_>>>()?.try_into().map_err(|_| bad("final victory ownership row"))?;
            if aligned != usize::from(raw_indicator_offset & !1) || aligned + 288 > 1152 || owners.iter().any(|&v| v > 3) {
                return Err(bad("final victory backdrop data"));
            }
            final_backdrops.push(FinalBackdrop {
                house,
                raw_region: parse(f[2])?,
                scroll: [parse(f[3])?, parse(f[4])?],
                raw_indicator_offset,
                indicator: exact(root, &format!("campaign/territory/victory-final-{}.4bpp", house.id()), 288)?,
                owners,
            });
        }
        let final_backdrops = final_backdrops
            .try_into()
            .map_err(|_| bad("final victory backdrop count"))?;
        Ok(Self {
            houses,
            records,
            final_backdrops,
            territory: TerritoryArt::load(root)?,
            marker: exact(root, &format!("{dir}/choice-marker.4bpp"), 640)?,
            mission_buttons: exact(root, &format!("{dir}/mission-buttons.4bpp"), 1280)?,
            house_buttons: exact(root, &format!("{dir}/house-buttons.4bpp"), 1280)?,
        })
    }
    /// Obtain the house for the briefing assets.
    ///
    /// - `house` The house selected for this operation.
    ///
    /// Returns the resulting `MentatArt`, or an error if the operation cannot complete.
    pub fn house(&self, house: House) -> Result<&MentatArt> {
        self.houses
            .get(house.id())
            .ok_or_else(|| bad("briefing house"))
    }
    /// Obtain the record for the briefing assets.
    ///
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the resulting `MapRecord`, or an error if the operation cannot complete.
    pub fn record(&self, house: House, stage: u8) -> Result<&MapRecord> {
        if house.id() >= 3 || !(1..=9).contains(&stage) {
            return Err(bad("briefing stage"));
        }
        Ok(&self.records[house.id() * 9 + usize::from(stage - 1)])
    }
    /// Obtain the phrases for the briefing assets.
    ///
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    pub fn phrases(&self, house: House, stage: u8, kind: TextKind) -> Result<&[Vec<u8>]> {
        let h = self.house(house)?;
        if kind == TextKind::Introduction {
            return Ok(&h.introduction);
        }
        let m = h
            .missions
            .get(usize::from(
                stage.checked_sub(1).ok_or_else(|| bad("briefing stage"))?,
            ))
            .ok_or_else(|| bad("briefing stage"))?;
        Ok(match kind {
            TextKind::Introduction => unreachable!(), // coverage-exclude: Introduction is handled before accessing mission text.
            TextKind::Briefing => &m.briefing,
            TextKind::Details => &m.details,
            TextKind::Victory => &m.victory,
            TextKind::Defeat => &m.defeat,
        })
    }
    /// Obtain the final backdrop for the briefing assets.
    ///
    /// - `house` The house selected for this operation.
    ///
    /// Returns the resulting `FinalBackdrop`, or an error if the operation cannot complete.
    pub fn final_backdrop(&self, house: House) -> Result<&FinalBackdrop> {
        self.final_backdrops
            .get(house.id())
            .ok_or_else(|| bad("final victory house"))
    }
    /// Obtain the backdrop owners for the briefing assets.
    ///
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    pub fn backdrop_owners(&self, house: House, stage: u8) -> Result<[u8; 10]> {
        if stage == 10 {
            Ok(self.final_backdrop(house)?.owners)
        } else {
            Ok(self.record(house, stage)?.owners)
        }
    }
    /// Obtain the colors for the briefing assets.
    ///
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    pub fn colors(&self, house: House, stage: u8) -> Result<[u16; 64]> {
        self.record(house, stage)?;
        self.backdrop_colors(house, stage)
    }
    /// Obtain the backdrop colors for the briefing assets.
    ///
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    pub fn backdrop_colors(&self, house: House, stage: u8) -> Result<[u16; 64]> {
        self.backdrop_owners(house, stage)?;
        let map = if stage == 9 {
            &self.territory.final_palette
        } else {
            &self.territory.normal_palette
        };
        let h = self.house(house)?;
        Ok(std::array::from_fn(|i| {
            if i < 32 {
                (map[i] >> 1) & 0x666
            } else {
                h.colors[i - 32]
            }
        }))
    }
}

#[cfg(any(test, feature = "test-support"))]
impl BriefingAssets {
    /// Install authored sprites for a test house.
    /// - `house` The house whose Mentat is displayed.
    /// - `pieces` The synthetic sprites in display order.
    #[cfg(test)]
    pub(super) fn set_test_mentat_pieces(&mut self, house: House, pieces: Vec<MentatPiece>) {
        self.houses[house.id()].pieces = pieces;
    }

    /// Construct authored briefing graphics.
    ///
    /// Returns the briefing and territory assets.
    pub(crate) fn synthetic() -> Self {
        let palette = crate::test_fixtures::palette();
        let intro = || vec![b"Training at the outpost.".to_vec()];
        Self {
            houses: (0..3)
                .map(|i| MentatArt {
                    base: std::array::from_fn(|j| {
                        crate::test_fixtures::tiles(72 + (i + j) as u16, 1).bytes
                    }),
                    primary: std::array::from_fn(|_| vec![0x36; 32]),
                    speech: std::array::from_fn(|_| vec![0x47; 32]),
                    pieces: vec![MentatPiece {
                        x: 8,
                        y: 8,
                        columns: 1,
                        rows: 1,
                        tile: TileRef(0),
                    }],
                    colors: palette,
                    oscillation_count: 2,
                    introduction: intro(),
                    missions: (1..=9)
                        .map(|stage| MissionTexts {
                            briefing: vec![format!("Training mission {stage}.").into_bytes()],
                            details: vec![b"Secure the practice field.".to_vec()],
                            victory: vec![b"Exercise complete.".to_vec()],
                            defeat: vec![b"Rally at the outpost.".to_vec()],
                        })
                        .collect(),
                })
                .collect(),
            records: House::ALL[..3]
                .iter()
                .copied()
                .flat_map(|house| {
                    (1..=9).map(move |stage| MapRecord {
                        house,
                        stage,
                        region: 0,
                        scroll: [0, 0],
                        indicator: 0,
                        focus: [128, 96],
                        owners: [house.id() as u8; 10],
                    })
                })
                .collect(),
            final_backdrops: std::array::from_fn(|i| FinalBackdrop {
                house: House::ALL[i],
                raw_region: 0,
                scroll: [0, 0],
                raw_indicator_offset: 0,
                indicator: vec![0x29; 32],
                owners: [0; 10],
            }),
            territory: TerritoryArt {
                interiors: Vec::new(),
                outlines: Vec::new(),
                interior_modes: [0; 10],
                remap: std::array::from_fn(|i| i as u8),
                mask: [0xf; 256],
                normal_palette: palette,
                final_palette: palette,
                indicators: std::array::from_fn(|i| vec![0x59 + i as u8; 32]),
                owner_colors: [[0x222, 0x444, 0x666, 0x888, 0xaaa, 0xccc]; 4],
                zoom: [[ZoomParameters::default(); 21]; 10],
            },
            marker: vec![0x57; 32],
            mission_buttons: vec![0x68; 32],
            house_buttons: vec![0x79; 32],
        }
    }
}
