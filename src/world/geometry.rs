//! Logical battlefield geometry. A cell has 256 subcell units so movement,
//! aim and arrival retain the resolution of the game's data. The coordinate
//! axes are independent signed quantities, never a packed memory address.
use super::scripts::GameRandom;
use crate::{
    assets::{read, AssetError, AssetSource, Result},
    mission::{Cell, Heading},
};

/// Cell size used to bound this operation.
pub const CELL_SIZE: i32 = 256;
/// World size used to bound this operation.
pub const WORLD_SIZE: i32 = 64 * CELL_SIZE;

/// The position used by the geometry module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, save_derive::Save)]
pub struct Position {
    /// The horizontal coordinate.
    pub x: i32,
    /// The vertical coordinate.
    pub y: i32,
}

/// The displacement used by the geometry module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, save_derive::Save)]
pub struct Displacement {
    /// The horizontal coordinate.
    pub x: i32,
    /// The vertical coordinate.
    pub y: i32,
}

impl Position {
    /// Off-map logical coordinate published for a suspended actor by
    /// script queries. It is never an occupied battlefield cell.
    pub const OFF_MAP: Self = Self { x: -1, y: -1 };

    /// Obtain the center for the position.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the constructed position.
    pub const fn center(cell: Cell) -> Self {
        Self {
            x: cell.x as i32 * CELL_SIZE + CELL_SIZE / 2,
            y: cell.y as i32 * CELL_SIZE + CELL_SIZE / 2,
        }
    }

    /// A prospective move can be outside the world; only in-bounds positions
    /// can be used for occupancy. The movement caller owns exit/impact policy.
    ///
    /// Returns the cell if it is available.
    pub fn cell(self) -> Option<Cell> {
        if !(0..WORLD_SIZE).contains(&self.x) || !(0..WORLD_SIZE).contains(&self.y) {
            return None;
        }
        Some(Cell {
            x: (self.x / CELL_SIZE) as u8,
            y: (self.y / CELL_SIZE) as u8,
        })
    }

    /// The script cell operand packs the two coordinate high bytes with
    /// OR. A horizontal edge coordinate can name a script cell even
    /// though it has no physical occupancy.
    ///
    /// Returns the script cell if it is available.
    pub fn script_cell(self) -> Option<Cell> {
        let packed = self.packed_script_cell();
        Cell::new((packed & 63) as u8, (packed >> 6) as u8).ok()
    }

    /// Turret orientation masks the decoded row back into the map before
    /// finding the bearing, even for a suspended FIELD's off-map coordinate.
    ///
    /// Returns the wrapped script cell.
    pub(super) fn wrapped_script_cell(self) -> Cell {
        let packed = self.packed_script_cell();
        Cell {
            x: (packed & 63) as u8,
            y: ((packed >> 6) & 63) as u8,
        }
    }

    /// Obtain the packed script cell for the position.
    ///
    /// Returns the packed script cell.
    fn packed_script_cell(self) -> u16 {
        let x = (self.x as u16) >> 8;
        let y = (self.y as u16) >> 8;
        (y << 6) | x
    }

    /// Obtain the source cell index for the position.
    ///
    /// Returns the source cell index.
    pub(super) fn source_cell_index(self) -> u16 {
        ((self.y as u16) >> 8) * 64 + ((self.x as u16) >> 8)
    }

    /// Constructing an inline target wraps the packed index even when
    /// a suspended actor has no physical position on the map.
    ///
    /// Returns the wrapped cell.
    pub(super) fn wrapped_cell(self) -> Cell {
        let index = self.source_cell_index();
        Cell {
            x: (index % 64) as u8,
            y: ((index / 64) % 64) as u8,
        }
    }

    /// Source effect projection adds the two unsigned cell bytes, rather
    /// than testing the independent axes. Only a real map index may be
    /// used for native terrain; outside it, radial effects still run.
    ///
    /// Returns the impact cell if it is available.
    pub fn impact_cell(self) -> Option<Cell> {
        let index = self.source_cell_index();
        (index < 4096).then_some(Cell {
            x: (index % 64) as u8,
            y: (index / 64) as u8,
        })
    }

    /// Compute distance at 0x0115B6 using wrapping 16-bit differences.
    /// Compare the magnitudes as signed words and halve the smaller one
    /// as an unsigned word. Effects may cross a map edge.
    ///
    /// - `other` The other used by this operation.
    ///
    /// Returns the source word distance.
    pub fn source_word_distance(self, other: Self) -> u16 {
        let mut a = (self.y as i16).wrapping_sub(other.y as i16).wrapping_abs() as u16;
        let mut b = (self.x as i16).wrapping_sub(other.x as i16).wrapping_abs() as u16;
        if (a as i16) < (b as i16) {
            a >>= 1;
        } else {
            b >>= 1;
        }
        a.wrapping_add(b)
    }

    /// Obtain the translated for the position.
    ///
    /// - `delta` The change used by this operation.
    ///
    /// Returns the constructed position.
    pub fn translated(self, delta: Displacement) -> Self {
        Self {
            x: self.x + delta.x,
            y: self.y + delta.y,
        }
    }

    /// The original ground vector operation wraps at the 64-cell world
    /// boundary. Air movement uses a non-wrapping prospective position.
    ///
    /// - `delta` The change used by this operation.
    ///
    /// Returns the constructed position.
    pub fn wrapped_translation(self, delta: Displacement) -> Self {
        let p = self.translated(delta);
        Self {
            x: p.x.rem_euclid(WORLD_SIZE),
            y: p.y.rem_euclid(WORLD_SIZE),
        }
    }

    /// Obtain the midpoint for the position.
    ///
    /// - `other` The other used by this operation.
    ///
    /// Returns the constructed position.
    pub fn midpoint(self, other: Self) -> Self {
        Self {
            x: ((i64::from(self.x) + i64::from(other.x)).div_euclid(2)) as i32,
            y: ((i64::from(self.y) + i64::from(other.y)).div_euclid(2)) as i32,
        }
    }

    /// Obtain the distance for the position.
    ///
    /// - `other` The other used by this operation.
    ///
    /// Returns the distance.
    pub fn distance(self, other: Self) -> u32 {
        approximate(self.x.abs_diff(other.x), self.y.abs_diff(other.y))
    }

    /// Obtain the rounded cells for the position.
    ///
    /// - `other` The other used by this operation.
    ///
    /// Returns the rounded cells.
    pub fn rounded_cells(self, other: Self) -> u32 {
        self.distance(other).saturating_add((CELL_SIZE / 2) as u32) / CELL_SIZE as u32
    }
}

/// Obtain the approximate for the geometry.
///
/// - `dx` The horizontal displacement.
/// - `dy` The vertical displacement.
///
/// Returns the approximate.
fn approximate(dx: u32, dy: u32) -> u32 {
    dx.max(dy).saturating_add(dx.min(dy) / 2)
}

/// Cell-coordinate distance deliberately rounds the short axis down.
/// This differs from the rounded subcell-distance operation used for sight.
///
/// - `a` The relevant map cell.
/// - `b` The relevant map cell.
///
/// Returns the cell distance.
pub fn cell_distance(a: Cell, b: Cell) -> u16 {
    let dx = u16::from(a.x.abs_diff(b.x));
    let dy = u16::from(a.y.abs_diff(b.y));
    dx.max(dy) + dx.min(dy) / 2
}

/// The possible direction values used by geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
#[derive(save_derive::Save)]
pub enum Direction {
    /// The north alternative for direction.
    North,
    /// The north east alternative for direction.
    NorthEast,
    /// The east alternative for direction.
    East,
    /// The south east alternative for direction.
    SouthEast,
    /// The south alternative for direction.
    South,
    /// The south west alternative for direction.
    SouthWest,
    /// The west alternative for direction.
    West,
    /// The north west alternative for direction.
    NorthWest,
}

impl Direction {
    /// All used by direction.
    pub const ALL: [Self; 8] = [
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
    ];

    /// Cardinal directions in clockwise grid-mask order.
    pub(super) const CARDINAL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    /// Resolve the horizontal component of a one-cell movement.
    /// Returns the signed horizontal step in cells.
    fn horizontal_step(self) -> i16 {
        match self {
            Self::North | Self::South => 0,
            Self::NorthEast | Self::East | Self::SouthEast => 1,
            Self::NorthWest | Self::West | Self::SouthWest => -1,
        }
    }

    /// Project a one-cell movement onto the horizontal and vertical axes.
    /// Returns the signed pair of cell steps, with south as positive Y.
    fn axis_steps(self) -> (i16, i16) {
        (self.horizontal_step(), self.turn(-2).horizontal_step())
    }

    /// Project a compass direction onto the linear rows of a grid.
    /// - `width` Number of cells in each row.
    /// Returns the signed offset from the starting grid index.
    pub(super) fn packed_step(self, width: i16) -> i16 {
        let (x, y) = self.axis_steps();
        x + y * width
    }

    /// Construct the direction from the supplied index.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns the index if it is available.
    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
    /// Obtain the index for the direction.
    ///
    /// Returns the index.
    pub fn index(self) -> usize {
        self as usize
    }
    /// Obtain the heading for the direction.
    ///
    /// Returns the heading.
    pub fn heading(self) -> Heading {
        Heading::from_byte(self as u8 * 32)
    }
    /// Construct the direction from the supplied heading.
    ///
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the constructed direction.
    pub fn from_heading(heading: Heading) -> Self {
        Self::ALL[heading.octant()]
    }
    /// Obtain the turn for the direction.
    ///
    /// - `steps` The steps used by this operation.
    ///
    /// Returns the constructed direction.
    pub fn turn(self, steps: i8) -> Self {
        Self::ALL[(i16::from(self as u8) + i16::from(steps)).rem_euclid(8) as usize]
    }
    /// Check the diagonal condition for the direction.
    ///
    /// Returns whether the diagonal test or action succeeded.
    pub fn diagonal(self) -> bool {
        !self.index().is_multiple_of(2)
    }
}

/// The geometry used by the geometry module.
#[derive(Debug)]
pub struct Geometry {
    /// The thresholds stored for this geometry.
    thresholds: [u32; 32],
    /// The quadrant angles stored for this geometry.
    quadrant_angles: [u16; 4],
    /// The quadrant mirror stored for this geometry.
    quadrant_mirror: [u8; 4],
    /// The cell angles stored for this geometry.
    cell_angles: [u16; 16],
    /// The sine stored for this geometry.
    sine: [i8; 256],
    /// The cosine stored for this geometry.
    cosine: [i8; 256],
    /// The adjacent stored for this geometry.
    adjacent: [Displacement; 8],
    /// The route turns stored for this geometry.
    pub(super) route_turns: [i8; 8],
    /// The route offsets stored for this geometry.
    pub(super) route_offsets: [i16; 8],
    /// The field regions stored for this geometry.
    field_regions: [FieldRegion; 18],
    /// The spice neighbors stored for this geometry.
    pub(super) spice_neighbors: [i16; 4],
    /// The spice search offsets stored for this geometry.
    pub(super) spice_search_offsets: [i16; 24],
    /// The spice selection offsets stored for this geometry.
    pub(super) spice_selection_offsets: [i16; 8],
    /// Target visibility and search order supplied by the asset pack.
    pub(super) selection: SelectionTables,
    /// The yard callback offsets stored for this geometry.
    pub(super) yard_callback_offsets: [i16; 4],
    /// The exit offsets stored for this geometry.
    pub(super) exit_offsets: [[i16; 16]; 7],
}

/// Selection data shared by visibility checks and target picking.
#[derive(Debug)]
pub(super) struct SelectionTables {
    /// Whether a tile can be selected, indexed from the lowest fog overlay.
    pub(super) overlay: [bool; 16],
    /// Signed cell offsets in priority order, including the clicked cell.
    pub(super) neighbors: [i16; 9],
}

impl SelectionTables {
    /// Decode the visibility mask and validate the nine cells in a 3×3 search.
    ///
    /// - `root` The directory or in-memory pack supplying the two tables.
    ///
    /// Returns the tables in file order or an error for missing or invalid data.
    fn load(root: &dyn AssetSource) -> Result<Self> {
        let overlay = Self::validated_overlay(exact(root, "selection-overlay.bin")?)?;
        let neighbors =
            words::<9>(&exact::<18>(root, "selection-neighbors.bin")?).map(|word| word as i16);
        Self::validate_neighbors(&neighbors)?;
        Ok(Self { overlay, neighbors })
    }

    /// Convert validated selection flags to their logical values.
    /// - `flags` Raw boolean flags in fog overlay order.
    /// Returns the visibility mask or an error for a non-boolean flag.
    fn validated_overlay(flags: [u8; 16]) -> Result<[bool; 16]> {
        if flags.iter().any(|&flag| flag > 1) {
            return Err(AssetError::invalid("invalid selection overlay flag"));
        }
        Ok(flags.map(|flag| flag != 0))
    }

    /// Require each cell of the clicked tile's 3×3 neighborhood exactly once.
    /// - `neighbors` Signed offsets in selection priority order.
    /// Returns success when every neighboring cell is present.
    fn validate_neighbors(neighbors: &[i16; 9]) -> Result<()> {
        for (index, &delta) in neighbors.iter().enumerate() {
            let adjacent = (-1..=1).any(|row| delta.abs_diff(row * MAP_WIDTH) <= 1);
            if !adjacent || neighbors[..index].contains(&delta) {
                return Err(AssetError::invalid("invalid selection neighbor offsets"));
            }
        }
        Ok(())
    }
}

/// The field region used by the geometry module.
#[derive(Debug)]
struct FieldRegion {
    /// The center point of the affected area.
    center: Displacement,
    /// The offsets stored for this field region.
    offsets: Vec<Displacement>,
}

/// Obtain the exact for the geometry.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn exact<const N: usize>(root: &dyn AssetSource, name: &str) -> Result<[u8; N]> {
    read(root, &format!("gameplay/movement/{name}"))?
        .as_ref()
        .try_into()
        .map_err(|_| AssetError::invalid(format!("invalid movement table size: {name}")))
}
/// Obtain the words for the geometry.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the words values in the order shown by the signature.
fn words<const N: usize>(bytes: &[u8]) -> [u16; N] {
    std::array::from_fn(|i| u16::from_be_bytes([bytes[i * 2], bytes[i * 2 + 1]]))
}

mod validation;
use validation::{
    pack_spice_offsets, validate_field_regions, validate_movement, validate_spice_neighbors,
    validate_yard_offsets, MAP_WIDTH,
};

#[cfg(any(test, feature = "test-support"))]
mod fixture;

impl Geometry {
    /// Load the geometry.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the geometry on success, or the error that prevented it from being created.
    pub fn load(root: &dyn AssetSource) -> Result<Self> {
        let raw = exact::<128>(root, "angle-thresholds.bin")?;
        let thresholds =
            std::array::from_fn(|i| u32::from_be_bytes(raw[i * 4..i * 4 + 4].try_into().unwrap()));
        let quadrant_angles = words::<4>(&exact::<8>(root, "angle-quadrants.bin")?);
        let quadrant_mirror = exact::<4>(root, "angle-mirror.bin")?;
        let cell_angles = words::<16>(&exact::<32>(root, "packed-angle.bin")?);
        let sine = exact::<256>(root, "sine.i8")?.map(|v| v as i8);
        let cosine = exact::<256>(root, "cosine.i8")?.map(|v| v as i8);
        let dx = words::<8>(&exact::<16>(root, "adjacent-x.bin")?);
        let dy = words::<8>(&exact::<16>(root, "adjacent-y.bin")?);
        let adjacent = std::array::from_fn(|i| Displacement {
            x: i32::from(dx[i] as i16),
            y: i32::from(dy[i] as i16),
        });
        let route_turns = exact::<8>(root, "route-turns.i8")?.map(|v| v as i8);
        let route_offsets =
            words::<8>(&exact::<16>(root, "direction-cells.bin")?).map(|v| v as i16);
        validate_movement(
            &thresholds,
            &quadrant_angles,
            &quadrant_mirror,
            &cell_angles,
            &adjacent,
            &route_offsets,
            &route_turns,
        )?;
        let centers = words::<66>(&exact::<132>(root, "footprint-centers.bin")?);
        let offsets = words::<528>(&exact::<1056>(root, "footprint-offsets.bin")?);
        let field_regions = std::array::from_fn(|i| {
            let n = i + 15;
            let pair = |a: &[u16]| Displacement {
                x: i32::from(a[1] as i16),
                y: i32::from(a[0] as i16),
            };
            let mut region = FieldRegion {
                center: pair(&centers[n * 2..n * 2 + 2]),
                offsets: vec![Displacement::default()],
            };
            for j in 0..8 {
                let offset = pair(&offsets[n * 16 + j * 2..n * 16 + j * 2 + 2]);
                if offset == Displacement::default() {
                    break;
                }
                region.offsets.push(offset);
            }
            region
        });
        validate_field_regions(&field_regions)?;
        let spice_neighbors =
            words::<4>(&exact::<8>(root, "spice-neighbors.bin")?).map(|v| v as i16);
        let pairs = words::<48>(&exact::<96>(root, "spice-search.bin")?);
        let spice_search_offsets = pack_spice_offsets(
            std::array::from_fn(|i| (pairs[i * 2] as i16, pairs[i * 2 + 1] as i16)),
            2,
            "invalid spice neighbor table",
        )?;
        validate_spice_neighbors(&spice_neighbors)?;
        let selection_pairs = words::<16>(&exact::<32>(root, "spice-selection-offsets.bin")?);
        let spice_selection_offsets = pack_spice_offsets(
            std::array::from_fn(|i| {
                (
                    selection_pairs[i * 2] as i16,
                    selection_pairs[i * 2 + 1] as i16,
                )
            }),
            1,
            "invalid spice selection offsets",
        )?;
        let yard_raw = read(root, "gameplay/construction/yard-callback-offsets.bin")?;
        if yard_raw.len() != 8 {
            return Err(AssetError::invalid("invalid yard placement offsets"));
        }
        let yard_callback_offsets = words::<4>(&yard_raw).map(|v| v as i16);
        validate_yard_offsets(&yard_callback_offsets)?;
        let exit_raw = read(root, "gameplay/construction/exit-offsets.bin")?;
        if exit_raw.len() != 7 * 32 {
            return Err(AssetError::invalid("invalid building exit table size"));
        }
        let exit_words = words::<112>(&exit_raw);
        let exit_offsets =
            std::array::from_fn(|i| std::array::from_fn(|j| exit_words[i * 16 + j] as i16));
        Ok(Self {
            thresholds,
            quadrant_angles,
            quadrant_mirror,
            cell_angles,
            sine,
            cosine,
            adjacent,
            route_turns,
            route_offsets,
            field_regions,
            spice_neighbors,
            spice_search_offsets,
            spice_selection_offsets,
            selection: SelectionTables::load(root)?,
            yard_callback_offsets,
            exit_offsets,
        })
    }

    /// Ordered field footprint probes for the source's small-region
    /// registration callback. Consecutive duplicate cells are skipped.
    /// The stock caller caps its width at 32; wide effects are separate.
    ///
    /// - `position` The position at which to perform the operation.
    /// - `width` The width of the requested area.
    ///
    /// Returns the collection of field region.
    pub fn field_region(&self, position: Position, width: u16) -> Vec<Cell> {
        self.field_region_cells(position, width).collect()
    }

    /// Visit the ordered registration footprint without allocating its cells.
    ///
    /// - `position` The center passed to field registration.
    /// - `width` The requested footprint width.
    ///
    /// Returns valid probes after suppressing consecutive duplicates and the initial origin.
    pub(crate) fn field_region_cells(
        &self,
        position: Position,
        width: u16,
    ) -> impl Iterator<Item = Cell> + '_ {
        let (base, offsets) =
            if width == 0 || position == Position::default() || position.cell().is_none() {
                (Position::default(), &[][..])
            } else {
                let region =
                    &self.field_regions[usize::from(width.saturating_sub(1).clamp(15, 32) - 15)];
                let x = position.x - region.center.x;
                // Subtracting the center borrows across the packed axes at the west edge.
                let base = Position {
                    x,
                    y: position.y - region.center.y - i32::from(x < 0),
                };
                (base, region.offsets.as_slice())
            };
        let mut previous = Cell { x: 0, y: 0 };
        offsets.iter().filter_map(move |&offset| {
            let cell = base.translated(offset).cell()?;
            (std::mem::replace(&mut previous, cell) != cell).then_some(cell)
        })
    }

    /// Obtain the cell angle index for the geometry.
    ///
    /// - `dx` The horizontal displacement.
    /// - `dy` The vertical displacement.
    ///
    /// Returns the cell angle index.
    fn cell_angle_index(dx: i32, dy: i32) -> usize {
        usize::from(dy <= 0) * 8
            + usize::from(dx <= 0) * 4
            + usize::from(dy.abs() > 2 * dx.abs()) * 2
            + usize::from(dx.abs() > 2 * dy.abs())
    }

    /// Obtain the cell direction for the geometry.
    ///
    /// - `from` The from used by this operation.
    /// - `to` The to used by this operation.
    ///
    /// Returns the cell direction.
    pub fn cell_direction(&self, from: Cell, to: Cell) -> Direction {
        let dx = i32::from(to.x) - i32::from(from.x);
        let dy = i32::from(to.y) - i32::from(from.y);
        let angle = self.cell_angles[Self::cell_angle_index(dx, dy)];
        Direction::ALL[usize::from(angle / 32)]
    }

    /// Table-quantized bearing, north = 0, east = 64. The native calculation
    /// preserves threshold and quadrant decisions without CPU register state.
    ///
    /// - `from` The from used by this operation.
    /// - `to` The to used by this operation.
    ///
    /// Returns the bearing.
    pub fn bearing(&self, from: Position, to: Position) -> Heading {
        let dx = i64::from(to.x) - i64::from(from.x);
        let dy = i64::from(to.y) - i64::from(from.y);
        let quadrant = usize::from(dy <= 0) * 2 + usize::from(dx < 0);
        let (x, y) = (dx.unsigned_abs(), dy.unsigned_abs());
        let (large, small, reversed) = if x < y { (y, x, true) } else { (x, y, false) };
        let ratio = if small == 0 {
            32767
        } else {
            large * 256 / small
        };
        let index = self
            .thresholds
            .partition_point(|&threshold| u64::from(threshold) > ratio) as i32;
        let offset = if reversed { index } else { 64 - index };
        let base = i32::from(self.quadrant_angles[quadrant]);
        let angle = if self.quadrant_mirror[quadrant] == 0 {
            base - offset + 64
        } else {
            base + offset
        };
        Heading::from_byte(angle.rem_euclid(256) as u8)
    }

    /// Obtain the components for the geometry.
    ///
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the components values in the order shown by the signature.
    fn components(&self, heading: Heading) -> (i32, i32) {
        let i = usize::from(heading.units());
        (i32::from(self.sine[i]), -i32::from(self.cosine[i]))
    }

    /// Large positive source magnitudes use the end of their 256-unit
    /// bucket. Team staging actually exercises this rule (up to 20 cells).
    ///
    /// - `magnitude` The magnitude used by this operation.
    ///
    /// Returns the travel factor.
    fn travel_factor(magnitude: u16) -> i32 {
        let v = i32::from(magnitude);
        if v < 256 {
            v
        } else {
            v.div_euclid(256) * 256 + 255
        }
    }

    /// Obtain the scalar displacement for the geometry.
    ///
    /// - `magnitude` The magnitude used by this operation.
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the scalar displacement.
    pub fn scalar_displacement(&self, magnitude: u16, heading: Heading) -> Displacement {
        let (x, y) = self.components(heading);
        let factor = Self::travel_factor(magnitude);
        let axis = |v: i32| (v * factor + 64).div_euclid(128);
        Displacement {
            x: axis(x),
            y: axis(y),
        }
    }

    /// The fixed-angle path has a bounded periodic steering displacement,
    /// unlike the wide scalar displacement path. Preserve that observable
    /// quantization for the original large-magnitude team/projectile calls.
    ///
    /// - `magnitude` The magnitude used by this operation.
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the fixed displacement.
    pub fn fixed_displacement(&self, magnitude: u16, heading: Heading) -> Displacement {
        let d = self.scalar_displacement(magnitude, heading);
        let quantize = |v: i32| (v + 256).rem_euclid(512) - 256;
        Displacement {
            x: quantize(d.x),
            y: quantize(d.y),
        }
    }

    /// Obtain the fixed motion for the geometry.
    ///
    /// - `position` The position at which to perform the operation.
    /// - `magnitude` The magnitude used by this operation.
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the fixed motion.
    pub fn fixed_motion(&self, position: Position, magnitude: u16, heading: Heading) -> Position {
        position.translated(self.fixed_displacement(magnitude, heading))
    }

    /// Obtain the adjacent for the geometry.
    ///
    /// - `position` The position at which to perform the operation.
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the adjacent.
    pub fn adjacent(&self, position: Position, heading: Heading) -> Position {
        let next = position.translated(self.adjacent[heading.octant()]);
        if (0..=WORLD_SIZE).contains(&next.x) && (0..=WORLD_SIZE).contains(&next.y) {
            next
        } else {
            position
        }
    }

    /// Draw two bytes (length then angle), reduce length by powers of two,
    /// quantize to 16 subunits and reject outside the interior. Rejection
    /// still consumes both draws. A zero magnitude consumes none.
    ///
    /// - `position` The position at which to perform the operation.
    /// - `magnitude` The magnitude used by this operation.
    /// - `snap_to_cell` Whether snap to cell applies to this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the random motion.
    pub fn random_motion(
        &self,
        position: Position,
        magnitude: u16,
        snap_to_cell: bool,
        random: &mut GameRandom,
    ) -> Position {
        if magnitude == 0 {
            return position;
        }
        let mut length = u16::from(random.next_byte());
        while length >= magnitude {
            length /= 2;
        }
        let (x, y) = self.components(Heading::from_byte(random.next_byte()));
        let quantize = |v: i32| (v * i32::from(length)).div_euclid(128) * 16;
        let next = position.translated(Displacement {
            x: quantize(x),
            y: quantize(y),
        });
        if !(CELL_SIZE..WORLD_SIZE - CELL_SIZE).contains(&next.x)
            || !(CELL_SIZE..WORLD_SIZE - CELL_SIZE).contains(&next.y)
        {
            return position;
        }
        if snap_to_cell {
            Position::center(next.cell().unwrap())
        } else {
            next
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::assets::MemoryAssets;

    #[test]
    fn a_quantized_projectile_step_can_consume_a_pulse_without_moving() {
        use crate::{
            mission::{FieldKind, House},
            test_fixtures,
            world::{
                combat::Shot, live::MotionTick, motion::Orientation, traversal::Target, World,
            },
        };
        let mut assets = test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut random = GameRandom::new([79, 52, 143]);
        let origin = Position::center(Cell { x: 33, y: 31 });
        let id = world
            .spawn_projectile(
                &assets,
                Shot {
                    origin,
                    kind: FieldKind::from_id(21).unwrap(),
                    owner: House::Atreides,
                    strength: 7,
                    target: Target::Cell(Cell { x: 38, y: 31 }),
                    source: None,
                    heavy_bullet: false,
                },
                &mut random,
            )
            .unwrap()
            .unwrap();
        let heading = Heading::from_byte(47);
        assets.geometry.sine[47] = 1;
        assets.geometry.cosine[47] = -1;
        let unit = world.unit_mut(id).unwrap();
        unit.motion.primary = Orientation::new(heading);
        unit.motion.speed.stride = 1;
        unit.motion.speed.phase = 1;
        unit.motion.speed.cadence = 255;
        assert_eq!(assets.geometry.fixed_motion(origin, 16, heading), origin);
        assert_eq!(
            world.tick_projectile(&assets, id, &mut random),
            Ok(MotionTick::Idle)
        );
        assert_eq!(world.unit(id).unwrap().position(), Some(origin));
        assert_eq!(world.unit(id).unwrap().motion.speed.phase, 0);
    }

    fn selection(flags: &[u8], offsets: &[i16]) -> Result<SelectionTables> {
        let mut pack = MemoryAssets::default();
        pack.insert(
            "gameplay/movement/selection-overlay.bin".into(),
            flags.to_vec(),
        )
        .unwrap();
        pack.insert(
            "gameplay/movement/selection-neighbors.bin".into(),
            offsets
                .iter()
                .flat_map(|delta| delta.to_be_bytes())
                .collect(),
        )
        .unwrap();
        SelectionTables::load(&pack)
    }

    #[test]
    fn selection_preserves_custom_flags_and_signed_search_order() {
        let flags: [u8; 16] = std::array::from_fn(|i| u8::from(i % 3 == 1));
        let offsets: [i16; 9] = std::array::from_fn(|i| {
            let n = i as i16;
            (n / 3 - 1) * 64 + n % 3 - 1
        });
        let tables = selection(&flags, &offsets).unwrap();
        assert_eq!(tables.overlay.map(u8::from), flags);
        assert_eq!(tables.neighbors, offsets);
    }

    #[test]
    fn selection_rejects_missing_truncated_or_invalid_tables() {
        assert!(SelectionTables::load(&MemoryAssets::default()).is_err());
        assert!(selection(&[0; 15], &[0; 9]).is_err());
        assert!(selection(&[2; 16], &[0; 9])
            .unwrap_err()
            .to_string()
            .contains("flag"));
        assert!(selection(&[0; 16], &[0; 8]).is_err());
        assert!(selection(&[0; 16], &[0; 9]).is_err());
        assert!(selection(&[0; 16], &[i16::MIN; 9]).is_err());
    }

    pub(crate) fn malformed_geometry_resources() -> [(&'static str, Vec<u8>, &'static str); 5] {
        [
            (
                "gameplay/movement/packed-angle.bin",
                vec![0xff; 32],
                "missing reachable cell direction",
            ),
            (
                "gameplay/movement/footprint-centers.bin",
                vec![0xff; 132],
                "invalid field footprint geometry",
            ),
            (
                "gameplay/movement/spice-selection-offsets.bin",
                vec![0xee; 32],
                "invalid spice selection offsets",
            ),
            (
                "gameplay/construction/yard-callback-offsets.bin",
                vec![0xb1, 0x29, 0x74],
                "invalid yard placement offsets",
            ),
            (
                "gameplay/construction/exit-offsets.bin",
                vec![0x9f, 0xc1, 0x6d, 0xb0, 0x07],
                "invalid building exit table size",
            ),
        ]
    }

    #[test]
    #[ignore = "requires the locally extracted canonical movement and construction tables"]
    fn movement_loading_reports_the_invalid_table_after_accepting_its_predecessors() {
        use crate::{assets::FileAssets, test_fixtures::ReplacedResource};
        use std::path::Path;

        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        for (path, bytes, expected) in malformed_geometry_resources() {
            let result = Geometry::load(&ReplacedResource {
                base: &FileAssets(&root),
                path,
                bytes: &bytes,
            });
            assert_eq!(result.err().unwrap().to_string(), expected, "{path}");
        }
    }

    #[test]
    fn signed_midpoint_and_field_probes_preserve_their_coordinate_boundaries() {
        let first = Position { x: i32::MAX, y: -8 };
        let second = Position {
            x: i32::MAX - 3,
            y: 3,
        };
        assert_eq!(
            first.midpoint(second),
            Position {
                x: i32::MAX - 2,
                y: -3
            }
        );
        assert_eq!(Direction::from_index(7), Some(Direction::NorthWest));
        assert_eq!(Direction::from_index(8), None);

        let mut geometry = Geometry::synthetic();
        let region = &mut geometry.field_regions[17];
        region.center = Displacement { x: 140, y: 0 };
        region.offsets = vec![
            Displacement { x: 0, y: 0 },
            Displacement { x: 28, y: 0 },
            Displacement { x: 31, y: 0 },
            Displacement { x: 300, y: 150 },
        ];
        let at = Position { x: 128, y: 256 };
        assert!(geometry.field_region(at, 0).is_empty());
        assert!(geometry.field_region(Position::OFF_MAP, 40).is_empty());
        assert_eq!(geometry.field_region(at, 40), [Cell { x: 1, y: 1 }]);
        let region = &mut geometry.field_regions[17];
        region.offsets.extend([
            Displacement { x: -4_000, y: 0 },
            Displacement { x: 300, y: 150 },
            Displacement { x: 28, y: 0 },
            Displacement { x: 300, y: 150 },
        ]);
        assert_eq!(
            geometry.field_region_cells(at, 40).collect::<Vec<_>>(),
            [
                Cell { x: 1, y: 1 },
                Cell { x: 0, y: 0 },
                Cell { x: 1, y: 1 }
            ],
        );
        assert!(geometry
            .field_region_cells(Position::default(), 40)
            .next()
            .is_none());
    }
}
