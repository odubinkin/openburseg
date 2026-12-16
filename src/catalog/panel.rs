//! Production and Starport visual resources, extracted and decoded offline.
use super::Family;
use crate::assets::{read, text, AssetError, AssetSource, FileAssets, Result};
use std::{borrow::Cow, collections::BTreeSet, path::Path};

/// Card columns used by panel.
pub const CARD_COLUMNS: usize = 12;
/// Card rows used by panel.
pub const CARD_ROWS: usize = 7;
/// Card width used by panel.
pub const CARD_WIDTH: usize = CARD_COLUMNS * 8;
/// Card height used by panel.
pub const CARD_HEIGHT: usize = CARD_ROWS * 8;

/// The possible panel values used by panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    /// The field alternative for panel.
    Field,
    /// The building alternative for panel.
    Building,
    /// The starport alternative for panel.
    Starport,
}

/// The card art used by the panel module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardArt {
    /// Kept for reference; rendering uses the actual decoded tile count.
    pub declared_upload_bytes: u16,
    /// The color palette used for selection or rendering.
    palette: [u16; 16],
    /// The map stored for this card art.
    map: [u16; CARD_COLUMNS * CARD_ROWS],
    /// The tiles stored for this card art.
    tiles: Vec<u8>,
}

/// Obtain the invalid for the panel.
///
/// - `message` The message used by this operation.
///
/// Returns the invalid.
fn invalid(message: &str) -> AssetError {
    AssetError::invalid(format!("invalid production asset: {message}"))
}
/// Obtain the words for the panel.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns an iterator over words.
fn words(bytes: &[u8]) -> impl Iterator<Item = u16> + '_ {
    bytes
        .chunks_exact(2)
        .map(|p| u16::from_be_bytes([p[0], p[1]]))
}
/// Obtain the palette for the panel.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn palette<const N: usize>(bytes: &[u8]) -> Result<[u16; N]> {
    if bytes.len() != N * 2 {
        return Err(invalid("palette length"));
    }
    let mut colors = [0; N];
    for (dst, value) in colors.iter_mut().zip(words(bytes)) {
        if value & !0x0eee != 0 {
            return Err(invalid("palette color"));
        }
        *dst = value;
    }
    Ok(colors)
}
/// Obtain the RGB for the panel.
///
/// - `color` The color used by this operation.
///
/// Returns the RGB values in the order shown by the signature.
fn rgb(color: u16) -> [u8; 3] {
    [1, 5, 9].map(|shift| ((((color >> shift) & 7) * 255) / 7) as u8)
}
impl CardArt {
    /// Shared tail start used by card art.
    const SHARED_TAIL_START: usize = 84 * 32 + 12;
    /// Shared tail bytes used by card art.
    pub(crate) const SHARED_TAIL_BYTES: usize = 20;
    /// Decode the card art.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    ///
    /// Returns the card art on success, or the error that prevented it from being created.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        /// Header used by card art.
        const HEADER: usize = 8 + 4 + 32 + CARD_COLUMNS * CARD_ROWS * 2;
        if bytes.len() < HEADER || &bytes[..8] != b"D2CARD1\n" {
            return Err(invalid("card header"));
        }
        let declared = u16::from_be_bytes([bytes[8], bytes[9]]);
        let actual = usize::from(u16::from_be_bytes([bytes[10], bytes[11]]));
        if declared == 0
            || declared > 4096
            || !declared.is_multiple_of(2)
            || actual == 0
            || actual > 4096
            || !actual.is_multiple_of(32)
            || bytes.len() != HEADER + actual
        {
            return Err(invalid("card tile length"));
        }
        let palette = palette(&bytes[12..44])?;
        let mut map = [0; CARD_COLUMNS * CARD_ROWS];
        for (dst, value) in map.iter_mut().zip(words(&bytes[44..HEADER])) {
            if value & 0xe000 != 0 || usize::from(value & 0x07ff) >= actual / 32 {
                return Err(invalid("card local tile reference"));
            }
            *dst = value;
        }
        Ok(Self {
            declared_upload_bytes: declared,
            palette,
            map,
            tiles: bytes[HEADER..].to_vec(),
        })
    }
    /// Obtain the palette for the card art.
    ///
    /// Returns the palette.
    pub fn palette(&self) -> &[u16; 16] {
        &self.palette
    }
    /// Obtain the tile map for the card art.
    ///
    /// Returns the tile map.
    pub fn tile_map(&self) -> &[u16; CARD_COLUMNS * CARD_ROWS] {
        &self.map
    }
    /// Obtain the tiles for the card art.
    ///
    /// Returns the tiles.
    pub fn tiles(&self) -> &[u8] {
        &self.tiles
    }
    /// Full canonical artwork, not a simulation of retained display memory.
    ///
    /// Returns the collection of RGB.
    pub fn render_rgb(&self) -> Vec<u8> {
        self.render_tiles(&self.tiles)
    }

    /// Retain the shared pixels.
    ///
    /// - `tail` The tail to update.
    pub(crate) fn retain_shared_pixels(&self, tail: &mut [u8; Self::SHARED_TAIL_BYTES]) {
        let published = self.tiles.len().min(usize::from(self.declared_upload_bytes));
        let end = published.min(Self::SHARED_TAIL_START + tail.len());
        if end > Self::SHARED_TAIL_START {
            tail[..end - Self::SHARED_TAIL_START]
                .copy_from_slice(&self.tiles[Self::SHARED_TAIL_START..end]);
        }
    }

    /// Obtain the modal tiles for the card art.
    ///
    /// - `tail` The tail used by this operation.
    ///
    /// Returns the modal tiles.
    pub(crate) fn modal_tiles(&self, tail: &[u8; Self::SHARED_TAIL_BYTES]) -> Cow<'_, [u8]> {
        // The refinery's last tile is published only through its first
        // three rows. The rest retains the previous image's pixel indices
        // and takes its colors from the refinery's palette.
        if usize::from(self.declared_upload_bytes) == Self::SHARED_TAIL_START
            && self.tiles.len() == Self::SHARED_TAIL_START + tail.len()
        {
            let mut tiles = self.tiles[..Self::SHARED_TAIL_START].to_vec();
            tiles.extend_from_slice(tail);
            Cow::Owned(tiles)
        } else {
            Cow::Borrowed(&self.tiles)
        }
    }

    /// Render the tiles.
    ///
    /// - `tiles` The tiles used by this operation.
    ///
    /// Returns the collection of tiles.
    fn render_tiles(&self, tiles: &[u8]) -> Vec<u8> {
        let mut out = vec![0; CARD_WIDTH * CARD_HEIGHT * 3];
        for (cell, &entry) in self.map.iter().enumerate() {
            let start = usize::from(entry & 0x07ff) * 32;
            for y in 0..8 {
                for x in 0..8 {
                    let sx = if entry & 0x0800 != 0 { 7 - x } else { x };
                    let sy = if entry & 0x1000 != 0 { 7 - y } else { y };
                    let byte = tiles[start + sy * 4 + sx / 2];
                    let index = if sx % 2 == 0 { byte >> 4 } else { byte & 15 };
                    let dst =
                        ((cell / CARD_COLUMNS * 8 + y) * CARD_WIDTH + cell % CARD_COLUMNS * 8 + x)
                            * 3;
                    out[dst..dst + 3].copy_from_slice(&rgb(self.palette[usize::from(index)]));
                }
            }
        }
        out
    }
}

/// The background used by the panel module.
#[derive(Debug)]
pub struct Background {
    /// The tiles stored for this background.
    pub tiles: Vec<u8>,
    /// 64 by 28 tile entries, retaining original tile attributes.
    pub window_map: Vec<u16>,
    /// The font stored for this background.
    pub font: Vec<u8>,
    /// The color palette used for selection or rendering.
    pub palette: [u16; 64],
}
impl Background {
    /// Load the background.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `starport` Whether starport applies to this operation.
    ///
    /// Returns the background on success, or the error that prevented it from being created.
    fn load(root: &dyn AssetSource, starport: bool) -> Result<Self> {
        let folder = if starport { "starport" } else { "product" };
        let load = |name| read(root, &format!("ui/panels/{folder}/{name}"));
        let tiles = load("tiles.4bpp")?;
        let map = load("window.bin")?;
        let font = load("font.4bpp")?;
        if tiles.len() != if starport { 16384 } else { 15360 } {
            return Err(invalid("background tiles"));
        }
        if map.len() != 64 * 28 * 2 || font.len() != 4096 {
            return Err(invalid("window or font length"));
        }
        Ok(Self {
            tiles: tiles.into_owned(),
            window_map: words(&map).collect(),
            font: font.into_owned(),
            palette: palette(&load("palette.bin")?)?,
        })
    }
    /// Obtain the palette with card for the background.
    ///
    /// - `card` The card used by this operation.
    ///
    /// Returns the palette with card values in the order shown by the signature.
    pub fn palette_with_card(&self, card: &CardArt) -> [u16; 64] {
        let mut colors = self.palette;
        colors[..16].copy_from_slice(card.palette());
        colors
    }
}

/// Semantic presentation metadata shared by product dispatch and rendering.
/// Loaded from the same reviewed type attributes as the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductMetadata {
    /// The sort stored for this product metadata.
    pub sort: i8,
    /// The power stored for this product metadata.
    pub power: i16,
    /// The power shape associated with this product metadata, when present.
    pub power_shape: Option<u8>,
}
/// Obtain the metadata for the panel.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `family` The family used by this operation.
///
/// Returns the resulting collection of `ProductMetadata` records, or an error if the operation cannot complete.
fn metadata(root: &dyn AssetSource, family: Family) -> Result<Vec<ProductMetadata>> {
    let building = family == Family::Building;
    let name = if building { "building" } else { "field" };
    let data = text(root, &format!("gameplay/{name}-attributes.tsv"))?;
    let mut lines = data.lines();
    let header: Vec<_> = lines
        .next()
        .ok_or_else(|| invalid("product metadata header"))?
        .split('\t')
        .collect();
    let col = |name: &str| {
        header
            .iter()
            .position(|&v| v == name)
            .ok_or_else(|| invalid("product metadata column"))
    };
    let id = col("id")?;
    let sort = col("word_32")?;
    let power = col(if building { "word_58" } else { "word_84" })?;
    let shape = if building {
        Some(col("word_60")?)
    } else {
        None
    };
    let mut result = Vec::new();
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let word = |i: usize| {
            fields
                .get(i)
                .and_then(|v| v.parse::<u16>().ok())
                .ok_or_else(|| invalid("product metadata value"))
        };
        if usize::from(word(id)?) != result.len() {
            return Err(invalid("product metadata ID order"));
        }
        let power = word(power)? as i16;
        let power_shape = match shape {
            Some(i) => {
                let v = word(i)?;
                if v >= 7 {
                    return Err(invalid("product power shape"));
                }
                Some(v as u8)
            }
            None => None,
        };
        result.push(ProductMetadata {
            sort: (word(sort)? >> 8) as i8,
            power: if building {
                power.wrapping_neg()
            } else {
                power
            },
            power_shape,
        });
    }
    if result.len()
        != if building {
            super::BUILDING_COUNT
        } else {
            super::FIELD_COUNT
        }
    {
        return Err(invalid("product metadata count"));
    }
    Ok(result)
}

/// The possible power indicator values used by panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerIndicator {
    /// The hidden alternative for power indicator.
    Hidden,
    /// The shape alternative for power indicator.
    Shape(u8),
    /// The retain alternative for power indicator.
    Retain,
}
/// The product detail used by the panel module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProductDetail {
    /// The family stored for this product detail.
    pub family: Family,
    /// The picture stored for this product detail.
    pub picture: u16,
    /// The argument stored for this product detail.
    pub argument: i16,
    /// The byte sequence to read, copy, or interpret.
    pub bytes: [u8; 37],
    /// The values associated with this product detail, when present.
    pub values: Option<[i16; 3]>,
    /// The power stored for this product detail.
    pub power: PowerIndicator,
    /// The amount of damage to apply.
    pub damage: bool,
}
impl ProductDetail {
    /// 008302/0276E8: normalize disabled commands, resolve the card
    /// independently of text, and retain the preceding power shape for
    /// upgrade cards. The selected building determines upgrade cost.
    ///
    /// - `catalog` The catalog of field and structure types.
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `family` The family used by this operation.
    /// - `building` The structure to inspect or update.
    /// - `pending` The pending used by this operation.
    /// - `upgrade` The upgrade, if supplied.
    /// - `selection` The selection used by this operation.
    ///
    /// Returns the resolve if it is available.
    pub fn resolve(
        catalog: &super::TypeCatalog,
        assets: &ProductionAssets,
        family: Family,
        building: u16,
        pending: u16,
        upgrade: Option<u16>,
        selection: i16,
    ) -> Option<Self> {
        let is_upgrade = selection
            == match family {
                Family::Field => 27,
                Family::Building => 19,
            };
        let argument = if is_upgrade {
            upgrade? as i16
        } else if selection <= -4 {
            selection + 2
        } else {
            selection
        };
        if argument < -3 {
            return None;
        }
        let (picture_family, picture) = if argument >= 0 {
            (family, argument as u16)
        } else if argument >= -2 {
            (Family::Building, building)
        } else {
            (family, pending)
        };
        let mut bytes = [b' '; 37];
        let damage = matches!(argument, -2 | -4);
        let (values, power) = if argument < 0 {
            if damage {
                bytes[..12].copy_from_slice(b"Dmg:        ");
            }
            (None, PowerIndicator::Hidden)
        } else {
            let (label, values, power) = if is_upgrade {
                let stats = catalog.stats(Family::Building, building)?;
                (
                    "* Upgrade * ",
                    [(stats.cost as i16) / 2, 0, 0],
                    PowerIndicator::Retain,
                )
            } else {
                let stats = catalog.stats(family, argument as u16)?;
                let meta = assets.metadata(family, argument as u16)?;
                (
                    stats.name.as_str(),
                    [stats.cost as i16, meta.power, stats.max_health as i16],
                    meta.power_shape
                        .map_or(PowerIndicator::Hidden, PowerIndicator::Shape),
                )
            };
            let n = label.len().min(12);
            let left = (12 - n) / 2;
            bytes[left..left + n].copy_from_slice(&label.as_bytes()[..n]);
            for (i, value) in values.into_iter().enumerate() {
                bytes[12 + 8 * i..20 + 8 * i].copy_from_slice(format!("{value:>8}").as_bytes());
            }
            bytes[36] = 0;
            (Some(values), power)
        };
        Some(Self {
            family: picture_family,
            picture,
            argument,
            bytes,
            values,
            power,
            damage,
        })
    }
}
/// Loaded production resources used by this subsystem.
#[derive(Debug)]
pub struct ProductionAssets {
    /// The field metadata stored for this production assets.
    field_metadata: Vec<ProductMetadata>,
    /// The building metadata stored for this production assets.
    building_metadata: Vec<ProductMetadata>,
    /// The cards stored for this production assets.
    cards: Vec<CardArt>,
    /// The icons stored for this production assets.
    icons: Vec<Vec<u8>>,
    /// The field cards stored for this production assets.
    field_cards: Vec<Option<usize>>,
    /// The building cards stored for this production assets.
    building_cards: Vec<Option<usize>>,
    /// The field icons stored for this production assets.
    field_icons: Vec<Option<usize>>,
    /// The building icons stored for this production assets.
    building_icons: Vec<Option<usize>>,
    /// The starport icons stored for this production assets.
    starport_icons: Vec<Option<usize>>,
    /// The field labels stored for this production assets.
    field_labels: Vec<Option<usize>>,
    /// The building labels stored for this production assets.
    building_labels: Vec<Option<usize>>,
    /// The unit, structure, or terrain product under production.
    pub product: Background,
    /// The starport stored for this production assets.
    pub starport: Background,
}
/// Obtain the slots for the panel.
///
/// - `lines` The lines to update.
/// - `key` The key or lookup key to resolve.
/// - `count` The number of records or iterations to process.
/// - `limit` The maximum value or count to allow.
///
/// Returns the computed value, or an error if the operation cannot complete.
fn slots(
    lines: &mut std::str::Lines<'_>,
    key: &str,
    count: usize,
    limit: usize,
) -> Result<Vec<Option<usize>>> {
    let mut parts = lines
        .next()
        .ok_or_else(|| invalid("missing index row"))?
        .split_whitespace();
    if parts.next() != Some(key) {
        return Err(invalid("index row name"));
    }
    let ids = parts
        .map(|s| {
            if s == "-" {
                return Ok(None);
            }
            let id: usize = s.parse().map_err(|_| invalid("resource ID"))?;
            if id >= limit {
                return Err(invalid("resource ID range"));
            }
            Ok(Some(id))
        })
        .collect::<Result<Vec<_>>>()?;
    if ids.len() != count {
        return Err(invalid("slot count"));
    }
    Ok(ids)
}
/// Count the IDs.
///
/// - `rows` The rows used by this operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn count_ids(rows: &[&[Option<usize>]]) -> Result<usize> {
    let ids: BTreeSet<_> = rows
        .iter()
        .flat_map(|row| row.iter().flatten().copied())
        .collect();
    if ids.is_empty() || !ids.iter().copied().eq(0..ids.len()) {
        return Err(invalid("noncontiguous resource IDs"));
    }
    Ok(ids.len())
}
impl ProductionAssets {
    /// Load the production assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the production assets on success, or the error that prevented it from being created.
    pub fn load(root: &Path) -> Result<Self> {
        Self::load_from(&FileAssets(root))
    }
    /// Load the from.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the production assets on success, or the error that prevented it from being created.
    pub fn load_from(root: &dyn AssetSource) -> Result<Self> {
        let index = text(root, "ui/panels/index.txt")?;
        let mut lines = index.lines();
        if lines.next() != Some("DUNE2-PANELS 1") {
            return Err(invalid("index version"));
        }
        let field_cards = slots(&mut lines, "field-cards", 33, 52)?;
        let building_cards = slots(&mut lines, "building-cards", 19, 52)?;
        let field_icons = slots(&mut lines, "field-icons", 33, 97)?;
        let building_icons = slots(&mut lines, "building-icons", 25, 97)?;
        let starport_icons = slots(&mut lines, "starport-icons", 33, 97)?;
        let field_labels = slots(&mut lines, "field-labels", 3, 97)?;
        let building_labels = slots(&mut lines, "building-labels", 3, 97)?;
        if lines.next().is_some() {
            return Err(invalid("extra index rows"));
        }
        // The supported asset schema represents these exact source slot domains.
        for (i, id) in field_cards.iter().enumerate() {
            if id.is_none() != (i == 6 || (18..=27).contains(&i)) {
                return Err(invalid("field card presence"));
            }
        }
        for (row, first) in [(&field_icons, -5), (&starport_icons, 0)] {
            for (i, id) in row.iter().enumerate() {
                if id.is_none() != matches!(i as i32 + first, 22 | 23 | 24 | 26) {
                    return Err(invalid("field/Starport icon presence"));
                }
            }
        }
        if [
            &building_cards,
            &building_icons,
            &field_labels,
            &building_labels,
        ]
        .iter()
        .any(|row| row.iter().any(Option::is_none))
        {
            return Err(invalid("required building/label slot"));
        }
        let cards = (0..count_ids(&[&field_cards, &building_cards])?)
            .map(|id| CardArt::decode(&read(root, &format!("ui/panels/cards/{id:02}.bin"))?))
            .collect::<Result<Vec<_>>>()?;
        let icons = (0..count_ids(&[
            &field_icons,
            &building_icons,
            &starport_icons,
            &field_labels,
            &building_labels,
        ])?)
            .map(|id| read(root, &format!("ui/panels/icons/{id:02}.4bpp")).map(std::borrow::Cow::into_owned))
            .collect::<Result<Vec<_>>>()?;
        for (row, size) in [
            (&field_icons, 384),
            (&building_icons, 384),
            (&starport_icons, 384),
            (&field_labels, 128),
            (&building_labels, 128),
        ] {
            if row.iter().flatten().any(|&id| icons[id].len() != size) {
                return Err(invalid("icon size"));
            }
        }
        Ok(Self {
            field_metadata: metadata(root, Family::Field)?,
            building_metadata: metadata(root, Family::Building)?,
            cards,
            icons,
            field_cards,
            building_cards,
            field_icons,
            building_icons,
            starport_icons,
            field_labels,
            building_labels,
            product: Background::load(root, false)?,
            starport: Background::load(root, true)?,
        })
    }
    /// Obtain the metadata for the production assets.
    ///
    /// - `family` The family used by this operation.
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the metadata if it is available.
    pub fn metadata(&self, family: Family, id: u16) -> Option<&ProductMetadata> {
        match family {
            Family::Field => &self.field_metadata,
            Family::Building => &self.building_metadata,
        }
        .get(usize::from(id))
    }
    /// Obtain the card ID for the production assets.
    ///
    /// - `family` The family used by this operation.
    /// - `selector` The selector used by this operation.
    ///
    /// Returns the card ID if it is available.
    pub fn card_id(&self, family: Family, selector: u16) -> Option<usize> {
        let row = match family {
            Family::Field => &self.field_cards,
            Family::Building => &self.building_cards,
        };
        row.get(usize::from(selector)).copied().flatten()
    }
    /// Obtain the card for the production assets.
    ///
    /// - `family` The family used by this operation.
    /// - `selector` The selector used by this operation.
    ///
    /// Returns the card if it is available.
    pub fn card(&self, family: Family, selector: u16) -> Option<&CardArt> {
        self.cards.get(self.card_id(family, selector)?)
    }
    /// Obtain the icon ID for the production assets.
    ///
    /// - `panel` The panel used by this operation.
    /// - `selector` The selector used by this operation.
    ///
    /// Returns the icon ID if it is available.
    pub fn icon_id(&self, panel: Panel, selector: i16) -> Option<usize> {
        let (row, first) = match panel {
            Panel::Field => (&self.field_icons, -5),
            Panel::Building => (&self.building_icons, -5),
            Panel::Starport => (&self.starport_icons, 0),
        };
        row.get(usize::try_from(i32::from(selector) - first).ok()?)
            .copied()
            .flatten()
    }
    /// Obtain the icon for the production assets.
    ///
    /// - `panel` The panel used by this operation.
    /// - `selector` The selector used by this operation.
    ///
    /// Returns the icon if it is available.
    pub fn icon(&self, panel: Panel, selector: i16) -> Option<&[u8]> {
        self.icons
            .get(self.icon_id(panel, selector)?)
            .map(Vec::as_slice)
    }
    /// Obtain the label icon for the production assets.
    ///
    /// - `family` The family used by this operation.
    /// - `slot` The slot index to inspect or use.
    ///
    /// Returns the label icon if it is available.
    pub fn label_icon(&self, family: Family, slot: usize) -> Option<&[u8]> {
        let row = match family {
            Family::Field => &self.field_labels,
            Family::Building => &self.building_labels,
        };
        self.icons
            .get(row.get(slot).copied().flatten()?)
            .map(Vec::as_slice)
    }
    /// Obtain the card count for the production assets.
    ///
    /// Returns the card count.
    pub fn card_count(&self) -> usize {
        self.cards.len()
    }
    /// Obtain the icon count for the production assets.
    ///
    /// Returns the icon count.
    pub fn icon_count(&self) -> usize {
        self.icons.len()
    }
}

#[cfg(test)]
pub(crate) fn authored_background_parts(
    tile_count: usize,
    map_len: usize,
    font_len: usize,
) -> [(&'static str, Vec<u8>); 4] {
    [
        ("tiles.4bpp", crate::test_fixtures::tiles(140, tile_count).bytes),
        ("window.bin", vec![0x13; map_len]),
        ("font.4bpp", vec![0x86; font_len]),
        ("palette.bin", vec![0x02; 126]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::MemoryAssets;

    #[test]
    fn local_tile_renderer_flips_and_expands_channels() {
        let mut bytes = b"D2CARD1\n".to_vec();
        bytes.extend_from_slice(&[0, 32, 0, 32]);
        for color in [0u16, 0x000e, 0x00e0, 0x0e00].into_iter().chain([0; 12]) {
            bytes.extend_from_slice(&color.to_be_bytes());
        }
        for i in 0..84 {
            let entry: u16 = match i {
                1 => 0x0800,
                2 => 0x1000,
                3 => 0x1800,
                _ => 0,
            };
            bytes.extend_from_slice(&entry.to_be_bytes());
        }
        let mut tile = [0; 32];
        tile[0] = 0x12;
        tile[28] = 0x30;
        bytes.extend_from_slice(&tile);
        let image = CardArt::decode(&bytes).unwrap().render_rgb();
        assert_eq!(&image[..6], &[255, 0, 0, 0, 255, 0]);
        assert_eq!(&image[15 * 3..16 * 3], &[255, 0, 0]);
        assert_eq!(&image[16 * 3..17 * 3], &[0, 0, 255]);
        assert_eq!(&image[31 * 3..32 * 3], &[0, 0, 255]);
        bytes[45] = 1; // one tile exists; local ID 1 is invalid.
        assert!(CardArt::decode(&bytes).is_err());
        bytes[45] = 0;
        assert!(CardArt::decode(&bytes[..bytes.len() - 1]).is_err());
        bytes[12] = 0x10;
        assert!(CardArt::decode(&bytes).is_err());
    }

    #[test]
    fn partial_card_upload_leaves_unpublished_pixels_from_the_previous_card() {
        let start = CardArt::SHARED_TAIL_START;
        let end = start + CardArt::SHARED_TAIL_BYTES;
        let mut card = CardArt {
            declared_upload_bytes: (start + 6) as u16,
            palette: crate::test_fixtures::palette()[..16].try_into().unwrap(),
            map: [0; CARD_COLUMNS * CARD_ROWS],
            tiles: crate::test_fixtures::tiles(137, end / 32).bytes,
        };
        let mut retained = [0xc7; CardArt::SHARED_TAIL_BYTES];
        card.retain_shared_pixels(&mut retained);
        assert_eq!(&retained[..6], &card.tiles[start..start + 6]);
        assert_eq!(&retained[6..], &[0xc7; 14]);
        assert!(matches!(card.modal_tiles(&retained), Cow::Borrowed(_)));

        card.declared_upload_bytes = start as u16;
        let published = card.modal_tiles(&retained);
        assert_eq!(&published[..start], &card.tiles[..start]);
        assert_eq!(&published[start..], &retained);
        assert_ne!(&published[start..], &card.tiles[start..]);
    }

    #[test]
    fn production_panel_rejects_stale_projections_and_missing_icons() {
        use crate::{
            mission::{Cell, House},
            presentation::live::{modal_piece_trace, production_panel_frame_observed, projection::SpriteTimeline, ModalProjection},
            test_fixtures,
            world::{control::product::ProductModal, World},
        };

        let mut assets = test_fixtures::mission_return_assets();
        let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
        let power = world.map.at(Cell { x: 30, y: 27 }).building.unwrap();
        let mut demolished = world.clone();
        demolished.demolish_building(&assets, power).unwrap();
        assert!(assets.live.product_grid(&assets, &demolished, power).is_empty());
        let mut projection = ModalProjection::new(&assets, &world, yard, &SpriteTimeline::default()).unwrap();
        let stale = production_panel_frame_observed(
            &assets, &world, power, 0, 300, None, None, Some((&mut projection, 0)),
        );
        assert!(stale.unwrap_err().to_string().contains("stale modal projection"));

        let grid = assets.live.product_grid(&assets, &world, yard);
        let detail = world.product_detail(&assets, yard, grid[0]).unwrap();
        assets.production.building_cards[usize::from(detail.picture)] = None;
        assert!(production_panel_frame_observed(
            &assets, &world, yard, 0, 300, None, None, Some((&mut projection, 0)),
        ).is_ok());

        assets.production.building_icons[(grid[0] + 5) as usize] = None;
        let modal = ProductModal::new(0, 0, assets.live.modal_positions(false)[0]);
        let missing = modal_piece_trace(&assets, &world, yard, 0, 300, &modal, &mut projection, 0);
        assert!(missing.unwrap_err().to_string().contains("missing modal icon"));
    }

    #[test]
    fn malformed_panel_descriptors_report_the_field_that_failed() {
        for (row, reason) in [
            ("", "missing index row"),
            ("bad-name 0 -", "index row name"),
            ("cards typo -", "resource ID"),
            ("cards 2 -", "resource ID range"),
            ("cards 0", "slot count"),
        ] {
            let err = slots(&mut row.lines(), "cards", 2, 2).unwrap_err();
            assert!(err.to_string().ends_with(reason), "{err}");
        }
        for ids in [[None, None], [Some(0), Some(2)]] {
            let err = count_ids(&[&ids]).unwrap_err();
            assert!(err.to_string().ends_with("noncontiguous resource IDs"));
        }
        let ids = slots(&mut "cards 0 -".lines(), "cards", 2, 2).unwrap();
        assert_eq!(ids, [Some(0), None]);
        assert_eq!(count_ids(&[&ids, &[Some(1), Some(0)]]).unwrap(), 2);

        for (value, reason) in [
            ("", "product metadata header"),
            ("id\tword_32", "product metadata column"),
            (
                "id\tword_32\tword_58\tword_60\nwrong\t771\t52\t5",
                "product metadata value",
            ),
            (
                "id\tword_32\tword_58\tword_60\n3\t771\t52\t5",
                "product metadata ID order",
            ),
            (
                "id\tword_32\tword_58\tword_60\n0\t771\t52\t7",
                "product power shape",
            ),
            (
                "id\tword_32\tword_58\tword_60\n0\t771\t52\t5",
                "product metadata count",
            ),
        ] {
            let mut files = MemoryAssets::default();
            files
                .insert(
                    "gameplay/building-attributes.tsv".into(),
                    value.as_bytes().to_vec(),
                )
                .unwrap();
            let err = metadata(&files, Family::Building).unwrap_err();
            assert!(err.to_string().ends_with(reason), "{err}");
        }
    }

    #[test]
    fn panel_background_enforces_tiles_map_font_and_palette_lengths() {
        for (tile_count, map_len, font_len, reason) in [
            (479, 3584, 4096, "background tiles"),
            (480, 3582, 4096, "window or font length"),
            (480, 3584, 4095, "window or font length"),
            (480, 3584, 4096, "palette length"),
        ] {
            let mut files = MemoryAssets::default();
            for (name, bytes) in authored_background_parts(tile_count, map_len, font_len) {
                files
                    .insert(format!("ui/panels/product/{name}"), bytes)
                    .unwrap();
            }
            let err = Background::load(&files, false).unwrap_err();
            assert!(err.to_string().ends_with(reason), "{err}");
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ProductionAssets {
    /// Construct invented production and market menus.
    ///
    /// Returns the fixture product art and configuration.
    pub(crate) fn synthetic() -> Self {
        use crate::catalog::{BUILDING_COUNT, FIELD_COUNT};

        let palette = crate::test_fixtures::palette();
        let background = |tiles| Background {
            tiles: (0..tiles * 32).map(|i| (19 + i % 211) as u8).collect(),
            window_map: vec![1; 64 * 28],
            font: vec![0x34; 4096],
            palette,
        };
        let metadata = |count| {
            (0..count)
                .map(|sort| ProductMetadata {
                    sort: sort as i8,
                    power: sort as i16 * 2,
                    power_shape: Some((sort % 7) as u8),
                })
                .collect()
        };
        Self {
            field_metadata: metadata(FIELD_COUNT),
            building_metadata: metadata(BUILDING_COUNT),
            cards: vec![CardArt {
                declared_upload_bytes: 64,
                palette: palette[..16].try_into().unwrap(),
                map: [1; CARD_COLUMNS * CARD_ROWS],
                tiles: vec![0x54; 64],
            }],
            icons: (0..33)
                .map(|i| crate::test_fixtures::tiles(300 + i, 4).bytes)
                .collect(),
            field_cards: vec![Some(0); 33],
            building_cards: vec![Some(0); BUILDING_COUNT],
            field_icons: (0..33).map(Some).collect(),
            building_icons: (0..25).map(Some).collect(),
            starport_icons: (0..33).map(Some).collect(),
            field_labels: vec![Some(0); 3],
            building_labels: vec![Some(0); 3],
            product: background(480),
            starport: background(512),
        }
    }
}

#[cfg(test)]
mod detail_tests;

#[cfg(test)]
pub(crate) mod asset_fixture;
