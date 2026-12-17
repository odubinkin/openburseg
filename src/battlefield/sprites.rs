//! Sprite piece geometry, logical atlas references and separate images.
use super::*;
use crate::mission::{FieldKind, Heading, House};

/// Slot count used to bound this operation.
pub const SLOT_COUNT: usize = 357;
/// Tank frame count used to bound this operation.
pub const TANK_FRAME_COUNT: usize = 256;
/// Secondary frame count used to bound this operation.
pub const SECONDARY_FRAME_COUNT: usize = 24;
/// Alternate frame count used to bound this operation.
pub const ALTERNATE_FRAME_COUNT: usize = 4;

/// Logical descriptor priority shared by allocation and raster publication.
/// The vertical key is the source's unsigned coordinate plus the first
/// piece offset; it is deliberately independent of the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[derive(save_derive::Save)]
pub struct SpritePriority {
    /// The class stored for this sprite priority.
    class: u8,
    /// The vertical stored for this sprite priority.
    vertical: u16,
}
impl SpritePriority {
    /// Construct the sprite priority with the supplied initial state.
    ///
    /// - `class` The class used by this operation.
    /// - `coordinate` The coordinate used by this operation.
    /// - `first_piece_y` The vertical coordinate of the first piece.
    ///
    /// Returns the constructed sprite priority.
    pub fn new(class: u8, coordinate: i32, first_piece_y: i16) -> Self {
        Self {
            class,
            vertical: (coordinate + i32::from(first_piece_y)) as u16,
        }
    }

    /// Obtain the for frame for the sprite priority.
    ///
    /// - `class` The class used by this operation.
    /// - `coordinate` The coordinate used by this operation.
    /// - `frame` The frame to render, decode, or advance.
    ///
    /// Returns the constructed sprite priority.
    pub fn for_frame(class: u8, coordinate: i32, frame: &SpriteFrame) -> Self {
        Self::new(class, coordinate, frame.pieces.first().map_or(0, |p| p.y))
    }

    /// Obtain the key for the sprite priority.
    ///
    /// Returns the key.
    pub fn key(self) -> u32 {
        u32::from(self.class) * 65536 + u32::from(self.vertical)
    }
}

/// Supported types of sprite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteKind {
    /// The missing alternative for sprite kind.
    Missing,
    /// The static alternative for sprite kind.
    Static,
    /// The embedded alternative for sprite kind.
    Embedded,
    /// The portrait alternative for sprite kind.
    Portrait,
    /// The cursor alternative for sprite kind.
    Cursor,
    /// The dynamic alternative for sprite kind.
    Dynamic,
}
/// The sprite piece used by the sprites module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpritePiece {
    /// The cull width stored for this sprite piece.
    pub cull_width: i16,
    /// The cull height stored for this sprite piece.
    pub cull_height: i16,
    /// The vertical coordinate.
    pub y: i16,
    /// The size stored for this sprite piece.
    pub size: u16,
    /// The tile index or descriptor to inspect or draw.
    pub tile: TileRef,
    /// The horizontal coordinate.
    pub x: i16,
}

impl SpritePiece {
    /// Maximum RGBA bytes for the encoded 4 × 4 tile dimensions.
    pub(crate) const MAX_RGBA_BYTES: usize = 32 * 32 * 4;

    /// Original per-piece world clipping and palette/flip composition.
    /// Explicit piece banks also retain their encoded reflection bits.
    ///
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `palette` The color palette used for selection or rendering.
    /// - `flips` The flips used by this operation.
    ///
    /// Returns the world if it is available.
    pub fn project_world(self, origin: (i32, i32), palette: u8, flips: u16) -> Option<Self> {
        self.project_in(origin,palette,flips,None)
    }

    /// Preserve Classic admission while allowing additional visible pieces.
    ///
    /// - `origin` Anchor relative to the logical camera.
    /// - `palette` Descriptor palette.
    /// - `flips` Descriptor reflections.
    /// - `bounds` Extra half-open clip rectangle.
    ///
    /// Returns the projected piece when it intersects either view.
    pub(crate) fn project_in(self, origin:(i32,i32),palette:u8,flips:u16,bounds:Option<[i32;4]>)->Option<Self>{
        let x = origin.0 + i32::from(self.x);
        let y = origin.1 + i32::from(self.y);
        if (x > 319
            || y > 223
            || x + i32::from(self.cull_width) < 0
            || y + i32::from(self.cull_height) < 0)
            && !bounds.is_some_and(|[l,t,r,b]| x<r && y<b &&
                x+self.columns() as i32*8>l && y+self.rows() as i32*8>t)
        {
            return None;
        }
        let attr = self.tile.0;
        let mut projected = (attr & 0x9fff) ^ (u16::from(palette & 3) << 13 | (flips & 3) << 11);
        if attr & 0x6000 != 0 {
            projected = (projected & 0x9fff) | attr;
        }
        Some(Self {
            tile: TileRef(projected),
            ..self
        })
    }

    /// Obtain the columns for the sprite piece.
    ///
    /// Returns the columns.
    pub fn columns(self) -> usize {
        usize::from((self.size >> 10) & 3) + 1
    }
    /// Obtain the rows for the sprite piece.
    ///
    /// Returns the rows.
    pub fn rows(self) -> usize {
        usize::from((self.size >> 8) & 3) + 1
    }
    /// Piece preview in RGBA; tiles are stored in column-major order.
    /// The caller can supply the actual per-frame graphics and choose a palette.
    ///
    /// - `atlas` The atlas used by this operation.
    /// - `variant` The variant, if supplied.
    /// - `palette` The color palette used for selection or rendering.
    /// - `phase` The phase, if supplied.
    ///
    /// Returns the RGBA if it is available.
    pub fn rgba(
        self,
        atlas: &Atlas,
        variant: Option<&TileChunk>,
        palette: Option<u8>,
        phase: Option<usize>,
    ) -> Option<Vec<u8>> {
        self.rgba_animated(atlas, variant, palette, [phase; 2])
    }

    /// Obtain the RGBA animated for the sprite piece.
    ///
    /// - `atlas` The atlas used by this operation.
    /// - `variant` The variant, if supplied.
    /// - `palette` The color palette used for selection or rendering.
    /// - `phases` The phases used by this operation.
    ///
    /// Returns the RGBA animated if it is available.
    pub fn rgba_animated(
        self,
        atlas: &Atlas,
        variant: Option<&TileChunk>,
        palette: Option<u8>,
        phases: [Option<usize>; 2],
    ) -> Option<Vec<u8>> {
        let palette = palette.unwrap_or(self.tile.palette());
        if palette > 3 || phases.iter().flatten().any(|&p| p >= 3) {
            return None;
        }
        self.rgba_with(
            |id| variant.and_then(|v| v.tile(id)).or_else(|| atlas.animated_tile(id, phases)),
            |c| atlas.color(palette, c),
        )
    }

    /// Shared column-major piece raster. The caller supplies the logical
    /// tile resource and color bank; neither mission nor modal owns a
    /// hardware tile address space.
    ///
    /// - `tile_at` The tile at used by this operation.
    /// - `color` The color used by this operation.
    ///
    /// Returns the RGBA with if it is available.
    pub(crate) fn rgba_with<'a>(
        self,
        tile_at: impl FnMut(u16) -> Option<&'a [u8; 32]>,
        color: impl FnMut(u8) -> [u8; 3],
    ) -> Option<Vec<u8>> {
        let mut out = vec![0; self.columns() * self.rows() * 8 * 8 * 4];
        self.rgba_into(&mut out, tile_at, color)?;
        Some(out)
    }

    /// Decode into reusable storage before publishing the piece.
    ///
    /// - `out` The caller's scratch buffer.
    /// - `tile_at` Resolves a logical tile index.
    /// - `color` Resolves an indexed color.
    ///
    /// Returns the completed RGBA slice if every tile was available.
    pub(crate) fn rgba_into<'a, 'out>(
        self,
        out: &'out mut [u8],
        mut tile_at: impl FnMut(u16) -> Option<&'a [u8; 32]>,
        mut color: impl FnMut(u8) -> [u8; 3],
    ) -> Option<&'out [u8]> {
        let (w, h) = (self.columns() * 8, self.rows() * 8);
        let out = out.get_mut(..w * h * 4)?;
        for y in 0..h {
            for x in 0..w {
                let sx = if self.tile.flip_x() { w - 1 - x } else { x };
                let sy = if self.tile.flip_y() { h - 1 - y } else { y };
                let id = self.tile.id() + (sx / 8 * self.rows() + sy / 8) as u16;
                let c = pixel(tile_at(id)?, sx % 8, sy % 8);
                let at = (y * w + x) * 4;
                out[at..at + 3].copy_from_slice(&color(c));
                out[at + 3] = if c == 0 { 0 } else { 255 };
            }
        }
        Some(out)
    }
}
/// The sprite frame used by the sprites module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteFrame {
    /// Embedded piece records retain the preceding word, not a fabricated count.
    pub source_header: u16,
    /// The pieces stored for this sprite frame.
    pub pieces: Vec<SpritePiece>,
}
impl SpriteFrame {
    /// Decode the sprite frame.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    /// - `embedded` Whether embedded applies to this operation.
    ///
    /// Returns the sprite frame on success, or the error that prevented it from being created.
    pub(crate) fn decode(bytes: &[u8], embedded: bool) -> Result<Self> {
        Self::decode_bounded(bytes, embedded, 16)
    }
    /// Full-screen modal descriptors may contain up to 32 sprite pieces.
    /// Ordinary field sprite banks retain their stricter sixteen-piece bound.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub(crate) fn decode_menu(bytes: &[u8]) -> Result<Self> {
        Self::decode_bounded(bytes, false, 32)
    }
    /// Decode the bounded.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    /// - `embedded` Whether embedded applies to this operation.
    /// - `limit` The maximum value or count to allow.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub(crate) fn decode_bounded(bytes: &[u8], embedded: bool, limit: usize) -> Result<Self> {
        if bytes.len() < 2 {
            return Err(invalid("short sprite frame"));
        }
        let source_header = word(bytes, 0);
        let n = if embedded {
            1
        } else {
            usize::from(source_header) + 1
        };
        if n > limit || bytes.len() != 2 + n * 12 {
            return Err(invalid("invalid sprite frame length"));
        }
        let pieces = bytes[2..]
            .chunks_exact(12)
            .map(|p| SpritePiece {
                cull_width: word(p, 0) as i16,
                cull_height: word(p, 2) as i16,
                y: word(p, 4) as i16,
                size: word(p, 6),
                tile: TileRef(word(p, 8)),
                x: word(p, 10) as i16,
            })
            .collect();
        Ok(Self {
            source_header,
            pieces,
        })
    }
    /// Obtain the encode for the sprite frame.
    ///
    /// Returns the collection of encode.
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = self.source_header.to_be_bytes().to_vec();
        for p in &self.pieces {
            for v in [
                p.cull_width as u16,
                p.cull_height as u16,
                p.y as u16,
                p.size,
                p.tile.0,
                p.x as u16,
            ] {
                bytes.extend(v.to_be_bytes());
            }
        }
        bytes
    }
    /// Obtain the validate for the sprite frame.
    ///
    /// - `atlas` The atlas used by this operation.
    /// - `kind` The entity, resource, or operation type.
    /// - `graphic` The graphic, if supplied.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn validate(&self, atlas: &Atlas, kind: SpriteKind, graphic: Option<&TileChunk>) -> Result<()> {
        for p in &self.pieces {
            let n = (p.columns() * p.rows()) as u16;
            for id in p.tile.id()..p.tile.id() + n {
                if atlas.tile(id, None).is_none()
                    && graphic.is_none_or(|g| g.tile(id).is_none())
                    && !(matches!(kind, SpriteKind::Cursor | SpriteKind::Dynamic)
                        && (1980..1996).contains(&id))
                {
                    return Err(invalid(format!("sprite references unavailable tile {id}")));
                }
            }
        }
        Ok(())
    }
}
/// The sprite slot used by the sprites module.
#[derive(Debug)]
pub struct SpriteSlot {
    /// The class stored for this sprite slot.
    pub class: u8,
    /// The entity, resource, or operation type.
    pub kind: SpriteKind,
    /// The frame to render, decode, or advance.
    pub frame: Option<SpriteFrame>,
    /// Portrait/cursor: independent local image, not atlas placement.
    /// Dynamic: local tile range for this particular frame.
    pub graphic: Option<TileChunk>,
}

/// The possible shared sprite bank values used by sprites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[derive(save_derive::Save)]
pub(crate) enum SharedSpriteBank {
    /// The sandworm bite alternative for shared sprite bank.
    SandwormBite,
    /// The missile alternative for shared sprite bank.
    Missile,
    /// The saboteur alternative for shared sprite bank.
    Saboteur,
    /// The dust alternative for shared sprite bank.
    Dust,
}

impl SharedSpriteBank {
    /// Obtain the for slot for the shared sprite bank.
    ///
    /// - `slot` The slot index to inspect or use.
    ///
    /// Returns the for slot if it is available.
    pub(crate) fn for_slot(slot: u16) -> Option<Self> {
        match slot {
            0xda..=0xde => Some(Self::SandwormBite),
            0x116..=0x11a => Some(Self::Missile),
            0x12d..=0x136 => Some(Self::Saboteur),
            0xb4..=0xb6 => Some(Self::Dust),
            _ => None,
        }
    }
}

/// The most recent extracted image selected for each shared bank.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub(crate) struct SharedSpriteImages([Option<u16>; 4]);

impl SharedSpriteImages {
    /// Banks used by shared sprite images.
    pub(crate) const BANKS: [SharedSpriteBank; 4] = [
        SharedSpriteBank::SandwormBite,
        SharedSpriteBank::Missile,
        SharedSpriteBank::Saboteur,
        SharedSpriteBank::Dust,
    ];

    /// Apply the select operation to the shared sprite images.
    ///
    /// - `slot` The slot index to inspect or use.
    pub(crate) fn select(&mut self, slot: u16) {
        if let Some(bank) = SharedSpriteBank::for_slot(slot) {
            self.0[bank as usize] = Some(slot);
        }
    }

    /// Look up the resource slot selected for a shared image.
    ///
    /// - `bank` The resource bank to inspect.
    ///
    /// Returns the selected slot if an image is available.
    pub(crate) fn slot(self, bank: SharedSpriteBank) -> Option<u16> {
        self.0[bank as usize]
    }

    /// Obtain the graphic for the shared sprite images.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `sprites` The sprites used by this operation.
    ///
    /// Returns the graphic if it is available.
    pub(crate) fn graphic(self, bank: SharedSpriteBank, sprites: &Sprites) -> Option<&TileChunk> {
        let slot = self.slot(bank)?;
        sprites.slots.get(usize::from(slot))?.graphic.as_ref()
    }
}

/// An image request survives descriptor replacement or retirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub(crate) enum SpriteImageUpdate {
    /// The shared alternative for sprite image update.
    Shared {
        /// The resource or memory bank to use.
        bank: SharedSpriteBank,
        /// The slot index to inspect or use.
        slot: u16 },
    /// The frigate alternative for sprite image update.
    Frigate(u8),
    /// The periodic alternative for sprite image update.
    Periodic {
        /// The group stored for this periodic.
        group: usize,
        /// The phase stored for this periodic.
        phase: usize },
    /// The credits alternative for sprite image update.
    Credits(u32),
    /// The radar image alternative for sprite image update.
    RadarImage(usize),
    /// The radar row alternative for sprite image update.
    RadarRow {
        /// The vertical coordinate.
        y: usize,
        /// The packed stored for this radar row.
        packed: [u8; 32] },
    /// The radar clear alternative for sprite image update.
    RadarClear(House),
}

/// Pointer-free published field descriptor. The variant is retained until
/// the next permitted source refresh; it is not recomputed by rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub enum FieldImage {
    /// The slot alternative for field image.
    Slot(u16),
    /// The tank alternative for field image.
    Tank {
        /// The entity, resource, or operation type.
        kind: u8,
        /// Whether firing applies to this tank.
        firing: bool,
        /// The primary stored for this tank.
        primary: u8,
        /// The secondary stored for this tank.
        secondary: u8,
    },
    /// The ornithopter alternative for field image.
    Ornithopter(u8),
    /// The frigate alternative for field image.
    Frigate {
        /// The slot index to inspect or use.
        slot: u16,
        /// The variant stored for this frigate.
        variant: u8,
    },
}

/// The field sprite used by the sprites module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct FieldSprite {
    /// The image stored for this field sprite.
    pub image: FieldImage,
    /// The color palette used for selection or rendering.
    pub palette: u8,
    /// The flips stored for this field sprite.
    pub flips: u16,
}

/// The field pose used by the sprites module.
#[derive(Debug, Clone, Copy)]
pub struct FieldPose {
    /// The entity, resource, or operation type.
    pub kind: FieldKind,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The primary stored for this field pose.
    pub primary: Heading,
    /// The secondary stored for this field pose.
    pub secondary: Heading,
    /// The animation state or sequence to use.
    pub animation: u8,
    /// Whether carrying applies to this field pose.
    pub carrying: bool,
    /// Whether waiting applies to this field pose.
    pub waiting: bool,
    /// Whether firing applies to this field pose.
    pub firing: bool,
}

impl FieldPose {
    /// Obtain the initial for the field pose.
    ///
    /// - `kind` The entity, resource, or operation type.
    /// - `owner` The house that owns or controls the entity.
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the constructed field pose.
    pub fn initial(kind: FieldKind, owner: House, heading: Heading) -> Self {
        Self {
            kind,
            owner,
            primary: heading,
            secondary: heading,
            animation: 0,
            carrying: false,
            waiting: false,
            firing: false,
        }
    }
}

impl FieldSprite {
    /// Obtain the initial for the field sprite.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `kind` The entity, resource, or operation type.
    /// - `owner` The house that owns or controls the entity.
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the constructed field sprite.
    pub fn initial(
        battlefield: &BattlefieldAssets,
        kind: FieldKind,
        owner: House,
        heading: Heading,
    ) -> Self {
        Self::select(battlefield, FieldPose::initial(kind, owner, heading))
    }

    /// Source 01220C and its stock selector branches. All selected images
    /// resolve through named extracted banks, not CPU descriptors.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `pose` The pose used by this operation.
    ///
    /// Returns the constructed field sprite.
    pub fn select(battlefield: &BattlefieldAssets, pose: FieldPose) -> Self {
        let k = pose.kind.id();
        let a = &battlefield.animations;
        let s = &battlefield.sprites;
        let v = a.fields[k];
        let octant = pose.primary.octant();
        let sector = (usize::from(pose.primary.units()) + 8) / 16 % 16;
        let mut palette = s.owner_palettes[pose.owner.id()];
        if k == 25 {
            palette = s.owner_palettes[House::Harkonnen.id()];
        }
        if matches!(k, 9 | 10) {
            return Self {
                image: FieldImage::Tank {
                    kind: k as u8,
                    firing: pose.firing,
                    primary: octant as u8,
                    secondary: pose.secondary.octant() as u8,
                },
                palette,
                flips: 0,
            };
        }
        let (offset, flips) = match v.mode {
            1 | 5 if k != 25 => {
                let d = a.directions.octants[octant];
                (d.variant, d.flips)
            }
            2 => {
                let d = a.directions.sectors[sector];
                (d.variant, d.flips)
            }
            3 | 4 => {
                let d = a.directions.infantry[octant];
                (
                    d.variant.wrapping_mul(3).wrapping_add_signed(i16::from(
                        a.directions.animation_delta[usize::from(pose.animation & 3)],
                    )),
                    d.flips,
                )
            }
            _ => (0, 0),
        };
        let image = match k {
            1 => FieldImage::Ornithopter((offset & 3) as u8),
            26 => FieldImage::Frigate {
                slot: v.base,
                variant: if pose.waiting { 3 } else { (offset & 3) as u8 },
            },
            24 => FieldImage::Slot(a.directions.sonic[sector]),
            _ => FieldImage::Slot(
                v.base
                    .wrapping_add(offset)
                    .wrapping_add(if k == 0 && pose.carrying { 3 } else { 0 }),
            ),
        };
        if let FieldImage::Slot(id) = image {
            if s.slots
                .get(usize::from(id))
                .is_some_and(|slot| slot.class == 0x0b)
            {
                palette = 0;
            }
        }
        Self {
            image,
            palette,
            flips,
        }
    }
}

/// The sprites used by the sprites module.
#[derive(Debug)]
pub struct Sprites {
    /// The slots stored for this sprites.
    pub slots: Vec<SpriteSlot>,
    /// Four groups of 64 records: type 9/10 normal, type 9/10 firing.
    pub tanks: Vec<SpriteFrame>,
    /// The secondary stored for this sprites.
    pub secondary: Vec<SpriteFrame>,
    /// The alternate stored for this sprites.
    pub alternate: Vec<SpriteFrame>,
    /// The frigate variants stored for this sprites.
    pub frigate_variants: Vec<TileChunk>,
    /// The secondary cursor stored for this sprites.
    pub secondary_cursor: TileChunk,
    /// The cursor short tails stored for this sprites.
    cursor_short_tails: Vec<u8>,
    /// The secondary cursor frame stored for this sprites.
    pub secondary_cursor_frame: SpriteFrame,
    /// The placement cursors stored for this sprites.
    pub placement_cursors: Vec<SpriteFrame>,
    /// Width and height in logical pixels for each cursor layout.
    cursor_extents: [(i32, i32); 9],
    /// Signed pixel displacement for each step over rough ground.
    pub(crate) rough_offsets: [(i32, i32); 8],
    /// The cursor palettes stored for this sprites.
    pub cursor_palettes: [u8; 3],
    /// The owner palettes stored for this sprites.
    pub owner_palettes: [u8; 8],
}
/// Obtain the group for the sprites.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
/// - `count` The number of records or iterations to process.
/// - `pieces` The pieces used by this operation.
/// - `atlas` The atlas used by this operation.
///
/// Returns the resulting collection of `SpriteFrame` records, or an error if the operation cannot complete.
fn group(
    root: &dyn AssetSource,
    name: &str,
    count: usize,
    pieces: usize,
    atlas: &Atlas,
) -> Result<Vec<SpriteFrame>> {
    let len = 2 + pieces * 12;
    let data = exact(root, name, len * count)?;
    data.chunks_exact(len)
        .map(|row| {
            let frame = SpriteFrame::decode(row, false)?;
            frame.validate(atlas, SpriteKind::Static, None)?;
            Ok(frame)
        })
        .collect()
}
/// Decode a fixed number of signed pixel pairs from the battlefield pack.
///
/// - `root` The source of the asset pack.
/// - `name` The path relative to the battlefield directory.
///
/// Returns the pairs in layout order or an error for missing or incorrectly sized data.
fn pixel_pairs<const N: usize>(root: &dyn AssetSource, name: &str) -> Result<[(i32, i32); N]> {
    let bytes = exact(root, name, N * 4)?;
    let signed = |at| i32::from(word(&bytes, at) as i16);
    Ok(std::array::from_fn(|i| (signed(i * 4), signed(i * 4 + 2))))
}

impl Sprites {
    /// Look up the logical dimensions of a cursor frame.
    ///
    /// - `layout` The layout identifier from the frame header.
    ///
    /// Returns the width and height in pixels, or None for an unknown layout.
    pub fn cursor_extent(&self, layout: u16) -> Option<(i32, i32)> {
        self.cursor_extents.get(usize::from(layout)).copied()
    }

    /// Load the sprites.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `atlas` The atlas used by this operation.
    ///
    /// Returns the sprites on success, or the error that prevented it from being created.
    pub(super) fn load(root: &dyn AssetSource, atlas: &Atlas) -> Result<Self> {
        let data = exact(root, "sprites/index.bin", SLOT_COUNT * 6)?;
        let mut slots = Vec::with_capacity(SLOT_COUNT);
        for (id, row) in data.chunks_exact(6).enumerate() {
            let kind = match row[1] {
                0 => SpriteKind::Missing,
                1 => SpriteKind::Static,
                2 => SpriteKind::Embedded,
                3 => SpriteKind::Portrait,
                4 => SpriteKind::Cursor,
                5 => SpriteKind::Dynamic,
                _ => return Err(invalid("unknown sprite slot kind")),
            };
            let first = word(row, 2);
            let count = usize::from(word(row, 4));
            let embedded = matches!(id, 109 | 110 | 116 | 117 | 118 | 126 | 127 | 128);
            if (kind == SpriteKind::Embedded) != embedded
                || (kind == SpriteKind::Portrait) != (64..=106).contains(&id)
            {
                return Err(invalid("invalid special sprite slot"));
            }
            let graphic = match kind {
                SpriteKind::Portrait
                    if first == 0 && count == 12 && matches!(row[0], 0xfe | 0xff) =>
                {
                    Some(TileChunk::load(
                        root,
                        &format!("sprites/{id:03}.4bpp"),
                        first,
                        count,
                    )?)
                }
                SpriteKind::Cursor if first == 0 && matches!(count, 4 | 8) => Some(
                    TileChunk::load(root, &format!("sprites/{id:03}.4bpp"), first, count)?,
                ),
                SpriteKind::Dynamic if (1..=16).contains(&count) => Some(TileChunk::load(
                    root,
                    &format!("sprites/{id:03}.4bpp"),
                    first,
                    count,
                )?),
                SpriteKind::Missing | SpriteKind::Static | SpriteKind::Embedded
                    if first == 0 && count == 0 =>
                {
                    None
                }
                _ => return Err(invalid(format!("invalid graphics for sprite {id}"))),
            };
            let frame = if matches!(kind, SpriteKind::Missing | SpriteKind::Portrait) {
                None
            } else {
                let frame =
                    SpriteFrame::decode(&read(root, &format!("sprites/{id:03}.frame"))?, embedded)?;
                frame
                    .validate(atlas, kind, graphic.as_ref())
                    .map_err(|e| invalid(format!("sprite {id}: {e}")))?;
                Some(frame)
            };
            slots.push(SpriteSlot {
                class: row[0],
                kind,
                frame,
                graphic,
            });
        }
        if slots
            .iter()
            .filter(|s| s.kind == SpriteKind::Missing)
            .count()
            != 74
        {
            return Err(invalid("invalid missing sprite count"));
        }
        let tanks = group(root, "sprites/tanks.frames", TANK_FRAME_COUNT, 2, atlas)?;
        let secondary = group(
            root,
            "sprites/secondary.frames",
            SECONDARY_FRAME_COUNT,
            1,
            atlas,
        )?;
        let alternate = group(
            root,
            "sprites/alternate.frames",
            ALTERNATE_FRAME_COUNT,
            1,
            atlas,
        )?;
        let frigate_variants = (0..4)
            .map(|i| TileChunk::load(root, &format!("sprites/frigate-{i}.4bpp"), 1022, 16))
            .collect::<Result<_>>()?;
        let cursor_short_tails = exact(root, "sprites/cursor-short-tails.4bpp", 5 * 128)?;
        let secondary_cursor =
            TileChunk::load(root, "sprites/cursor-default-secondary.4bpp", 0, 8)?;
        let default = slots[1]
            .graphic
            .as_ref()
            .ok_or_else(|| invalid("missing default cursor graphics"))?;
        let combined = TileChunk {
            first: 1980,
            bytes: default
                .bytes
                .iter()
                .chain(&secondary_cursor.bytes)
                .copied()
                .collect(),
        };
        let secondary_cursor_frame = SpriteFrame::decode(
            &exact(root, "sprites/cursor-default-secondary.frame", 26)?,
            false,
        )?;
        secondary_cursor_frame.validate(atlas, SpriteKind::Static, Some(&combined))?;
        let placement_cursors = exact(root, "sprites/placement-cursors.frames", 16 * 50)?
            .chunks_exact(50)
            .map(|row| {
                let frame = SpriteFrame::decode(row, false)?;
                frame.validate(atlas, SpriteKind::Static, Some(&combined))?;
                Ok(frame)
            })
            .collect::<Result<_>>()?;
        let cursor_extents = pixel_pairs(root, "sprites/cursor-extents.bin")?;
        if cursor_extents.iter().any(|&(w, h)| w < 0 || h < 0) {
            return Err(invalid("negative cursor extent"));
        }
        let rough_offsets = pixel_pairs(root, "sprites/rough-offsets.bin")?;
        let colors = exact(root, "sprites/cursor-palettes.bin", 6)?;
        if (0..3).any(|i| word(&colors, 2 * i) & !0x6000 != 0) {
            return Err(invalid("invalid cursor palette mask"));
        }
        let cursor_palettes = std::array::from_fn(|i| (word(&colors, 2 * i) >> 13) as u8);
        let owner_palettes: [u8; 8] = exact(root, "sprites/owner-palettes.bin", 8)?
            .try_into()
            .unwrap();
        if owner_palettes.iter().any(|p| *p > 3) {
            return Err(invalid("invalid owner palette"));
        }
        Ok(Self {
            slots,
            tanks,
            secondary,
            alternate,
            frigate_variants,
            secondary_cursor,
            cursor_short_tails,
            secondary_cursor_frame,
            placement_cursors,
            cursor_extents,
            rough_offsets,
            cursor_palettes,
            owner_palettes,
        })
    }
    /// Resolve one tile of the original eight-tile cursor image. Some
    /// shapes normally use only four tiles; their trailing image data
    /// is retained for the preceding geometry during a bank transition.
    ///
    /// - `id` The identifier of the object to find or update.
    /// - `tile` The tile index or descriptor to inspect or draw.
    ///
    /// Returns the cursor image tile if it is available.
    pub fn cursor_image_tile(&self, id: u16, tile: u16) -> Option<&[u8; 32]> {
        let slot = self.slots.get(usize::from(id))?;
        if let Some(data) = slot.graphic.as_ref()?.tile(tile) {
            return Some(data);
        }
        if !(4..8).contains(&tile) {
            return None;
        }
        let short = [8, 9, 10, 11, 30].iter().position(|&n| n == id)?;
        let at = short * 128 + usize::from(tile - 4) * 32;
        self.cursor_short_tails.get(at..at + 32)?.try_into().ok()
    }
    /// The constructor selects the base slot before dynamic pose refresh.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the constructor class.
    pub fn constructor_class(&self, battlefield: &BattlefieldAssets, kind: FieldKind) -> u8 {
        self.slots[usize::from(battlefield.animations.fields[kind.id()].base)].class
    }
    /// Obtain the field frame for the sprites.
    ///
    /// - `sprite` Sprite descriptor containing the graphics and placement.
    ///
    /// Returns the field frame if it is available.
    pub fn field_frame(&self, sprite: FieldSprite) -> Option<(&SpriteFrame, Option<&TileChunk>)> {
        match sprite.image {
            FieldImage::Slot(id) => {
                let slot = self.slots.get(usize::from(id))?;
                Some((slot.frame.as_ref()?, slot.graphic.as_ref()))
            }
            FieldImage::Tank {
                kind,
                firing,
                primary,
                secondary,
            } => Some((
                self.tank_frame(kind, firing, usize::from(primary), usize::from(secondary))?,
                None,
            )),
            FieldImage::Ornithopter(variant) => {
                Some((self.alternate.get(usize::from(variant))?, None))
            }
            FieldImage::Frigate { slot, variant } => Some((
                self.slots.get(usize::from(slot))?.frame.as_ref()?,
                Some(self.frigate_variants.get(usize::from(variant))?),
            )),
        }
    }

    /// Obtain the tank frame for the sprites.
    ///
    /// - `unit_type` The unit type used by this operation.
    /// - `firing` Whether firing applies to this operation.
    /// - `primary` The primary used by this operation.
    /// - `secondary` The secondary used by this operation.
    ///
    /// Returns the tank frame if it is available.
    pub fn tank_frame(
        &self,
        unit_type: u8,
        firing: bool,
        primary: usize,
        secondary: usize,
    ) -> Option<&SpriteFrame> {
        if primary >= 8 || secondary >= 8 {
            return None;
        }
        let kind = match unit_type {
            9 => 0,
            10 => 1,
            _ => return None,
        };
        self.tanks
            .get((usize::from(firing) * 2 + kind) * 64 + primary * 8 + secondary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::MemoryAssets;

    #[test]
    fn pixel_pairs_preserve_signed_coordinates_and_require_exact_size() {
        let mut pack = MemoryAssets::default();
        let name = "sprites/test.bin";
        let missing = pixel_pairs::<2>(&pack, name).unwrap_err().to_string();
        assert!(missing.contains(name) && missing.contains("openburseg-extractor"));
        let bytes = [300i16, -7, -301, 5].into_iter().flat_map(i16::to_be_bytes).collect();
        pack.insert(format!("battlefield/{name}"), bytes).unwrap();
        assert_eq!(pixel_pairs::<2>(&pack, name).unwrap(), [(300, -7), (-301, 5)]);
        assert!(pixel_pairs::<1>(&pack, name).is_err());
        assert!(pixel_pairs::<3>(&pack, name).is_err());
    }
}

#[cfg(any(test, feature = "test-support"))]
pub(crate) mod fixture;
#[cfg(test)]
mod format_tests;
