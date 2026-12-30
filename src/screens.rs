//! File-only catalog of stock screen tile banks, maps and presentation data.
//! Selector IDs are semantic resource keys, not source addresses.
use crate::assets::{read, sha256_hex, AssetError, AssetSource, FileAssets, Result};
use crate::battlefield::sprites::SpriteFrame;
use std::{collections::BTreeMap, path::Path};

/// Screen count used to bound this operation.
pub const SCREEN_COUNT: usize = 15;
/// Tile banks used by screens.
pub const TILE_BANKS: [u8; 10] = [0, 1, 4, 5, 6, 7, 9, 10, 11, 12];
/// Map banks used by screens.
pub const MAP_BANKS: [u8; 11] = [0, 1, 5, 6, 7, 8, 9, 10, 11, 12, 13];
/// Palette banks used by screens.
pub const PALETTE_BANKS: [u8; 7] = [0, 1, 4, 7, 9, 11, 12];

/// Obtain the bad for the screens.
///
/// - `reason` Cause recorded in the error or status report.
///
/// Returns the bad.
fn bad(reason: impl Into<String>) -> AssetError {
    AssetError::invalid(format!("screen assets: {}", reason.into()))
}
/// Obtain the bytes for the screens.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
/// - `size` The size used by this operation.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
fn bytes(root: &dyn AssetSource, path: &str, size: usize) -> Result<Vec<u8>> {
    let data = read(root, path)?;
    if data.len() != size {
        return Err(bad(format!("{path}: expected {size} bytes")));
    }
    Ok(data.into_owned())
}
/// Obtain the words for the screens.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
/// - `count` The number of records or iterations to process.
///
/// Returns the resulting collection of `u16` records, or an error if the operation cannot complete.
fn words(root: &dyn AssetSource, path: &str, count: usize) -> Result<Vec<u16>> {
    Ok(bytes(root, path, count * 2)?
        .chunks_exact(2)
        .map(|v| u16::from_be_bytes([v[0], v[1]]))
        .collect())
}
/// Obtain the colors for the screens.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
/// - `count` The number of records or iterations to process.
///
/// Returns the resulting collection of `u16` records, or an error if the operation cannot complete.
fn colors(root: &dyn AssetSource, path: &str, count: usize) -> Result<Vec<u16>> {
    let values = words(root, path, count)?;
    if values.iter().any(|v| v & !0x0eee != 0) {
        return Err(bad(format!("{path}: invalid palette color")));
    }
    Ok(values)
}
/// Obtain the labels for the screens.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
/// - `count` The number of records or iterations to process.
///
/// Returns the resulting collection of `String` records, or an error if the operation cannot complete.
fn labels(root: &dyn AssetSource, path: &str, count: usize) -> Result<Vec<String>> {
    let data = read(root, path)?;
    let body = data
        .strip_suffix(&[0])
        .ok_or_else(|| bad("unterminated labels"))?;
    let parts: Vec<_> = body.split(|&b| b == 0).collect();
    if parts.len() != count
        || parts
            .iter()
            .any(|s| s.is_empty() || s.len() > 64 || s.iter().any(|b| !(32..=126).contains(b)))
    {
        return Err(bad(format!("{path}: invalid labels")));
    }
    parts
        .into_iter()
        .map(|s| String::from_utf8(s.to_vec()).map_err(|_| bad("label encoding")))
        .collect()
}

/// Source-declared upload length and actual decoded prefix. Four banks
/// retain earlier scratch bytes after a short final decode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkLength {
    /// The declared stored for this chunk length.
    pub declared: u16,
    /// The decoded stored for this chunk length.
    pub decoded: u16,
}
/// The tile bank used by the screens module.
#[derive(Debug, Clone)]
pub struct TileBank {
    /// The byte sequence to read, copy, or interpret.
    pub bytes: Vec<u8>,
    /// The chunks stored for this tile bank.
    pub chunks: Vec<ChunkLength>,
}
impl TileBank {
    /// Read a tile bank and validate each decoded prefix against the upload size.
    ///
    /// - `root` Source of the screen resources.
    /// - `path` Packed tile data, including any retained bytes.
    /// - `meta` Big-endian pairs of declared and decoded byte counts.
    ///
    /// Returns the bank or an error for an inconsistent upload or retained tail.
    fn load(root: &dyn AssetSource, path: &str, meta: &str) -> Result<Self> {
        /// Maximum number of bytes in a single tile upload.
        const BLOCK: usize = 4096;
        let records = read(root, meta)?;
        let data = read(root, path)?;
        let count = data.len().div_ceil(BLOCK);
        if count == 0 || records.len() != count * 4 {
            return Err(bad(format!("{meta}: invalid chunk count")));
        }
        let mut chunks = Vec::with_capacity(count);
        for (i, row) in records.chunks_exact(4).enumerate() {
            let declared = u16::from_be_bytes([row[0], row[1]]);
            let decoded = u16::from_be_bytes([row[2], row[3]]);
            let start = i * BLOCK;
            let len = usize::from(declared);
            if len != (data.len() - start).min(BLOCK) || decoded == 0 || decoded > declared {
                return Err(bad(format!("{meta}: unexpected chunk length at {i}")));
            }
            // A short final upload keeps the unused suffix of the preceding block.
            if decoded < declared {
                let prefix = usize::from(decoded);
                if i == 0
                    || i + 1 != count
                    || data[start + prefix..] != data[start - BLOCK + prefix..start - BLOCK + len]
                {
                    return Err(bad(format!(
                        "{meta}: retained screen scratch tail mismatch"
                    )));
                }
            }
            chunks.push(ChunkLength { declared, decoded });
        }
        Ok(Self {
            bytes: data.into_owned(),
            chunks,
        })
    }
}

/// Check the complete layout for the supported asset revision.
///
/// - `banks` Numbered banks in ascending ID order, followed by the logo and title.
///
/// Returns an error if any length or bank boundary differs from the supported layout.
fn validate_chunk_layout<'a>(banks: impl Iterator<Item = &'a TileBank>) -> Result<()> {
    // Prefix each bank's big-endian records with its 32-bit record count.
    let mut layout = Vec::new();
    for bank in banks {
        layout.extend_from_slice(&(bank.chunks.len() as u32).to_be_bytes());
        for chunk in &bank.chunks {
            layout.extend_from_slice(&chunk.declared.to_be_bytes());
            layout.extend_from_slice(&chunk.decoded.to_be_bytes());
        }
    }
    if sha256_hex(&layout) != "fd535d324449388c579875d1817604666a113b2121d36a78c5a9a7e29d6ef5bb" {
        return Err(bad("unsupported screen chunk layout"));
    }
    Ok(())
}

/// Map data contains the entire decoded block, including the extra 256
/// words in banks 9 and 11. Only the declared prefix is uploaded.
#[derive(Debug)]
pub struct MapBank {
    /// The words stored for this map bank.
    pub words: Vec<u16>,
    /// The declared words stored for this map bank.
    pub declared_words: usize,
}
impl MapBank {
    /// Obtain the uploaded for the map bank.
    ///
    /// Returns the uploaded.
    pub fn uploaded(&self) -> &[u16] {
        &self.words[..self.declared_words]
    }
}
/// The possible plane values used by screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
    /// The window alternative for plane.
    Window,
    /// The a alternative for plane.
    A,
    /// The b alternative for plane.
    B,
}
/// The possible palette source values used by screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteSource {
    /// The fixed alternative for palette source.
    Fixed(u8),
    /// The caller alternative for palette source.
    Caller,
    /// No value has been selected.
    None,
}
/// The screen used by the screens module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// The tile bank stored for this screen.
    pub tile_bank: u8,
    /// The map associated with this screen, when present.
    pub map: Option<(u8, Plane)>,
    /// The color palette used for selection or rendering.
    pub palette: PaletteSource,
    /// Whether shared font applies to this screen.
    pub shared_font: bool,
}
/// Loaded logo resources used by this subsystem.
#[derive(Debug)]
pub struct LogoAssets {
    /// The tiles stored for this logo assets.
    pub tiles: TileBank,
    /// The map stored for this logo assets.
    pub map: Vec<u16>,
    /// The color palette used for selection or rendering.
    pub palette: Vec<u16>,
    /// 31-color sweep; each source window consists of eleven colors.
    pub sweep: Vec<u16>,
}
/// Loaded title resources used by this subsystem.
#[derive(Debug)]
pub struct TitleAssets {
    /// The scenes stored for this title assets.
    pub scenes: Vec<TitleScene>,
    /// The current pointer position or cursor state.
    pub cursor: SpriteFrame,
    /// The font stored for this title assets.
    pub font: Vec<u8>,
    /// The choreography stored for this title assets.
    pub choreography: TileBank,
    /// The labels stored for this title assets.
    pub labels: Vec<String>,
    /// The reveal colors stored for this title assets.
    pub reveal_colors: Vec<u16>,
    /// The steady colors stored for this title assets.
    pub steady_colors: Vec<u16>,
}
/// Each coordinate is held for three display ticks. Frame changes are
/// normalized during loading; no source pointers or instructions survive.
#[derive(Debug)]
pub struct TitleScene {
    /// The frames to process.
    pub frames: Vec<SpriteFrame>,
    /// The positions stored for this title scene.
    pub positions: Vec<TitlePosition>,
}
/// The title position used by the screens module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitlePosition {
    /// The frame to render, decode, or advance.
    pub frame: usize,
    /// The horizontal coordinate.
    pub x: i16,
    /// The vertical coordinate.
    pub y: i16,
}
/// Load the title scene.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `scene` The scene used by this operation.
///
/// Returns the resulting `TitleScene`, or an error if the operation cannot complete.
fn load_title_scene(root: &dyn AssetSource, scene: usize) -> Result<TitleScene> {
    let base = format!("ui/screens/title/choreography/{scene}");
    let script = crate::assets::text(root, &format!("{base}/script.txt"))?;
    let mut lines = script.lines();
    if lines.next() != Some("D2TITLE1") {
        return Err(bad("title choreography header"));
    }
    let mut frames = Vec::new();
    for i in 0..15 {
        let f = SpriteFrame::decode(&read(root, &format!("{base}/{i:02}.frame"))?, false)?;
        if f.pieces.iter().any(|p| {
            let start = usize::from(p.tile.id());
            start < 784 || start + p.columns() * p.rows() > 1064
        }) {
            return Err(bad("title choreography sprite tile range"));
        }
        frames.push(f);
    }
    let mut positions = Vec::new();
    let mut frame = 0;
    let mut ended = false;
    for line in lines {
        if ended {
            return Err(bad("title choreography trailing command"));
        }
        let parts: Vec<_> = line.split_ascii_whitespace().collect();
        match parts.as_slice() {
            ["position", x, y] if frame < 15 && positions.len() < 30 => {
                let coord = |s: &str| {
                    s.parse::<u16>()
                        .map(|v| v as i16)
                        .map_err(|_| bad("title coordinate"))
                };
                positions.push(TitlePosition {
                    frame,
                    x: coord(x)?,
                    y: coord(y)?,
                });
            }
            ["next-frame"] if frame < 14 => frame += 1,
            ["end"] => ended = true,
            _ => return Err(bad("title choreography command")),
        }
    }
    if !ended || positions.len() != 30 || frame != 14 {
        return Err(bad("title choreography extent"));
    }
    Ok(TitleScene { frames, positions })
}
/// Loaded menu resources used by this subsystem.
#[derive(Debug)]
pub struct MenuAssets {
    /// The settings font stored for this menu assets.
    pub settings_font: Vec<u8>,
    /// The confirmation font stored for this menu assets.
    pub confirmation_font: Vec<u8>,
    /// The settings palette stored for this menu assets.
    pub settings_palette: Vec<u16>,
    /// The confirmation colors stored for this menu assets.
    pub confirmation_colors: Vec<u16>,
    /// The confirmation tiles stored for this menu assets.
    pub confirmation_tiles: Vec<u8>,
    /// The settings labels stored for this menu assets.
    pub settings_labels: Vec<String>,
    /// The confirmation labels stored for this menu assets.
    pub confirmation_labels: Vec<String>,
    /// The keyboard labels stored for this menu assets.
    pub keyboard_labels: Vec<String>,
    /// The version label stored for this menu assets.
    pub version_label: String,
    /// The settings frame stored for this menu assets.
    pub settings_frame: SpriteFrame,
    /// The settings cursor stored for this menu assets.
    pub settings_cursor: SpriteFrame,
    /// The confirmation frame stored for this menu assets.
    pub confirmation_frame: SpriteFrame,
    /// The password frame stored for this menu assets.
    pub password_frame: SpriteFrame,
    /// The password cursor stored for this menu assets.
    pub password_cursor: SpriteFrame,
    /// The password small cursor stored for this menu assets.
    pub password_small_cursor: SpriteFrame,
    /// The scroll stored for this menu assets.
    pub scroll: [u16; 7],
    /// The direction delta provided by the keyboard.
    pub keyboard: [u8; 30],
}
/// Loaded finale resources used by this subsystem.
#[derive(Debug)]
pub struct FinaleAssets {
    /// Text, LF and FF color directives, followed by a NUL repeat marker.
    pub credits: Vec<u8>,
    /// Repeat offset recorded for this finale assets.
    pub repeat_offset: usize,
    /// Four source ten-color groups (white followed by the three houses).
    pub palette_ramps: Vec<u16>,
}
/// Load the credits.
///
/// - `root` The root of the asset bundle or filesystem operation.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
fn load_credits(root: &dyn AssetSource) -> Result<Vec<u8>> {
    let data = bytes(root, "ui/screens/finale/credits.bin", 1354)?;
    let mut pos = 0;
    let mut width = 0;
    while pos < data.len() {
        let b = data[pos];
        pos += 1;
        match b {
            0 if pos == data.len() && width == 0 => return Ok(data),
            10 => width = 0,
            255 if data.get(pos).is_some_and(|c| *c <= 3) => pos += 1,
            32..=126 => {
                width += 1;
                if width > 40 {
                    return Err(bad("credit line wider than 40 characters"));
                }
            }
            _ => return Err(bad("invalid credits directive")),
        }
    }
    Err(bad("credits missing end marker"))
}
/// Loaded screen resources used by this subsystem.
#[derive(Debug)]
pub struct ScreenAssets {
    /// The screens stored for this screen assets.
    pub screens: Vec<Screen>,
    /// The tiles stored for this screen assets.
    pub tiles: BTreeMap<u8, TileBank>,
    /// The maps stored for this screen assets.
    pub maps: BTreeMap<u8, MapBank>,
    /// The palettes stored for this screen assets.
    pub palettes: BTreeMap<u8, Vec<u16>>,
    /// The shared font stored for this screen assets.
    pub shared_font: Vec<u8>,
    /// The logo stored for this screen assets.
    pub logo: LogoAssets,
    /// The title stored for this screen assets.
    pub title: TitleAssets,
    /// The menu stored for this screen assets.
    pub menu: MenuAssets,
    /// The finale stored for this screen assets.
    pub finale: FinaleAssets,
}
impl ScreenAssets {
    /// Load the screen assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the screen assets on success, or the error that prevented it from being created.
    pub fn load(root: &Path) -> Result<Self> {
        Self::load_from(&FileAssets(root))
    }
    /// Load the from.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the screen assets on success, or the error that prevented it from being created.
    pub fn load_from(root: &dyn AssetSource) -> Result<Self> {
        let mut tiles = BTreeMap::new();
        for id in TILE_BANKS {
            let path = match id {
                4 => "battlefield/terrain.4bpp".into(),
                5 => "ui/panels/product/tiles.4bpp".into(),
                6 => "ui/panels/starport/tiles.4bpp".into(),
                _ => format!("ui/screens/tiles/{id:02}.4bpp"),
            };
            let bank = TileBank::load(root, &path, &format!("ui/screens/tiles/{id:02}.chunks"))?;
            tiles.insert(id, bank);
        }
        let mut maps = BTreeMap::new();
        for id in MAP_BANKS {
            let path = match id {
                5 => "ui/panels/product/window.bin".into(),
                6 => "ui/panels/starport/window.bin".into(),
                _ => format!("ui/screens/maps/{id:02}.bin"),
            };
            let declared_words = if id >= 12 { 4096 } else { 1792 };
            let decoded_words = if matches!(id, 9 | 11) {
                2048
            } else {
                declared_words
            };
            maps.insert(
                id,
                MapBank {
                    words: words(root, &path, decoded_words)?,
                    declared_words,
                },
            );
        }
        let mut palettes = BTreeMap::new();
        for id in PALETTE_BANKS {
            let path = if id == 4 {
                "battlefield/palette.bin".into()
            } else {
                format!("ui/screens/palettes/{id:02}.bin")
            };
            palettes.insert(id, colors(root, &path, 64)?);
        }
        let index = bytes(root, "ui/screens/index.bin", SCREEN_COUNT * 5)?;
        let mut screens = Vec::new();
        for (id, row) in index.chunks_exact(5).enumerate() {
            let map = match (row[1], row[2]) {
                (255, 255) => None,
                (m, p) if maps.contains_key(&m) && p <= 2 => Some((
                    m,
                    match p {
                        0 => Plane::Window,
                        1 => Plane::A,
                        _ => Plane::B,
                    },
                )),
                _ => return Err(bad("invalid map selector")),
            };
            let palette = match row[3] {
                254 => PaletteSource::Caller,
                255 => PaletteSource::None,
                p if palettes.contains_key(&p) => PaletteSource::Fixed(p),
                _ => return Err(bad("invalid palette selector")),
            };
            if !tiles.contains_key(&row[0])
                || row[4] > 1
                || (map.is_none() != (id == 4))
                || (palette == PaletteSource::Caller) != matches!(id, 5 | 6)
                || (palette == PaletteSource::None) != (id == 14)
            {
                return Err(bad(format!("invalid screen selector {id}")));
            }
            screens.push(Screen {
                tile_bank: row[0],
                map,
                palette,
                shared_font: row[4] != 0,
            });
        }
        let shared_font = bytes(root, "ui/panels/product/font.4bpp", 4096)?;
        if shared_font != bytes(root, "ui/panels/starport/font.4bpp", 4096)? {
            return Err(bad("inconsistent shared font copies"));
        }
        let logo = LogoAssets {
            tiles: TileBank::load(
                root,
                "ui/screens/logo/tiles.4bpp",
                "ui/screens/logo/tiles.chunks",
            )?,
            map: words(root, "ui/screens/logo/map.bin", 2048)?,
            palette: colors(root, "ui/screens/logo/palette.bin", 64)?,
            sweep: colors(root, "ui/screens/logo/sweep.bin", 31)?,
        };
        let title = TitleAssets {
            scenes: (0..3)
                .map(|i| load_title_scene(root, i))
                .collect::<Result<_>>()?,
            cursor: SpriteFrame::decode(
                &bytes(root, "ui/screens/title/menu-cursor.frame", 14)?,
                false,
            )?,
            font: bytes(root, "ui/screens/title/font.4bpp", 4096)?,
            choreography: TileBank::load(
                root,
                "ui/screens/title/choreography.4bpp",
                "ui/screens/title/choreography.chunks",
            )?,
            labels: labels(root, "ui/screens/title/labels.bin", 4)?,
            reveal_colors: colors(root, "ui/screens/title/reveal.bin", 48)?,
            steady_colors: colors(root, "ui/screens/title/steady.bin", 48)?,
        };
        validate_chunk_layout(tiles.values().chain([&logo.tiles, &title.choreography]))?;
        let menu_frame = |name: &str, count: usize| {
            SpriteFrame::decode_menu(&bytes(
                root,
                &format!("ui/screens/menu/{name}.frame"),
                2 + count * 12,
            )?)
        };
        let scroll: [u16; 7] = words(root, "ui/screens/menu/pause-scroll.bin", 7)?
            .try_into()
            .unwrap();
        let keyboard: [u8; 30] = bytes(root, "ui/screens/menu/keyboard.txt", 30)?
            .try_into()
            .unwrap();
        // The editor follows the alphabet with two cursor keys and a double-width submit key.
        let [.., back, forward, submit, submit_tail] = keyboard;
        if scroll.iter().any(|&n| n == 0 || n % 4 != 0)
            || scroll.iter().sum::<u16>() != 128
            || keyboard[..26].iter().copied().ne(b'A'..=b'Z')
            || back != b'<'
            || forward != b'>'
            || submit != b'!'
            || submit_tail != submit
        {
            return Err(bad("invalid pause navigation assets"));
        }
        let menu = MenuAssets {
            settings_font: bytes(root, "ui/screens/menu/settings.4bpp", 4096)?,
            confirmation_font: bytes(root, "ui/screens/menu/confirmation.4bpp", 4096)?,
            settings_palette: colors(root, "ui/screens/menu/palette.bin", 64)?,
            confirmation_colors: colors(root, "ui/screens/menu/accent.bin", 8)?,
            confirmation_tiles: bytes(root, "ui/screens/menu/confirmation-tiles.4bpp", 96)?,
            settings_labels: labels(root, "ui/screens/menu/settings-labels.bin", 14)?,
            confirmation_labels: labels(root, "ui/screens/menu/confirmation-labels.bin", 3)?,
            keyboard_labels: labels(root, "ui/screens/menu/keyboard-labels.bin", 3)?,
            version_label: labels(root, "ui/screens/menu/version-label.bin", 1)?.remove(0),
            settings_frame: menu_frame("settings-cursor", 20)?,
            settings_cursor: menu_frame("settings-small-cursor", 1)?,
            confirmation_frame: menu_frame("confirmation-box", 26)?,
            password_frame: menu_frame("password-box", 3)?,
            password_cursor: menu_frame("password-cursor", 2)?,
            password_small_cursor: menu_frame("password-small-cursor", 2)?,
            scroll,
            keyboard,
        };
        let finale = FinaleAssets {
            credits: load_credits(root)?,
            repeat_offset: 14,
            palette_ramps: colors(root, "ui/screens/finale/ramps.bin", 40)?,
        };
        Ok(Self {
            screens,
            tiles,
            maps,
            palettes,
            shared_font,
            logo,
            title,
            menu,
            finale,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::assets::MemoryAssets;

    pub(crate) fn authored_title_choreography() -> Vec<(String, Vec<u8>)> {
        use std::fmt::Write;

        let mut parts = Vec::new();
        let mut script = String::from("D2TITLE1\n");
        for index in 0..15 {
            let frame = crate::test_fixtures::sprite_frame(817 + 9 * index);
            parts.push((format!("{index:02}.frame"), frame.encode()));
            writeln!(script, "position {} {}", 67 + index * 5, 41 + index * 3).unwrap();
            writeln!(
                script,
                "position {} {}",
                (5 - index as i16) as u16,
                53 + index * 3
            )
            .unwrap();
            if index < 14 {
                script.push_str("next-frame\n");
            }
        }
        script.push_str("end\n");
        parts.push(("script.txt".into(), script.into_bytes()));
        parts
    }

    pub(crate) fn authored_credits() -> Vec<u8> {
        use std::fmt::Write;
        let mut credits = String::new();
        for index in 0..33 {
            writeln!(credits, "Trial credit {index:02} {index:24}").unwrap();
        }
        let mut bytes = credits.into_bytes();
        bytes[..2].copy_from_slice(&[255, 2]);
        bytes.push(0);
        bytes
    }

    pub(crate) fn malformed_screen_resources() -> Vec<(&'static str, Vec<u8>, &'static str)> {
        let selectors = |invalid_row: [u8; 5]| {
            let mut bytes = vec![0xbe; SCREEN_COUNT * 5];
            bytes[..5].copy_from_slice(&invalid_row);
            bytes
        };
        vec![
            (
                "ui/screens/maps/00.bin",
                vec![0x37; 73],
                "expected 3584 bytes",
            ),
            (
                "ui/screens/palettes/00.bin",
                vec![0xa9; 128],
                "invalid palette color",
            ),
            (
                "ui/screens/index.bin",
                selectors([0, 222, 0, 0, 0]),
                "invalid map selector",
            ),
            (
                "ui/screens/index.bin",
                selectors([0, 0, 0, 219, 0]),
                "invalid palette selector",
            ),
            (
                "ui/screens/index.bin",
                selectors([0, 0, 0, 0, 4]),
                "invalid screen selector 0",
            ),
            (
                "ui/panels/starport/font.4bpp",
                vec![0x63; 4096],
                "inconsistent shared font copies",
            ),
            (
                "ui/screens/title/labels.bin",
                // provenance: Invented title labels use an empty separator field to test rejection.
                b"PRACTICE\0\0REPLAY\0OPTIONS\0".to_vec(),
                "invalid labels",
            ),
            (
                "ui/screens/logo/tiles.chunks",
                vec![0x51; 3],
                "logo/tiles.chunks: invalid chunk count",
            ),
            (
                "ui/screens/title/menu-cursor.frame",
                vec![0x71; 14],
                "invalid sprite frame length",
            ),
            (
                "ui/screens/title/choreography.chunks",
                vec![0x69; 3],
                "choreography.chunks: invalid chunk count",
            ),
            (
                "ui/screens/menu/settings-cursor.frame",
                vec![0x53; 27],
                "settings-cursor.frame: expected 242 bytes",
            ),
        ]
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn screen_loading_validates_selectors_fonts_and_labels_against_the_loaded_banks() {
        use crate::test_fixtures::ReplacedResource;

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let assets = ScreenAssets::load(&root).unwrap();
        for id in [9, 11] {
            let bank = &assets.maps[&id];
            assert_eq!(bank.words.len(), 2048);
            assert_eq!(bank.uploaded(), &bank.words[..1792]);
        }
        let base = FileAssets(&root);
        for (path, bytes, expected) in malformed_screen_resources() {
            let corrupt = ReplacedResource {
                base: &base,
                path,
                bytes: &bytes,
            };
            let error = ScreenAssets::load_from(&corrupt).unwrap_err();
            assert!(error.to_string().ends_with(expected), "{path}: {error}");
        }
    }

    #[test]
    fn title_choreography_loader_checks_tile_ranges_script_order_and_extent() {
        let load = |replace: Option<(&str, &[u8])>| {
            let mut pack = MemoryAssets::default();
            for (name, mut data) in authored_title_choreography() {
                if let Some((_, bytes)) = replace.filter(|(entry, _)| *entry == name) {
                    data = bytes.to_vec();
                }
                pack.insert(format!("ui/screens/title/choreography/0/{name}"), data)?;
            }
            load_title_scene(&pack, 0)
        };
        let title = load(None).unwrap();
        assert_eq!(title.frames.len(), 15);
        assert_eq!(title.positions.len(), 30);
        assert_eq!(
            title.positions[29],
            TitlePosition {
                frame: 14,
                x: -9,
                y: 95
            }
        );
        for (name, replacement, message) in [
            (
                "script.txt",
                &b"bad header\n"[..],
                "title choreography header",
            ),
            (
                "script.txt",
                &b"D2TITLE1\nposition bad 102\n"[..],
                "title coordinate",
            ),
            (
                "script.txt",
                &b"D2TITLE1\nunknown\n"[..],
                "title choreography command",
            ),
            (
                "script.txt",
                &b"D2TITLE1\nend\nposition 57 83\n"[..],
                "title choreography trailing command",
            ),
            (
                "script.txt",
                &b"D2TITLE1\nend\n"[..],
                "title choreography extent",
            ),
            (
                "00.frame",
                crate::test_fixtures::sprite_frame(733).encode().as_slice(),
                "title choreography sprite tile range",
            ),
        ] {
            let error = load(Some((name, replacement))).unwrap_err();
            assert!(error.to_string().ends_with(message), "{error}");
        }
    }

    #[test]
    fn credits_reject_missing_terminators_and_invalid_directives() {
        let load = |data: Vec<u8>| {
            let mut pack = MemoryAssets::default();
            pack.insert("ui/screens/finale/credits.bin".into(), data)?;
            load_credits(&pack)
        };
        let mut example = authored_credits();
        assert_eq!(load(example.clone()).unwrap(), example);
        *example.last_mut().unwrap() = b'\n';
        assert!(load(example.clone())
            .unwrap_err()
            .to_string()
            .ends_with("credits missing end marker"));
        example[1] = 17;
        assert!(load(example)
            .unwrap_err()
            .to_string()
            .ends_with("invalid credits directive"));
        let mut lines = authored_credits();
        lines[40] = b'R';
        assert!(load(lines)
            .unwrap_err()
            .to_string()
            .ends_with("credit line wider than 40 characters"));
    }

    fn load_bank(data: &[u8], lengths: &[u16]) -> Result<TileBank> {
        let mut pack = MemoryAssets::default();
        pack.insert("tiles".into(), data.to_vec()).unwrap();
        pack.insert(
            "lengths".into(),
            lengths.iter().flat_map(|v| v.to_be_bytes()).collect(),
        )
        .unwrap();
        TileBank::load(&pack, "tiles", "lengths")
    }

    #[test]
    fn short_upload_requires_the_previous_block_suffix() {
        let mut data = vec![7; 4096 + 96];
        data[4096..4096 + 32].fill(3);
        let lengths = [4096, 4096, 96, 32];
        let bank = load_bank(&data, &lengths).unwrap();
        assert_eq!(bank.bytes, data);
        assert_eq!(bank.chunks[1].decoded, 32);
        data[4096 + 32] ^= 1;
        assert!(load_bank(&data, &lengths).is_err());
        assert!(load_bank(&data[..96], &[96, 32]).is_err());
    }

    #[test]
    fn chunk_lengths_must_cover_the_data_and_bound_the_prefix() {
        assert!(load_bank(&[], &[]).is_err());
        for lengths in [&[32][..], &[32, 0], &[32, 33], &[31, 31], &[32, 32, 1, 1]] {
            assert!(load_bank(&[0; 32], lengths).is_err());
        }
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn screen_layout_rejects_a_changed_length_in_every_bank() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let screens = ScreenAssets::load(&root).unwrap();
        let mut banks: Vec<_> = screens.tiles.into_values().collect();
        banks.extend([screens.logo.tiles, screens.title.choreography]);
        for i in 0..banks.len() {
            let last = banks[i].chunks.len() - 1;
            let saved = banks[i].chunks[last].decoded;
            banks[i].chunks[last].decoded = saved - 1;
            assert!(validate_chunk_layout(banks.iter()).is_err());
            banks[i].chunks[last].decoded = saved;
        }
        validate_chunk_layout(banks.iter()).unwrap();
    }
}
