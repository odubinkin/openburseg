//! Original 32 × 32 pointers. Each nonzero nibble selects a battlefield color.
use crate::battlefield::{sprites::{SpriteFrame, SpritePiece}, TileRef, TILE_BYTES};
use std::sync::LazyLock;

/// Additional cursor images drawn for OpenBurseg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerArt {
    /// Four arrows pointing at a destination.
    Move,
    /// An arrow crossing a doorway.
    Enter,
}

/// Packed cursor graphics.
type Tiles = [[u8; TILE_BYTES]; 8];

// Mirror each top half vertically to stay within the eight-tile cursor bank.
/// Cursor pattern for movement.
const MOVE: Tiles = pack([
    b"................................",
    b"................................",
    b"................................",
    b"...............##...............",
    b"..............#FF#..............",
    b"..............#FF#..............",
    b"..........##..#FF#..##..........",
    b"..........#F#.#FF#.#F#..........",
    b"...........#F##FF##F#...........",
    b"............#F#FF#F#............",
    b"......##.....#FFFF#.....##......",
    b"......#F#.....#FF#.....#F#......",
    b".......#F#.....##.....#F#.......",
    b"........#F#..........#F#........",
    b"....######F#........#F######....",
    b"...#FFFFFFFF#......#FFFFFFFF#...",
]);

/// Cursor pattern for facility entry.
const ENTER: Tiles = pack([
    b"................................",
    b"................................",
    b"................................",
    b"..............#############.....",
    b".............#FFFFFFFFFFFFF#....",
    b".............#F###########F#....",
    b".............#F#.........#F#....",
    b".............#F#.........#F#....",
    b"..............#..........#F#....",
    b"...............##........#F#....",
    b"...............#F#.......#F#....",
    b"................#F#......#F#....",
    b".................#F#.....#F#....",
    b"..................#F#....#F#....",
    b"...#################F#...#F#....",
    b"...#FFFFFFFFFFFFFFFFFF#..#F#....",
]);

// Sprite tiles run down each column, high nibble first.
/// Convert authored cursor rows to tile data.
/// - `rows` Authored pixel rows.
/// Returns the packed cursor tiles.
const fn pack(rows: [&[u8; 32]; 16]) -> Tiles {
    let mut tiles = [[0; TILE_BYTES]; 8];
    let mut i = 0;
    while i < 512 {
        let (x, y) = (i % 32, i / 32);
        let color = match rows[y][x] {
            b'.' => 0,
            b'#' => 11, // dark outline
            b'F' => 9,  // white
            _ => panic!("unknown cursor color"),
        };
        tiles[x / 8 * 2 + y / 8][y % 8 * 4 + x % 8 / 2] |= color << (4 - x % 2 * 4);
        i += 1;
    }
    tiles
}

impl PointerArt {
    /// Look up a packed cursor tile.
    /// - `index` Entry to inspect.
    /// Returns the tile bytes when the index exists.
    pub(super) fn tile(self, index: u16) -> Option<&'static [u8; TILE_BYTES]> {
        match self {
            Self::Move => MOVE.get(index as usize),
            Self::Enter => ENTER.get(index as usize),
        }
    }
}

/// Cursor animation frame data.
pub(super) static FRAME: LazyLock<SpriteFrame> = LazyLock::new(|| {
    let top = SpritePiece {
        x: -16, y: -16, cull_width: 32, cull_height: 32,
        size: 0x0d00, tile: TileRef(0x8000 | 1980),
    };
    let bottom = SpritePiece {
        y: 0, cull_height: 16, tile: TileRef(top.tile.0 | 0x1000), ..top
    };
    SpriteFrame { source_header: 1, pieces: vec![top, bottom] }
});
