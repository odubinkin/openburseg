//! Original 16 × 16 pointers. Each nonzero nibble selects a battlefield color.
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

type Tiles = [[u8; TILE_BYTES]; 4];

const MOVE: Tiles = pack([
    b".......##.......",
    b"......#FF#......",
    b".....#FFFF#.....",
    b"....###FF###....",
    b"...#..#FF#..#...",
    b"..#F#.####.#F#..",
    b".#FF##....##FF#.",
    b"#FFFF#....#FFFF#",
    b"#FFFF#....#FFFF#",
    b".#FF##....##FF#.",
    b"..#F#.####.#F#..",
    b"...#..#FF#..#...",
    b"....###FF###....",
    b".....#FFFF#.....",
    b"......#FF#......",
    b".......##.......",
]);

const ENTER: Tiles = pack([
    b"......##########",
    b"......#FFFFFFFF#",
    b"......#F######F#",
    b".....###....##F#",
    b".....#F#....##F#",
    b".....#FF#...##F#",
    b"######FFF#..##F#",
    b"#FFFFFFFFF#.##F#",
    b"#FFFFFFFFF#.##F#",
    b"######FFF#..##F#",
    b".....#FF#...##F#",
    b".....#F#....##F#",
    b".....###....##F#",
    b"......#F######F#",
    b"......#FFFFFFFF#",
    b"......##########",
]);

// Sprite tiles run down each column, high nibble first.
const fn pack(rows: [&[u8; 16]; 16]) -> Tiles {
    let mut tiles = [[0; TILE_BYTES]; 4];
    let mut i = 0;
    while i < 256 {
        let (x, y) = (i % 16, i / 16);
        let color = match rows[y][x] {
            b'.' => 0,
            b'#' => 1,
            b'F' => 15,
            _ => panic!("unknown cursor color"),
        };
        tiles[x / 8 * 2 + y / 8][y % 8 * 4 + x % 8 / 2] |= color << (4 - x % 2 * 4);
        i += 1;
    }
    tiles
}

impl PointerArt {
    pub(super) fn tile(self, index: u16) -> Option<&'static [u8; TILE_BYTES]> {
        match self {
            Self::Move => MOVE.get(index as usize),
            Self::Enter => ENTER.get(index as usize),
        }
    }
}

pub(super) static FRAME: LazyLock<SpriteFrame> = LazyLock::new(|| SpriteFrame {
    source_header: 1,
    pieces: vec![SpritePiece {
        x: -8, y: -8, cull_width: 16, cull_height: 16,
        size: 0x500, tile: TileRef(0x8000 | 1980),
    }],
});
