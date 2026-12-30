//! Native resource layer: the visible metatile and its restoration backing
//! are updated together except for the source's thick-to-thin transition.
use super::{WorldMap, CELL_COUNT};
use crate::{
    assets::GameAssets,
    mission::{Cell, Region},
    world::{geometry::cell_distance, scripts::GameRandom},
};
use std::sync::Arc;

// Logical metatile identifiers in the extracted battlefield pattern atlas.
// The source ground palette maps indices 0, 49..64 and 65..80 to these
// contiguous patterns (including all four-bit connection masks).
/// Sand used by spice.
const SAND: u16 = 127;
/// Spice used by spice.
const SPICE: u16 = 176;
/// Thick used by spice.
const THICK: u16 = 192;

/// Obtain the indexed for the spice.
///
/// - `index` The zero-based index into the relevant sequence.
///
/// Returns the indexed if it is available.
fn indexed(index: i32) -> Option<Cell> {
    (0..CELL_COUNT as i32).contains(&index).then_some(Cell {
        x: (index % 64) as u8,
        y: (index / 64) as u8,
    })
}

/// Obtain the packed neighbor for the spice.
///
/// - `c` The relevant map cell.
/// - `offset` The offset from the start of the relevant region or record.
///
/// Returns the packed neighbor if it is available.
pub(crate) fn packed_neighbor(c: Cell, offset: i16) -> Option<Cell> {
    indexed(c.index() as i32 + i32::from(offset))
}

impl WorldMap {
    /// Return the current visible terrain concentration. Occupancy does
    /// not change the ground class, but overlay class 13 does.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the spice class.
    pub fn spice_class(&self, assets: &GameAssets, cell: Cell) -> i8 {
        self.class(cell, &assets.battlefield)
    }

    /// Northern blast probes can read pairs of restoration tiles. The
    /// last sample within that layer begins four tiles before its end.
    ///
    /// - `projected_index` The projected index used to locate, size, or bound the operation.
    ///
    /// Returns the northern restoration material if it is available.
    pub(in crate::world) fn northern_restoration_material(
        &self,
        projected_index: u16,
    ) -> Option<u16> {
        let samples_from_end = usize::from((255u16 * 64 - 1).checked_sub(projected_index)?);
        let start = CELL_COUNT.checked_sub(samples_from_end * 4)?;
        Some(u16::from_be_bytes(
            self.original_ground
                .get(start..start + 2)?
                .try_into()
                .ok()?,
        ))
    }

    /// Paint the spice.
    ///
    /// - `c` The relevant map cell.
    /// - `tile` The tile index or descriptor to inspect or draw.
    fn paint_spice(&mut self, c: Cell, tile: u16) {
        if self.at(c).ground != tile {
            self.at_mut(c).ground = tile;
        }
        let index = c.index();
        if self.original_ground[index] != tile as u8 {
            Arc::make_mut(&mut self.original_ground)[index] = tile as u8;
        }
    }

    /// Refresh one source connection mask (north, east, south, west).
    /// Off-map neighbors have no native terrain; there is no fabricated RAM.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    pub fn refresh_spice(&mut self, assets: &GameAssets, c: Cell) {
        let class = self.spice_class(assets, c);
        if !matches!(class, 8 | 9) {
            return;
        }
        let mask =
            assets
                .geometry
                .spice_neighbors
                .iter()
                .enumerate()
                .fold(0, |mask, (i, &delta)| {
                    let other = packed_neighbor(c, delta).map(|n| self.spice_class(assets, n));
                    if other == Some(9) || (class == 8 && other == Some(8)) {
                        mask | 1 << i
                    } else {
                        mask
                    }
                });
        self.paint_spice(c, if class == 8 { SPICE } else { THICK } + mask);
    }

    /// Change by one concentration level, irrespective of magnitude.
    /// Return whether a resource transition occurred.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    /// - `delta` The change used by this operation.
    ///
    /// Returns whether the change spice test or action succeeded.
    pub fn change_spice(&mut self, assets: &GameAssets, c: Cell, delta: i16) -> bool {
        let class = self.spice_class(assets, c);
        let next = match (class, delta.signum()) {
            (0, 1) | (9, -1) => SPICE,
            (8, 1) => THICK,
            (8, -1) => SAND,
            _ => return false,
        };
        self.paint_spice(c, next);
        if delta > 0 {
            self.refresh_spice(assets, c);
        } else if next == SPICE {
            // Intentional source asymmetry: exhausted thick spice has
            // the fully connected ordinary image, but B0 in the backing.
            self.at_mut(c).ground = SPICE + 15;
        }
        // The refresh child normalizes its center to the 64x64 map.
        // Unlike a neighbor-class query, this is a valid logical cell
        // even when the requested center crosses the first/last row.
        for d in [1, -1, -64, 64] {
            let index = (c.index() as i32 + d).rem_euclid(CELL_COUNT as i32);
            let n = indexed(index).expect("normalized map cell");
            self.refresh_spice(assets, n);
        }
        true
    }

    /// Source bloom resource child. The caller owns impact, entity damage
    /// and audio. The row-major boundary RNG is consumed before class tests.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    /// - `radius` The distance from the center of the affected area.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the spread spice test or action succeeded.
    pub fn spread_spice(
        &mut self,
        assets: &GameAssets,
        c: Cell,
        radius: i16,
        random: &mut GameRandom,
    ) -> bool {
        if radius == 0 || !(-64..=64).contains(&radius) {
            return false;
        }
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let index = c.index() as i32 + i32::from(dy) * 64 + i32::from(dx);
                let Some(q) = indexed(index) else { continue };
                let d = cell_distance(c, q) as i16;
                if d > radius || (d == radius && random.next_byte() & 1 == 0) {
                    continue;
                }
                if self.spice_class(assets, q) != 8 {
                    self.change_spice(assets, q, 1);
                }
            }
        }
        self.change_spice(assets, c, 1)
    }

    /// Open the spice.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    /// - `class` The class used by this operation.
    ///
    /// Returns whether the spice test or action succeeded.
    fn open_spice(&self, assets: &GameAssets, c: Cell, class: i8) -> bool {
        self.active(c)
            && !self.at(c).has_registration_target()
            && self.spice_class(assets, c) == class
            && self.at(c).ground != if class == 8 { SPICE + 15 } else { THICK + 15 }
    }

    /// The 24-neighbor source order is an extracted gameplay asset.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns the thick spice neighbor if it is available.
    pub fn thick_spice_neighbor(&self, assets: &GameAssets, c: Cell) -> Option<Cell> {
        assets.geometry.spice_search_offsets.iter().find_map(|&d| {
            let n = packed_neighbor(c, d)?;
            self.open_spice(assets, n, 9).then_some(n)
        })
    }

    /// Player order 027394 differs from the autonomous 24-cell search:
    /// it only checks the eight neighboring cells of ordinary spice,
    /// without the resource search's occupancy or pattern exclusions.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns the selected spice neighbor.
    pub fn selected_spice_neighbor(&self, assets: &GameAssets, c: Cell) -> Cell {
        if self.spice_class(assets, c) != 8 {
            return c;
        }
        assets
            .geometry
            .spice_selection_offsets
            .iter()
            .find_map(|&d| {
                let n = packed_neighbor(c, d)?;
                (self.active(n) && self.spice_class(assets, n) == 9).then_some(n)
            })
            .unwrap_or(c)
    }

    /// Obtain the spice candidate for the world map.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns the spice candidate if it is available.
    fn spice_candidate(&self, assets: &GameAssets, c: Cell) -> Option<Cell> {
        if self.open_spice(assets, c, 8) {
            Some(self.thick_spice_neighbor(assets, c).unwrap_or(c))
        } else if self.open_spice(assets, c, 9) {
            Some(c)
        } else {
            None
        }
    }

    /// Synchronous bounded stock-domain search, retaining the source's
    /// clipped square perimeters, row order, and exclusive maximum radius.
    /// No cursor escapes a completed search in the native runtime.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    /// - `maximum` The maximum used by this operation.
    ///
    /// Returns the spice if it is available.
    pub fn find_spice(&self, assets: &GameAssets, c: Cell, maximum: u8) -> Option<Cell> {
        let margin = match self.region {
            Region::Full => 1,
            Region::Centered => 16,
        };
        let end = 63 - margin;
        for radius in 0..i16::from(maximum) {
            let left = (i16::from(c.x) - radius).max(margin);
            let right = (i16::from(c.x) + radius).min(end);
            let top = (i16::from(c.y) - radius).max(margin);
            let bottom = (i16::from(c.y) + radius).min(end);
            if left > right || top > bottom {
                continue;
            }
            for y in top..=bottom {
                let test = |x| {
                    self.spice_candidate(
                        assets,
                        Cell {
                            x: x as u8,
                            y: y as u8,
                        },
                    )
                };
                if y == top || y == bottom {
                    for x in left..=right {
                        if let Some(q) = test(x) {
                            return Some(q);
                        }
                    }
                } else if let Some(q) = test(left).or_else(|| test(right)) {
                    return Some(q);
                }
            }
        }
        None
    }
}
