//! Device-independent screen descriptions. Only the graphical host opts in.
use super::{bad, Raster, TileRef};
use super::live::view::RadarOutline;
use crate::{assets::Result, battlefield::sprites::SpritePiece};
use std::{cell::Cell, sync::Arc};

thread_local! {
    /// Output selection on the host display thread only.
    static ENABLED:Cell<bool>=const{Cell::new(false)};
}

/// Choose the representation of future screen publications on this thread.
///
/// - `enabled` Whether to build immutable tile lists instead of software pictures.
///
/// Returns the preceding selection.
pub fn select(enabled: bool) -> bool {
    ENABLED.replace(enabled)
}

/// Returns whether the current display thread requests retained graphics.
pub fn enabled() -> bool {
    ENABLED.get()
}

/// A packed source tile with a signed destination and immutable attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp {
    /// Position relative to the authored composition.
    pub at: (i32, i32),
    /// Source attributes.
    pub tile: TileRef,
    /// Runtime indices copied before a dynamic bank can be reused.
    pub pixels: [u8; 32],
}

/// One screen. Plane order is stable within each priority class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Loaded presentation colors.
    pub colors: [u16; 64],
    /// Background followed by foreground.
    pub planes: Vec<Stamp>,
    /// Ordered sprites, last drawn wins.
    pub sprites: Vec<Stamp>,
    /// Procedural radar ink after this many back-to-front sprite stamps.
    pub radar: Option<(usize, RadarOutline)>,
    /// Sparse text mask corrections applied before sprites.
    pub patches: Vec<(u16, u16, [u8; 3])>,
    /// When false, uncovered terrain starts black.
    pub backdrop: bool,
    /// Painted backdrop rectangles for partially initialized battlefield planes.
    pub covered: Vec<(i32, i32)>,
}

impl Default for Picture {
    /// Returns a blank composition with the palette backdrop enabled.
    fn default() -> Self {
        Self {
            colors: [0; 64],
            planes: Vec::new(),
            sprites: Vec::new(),
            radar: None,
            patches: Vec::new(),
            backdrop: true,
            covered: Vec::new(),
        }
    }
}

impl Raster {
    /// Begin or continue a retained composition.
    ///
    /// - `colors` Current display palette.
    ///
    /// Returns the writable description only in device mode.
    pub(crate) fn record(&mut self, colors: &[u16]) -> Option<&mut Picture> {
        let picture = Arc::make_mut(self.picture.as_mut()?);
        picture.colors[..colors.len()].copy_from_slice(colors);
        Some(picture)
    }
}

impl Picture {
    /// Borrow a complete indexed graphic from its source bank.
    ///
    /// - `bank` Runtime graphics.
    /// - `id` Local tile number.
    ///
    /// Returns one packed tile or an invalid range error.
    pub(crate) fn source(bank: &[u8], id: u16) -> Result<&[u8; 32]> {
        let at = id as usize * 32;
        bank.get(at..at + 32)
            .and_then(|v| v.try_into().ok())
            .ok_or_else(|| bad("missing screen tile"))
    }
    /// Append an indexed plane tile.
    ///
    /// - `at` Signed origin.
    /// - `tile` Local reference.
    /// - `bank` Original graphics.
    ///
    /// Returns an error for a missing tile.
    pub(crate) fn plane(&mut self, at: (i32, i32), tile: TileRef, bank: &[u8]) -> Result<()> {
        self.planes.push(Stamp {
            at,
            tile,
            pixels: *Self::source(bank, tile.id())?,
        });
        Ok(())
    }
    /// Record a complete column-major piece, rejecting partial sources.
    ///
    /// - `piece` Accepted descriptor geometry.
    /// - `at` Position including the piece offset.
    /// - `source` Resolver for versioned source banks.
    ///
    /// Returns whether every referenced source tile existed.
    pub(crate) fn piece<'a>(
        &mut self,
        piece: SpritePiece,
        at: (i32, i32),
        mut source: impl FnMut(u16) -> Option<&'a [u8; 32]>,
    ) -> bool {
        let start = self.sprites.len();
        let tile = piece.tile;
        for column in 0..piece.columns() {
            for row in 0..piece.rows() {
                let Some(pixels) = source(tile.id() + (column * piece.rows() + row) as u16) else {
                    self.sprites.truncate(start);
                    return false;
                };
                let x = if tile.flip_x() {
                    piece.columns() - 1 - column
                } else {
                    column
                };
                let y = if tile.flip_y() {
                    piece.rows() - 1 - row
                } else {
                    row
                };
                self.sprites.push(Stamp {
                    at: (at.0 + x as i32 * 8, at.1 + y as i32 * 8),
                    tile,
                    pixels: *pixels,
                });
            }
        }
        true
    }
}

impl Stamp {
    /// Visit only opaque pixels inside the authored viewport during recovery.
    ///
    /// - `visit` Callback receiving the destination address and palette entry.
    fn opaque(&self, mut visit: impl FnMut(usize, usize)) {
        for y in 0..8 {
            for x in 0..8 {
                let (sx, sy) = (self.at.0 + x, self.at.1 + y);
                if !(0..320).contains(&sx) || !(0..224).contains(&sy) {
                    continue;
                }
                let tile = TileRef(self.tile.0 & !0x7ff);
                let ink = super::index(&self.pixels, tile, x as usize, y as usize).unwrap();
                if ink != 0 {
                    visit(
                        (sy * 320 + sx) as usize,
                        usize::from(16 * tile.palette() + ink),
                    );
                }
            }
        }
    }
}
impl Raster {
    /// Reconstruct the exact pending frame when device resources are unavailable.
    /// This path never advances an observation or samples the current simulation.
    ///
    /// Returns a standalone software picture including the retained fade step.
    pub fn recover(&self) -> Self {
        let Some(list) = &self.picture else {
            return self.clone();
        };
        let colors = list.colors.map(|mut c| {
            for _ in 0..self.fade {
                c = super::palette::color_step(c, 0);
            }
            crate::battlefield::color_rgb(c)
        });
        let mut pixels = vec![if list.backdrop { colors[0] } else { [0; 3] }; 320 * 224];
        let mut high = vec![false; pixels.len()];
        for &(x, y) in &list.covered {
            for sy in y.max(0)..(y + 8).min(224) {
                for sx in x.max(0)..(x + 8).min(320) {
                    pixels[(sy * 320 + sx) as usize] = colors[0];
                }
            }
        }
        for stamp in &list.planes {
            stamp.opaque(|i, entry| {
                if !high[i] || stamp.tile.priority() {
                    high[i] = stamp.tile.priority();
                    pixels[i] = colors[entry];
                }
            });
        }
        for &(x, y, rgb) in &list.patches {
            let entry = list
                .colors
                .iter()
                .position(|&c| crate::battlefield::color_rgb(c) == rgb)
                .unwrap_or(0);
            let i = usize::from(y) * 320 + usize::from(x);
            pixels[i] = colors[entry];
            high[i] = false;
        }
        let mut occupied = vec![false; pixels.len()];
        let mut radar = list.radar;
        let paint_radar = |outline: RadarOutline, occupied: &mut [bool], pixels: &mut [[u8; 3]]| {
            let white = RadarOutline::intensity(self.fade);
            for (x, y) in outline.pixels(320, 224) {
                let i = y * 320 + x;
                if !std::mem::replace(&mut occupied[i], true) {
                    pixels[i] = [white; 3];
                }
            }
        };
        for (i, stamp) in list.sprites.iter().enumerate().rev() {
            if radar.is_some_and(|(at, _)| at == i + 1) {
                paint_radar(radar.take().unwrap().1, &mut occupied, &mut pixels);
            }
            stamp.opaque(|i, entry| {
                if !occupied[i] && (!high[i] || stamp.tile.priority()) {
                    pixels[i] = colors[entry];
                }
                occupied[i] = true;
            });
        }
        if let Some((_, outline)) = radar {
            paint_radar(outline, &mut occupied, &mut pixels);
        }
        let rgba = pixels
            .into_iter()
            .flat_map(|[r, g, b]| [r, g, b, 255])
            .collect();
        Self {
            width: 320,
            height: 224,
            rgba,
            picture: None,
            fade: 0,
        }
    }
}
