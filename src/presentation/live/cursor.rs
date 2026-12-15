//! Logical cursor requests and display publication. Geometry changes at
//! input time, while the two eight-tile images settle on independent
//! display observations. This models visible timing, not a device queue.
use super::{descriptors::credit_tile, Camera, Point};
use crate::{
    assets::GameAssets,
    battlefield::{sprites::SpriteFrame, TILE_BYTES},
    mission::{Cell, House},
    world::{
        control::{Control, Selection},
        geometry::Position,
        World,
    },
};

/// The possible cursor shape values used by cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorShape {
    /// The slot alternative for cursor shape.
    Slot(u16),
    /// The placement alternative for cursor shape.
    Placement(u8),
}
impl CursorShape {
    /// Obtain the frame for the cursor shape.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the frame if it is available.
    pub fn frame(self, assets: &GameAssets) -> Option<&SpriteFrame> {
        let s = &assets.battlefield.sprites;
        match self {
            Self::Slot(id) => s.slots.get(usize::from(id))?.frame.as_ref(),
            Self::Placement(score) => s.placement_cursors.get(usize::from(score)),
        }
    }
}

/// The possible cursor image values used by cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorImage {
    /// The blank alternative for cursor image.
    Blank,
    /// The slot alternative for cursor image.
    Slot(u16),
    /// The placement secondary alternative for cursor image.
    PlacementSecondary,
}
impl CursorImage {
    /// Obtain the tile for the cursor image.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `i` The index of the item to process.
    ///
    /// Returns the tile if it is available.
    fn tile(self, assets: &GameAssets, i: u16) -> Option<&[u8; TILE_BYTES]> {
        let s = &assets.battlefield.sprites;
        match self {
            Self::Blank => None,
            Self::Slot(id) => s.cursor_image_tile(id, i),
            Self::PlacementSecondary => s.secondary_cursor.tile(i),
        }
    }
}

// The longest signed decimal text has eleven characters. Its final five
// glyphs share the primary cursor's eight-tile image.
/// Credit cursor tiles used by cursor.
const CREDIT_CURSOR_TILES: usize = 5;

/// The cursor banks used by the cursor module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorBanks(
    pub [CursorImage; 2],
    [Option<u8>; CREDIT_CURSOR_TILES],
    [Option<[u8; TILE_BYTES]>; CREDIT_CURSOR_TILES],
);
impl CursorBanks {
    /// Obtain the tile for the cursor banks.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the tile if it is available.
    pub fn tile<'a>(&'a self, assets: &'a GameAssets, id: u16) -> Option<&'a [u8; TILE_BYTES]> {
        let index = id.checked_sub(1980)?;
        if let Some(Some(tile)) = self.2.get(usize::from(index)) {
            return Some(tile);
        }
        if let Some(&Some(glyph)) = self.1.get(usize::from(index)) {
            return Some(credit_tile(assets, glyph));
        }
        let bank = usize::from(index / 8);
        self.0.get(bank)?.tile(assets, index % 8)
    }
}

/// The image bank used by the cursor module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ImageBank {
    /// The displayed stored for this image bank.
    displayed: CursorImage,
    /// The pending associated with this image bank, when present.
    pending: Option<CursorImage>,
    /// Whether observed applies to this image bank.
    observed: bool,
    /// Whether show on publish applies to this image bank.
    show_on_publish: bool,
}
impl ImageBank {
    /// Construct the image bank with the supplied initial state.
    ///
    /// - `displayed` The displayed used by this operation.
    ///
    /// Returns the constructed image bank.
    fn new(displayed: CursorImage) -> Self {
        Self {
            displayed,
            pending: None,
            observed: false,
            show_on_publish: false,
        }
    }
    /// Apply the request operation to the image bank.
    ///
    /// - `image` The image used by this operation.
    fn request(&mut self, image: CursorImage) {
        // A replacement before settlement retains the already observed
        // wait, just like a repeated hover with a different footprint.
        self.pending = Some(image);
    }
    /// Advance the image bank.
    ///
    /// Returns whether the advance test or action succeeded.
    fn advance(&mut self) -> bool {
        let Some(image) = self.pending else {
            return false;
        };
        if !self.observed {
            self.observed = true;
            return false;
        }
        self.displayed = image;
        self.pending = None;
        self.observed = false;
        std::mem::take(&mut self.show_on_publish)
    }
}

/// A positive primary request can leave the secondary key untouched.
/// A changed negative placement request replaces both image requests
/// but only the primary geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorPublication {
    /// The keys stored for this cursor publication.
    keys: [Option<CursorShape>; 2],
    /// The geometry stored for this cursor publication.
    geometry: [CursorShape; 2],
    /// The images stored for this cursor publication.
    images: [ImageBank; 2],
    /// The credit glyphs stored for this cursor publication.
    credit_glyphs: [Option<u8>; CREDIT_CURSOR_TILES],
    /// The credit tiles stored for this cursor publication.
    credit_tiles: [Option<[u8; TILE_BYTES]>; CREDIT_CURSOR_TILES],
    /// The shown stored for this cursor publication.
    shown: [bool; 2],
    /// The primary palette stored for this cursor publication.
    primary_palette: u8,
    /// Pending offset recorded for this cursor publication.
    pending_offset: Point,
}
impl Default for CursorPublication {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed cursor publication.
    fn default() -> Self {
        Self {
            keys: [Some(CursorShape::Slot(0)), Some(CursorShape::Slot(6))],
            geometry: [CursorShape::Slot(0), CursorShape::Slot(6)],
            images: [
                ImageBank::new(CursorImage::Slot(0)),
                ImageBank::new(CursorImage::Slot(6)),
            ],
            credit_glyphs: [None; CREDIT_CURSOR_TILES],
            credit_tiles: [None; CREDIT_CURSOR_TILES],
            shown: [true, false],
            primary_palette: 0,
            pending_offset: (0, 0),
        }
    }
}
impl CursorPublication {
    /// Obtain the blanked for the cursor publication.
    ///
    /// Returns the constructed cursor publication.
    pub(super) fn blanked() -> Self {
        Self {
            images: [ImageBank::new(CursorImage::Blank); 2],
            ..Self::default()
        }
    }

    /// Read the keys recorded in the cursor publication.
    ///
    /// Returns the keys values in the order shown by the signature.
    pub fn keys(self) -> [Option<CursorShape>; 2] {
        self.keys
    }
    /// Read the geometry recorded in the cursor publication.
    ///
    /// Returns the geometry values in the order shown by the signature.
    pub fn geometry(self) -> [CursorShape; 2] {
        self.geometry
    }
    /// Obtain the banks for the cursor publication.
    ///
    /// Returns the banks.
    pub fn banks(self) -> CursorBanks {
        CursorBanks(self.images.map(|b| b.displayed), self.credit_glyphs, self.credit_tiles)
    }
    /// The credit strip ends immediately before the primary cursor image.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    /// - `glyph` The glyph used by this operation.
    pub(super) fn overwrite_credit_tile(&mut self, index: usize, glyph: u8) {
        self.credit_glyphs[index] = Some(glyph);
        self.credit_tiles[index] = None;
    }

    /// Write the credit bytes.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `index` The zero-based index into the relevant sequence.
    /// - `glyph` The glyph used by this operation.
    /// - `range` The range used by this operation.
    pub(super) fn write_credit_bytes(
        &mut self, assets: &GameAssets, index: usize, glyph: u8, range: std::ops::Range<usize>,
    ) {
        if range.len() == TILE_BYTES {
            self.overwrite_credit_tile(index, glyph);
            return;
        }
        let banks = self.banks();
        let mut tile = banks.tile(assets, 1980 + index as u16).copied().unwrap_or([0; TILE_BYTES]);
        tile[range.clone()].copy_from_slice(&credit_tile(assets, glyph)[range]);
        self.credit_tiles[index] = Some(tile);
    }
    /// Obtain the pending for the cursor publication.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the pending if it is available.
    pub fn pending(self, bank: usize) -> Option<(CursorImage, bool)> {
        let b = self.images[bank];
        b.pending.map(|image| (image, b.observed))
    }
    /// Check the visible condition for the cursor publication.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns whether the visible test or action succeeded.
    pub fn visible(self, bank: usize) -> bool {
        self.shown[bank]
    }
    /// Obtain the palette for the cursor publication.
    ///
    /// Returns the palette.
    pub fn palette(self) -> u8 {
        self.primary_palette
    }
    /// Check the deferred show condition for the cursor publication.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns whether the deferred show test or action succeeded.
    pub fn deferred_show(self, bank: usize) -> bool {
        self.images[bank].show_on_publish
    }

    /// Retain one logical screen-coordinate displacement until the common
    /// request tail consumes it. A changed negative footprint skips that tail.
    ///
    /// - `offset` The offset from the start of the relevant region or record.
    pub fn queue_offset(&mut self, offset: Point) {
        self.pending_offset = offset;
    }
    /// Read the pending offset recorded in the cursor publication.
    ///
    /// Returns the pending offset.
    pub fn pending_offset(self) -> Point {
        self.pending_offset
    }

    /// Returns the consumed offset, or None when the common tail is skipped.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `primary` The primary used by this operation.
    /// - `secondary` The secondary, if supplied.
    pub fn request(
        &mut self,
        assets: &GameAssets,
        house: House,
        primary: CursorShape,
        secondary: Option<u16>,
    ) -> Option<Point> {
        if self.keys[0] != Some(primary) {
            self.keys[0] = Some(primary);
            self.geometry[0] = primary;
            self.primary_palette = match primary {
                CursorShape::Slot(28 | 30) => assets
                    .battlefield
                    .sprites
                    .cursor_palettes
                    .get(house.id())
                    .copied()
                    .unwrap_or(0),
                _ => 0,
            };
            match primary {
                CursorShape::Placement(_) => {
                    self.keys[1] = Some(primary);
                    self.images[0].request(CursorImage::Slot(1));
                    self.images[1].request(CursorImage::PlacementSecondary);
                    return None;
                }
                CursorShape::Slot(id) => self.images[0].request(CursorImage::Slot(id)),
            }
        }
        if matches!(primary, CursorShape::Placement(_)) {
            return Some(std::mem::take(&mut self.pending_offset));
        }
        if let Some(id) = secondary {
            let key = CursorShape::Slot(id);
            if self.keys[1] != Some(key) {
                self.keys[1] = Some(key);
                self.geometry[1] = key;
                self.images[1].request(CursorImage::Slot(id));
            }
        }
        Some(std::mem::take(&mut self.pending_offset))
    }
    /// Apply the hide operation to the cursor publication.
    ///
    /// - `bank` The resource or memory bank to use.
    pub fn hide(&mut self, bank: usize) {
        self.shown[bank] = false;
        self.images[bank].show_on_publish = false;
    }
    /// Apply the show operation to the cursor publication.
    ///
    /// - `bank` The resource or memory bank to use.
    pub fn show(&mut self, bank: usize) {
        if self.images[bank].pending.is_some() {
            self.images[bank].show_on_publish = true;
        } else {
            self.shown[bank] = true;
        }
    }
    /// The ordinary/grid display boundary advances both independent banks.
    /// Stopped screens do not call this operation.
    /// Returns whether the secondary cursor image was accepted.
    pub fn advance(&mut self) -> bool {
        let secondary_accepted = self.pending(1).is_some_and(|(_, observed)| observed);
        self.advance_bank(0);
        self.advance_bank(1);
        secondary_accepted
    }
    /// Advance the bank.
    ///
    /// - `bank` The resource or memory bank to use.
    fn advance_bank(&mut self, bank: usize) {
        if bank == 0 && self.images[0].pending.is_some() && self.images[0].observed {
            self.credit_glyphs.fill(None);
            self.credit_tiles.fill(None);
        }
        if self.images[bank].advance() {
            self.shown[bank] = true;
        }
    }
    /// Restore the primary.
    pub(super) fn restore_primary(&mut self) {
        let image = match self.geometry[0] {
            CursorShape::Slot(id) => CursorImage::Slot(id),
            CursorShape::Placement(_) => CursorImage::Slot(1),
        };
        self.images[0].request(image);
        self.advance_bank(0);
        self.advance_bank(0);
    }
    /// Apply the force reload operation to the cursor publication.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    pub fn force_reload(&mut self, assets: &GameAssets, house: House) {
        let [first, second] = self.keys;
        self.keys = [None; 2];
        if let Some(first) = first {
            self.request(
                assets,
                house,
                first,
                match second {
                    Some(CursorShape::Slot(id)) => Some(id),
                    _ => None,
                },
            );
        }
    }
    /// Initial entry has no previous native frame; its images are already
    /// settled. Subsequent input requests never use this shortcut.
    pub fn settle_initial(&mut self) {
        self.advance();
        self.advance();
    }
}

/// The cursor request used by the cursor module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CursorRequest {
    /// The primary stored for this cursor request.
    pub primary: CursorShape,
    /// The secondary associated with this cursor request, when present.
    pub secondary: Option<u16>,
    /// The selected associated with this cursor request, when present.
    pub selected: Option<Selection>,
    /// The grid limit associated with this cursor request, when present.
    pub grid_limit: Option<Point>,
    /// The field selection revision stored for this cursor request.
    field_selection_revision: u64,
}
impl Default for CursorRequest {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed cursor request.
    fn default() -> Self {
        Self {
            primary: CursorShape::Slot(0),
            secondary: None,
            selected: None,
            grid_limit: None,
            field_selection_revision: 0,
        }
    }
}
impl CursorRequest {
    /// Obtain the mission entry for the cursor request.
    ///
    /// Returns the constructed cursor request.
    pub(super) fn mission_entry() -> Self {
        Self {
            primary: CursorShape::Slot(5),
            secondary: Some(5),
            ..Self::default()
        }
    }

    /// Obtain the for world for the cursor request.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `cursor` The current pointer position or cursor state.
    /// - `grid_cell` The grid cell, if supplied.
    ///
    /// Returns the constructed cursor request.
    pub fn for_world(
        assets: &GameAssets,
        world: &World,
        control: &Control,
        camera: Camera,
        cursor: Point,
        grid_cell: Option<Cell>,
    ) -> Self {
        if let Some((_, kind)) = control.ready_placement(world) {
            let shape = &assets.battlefield.animations.footprints
                [usize::from(assets.catalog.buildings[kind.id()].footprint_id)];
            let placement = grid_cell
                .or_else(|| camera.placement_cell(assets, world, control, cursor))
                .map(|cell| world.placement(assets, world.mission.house, kind, cell));
            // The selected ready yard owns the mode and bounds even when
            // the current camera cannot project a usable placement cell.
            let primary = match placement {
                Some(p) if p.score >= 0 => CursorShape::Placement(p.score.min(15) as u8),
                p => CursorShape::Slot(shape.placement_selectors[usize::from(p.is_none_or(|p| !p.valid))]),
            };
            if primary.frame(assets).is_some() {
                return Self {
                    primary,
                    secondary: match primary {
                        CursorShape::Slot(id) => Some(id),
                        _ => None,
                    },
                    grid_limit: Some((
                        i32::from(shape.placement_bounds[0]),
                        i32::from(shape.placement_bounds[1]),
                    )),
                    ..Self::default()
                };
            }
        }
        let mut request = Self::default();
        match control.selection {
            Some(Selection::Unit(id)) => {
                if let Some(u) = world
                    .unit(id)
                    .filter(|u| u.position().is_some())
                {
                    let own = u.owner == world.mission.house && u.kind.id() != 6;
                    request.primary = CursorShape::Slot(if own { 5 } else { 0 });
                    request.secondary = Some(if own { 6 } else { 29 });
                    request.selected = control.selection;
                    request.field_selection_revision = world.field_selection_revision(id);
                }
            }
            Some(Selection::Building(id)) => {
                if let Some(b) = world.building(id) {
                    let shape = &assets.battlefield.animations.footprints
                        [usize::from(assets.catalog.buildings[b.kind.id()].footprint_id)];
                    if world.palace_aim_cursor(id) {
                        request.primary = CursorShape::Slot(5);
                    }
                    request.secondary = Some(shape.hover_selector);
                    request.selected = control.selection;
                }
            }
            None => {}
        }
        request
    }

    /// Check the lost field selection condition for the cursor request.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    ///
    /// Returns whether the lost field selection test or action succeeded.
    pub fn lost_field_selection(self, world: &World) -> bool {
        matches!(self.selected, Some(Selection::Unit(id))
            if self.field_selection_revision != world.field_selection_revision(id))
    }

    /// Update the cursor request.
    ///
    /// - `state` The state to update.
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    ///
    /// Returns the update if it is available.
    pub fn update(
        self,
        state: &mut CursorPublication,
        assets: &GameAssets,
        house: House,
    ) -> Option<Point> {
        state.hide(1);
        let offset = state.request(assets, house, self.primary, self.secondary);
        if self.selected.is_some() {
            state.show(1);
        }
        offset
    }
    /// Obtain the selected position for the cursor request.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    ///
    /// Returns the selected position if it is available.
    pub fn selected_position(self, world: &World) -> Option<Position> {
        world.selection_marker_position(self.selected?)
    }
}
