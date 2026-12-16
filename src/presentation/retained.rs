//! Device-independent screen descriptions. Only the graphical host opts in.
use super::{bad, Raster, TileRef};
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
