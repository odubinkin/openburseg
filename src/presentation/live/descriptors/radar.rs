//! Radar sprite frames, projected coordinates, and screen descriptors.

use super::*;

/// The animated radar reuses the first normal quadrant in all four
/// positions, reflecting it in X/Y and using the inherited palette.
/// Both descriptors have identical piece geometry.
///
/// - `normal` The normal used by this operation.
///
/// Returns the decoded sprite frame, or an error if the operation cannot complete.
pub(in crate::presentation::live) fn radar_animation_frame(normal: &SpriteFrame) -> Result<SpriteFrame> {
    if normal.pieces.len() != 4
        || normal.pieces[0].tile.id() > 2048 - 64
        || normal.pieces.iter().enumerate().any(|(i, p)| {
            p.columns() != 4
                || p.rows() != 4
                || p.x != (i % 2) as i16 * 32
                || p.y != (i / 2) as i16 * 32
                || p.tile.id() != normal.pieces[0].tile.id() + i as u16 * 16
                || p.tile.0 & 0xf800 != 0xc000
        })
    {
        return Err(bad("radar quadrant geometry"));
    }
    let mut frame = normal.clone();
    let first = normal.pieces[0].tile.id();
    for (i, p) in frame.pieces.iter_mut().enumerate() {
        p.tile =
            TileRef((p.tile.0 & 0x8000) | first | ((i as u16 & 1) << 11) | ((i as u16 & 2) << 11));
    }
    Ok(frame)
}

/// Obtain the radar graphic for the radar.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
///
/// Returns the radar graphic.
pub(in crate::presentation::live) fn radar_graphic(
    assets: &GameAssets,
    world: &World,
) -> TileChunk {
    // The normal descriptor enumerates all four stored quadrants. Animated
    // geometry references and mirrors only the first, without replacing
    // the remaining three graphic banks.
    let frame = assets.live.radar_descriptor(false);
    let first = frame.pieces[0].tile.id();
    let mut bytes = vec![0; 64 * 32];
    for p in &frame.pieces {
        for tx in 0..4 {
            for ty in 0..4 {
                let at = (usize::from(p.tile.id() - first) + tx * 4 + ty) * 32;
                for y in 0..8 {
                    for x in (0..8).step_by(2) {
                        let wx = p.x as usize + tx * 8 + x;
                        let wy = p.y as usize + ty * 8 + y;
                        let sample =
                            |x| world.radar.bank_color(&assets.radar, world.mission.house, x, wy);
                        bytes[at + y * 4 + x / 2] = (sample(wx) << 4) | sample(wx + 1);
                    }
                }
            }
        }
    }
    TileChunk { first, bytes }
}

/// Apply the radar descriptors operation to the radar.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `cursor` The current pointer position or cursor state.
/// - `pixels` Whether pixels applies to this operation.
/// - `out` The out to update.
pub(in crate::presentation::live) fn radar_descriptors<'a>(
    assets: &'a GameAssets,
    world: &World,
    camera: Camera,
    cursor: Point,
    pixels: bool,
    out: &mut Vec<WorldDescriptor<'a>>,
) {
    radar_descriptors_at(assets, world, camera.radar_cursor(world.map.region, cursor), pixels, out);
}

/// Apply the radar descriptors at operation to the radar.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `anchor` The anchor, if supplied.
/// - `pixels` Whether pixels applies to this operation.
/// - `out` The out to update.
pub(super) fn radar_descriptors_at<'a>(
    assets: &'a GameAssets,
    world: &World,
    anchor: Option<Point>,
    pixels: bool,
    out: &mut Vec<WorldDescriptor<'a>>,
) {
    let h = &assets.live;
    let palette = assets.radar.palettes[world.mission.house.id()];
    out.push(WorldDescriptor::ui(
        UiRole::RadarCursor,
        &h.radar_cursor_frame,
        (pixels && world.radar_enabled && anchor.is_some())
            .then(|| local_graphic(&h.radar_cursor_frame, h.radar_cursor.clone())),
        anchor.unwrap_or((240, 144)),
        palette,
        world.radar_enabled && anchor.is_some(),
    ));
    let animated = world.radar.animation_active();
    let frame = h.radar_descriptor(animated);
    out.push(WorldDescriptor::ui(
        UiRole::Radar,
        frame,
        (pixels && world.radar_enabled)
            .then(|| Cow::Owned(radar_graphic(assets, world))),
        (240, 144),
        palette,
        world.radar_enabled,
    ));
}
