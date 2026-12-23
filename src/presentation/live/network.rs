//! One camera and HUD adapter for the local authority, replica and replay.
use super::{blit_world_piece, MissionFrames, Raster, HEIGHT, WIDTH};
use crate::{
    battlefield::{
        pixel,
        sprites::{FieldPose, FieldSprite},
        BattlefieldAssets,
    },
    mission::{Cell, FieldKind, Heading, House},
    network::*,
};

/// Local controls and viewport for rendering a network seat.
#[derive(Clone, Debug, Default)]
pub struct LocalView {
    /// Map cell at the upper-left corner of the viewport.
    pub origin: (u8, u8),
    /// Actor handles currently selected by the local player.
    pub selection: Vec<Handle>,
    /// Map cell under the pointer, when present.
    pub cursor: Option<Cell>,
    /// Local placement preview dimensions in cells.
    pub placement: Option<(u8, u8)>,
}
/// Battlefield raster and interface data for the observing seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatFrame {
    /// Pixel buffer drawn from the filtered world view.
    pub raster: Raster,
    /// Resource and command counters for the HUD.
    pub economy: Economy,
    /// Local selection filtered to current actors.
    pub selected: Vec<Handle>,
    /// Facility details from the current selection, if available.
    pub facility: Option<Facility>,
    /// Observed entity under the pointer.
    pub hovered: Option<Handle>,
    /// Observed actor handles and cell indices for radar markers.
    pub radar: Vec<(Handle, u16)>,
}

/// Draw a clipped rectangular outline.
///
/// - `color` RGB line color.
/// - `h` rectangle height in pixels.
/// - `out` raster to draw into.
/// - `w` rectangle width in pixels.
/// - `x` left pixel coordinate.
/// - `y` top pixel coordinate.
fn outline(out: &mut Raster, x: i32, y: i32, w: i32, h: i32, color: [u8; 3]) {
    let mut put = |x, y| {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            out.put(x as usize, y as usize, color)
        }
    };
    for i in 0..w {
        put(x + i, y);
        put(x + i, y + h - 1)
    }
    for i in 0..h {
        put(x, y + i);
        put(x + w - 1, y + i)
    }
}
/// Render a terrain cell and its overlay.
///
/// - `assets` tile atlas and palette data.
/// - `out` destination raster.
/// - `t` observed terrain and visibility of the cell.
/// - `x` left pixel of the destination cell.
/// - `y` top pixel of the destination cell.
fn ground(out: &mut Raster, assets: &BattlefieldAssets, t: &Terrain, x: usize, y: usize) {
    let Some((base, over)) = assets.cell_patterns(t.ground, t.overlay) else {
        return;
    };
    for n in 0..16 {
        for (layer, reference) in [base[n], over[n]].into_iter().enumerate() {
            if layer == 1 && t.overlay == 0 {
                continue;
            }
            let Some(data) = assets.atlas.tile(reference.id(), None) else {
                continue;
            };
            for v in 0..8 {
                for u in 0..8 {
                    let index = pixel(
                        data,
                        if reference.flip_x() { 7 - u } else { u },
                        if reference.flip_y() { 7 - v } else { v },
                    );
                    if layer == 1 && index == 0 {
                        continue;
                    }
                    let rgb = assets.atlas.color(reference.palette(), index);
                    out.put(
                        x + n % 4 * 8 + u,
                        y + n / 4 * 8 + v,
                        if t.visible { rgb } else { rgb.map(|c| c / 2) },
                    );
                }
            }
        }
    }
}
impl MissionFrames {
    /// The sample clock is local. It never feeds a hit, order or sight test.
    ///
    /// - `assets` battlefield patterns, sprites, and palette.
    /// - `clock` local presentation clock in simulation ticks.
    /// - `local` viewport, selection, and pointer state.
    /// - `view` filtered observation for the local seat.
    ///
    /// Returns the raster and interface details derived from the replicated view.
    pub fn seat_frame(
        assets: &BattlefieldAssets,
        view: &PlayerWorldView,
        local: &LocalView,
        clock: u64,
    ) -> SeatFrame {
        let tick = clock.saturating_sub(2);
        let mut out = Raster {
            width: WIDTH as u16,
            height: HEIGHT as u16,
            rgba: [0, 0, 0, 255].repeat(WIDTH * HEIGHT),
            picture: None,
            fade: 0,
        };
        let (left, top) = (
            i32::from(local.origin.0.min(54)),
            i32::from(local.origin.1.min(57)),
        );
        for y in 0..7 {
            for x in 0..10 {
                let id = ((top + y) * 64 + left + x) as u16;
                if let Some(t) = view.cells.get(&id) {
                    ground(&mut out, assets, t, x as usize * 32, y as usize * 32)
                }
            }
        }
        let selected: Vec<_> = local
            .selection
            .iter()
            .copied()
            .filter(|id| view.entities.contains_key(id))
            .collect();
        let facility = selected
            .first()
            .and_then(|id| view.entities[id].facility.clone());
        let mut hovered = None;
        let mut radar = Vec::new();
        let mut occupied = vec![false; WIDTH * HEIGHT];
        for (&id, e) in &view.entities {
            let Some(p) = &e.pose else { continue };
            let (px, py) = p.sample(tick);
            let (cx, cy) = (px.div_euclid(256), py.div_euclid(256));
            if (0..64).contains(&cx) && (0..64).contains(&cy) && id.kind != EFFECT {
                let cell = (cy * 64 + cx) as u16;
                if view.economy.radar {
                    radar.push((id, cell))
                }
                if local.cursor.is_some_and(|c| c.index() == cell as usize) {
                    hovered = Some(id)
                }
            }
            let (x, y) = (px.div_euclid(8) - left * 32, py.div_euclid(8) - top * 32);
            if !(-64..384).contains(&x) || !(-64..288).contains(&y) {
                continue;
            }
            if id.kind == UNIT {
                if let (Ok(kind), Ok(owner)) =
                    (FieldKind::from_id(e.model), House::from_id(e.owner.into()))
                {
                    let sprite = FieldSprite::select(
                        assets,
                        FieldPose {
                            kind,
                            owner,
                            primary: Heading::from_byte(p.heading),
                            secondary: Heading::from_byte(p.turret),
                            animation: e.animation,
                            carrying: e.cargo.is_some_and(|n| n > 0),
                            waiting: false,
                            firing: false,
                        },
                    );
                    if let Some((frame, variant)) = assets.sprites.field_frame(sprite) {
                        for piece in frame.pieces.iter().filter_map(|piece| {
                            piece.project_world((x, y), sprite.palette, sprite.flips)
                        }) {
                            if let Some(bytes) = piece.rgba(&assets.atlas, variant, None, None) {
                                blit_world_piece(
                                    &mut out,
                                    (x + i32::from(piece.x), y + i32::from(piece.y)),
                                    &bytes,
                                    piece.columns() * 8,
                                    piece.rows() * 8,
                                    &[],
                                    &mut occupied,
                                    true,
                                );
                            }
                        }
                    }
                }
            }
            if id.kind == EFFECT {
                outline(&mut out, x - 5, y - 5, 11, 11, [255, 190, 60])
            }
            if selected.contains(&id) {
                outline(&mut out, x - 14, y - 14, 28, 28, [80, 255, 140]);
                if let Some(load) = e.cargo {
                    outline(
                        &mut out,
                        x - 13,
                        y + 11,
                        (i32::from(load) / 4).min(26),
                        2,
                        [255, 170, 50],
                    )
                }
            }
        }
        if let Some(c) = local.cursor {
            let (w, h) = local.placement.unwrap_or((1, 1));
            outline(
                &mut out,
                (i32::from(c.x) - left) * 32,
                (i32::from(c.y) - top) * 32,
                i32::from(w) * 32,
                i32::from(h) * 32,
                [255, 255, 255],
            )
        }
        SeatFrame {
            raster: out,
            economy: view.economy.clone(),
            selected,
            facility,
            hovered,
            radar,
        }
    }
}
