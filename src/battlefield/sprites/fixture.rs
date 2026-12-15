//! Synthetic sprite data used by the integration tests.
use super::*;

impl Sprites {
    pub(crate) fn synthetic() -> Self {
        let frame = crate::test_fixtures::sprite_frame;
        Self {
            slots: (0..SLOT_COUNT)
                .map(|i| {
                    let cursor = matches!(i, 0..=6 | 8..=11 | 27 | 30);
                    let portrait = matches!(i, 64 | 94 | 104 | 340..=351);
                    SpriteSlot {
                        class: if portrait { 0xff } else { 5 },
                        kind: if portrait {
                            SpriteKind::Portrait
                        } else if cursor {
                            SpriteKind::Cursor
                        } else if SharedSpriteBank::for_slot(i as u16).is_some() {
                            SpriteKind::Dynamic
                        } else {
                            SpriteKind::Static
                        },
                        frame: Some(frame(if cursor {
                            if i == 6 {
                                1988
                            } else {
                                1980
                            }
                        } else {
                            1 + i as u16
                        })),
                        graphic: if cursor {
                            Some(TileChunk {
                                first: 0,
                                bytes: crate::test_fixtures::tiles(1980 + i as u16, 8).bytes,
                            })
                        } else if portrait {
                            Some(crate::test_fixtures::tiles(3 * i as u16, 12))
                        } else {
                            SharedSpriteBank::for_slot(i as u16).map(|_| TileChunk {
                                first: 1 + i as u16,
                                bytes: (0..TILE_BYTES)
                                    .map(|offset| (i * 11 + offset * 17) as u8)
                                    .collect(),
                            })
                        },
                    }
                })
                .collect(),
            tanks: (0..TANK_FRAME_COUNT)
                .map(|i| frame(400 + i as u16))
                .collect(),
            secondary: (0..SECONDARY_FRAME_COUNT)
                .map(|i| frame(660 + i as u16))
                .collect(),
            alternate: (0..ALTERNATE_FRAME_COUNT)
                .map(|i| frame(690 + i as u16))
                .collect(),
            frigate_variants: Vec::new(),
            secondary_cursor: TileChunk {
                first: 0,
                bytes: vec![0x39; TILE_BYTES],
            },
            cursor_short_tails: Vec::new(),
            secondary_cursor_frame: frame(1),
            placement_cursors: (0..9).map(|_| frame(2)).collect(),
            cursor_extents: [(8, 8); 9],
            rough_offsets: [(0, 0); 8],
            cursor_palettes: [1, 2, 3],
            owner_palettes: [1, 2, 3, 1, 2, 3, 1, 2],
        }
    }
}
