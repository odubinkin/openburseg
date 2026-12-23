//! Live battlefield graphics and production-panel asset loading.

use super::*;

/// The type visual used by the assets module.
#[derive(Debug)]
pub(super) struct TypeVisual {
    /// The icon stored for this type visual.
    pub(super) icon: u16,
}
/// Loaded live resources used by this subsystem.
#[derive(Debug)]
pub struct LiveAssets {
    /// The field stored for this live assets.
    pub(super) field: Vec<TypeVisual>,
    /// The structure to inspect or update.
    pub(super) building: Vec<TypeVisual>,
    /// The credit stored for this live assets.
    pub(super) credit: Vec<u8>,
    /// The minus stored for this live assets.
    pub(super) minus: Vec<u8>,
    /// The fills stored for this live assets.
    pub(super) fills: [u32; 8],
    /// The edges stored for this live assets.
    pub(super) edges: [u32; 8],
    /// The colors stored for this live assets.
    pub(super) colors: [u32; 4],
    /// The radar frame stored for this live assets.
    radar_frame: SpriteFrame,
    /// The radar animation frame stored for this live assets.
    radar_animation_frame: SpriteFrame,
    /// The notice frame stored for this live assets.
    pub(super) notice_frame: SpriteFrame,
    /// The primary stored for this live assets.
    pub(super) primary: SpriteFrame,
    /// The secondary stored for this live assets.
    pub(super) secondary: SpriteFrame,
    /// The credits frame stored for this live assets.
    pub(super) credits_frame: SpriteFrame,
    /// The primary bar stored for this live assets.
    pub(super) primary_bar: SpriteFrame,
    /// The secondary bar stored for this live assets.
    pub(super) secondary_bar: SpriteFrame,
    /// The status stored for this live assets.
    pub(super) status: SpriteFrame,
    /// The power shortage stored for this live assets.
    power_shortage: SpriteFrame,
    /// The ready stored for this live assets.
    ready: Vec<SpriteFrame>,
    /// The repair stored for this live assets.
    repair: Vec<SpriteFrame>,
    /// The panel slots stored for this live assets.
    pub(super) panel_slots: Vec<(Point, SpriteFrame)>,
    /// The product map patches stored for this live assets.
    product_map_patches: [Vec<u8>; 3],
    /// The product blink colors stored for this live assets.
    product_blink_colors: [u8; 4],
    /// The starport blink colors stored for this live assets.
    starport_blink_colors: [u8; 4],
    /// The damage colors stored for this live assets.
    pub(super) damage_colors: [[u8; 16]; 2],
    /// The damage frame stored for this live assets.
    pub(super) damage_frame: SpriteFrame,
    /// The product power tiles stored for this live assets.
    pub(super) product_power_tiles: Vec<u8>,
    /// The product power shapes stored for this live assets.
    pub(super) product_power_shapes: [u8; 7],
    /// The product power frames stored for this live assets.
    pub(super) product_power_frames: Vec<SpriteFrame>,
    /// The product power position stored for this live assets.
    pub(super) product_power_position: Point,
    /// The starport slots stored for this live assets.
    pub(super) starport_slots: Vec<(Point, SpriteFrame)>,
    /// The starport crane stored for this live assets.
    pub(super) starport_crane: Vec<(Point, SpriteFrame)>,
    /// The starport flight stored for this live assets.
    pub(super) starport_flight: SpriteFrame,
    /// The starport flight positions stored for this live assets.
    pub(super) starport_flight_positions: Vec<Point>,
    /// The starport map patches stored for this live assets.
    starport_map_patches: [Vec<u8>; 2],
    /// The panel labels stored for this live assets.
    pub(super) panel_labels: Vec<(Point, SpriteFrame)>,
    /// The panel cursor stored for this live assets.
    pub(super) panel_cursor: SpriteFrame,
    /// The panel cursor tiles stored for this live assets.
    panel_cursor_tiles: Vec<u8>,
    /// The panel text stored for this live assets.
    pub(super) panel_text: [u16; 18],
}
/// Obtain the exact for the assets.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
/// - `len` The number of elements to read or process.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
pub(super) fn exact(root: &dyn AssetSource, name: &str, len: usize) -> Result<Vec<u8>> {
    let b = read(root, name)?;
    if b.len() != len {
        return Err(bad(name));
    }
    Ok(b.into_owned())
}
/// Obtain the words for the assets.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub(super) fn words<const N: usize>(root: &dyn AssetSource, name: &str) -> Result<[u16; N]> {
    let b = exact(root, name, N * 2)?;
    Ok(std::array::from_fn(|i| {
        u16::from_be_bytes([b[2 * i], b[2 * i + 1]])
    }))
}
/// Obtain the longs for the assets.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub(super) fn longs<const N: usize>(root: &dyn AssetSource, name: &str) -> Result<[u32; N]> {
    let b = exact(root, name, N * 4)?;
    Ok(std::array::from_fn(|i| {
        u32::from_be_bytes(b[i * 4..i * 4 + 4].try_into().unwrap())
    }))
}
/// Obtain the frame for the assets.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
///
/// Returns the decoded sprite frame, or an error if the operation cannot complete.
pub(super) fn frame(root: &dyn AssetSource, path: &str) -> Result<SpriteFrame> {
    SpriteFrame::decode(&read(root, path)?, false)
}
/// Obtain the visuals for the assets.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `family` The family used by this operation.
/// - `count` The number of records or iterations to process.
///
/// Returns the resulting collection of `TypeVisual` records, or an error if the operation cannot complete.
pub(super) fn visuals(
    root: &dyn AssetSource,
    family: &str,
    count: usize,
) -> Result<Vec<TypeVisual>> {
    let path = format!("gameplay/{family}-attributes.tsv");
    let contents = text(root, &path)?;
    let mut rows = contents.lines();
    let header: Vec<_> = rows.next().ok_or_else(|| bad(&path))?.split('\t').collect();
    let col = |name| {
        header
            .iter()
            .position(|&h| h == name)
            .ok_or_else(|| bad(&path))
    };
    let (id, icon) = (col("id")?, col("word_20")?);
    let mut out = Vec::new();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        let parse = |n: usize| {
            fields
                .get(n)
                .and_then(|s| s.parse::<u16>().ok())
                .ok_or_else(|| bad(&path))
        };
        if usize::from(parse(id)?) != out.len() {
            return Err(bad(&path));
        }
        out.push(TypeVisual { icon: parse(icon)? });
    }
    if out.len() != count {
        return Err(bad(&path));
    }
    Ok(out)
}
/// Obtain the slots for the assets.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `family` The family used by this operation.
/// - `n` The number of items to process.
///
/// Returns the computed value, or an error if the operation cannot complete.
pub(super) fn slots(
    root: &dyn AssetSource,
    family: &str,
    n: usize,
) -> Result<Vec<(Point, SpriteFrame)>> {
    let dir = format!("ui/panels/{family}");
    let positions = exact(root, &format!("{dir}/positions.bin"), n * 4)?;
    positions
        .chunks_exact(4)
        .enumerate()
        .map(|(i, p)| {
            let xy = (
                i32::from(u16::from_be_bytes([p[0], p[1]])),
                i32::from(u16::from_be_bytes([p[2], p[3]])),
            );
            Ok((xy, frame(root, &format!("{dir}/slot-{i:02}.frame"))?))
        })
        .collect()
}
impl LiveAssets {
    /// Relocate the authored radar quadrants for a marker source test.
    /// - `first` First synthetic tile index of the ordinary radar image.
    #[cfg(test)]
    pub(super) fn relocate_synthetic_radar(&mut self, first: u16) {
        for (i, piece) in self.radar_frame.pieces.iter_mut().enumerate() {
            piece.tile.0 = (piece.tile.0 & !0x07ff) | (first + 16 * i as u16);
        }
        self.radar_animation_frame =
            super::descriptors::radar_animation_frame(&self.radar_frame).unwrap();
    }

    /// Stock radar descriptors share four quadrants; the animation
    /// reflects a single tile image and inherits its palette.
    ///
    /// - `animated` Whether animated applies to this operation.
    ///
    /// Returns the radar descriptor.
    pub fn radar_descriptor(&self, animated: bool) -> &SpriteFrame {
        if animated {
            &self.radar_animation_frame
        } else {
            &self.radar_frame
        }
    }
    /// Load the live assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the live assets on success, or the error that prevented it from being created.
    pub(crate) fn load(root: &dyn AssetSource) -> Result<Self> {
        let h = |name: &str| format!("ui/hud/{name}");
        let f = |name: &str| frame(root, &h(&format!("{name}.frame")));
        let flight = exact(root, "ui/panels/starport/flight-positions.bin", 180 * 4)?;
        let positions = exact(root, "ui/panels/starport/animation-positions.bin", 40)?;
        let crane = positions
            .chunks_exact(4)
            .enumerate()
            .map(|(i, p)| {
                let xy = (
                    i32::from(u16::from_be_bytes([p[0], p[1]])),
                    i32::from(u16::from_be_bytes([p[2], p[3]])),
                );
                Ok((
                    xy,
                    frame(root, &format!("ui/panels/starport/animation-{i:02}.frame"))?,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        let power_position = words::<3>(root, "ui/panels/product/power-indicator-position.bin")?;
        let power_shapes: [u8; 7] = exact(root, "ui/panels/product/power-indicator-shapes.bin", 7)?
            .try_into()
            .unwrap();
        if power_shapes.iter().any(|&v| v >= 4) {
            return Err(bad("product power shape"));
        }
        let power_frames = (0..4)
            .map(|i| {
                frame(
                    root,
                    &format!("ui/panels/product/power-indicator-{i:02}.frame"),
                )
            })
            .collect::<Result<Vec<_>>>()?;
        if power_frames
            .iter()
            .flat_map(|f| &f.pieces)
            .any(|p| p.tile.id() < 748 || usize::from(p.tile.id()) + p.rows() * p.columns() > 764)
        {
            return Err(bad("product power graphic range"));
        }
        let blink: [u8; 4] = exact(root, "ui/panels/product/blink-colors.bin", 4)?
            .try_into()
            .unwrap();
        if blink.iter().any(|&c| c > 15) {
            return Err(bad("product cursor blink color"));
        }
        let starport_blink_colors: [u8; 4] = exact(root, "ui/panels/starport/blink-colors.bin", 4)?
            .try_into()
            .unwrap();
        let damage_colors = [
            exact(root, "ui/panels/product/damage-colors.bin", 16)?
                .try_into()
                .unwrap(),
            exact(root, "ui/panels/starport/damage-colors.bin", 16)?
                .try_into()
                .unwrap(),
        ];
        if starport_blink_colors
            .iter()
            .chain(damage_colors.iter().flatten())
            .any(|&v| v > 15)
        {
            return Err(bad("modal color table"));
        }
        let radar_frame = f("cursor-box")?;
        let radar_animation_frame = descriptors::radar_animation_frame(&radar_frame)?;
        Ok(Self {
            field: visuals(root, "field", 27)?,
            building: visuals(root, "building", 19)?,
            credit: exact(root, &h("credit-font.4bpp"), 352)?,
            minus: exact(root, &h("credit-minus.4bpp"), 32)?,
            fills: longs(root, &h("bar-fill-masks.bin"))?,
            edges: longs(root, &h("bar-edge-masks.bin"))?,
            colors: longs(root, &h("bar-colors.bin"))?,
            radar_frame,
            radar_animation_frame,
            notice_frame: f("minimap")?,
            primary: f("primary-icon")?,
            secondary: f("secondary-icon")?,
            credits_frame: f("credits")?,
            primary_bar: f("primary-bar")?,
            secondary_bar: f("secondary-bar")?,
            status: f("status")?,
            power_shortage: f("power")?,
            ready: (0..7)
                .map(|i| f(&format!("ready-{i}")))
                .collect::<Result<_>>()?,
            repair: (0..7)
                .map(|i| f(&format!("repair-{i}")))
                .collect::<Result<_>>()?,
            panel_slots: slots(root, "product", 18)?,
            product_map_patches: [
                exact(root, "ui/panels/product/map-animation-0.bin", 64)?,
                exact(root, "ui/panels/product/map-animation-1.bin", 4)?,
                exact(root, "ui/panels/product/map-animation-2.bin", 4)?,
            ],
            product_blink_colors: blink,
            starport_blink_colors,
            damage_colors,
            damage_frame: frame(root, "ui/panels/damage.frame")?,
            product_power_tiles: exact(root, "ui/panels/product/indicator.4bpp", 512)?,
            product_power_shapes: power_shapes,
            product_power_frames: power_frames,
            product_power_position: (i32::from(power_position[0]), i32::from(power_position[1])),
            starport_slots: slots(root, "starport", 12)?,
            starport_crane: crane,
            starport_flight: frame(root, "ui/panels/starport/flight.frame")?,
            starport_flight_positions: flight
                .chunks_exact(4)
                .map(|p| {
                    (
                        i32::from(i16::from_be_bytes([p[2], p[3]])),
                        i32::from(i16::from_be_bytes([p[0], p[1]])),
                    )
                })
                .collect(),
            starport_map_patches: [
                exact(root, "ui/panels/starport/map-animation-0.bin", 32)?,
                exact(root, "ui/panels/starport/map-animation-1.bin", 96)?,
            ],
            panel_labels: slots(root, "labels", 3)?,
            panel_cursor: frame(root, "ui/panels/cursor.frame")?,
            panel_cursor_tiles: exact(root, "ui/panels/cursor-mask.4bpp", 384)?,
            panel_text: words(root, "ui/panels/card-text-offsets.bin")?,
        })
    }

    /// Source 81C8/28DF6: compact the available list, stable sort by
    /// the signed metadata byte, then prepend exit/repair/cancel slots.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the collection of product grid.
    pub fn product_grid(&self, assets: &GameAssets, world: &World, id: BuildingId) -> Vec<i16> {
        let Some(b) = world.building(id) else {
            return vec![];
        };
        if b.kind.id() == 11 {
            return world.starport_grid(assets, id);
        }
        world.ordinary_product_grid(assets, id)
    }
    /// Exact stock descriptor selected by the simulation-owned indicator.
    ///
    /// - `marker` The marker used by this operation.
    ///
    /// Returns the indicator frame if it is available.
    pub fn indicator_frame(
        &self,
        marker: crate::world::construction::status::Marker,
    ) -> Option<&SpriteFrame> {
        use crate::world::construction::status::Marker;
        match marker {
            Marker::PowerShortage => Some(&self.power_shortage),
            Marker::Ready(shape) => self.ready.get(usize::from(shape)),
            Marker::Repair(shape) => self.repair.get(usize::from(shape)),
        }
    }

    /// Obtain the product positions for the live assets.
    ///
    /// Returns the product positions values in the order shown by the signature.
    pub fn product_positions(&self) -> [Point; 18] {
        std::array::from_fn(|i| self.panel_slots[i].0)
    }
    /// Obtain the modal positions for the live assets.
    ///
    /// - `starport` Whether starport applies to this operation.
    ///
    /// Returns the collection of modal positions.
    pub fn modal_positions(&self, starport: bool) -> Vec<Point> {
        let slots = if starport {
            &self.starport_slots
        } else {
            &self.panel_slots
        };
        slots.iter().map(|s| s.0).collect()
    }
    /// Obtain the product map patch for the live assets.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `frame` The frame to render, decode, or advance.
    ///
    /// Returns the product map patch if it is available.
    pub fn product_map_patch(&self, bank: usize, frame: usize) -> Option<&[u8]> {
        let size = [16, 2, 2].get(bank).copied()?;
        let start = frame.checked_mul(size)?;
        self.product_map_patches[bank].get(start..start + size)
    }
    /// Obtain the starport map patch for the live assets.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `frame` The frame to render, decode, or advance.
    ///
    /// Returns the starport map patch if it is available.
    pub fn starport_map_patch(&self, bank: usize, frame: usize) -> Option<&[u8]> {
        let size = [8, 6].get(bank).copied()?;
        let start = frame.checked_mul(size)?;
        self.starport_map_patches[bank].get(start..start.checked_add(size)?)
    }
    /// Obtain the product cursor graphic for the live assets.
    ///
    /// - `blink` The blink, if supplied.
    ///
    /// Returns the collection of product cursor graphic.
    pub fn product_cursor_graphic(&self, blink: Option<usize>) -> Vec<u8> {
        self.modal_cursor_graphic(false, blink)
    }
    /// Obtain the modal cursor graphic for the live assets.
    ///
    /// - `starport` Whether starport applies to this operation.
    /// - `blink` The blink, if supplied.
    ///
    /// Returns the collection of modal cursor graphic.
    pub fn modal_cursor_graphic(&self, starport: bool, blink: Option<usize>) -> Vec<u8> {
        let colors = if starport {
            &self.starport_blink_colors
        } else {
            &self.product_blink_colors
        };
        match blink.and_then(|i| colors.get(i)) {
            Some(c) => self
                .panel_cursor_tiles
                .iter()
                .map(|&v| if v == 0 { 0 } else { c * 17 })
                .collect(),
            None => self.panel_cursor_tiles.clone(),
        }
    }
    /// Obtain the panel hit for the live assets.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    /// - `count` The number of records or iterations to process.
    ///
    /// Returns the panel hit if it is available.
    pub fn panel_hit(&self, x: i32, y: i32, count: usize) -> Option<usize> {
        self.panel_hit_kind(x, y, count, false)
    }
    /// Obtain the starport slot position for the live assets.
    ///
    /// - `slot` The slot index to inspect or use.
    ///
    /// Returns the starport slot position if it is available.
    pub fn starport_slot_position(&self, slot: usize) -> Option<(i32, i32)> {
        self.starport_slots.get(slot).map(|entry| entry.0)
    }
    /// Obtain the panel hit kind for the live assets.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    /// - `count` The number of records or iterations to process.
    /// - `starport` Whether starport applies to this operation.
    ///
    /// Returns the panel hit kind if it is available.
    pub fn panel_hit_kind(&self, x: i32, y: i32, count: usize, starport: bool) -> Option<usize> {
        let slots = if starport {
            &self.starport_slots
        } else {
            &self.panel_slots
        };
        slots.iter().take(count).position(|&((px, py), ref f)| {
            let p = f.pieces[0];
            let (left, top) = (px + i32::from(p.x), py + i32::from(p.y));
            x >= left
                && x < left + (p.columns() * 8) as i32
                && y >= top
                && y < top + (p.rows() * 8) as i32
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        assets::{FileAssets, MemoryAssets},
        test_fixtures,
    };

    #[test]
    fn authored_directory_and_browser_layouts_allow_surplus_legacy_radar_files() {
        use crate::assets::bundle;
        use std::{collections::BTreeMap, fs};

        let ui = LiveAssets::synthetic();
        let mut files = BTreeMap::new();
        let mut add = |name: &str, bytes: Vec<u8>| {
            assert!(files.insert(name.to_owned(), bytes).is_none(), "{name}");
        };
        for (name, len) in [
            ("ui/panels/starport/flight-positions.bin", 720),
            ("ui/panels/starport/animation-positions.bin", 40),
            ("ui/panels/product/power-indicator-position.bin", 6),
            ("ui/panels/product/power-indicator-shapes.bin", 7),
            ("ui/panels/product/blink-colors.bin", 4),
            ("ui/panels/starport/blink-colors.bin", 4),
            ("ui/panels/product/damage-colors.bin", 16),
            ("ui/panels/starport/damage-colors.bin", 16),
            ("ui/panels/product/map-animation-0.bin", 64),
            ("ui/panels/product/map-animation-1.bin", 4),
            ("ui/panels/product/map-animation-2.bin", 4),
            ("ui/panels/starport/map-animation-0.bin", 32),
            ("ui/panels/starport/map-animation-1.bin", 96),
            ("ui/panels/product/indicator.4bpp", 512),
            ("ui/panels/cursor-mask.4bpp", 384),
            ("ui/panels/card-text-offsets.bin", 36),
            ("ui/hud/credit-font.4bpp", 352),
            ("ui/hud/credit-minus.4bpp", 32),
            ("ui/hud/bar-fill-masks.bin", 32),
            ("ui/hud/bar-edge-masks.bin", 32),
            ("ui/hud/bar-colors.bin", 16),
        ] {
            add(name, vec![0; len]);
        }
        for (family, count) in [("field", 27), ("building", 19)] {
            let mut attributes = String::from("id\tword_20\n");
            for id in 0..count {
                use std::fmt::Write;
                writeln!(&mut attributes, "{id}\t{}", id + 13).unwrap();
            }
            add(
                &format!("gameplay/{family}-attributes.tsv"),
                attributes.into_bytes(),
            );
        }
        for (family, count) in [("product", 18), ("starport", 12), ("labels", 3)] {
            add(
                &format!("ui/panels/{family}/positions.bin"),
                vec![0; count * 4],
            );
            for i in 0..count {
                add(
                    &format!("ui/panels/{family}/slot-{i:02}.frame"),
                    ui.panel_cursor.encode(),
                );
            }
        }
        for i in 0..10 {
            add(
                &format!("ui/panels/starport/animation-{i:02}.frame"),
                ui.panel_cursor.encode(),
            );
        }
        for i in 0..4 {
            add(
                &format!("ui/panels/product/power-indicator-{i:02}.frame"),
                test_fixtures::sprite_frame(748 + i).encode(),
            );
        }
        for (path, frame) in [
            ("ui/panels/damage.frame", &ui.damage_frame),
            ("ui/panels/starport/flight.frame", &ui.starport_flight),
            ("ui/panels/cursor.frame", &ui.panel_cursor),
            ("ui/hud/cursor-box.frame", &ui.radar_frame),
            ("ui/hud/minimap.frame", &ui.notice_frame),
            ("ui/hud/primary-icon.frame", &ui.primary),
            ("ui/hud/secondary-icon.frame", &ui.secondary),
            ("ui/hud/credits.frame", &ui.credits_frame),
            ("ui/hud/primary-bar.frame", &ui.primary_bar),
            ("ui/hud/secondary-bar.frame", &ui.secondary_bar),
            ("ui/hud/status.frame", &ui.status),
            ("ui/hud/power.frame", &ui.power_shortage),
        ] {
            add(path, frame.encode());
        }
        for (family, frames) in [("ready", &ui.ready), ("repair", &ui.ready)] {
            for (i, frame) in frames.iter().enumerate() {
                add(&format!("ui/hud/{family}-{i}.frame"), frame.encode());
            }
        }

        let check = |source: &dyn AssetSource| {
            let actual = LiveAssets::load(source).unwrap();
            assert_eq!(actual.radar_descriptor(false), ui.radar_descriptor(false));
            assert_eq!(actual.radar_descriptor(true), ui.radar_descriptor(true));
        };
        let browser = |entries: &BTreeMap<String, Vec<u8>>| {
            let mut bytes = bundle::MAGIC.to_vec();
            bytes.extend((entries.len() as u32).to_le_bytes());
            for (name, data) in entries {
                bytes.extend((name.len() as u16).to_le_bytes());
                bytes.extend((data.len() as u32).to_le_bytes());
                bytes.extend(name.as_bytes());
                bytes.extend(data);
            }
            bytes
        };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/radar-loader-fixture-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        let write = |name: &str, bytes: &[u8]| {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        };
        for (name, bytes) in &files {
            write(name, bytes);
        }
        let directory = FileAssets(&root);
        check(&directory);
        check(&bundle::index(&browser(&files)).unwrap());
        for (name, bytes) in [
            ("ui/hud/cursor-tile.frame", b"surplus frame".as_slice()),
            ("ui/hud/cursor-tile.4bpp", b"surplus tile".as_slice()),
        ] {
            write(name, bytes);
            files.insert(name.into(), bytes.into());
        }
        check(&directory);
        check(&bundle::index(&browser(&files)).unwrap());

        let needed = "ui/hud/credit-font.4bpp";
        fs::remove_file(root.join(needed)).unwrap();
        files.remove(needed).unwrap();
        let missing = |source: &dyn AssetSource| {
            assert!(LiveAssets::load(source)
                .unwrap_err()
                .to_string()
                .contains(needed));
        };
        missing(&directory);
        missing(&bundle::index(&browser(&files)).unwrap());
        fs::remove_dir_all(&root).unwrap();
    }

    pub(crate) fn malformed_hud_resources() -> Vec<(&'static str, Vec<u8>, &'static str)> {
        vec![
            (
                "ui/panels/starport/flight-positions.bin",
                vec![0x45; 63],
                "flight-positions.bin",
            ),
            (
                "ui/panels/product/power-indicator-shapes.bin",
                vec![0x51; 7],
                "product power shape",
            ),
            (
                "ui/panels/product/power-indicator-00.frame",
                test_fixtures::sprite_frame(347).encode(),
                "product power graphic range",
            ),
            (
                "ui/panels/product/blink-colors.bin",
                vec![0x33, 9, 11, 3],
                "product cursor blink color",
            ),
            (
                "ui/panels/starport/damage-colors.bin",
                vec![0x58; 16],
                "modal color table",
            ),
            (
                "gameplay/field-attributes.tsv",
                b"id\tword_20\n0\t154\n2\t175\n".to_vec(),
                "field-attributes.tsv",
            ),
            (
                "gameplay/field-attributes.tsv",
                b"id\tword_20\n0\t154\n".to_vec(),
                "field-attributes.tsv",
            ),
        ]
    }

    #[test]
    fn modal_ui_slots_distinguish_ordinary_and_market_hover_and_recolor_only_visible_pixels() {
        let ui = LiveAssets::synthetic();
        let (x, y) = ui.product_positions()[0];
        assert_eq!(ui.panel_hit(x, y, 1), Some(0));
        assert_eq!(ui.panel_hit(x, y, 0), None);
        let (x, y) = ui.starport_slot_position(0).unwrap();
        assert_eq!(ui.panel_hit_kind(x, y, 1, true), Some(0));
        assert_eq!(ui.starport_slot_position(usize::MAX), None);
        assert_eq!(
            ui.product_cursor_graphic(Some(usize::MAX)),
            ui.panel_cursor_tiles
        );
        let flash = ui.product_blink_colors[1] * 17;
        assert_ne!(flash, 0);
        assert_eq!(
            ui.product_cursor_graphic(Some(1)),
            ui.panel_cursor_tiles
                .iter()
                .map(|&byte| if byte == 0 { 0 } else { flash })
                .collect::<Vec<_>>()
        );

        for (path, bytes, expected) in malformed_hud_resources()
            .into_iter()
            .filter(|case| case.0.starts_with("gameplay/"))
        {
            let mut data = MemoryAssets::default();
            data.insert(path.into(), bytes).unwrap();
            assert!(visuals(&data, "field", 27)
                .err()
                .unwrap()
                .to_string()
                .ends_with(expected));
        }
    }

    #[test]
    #[ignore = "requires locally extracted HUD and production layout resources"]
    fn live_ui_loading_rejects_invalid_geometry_and_color_tables() {
        use crate::test_fixtures::ReplacedResource;

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let base = FileAssets(&root);
        for (path, bytes, expected) in malformed_hud_resources()
            .into_iter()
            .filter(|case| case.0.starts_with("ui/"))
        {
            let bad = ReplacedResource {
                base: &base,
                path,
                bytes: &bytes,
            };
            let error = LiveAssets::load(&bad).unwrap_err();
            assert!(error.to_string().ends_with(expected), "{path}: {error}");
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl LiveAssets {
    /// Construct authored battlefield UI assets.
    ///
    /// Returns the live menu and battlefield graphics.
    pub(crate) fn synthetic() -> Self {
        let frame = crate::test_fixtures::sprite_frame;
        let radar_frame = SpriteFrame {
            source_header: 3,
            pieces: (0..4)
                .map(|i| {
                    let mut piece = frame(0xc000 | (520 + 16 * i)).pieces[0];
                    piece.size = (3 << 10) | (3 << 8);
                    piece.cull_width = 32;
                    piece.cull_height = 32;
                    piece.x = (i % 2) as i16 * 32;
                    piece.y = (i / 2) as i16 * 32;
                    piece
                })
                .collect(),
        };
        let radar_animation_frame =
            super::descriptors::radar_animation_frame(&radar_frame).unwrap();
        let patch = |bytes: u16, first: u16| {
            (first..first + bytes / 2)
                .flat_map(u16::to_be_bytes)
                .collect()
        };
        let slot = |i| ((i * 16, i * 8), frame(1 + i as u16));
        Self {
            field: (0..crate::catalog::FIELD_COUNT)
                .map(|i| TypeVisual {
                    icon: 340 + i as u16 % 12,
                })
                .collect(),
            building: (0..crate::catalog::BUILDING_COUNT)
                .map(|i| TypeVisual {
                    icon: 340 + i as u16 % 12,
                })
                .collect(),
            credit: crate::test_fixtures::tiles(147, 11).bytes,
            minus: vec![0x29; 32],
            fills: [0x55555555; 8],
            edges: [0x66666666; 8],
            colors: [0x33333333, 0x77777777, 0xaaaa_aaaa, 0xdddd_dddd],
            radar_frame,
            radar_animation_frame,
            notice_frame: frame(4),
            primary: frame(5),
            secondary: frame(6),
            credits_frame: frame(7),
            primary_bar: frame(8),
            secondary_bar: frame(9),
            status: frame(10),
            power_shortage: frame(11),
            ready: (12..18).chain([34]).map(frame).collect(),
            repair: (18..24).map(frame).collect(),
            panel_slots: (0..18).map(slot).collect(),
            product_map_patches: [patch(64, 65), patch(4, 102), patch(4, 110)],
            product_blink_colors: [1, 3, 7, 9],
            starport_blink_colors: [2, 4, 8, 10],
            damage_colors: std::array::from_fn(|line| {
                std::array::from_fn(|i| (line * 2 + i) as u8 % 16)
            }),
            damage_frame: frame(24),
            product_power_tiles: vec![0x3a; 32],
            product_power_shapes: std::array::from_fn(|i| i as u8),
            product_power_frames: (25..32).map(frame).collect(),
            product_power_position: (72, 80),
            starport_slots: (0..18).map(slot).collect(),
            starport_crane: (0..10).map(slot).collect(),
            starport_flight: frame(32),
            starport_flight_positions: (0..180).map(|i| (40 + i, 24 + i / 6)).collect(),
            starport_map_patches: [patch(32, 107), patch(96, 130)],
            panel_labels: (0..3).map(slot).collect(),
            panel_cursor: frame(33),
            panel_cursor_tiles: vec![0x48; 32],
            panel_text: [1; 18],
        }
    }
}
