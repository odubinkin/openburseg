//! Synthetic sprite data used by the integration tests.
use super::*;

impl Sprites {
    /// Construct authored sprite definitions.
    ///
    /// Returns the descriptor and image tables.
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

#[cfg(test)]
pub(crate) fn authored_sprite_resources() -> std::collections::BTreeMap<String, Vec<u8>> {
    use crate::test_fixtures::tiles;

    let mut resources = std::collections::BTreeMap::new();
    let mut add = |path: &str, data: Vec<u8>| {
        assert!(resources
            .insert(format!("battlefield/sprites/{path}"), data)
            .is_none());
    };
    let frame = |i: usize, count: usize, embedded: bool| SpriteFrame {
        source_header: if embedded { 0xa479 } else { (count - 1) as u16 },
        pieces: (0..count)
            .map(|p| SpritePiece {
                cull_width: 8,
                cull_height: 8,
                x: -53 + (i % 41 + 9 * p) as i16,
                y: 27 + (i % 49 + 7 * p) as i16,
                size: 0,
                tile: TileRef(59 + (i * 13 + 5 * p) as u16 % 913),
            })
            .collect(),
    };
    let mut index = Vec::new();
    for id in 0..SLOT_COUNT {
        let (class, kind, first, count) = match id {
            1 | 8 => (5, 4, 0, 4),
            64..=106 => (0xfe, 3, 0, 12),
            109 | 110 | 116 | 117 | 118 | 126 | 127 | 128 => (37, 2, 0, 0),
            178 => (17, 5, 662, 3),
            _ if id >= SLOT_COUNT - 74 => (41, 0, 0, 0),
            _ => (41, 1, 0, 0),
        };
        index.extend([class, kind]);
        index.extend(
            [first as u16, count as u16]
                .into_iter()
                .flat_map(u16::to_be_bytes),
        );
        if !matches!(kind, 0 | 3) {
            add(&format!("{id:03}.frame"), frame(id, 1, kind == 2).encode());
        }
        if count != 0 {
            add(
                &format!("{id:03}.4bpp"),
                tiles(53 + 7 * id as u16, count).bytes,
            );
        }
    }
    add("index.bin", index);
    for (name, count, pieces, first) in [
        ("tanks.frames", TANK_FRAME_COUNT, 2, 401),
        ("secondary.frames", SECONDARY_FRAME_COUNT, 1, 771),
        ("alternate.frames", ALTERNATE_FRAME_COUNT, 1, 882),
        ("placement-cursors.frames", 16, 4, 923),
    ] {
        add(
            name,
            (first..first + count)
                .flat_map(|i| frame(i, pieces, false).encode())
                .collect(),
        );
    }
    for i in 0..4 {
        add(&format!("frigate-{i}.4bpp"), tiles(71 + i * 29, 16).bytes);
    }
    add("cursor-short-tails.4bpp", tiles(561, 20).bytes);
    add("cursor-default-secondary.4bpp", tiles(349, 8).bytes);
    add(
        "cursor-default-secondary.frame",
        frame(193, 2, false).encode(),
    );
    let pairs = |n, f: fn(i16) -> [i16; 2]| {
        (0..n)
            .flat_map(f)
            .flat_map(i16::to_be_bytes)
            .collect::<Vec<_>>()
    };
    add("cursor-extents.bin", pairs(9, |i| [11 + 3 * i, 7 + i]));
    add("rough-offsets.bin", pairs(8, |i| [-21 + 4 * i, 17 - 5 * i]));
    add(
        "cursor-palettes.bin",
        [0x4000u16, 0, 0x6000]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    );
    add("owner-palettes.bin", vec![2, 0, 3, 0, 1, 2, 2, 1]);
    resources
}

#[cfg(test)]
pub(crate) fn bad_sprite_resources(
    files: &std::collections::BTreeMap<String, Vec<u8>>,
) -> Vec<(&'static str, Vec<u8>, &'static str)> {
    let index = "battlefield/sprites/index.bin";
    let replace = |offset, value| {
        let mut data = files[index].clone();
        data[offset] = value;
        data
    };
    let bad_tile = SpriteFrame {
        source_header: 0,
        pieces: vec![SpritePiece {
            cull_width: 16,
            cull_height: 8,
            x: -73,
            y: 41,
            size: 1 << 10,
            tile: TileRef(2047),
        }],
    };
    let extents = "battlefield/sprites/cursor-extents.bin";
    let mut negative = files[extents].clone();
    negative[..2].copy_from_slice(&(-17i16).to_be_bytes());
    let secondary = "battlefield/sprites/cursor-default-secondary.frame";
    let mut too_many_pieces = files[secondary].clone();
    too_many_pieces[..2].copy_from_slice(&23u16.to_be_bytes());
    vec![
        (index, replace(1, 87), "unknown sprite slot kind"),
        (
            index,
            replace(109 * 6 + 1, 1),
            "invalid special sprite slot",
        ),
        (index, replace(6 + 5, 9), "invalid graphics for sprite 1"),
        (index, replace(2 * 6 + 1, 0), "invalid missing sprite count"),
        (
            "battlefield/sprites/003.frame",
            vec![0x8f],
            "short sprite frame",
        ),
        (secondary, too_many_pieces, "invalid sprite frame length"),
        (
            "battlefield/sprites/002.frame",
            bad_tile.encode(),
            "unavailable tile 2048",
        ),
        (extents, negative, "negative cursor extent"),
        (
            "battlefield/sprites/cursor-palettes.bin",
            vec![0x41, 0x02, 0x20, 0x00, 0x60, 0x00],
            "invalid cursor palette mask",
        ),
        (
            "battlefield/sprites/owner-palettes.bin",
            vec![3, 1, 2, 0, 14, 3, 0, 3],
            "invalid owner palette",
        ),
    ]
}
