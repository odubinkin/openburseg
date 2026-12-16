//! Semantic validation shared by loaded movement tables and authored geometry fixtures.

use super::{Direction, Displacement, FieldRegion, Geometry, CELL_SIZE, WORLD_SIZE};
use crate::assets::{AssetError, Result};

/// Number of cells in one packed battlefield row.
pub(super) const MAP_WIDTH: i16 = (WORLD_SIZE / CELL_SIZE) as i16;

/// Validate configurable bearing and route tables and the fixed compass projections.
/// - `thresholds` Descending nonzero ratios for fine bearing queries.
/// - `quadrant_angles` Heading origin for each signed axis quadrant.
/// - `quadrant_mirror` Flags indicating the sense of rotation in each quadrant.
/// - `cell_angles` Heading for each comparison class used by cell direction.
/// - `adjacent` Fixed-point offsets to adjacent cells in compass order.
/// - `route_offsets` Packed offsets of the same adjacent cells.
/// - `route_turns` Configurable relative turns indexed by direction difference.
/// Returns success when the tables cover every reachable direction.
pub(super) fn validate_movement(
    thresholds: &[u32; 32],
    quadrant_angles: &[u16; 4],
    quadrant_mirror: &[u8; 4],
    cell_angles: &[u16; 16],
    adjacent: &[Displacement; 8],
    route_offsets: &[i16; 8],
    route_turns: &[i8; 8],
) -> Result<()> {
    if thresholds.windows(2).any(|w| w[0] <= w[1])
        || thresholds[31] == 0
        || quadrant_angles.iter().any(|&v| v > 255)
        || quadrant_mirror.iter().any(|&v| v > 1)
        || cell_angles
            .iter()
            .any(|&v| v != u16::MAX && (v > 255 || v % 32 != 0))
        || Direction::ALL.into_iter().any(|direction| {
            let i = direction.index();
            let (x, y) = direction.axis_steps();
            adjacent[i].x != i32::from(x) * CELL_SIZE
                || adjacent[i].y != i32::from(y) * CELL_SIZE
                || route_offsets[i] != direction.packed_step(MAP_WIDTH)
        })
        || route_turns.iter().any(|&v| !(-2..=3).contains(&v))
    {
        return Err(AssetError::invalid("invalid movement table contents"));
    }
    let edge = i32::from(MAP_WIDTH - 1);
    for y in -edge..=edge {
        for x in -edge..=edge {
            if cell_angles[Geometry::cell_angle_index(x, y)] == u16::MAX {
                return Err(AssetError::invalid("missing reachable cell direction"));
            }
        }
    }
    Ok(())
}

/// Validate field-region centers and probe displacements.
/// - `regions` Field regions indexed by width.
/// Returns success when all coordinates are within their permitted domains.
pub(super) fn validate_field_regions(regions: &[FieldRegion]) -> Result<()> {
    if regions.iter().any(|r| {
        !(0..=512).contains(&r.center.x)
            || !(0..=512).contains(&r.center.y)
            || r.offsets
                .iter()
                .any(|v| !(0..=1024).contains(&v.x) || !(0..=1024).contains(&v.y))
    }) {
        return Err(AssetError::invalid("invalid field footprint geometry"));
    }
    Ok(())
}

/// Check cardinal spice neighbors in the order of the mask bits.
/// - `neighbors` Packed offsets from the center cell.
/// Returns success when the offsets follow clockwise cardinal order.
pub(super) fn validate_spice_neighbors(neighbors: &[i16; 4]) -> Result<()> {
    if neighbors
        .iter()
        .copied()
        .ne(Direction::CARDINAL.map(|d| d.packed_step(MAP_WIDTH)))
    {
        return Err(AssetError::invalid("invalid spice neighbor table"));
    }
    Ok(())
}

/// Validate and combine distinct components of loaded spice offsets.
/// - `pairs` Horizontal cell deltas and vertical deltas in whole packed rows.
/// - `radius` Maximum absolute displacement in cells on either axis.
/// - `error` Error message for malformed pairs.
/// Returns packed offsets in the original search order.
pub(super) fn pack_spice_offsets<const N: usize>(
    pairs: [(i16, i16); N],
    radius: i16,
    error: &'static str,
) -> Result<[i16; N]> {
    if pairs.iter().any(|&(x, row)| {
        !(-radius..=radius).contains(&x)
            || !(-radius * MAP_WIDTH..=radius * MAP_WIDTH).contains(&row)
            || row % MAP_WIDTH != 0
    }) {
        return Err(AssetError::invalid(error));
    }
    Ok(pairs.map(|(x, row)| x + row))
}

/// Visit a two-by-two footprint by row and column from its lower right.
/// - `index` Zero-based index in the callback traversal.
/// Returns the signed packed offset of that cell.
pub(super) fn yard_offset(index: usize) -> i16 {
    let row = (index / 2) as i16;
    let column = (index % 2) as i16;
    -(row * MAP_WIDTH + column)
}

/// Check the fixed yard placement traversal.
/// - `offsets` The four loaded packed cell offsets.
/// Returns success for the required footprint visits in order.
pub(super) fn validate_yard_offsets(offsets: &[i16; 4]) -> Result<()> {
    if offsets
        .iter()
        .copied()
        .ne((0..offsets.len()).map(yard_offset))
    {
        return Err(AssetError::invalid("invalid yard placement candidates"));
    }
    Ok(())
}
