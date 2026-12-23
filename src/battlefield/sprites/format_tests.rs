//! Sprite loader tests over authored slot, frame, and palette data.

use super::{
    fixture::{authored_sprite_resources, bad_sprite_resources},
    *,
};
use crate::{assets::MemoryAssets, test_fixtures};
use std::collections::BTreeMap;

#[test]
fn piece_scratch_preserves_column_order_reflection_and_transparency() {
    let tiles: [[u8; 32]; 4] = std::array::from_fn(|tile| {
        std::array::from_fn(|byte| {
            let high = (tile * 3 + byte) % 16;
            let low = (tile * 3 + byte + 5) % 16;
            (high * 16 + low) as u8
        })
    });
    let lookup = |id| tiles.get(usize::from(id));
    let color = |index| [index, 41 + index, 139 - index];
    let mut scratch = [0x77; SpritePiece::MAX_RGBA_BYTES];
    for flip_x in [false, true] {
        for flip_y in [false, true] {
            let piece = SpritePiece {
                cull_width: 16,
                cull_height: 16,
                y: 0,
                size: (1 << 10) | (1 << 8),
                tile: TileRef((u16::from(flip_x) << 11) | (u16::from(flip_y) << 12)),
                x: 0,
            };
            let decoded = piece.rgba_into(&mut scratch, lookup, color).unwrap();
            assert_eq!(decoded.len(), 16 * 16 * 4);
            for y in 0..16 {
                for x in 0..16 {
                    let sx = if flip_x { 15 - x } else { x };
                    let sy = if flip_y { 15 - y } else { y };
                    let tile = sx / 8 * 2 + sy / 8;
                    let byte = (sy % 8) * 4 + (sx % 8) / 2;
                    let shade = ((tile * 3 + byte + if sx % 2 == 0 { 0 } else { 5 }) % 16) as u8;
                    let at = (y * 16 + x) * 4;
                    assert_eq!(&decoded[at..at + 3], &color(shade));
                    assert_eq!(decoded[at + 3], if shade == 0 { 0 } else { 255 });
                }
            }
            assert!(piece
                .rgba_into(
                    &mut scratch,
                    |id| if id == 3 { None } else { lookup(id) },
                    color
                )
                .is_none());
            assert!(piece.rgba_into(&mut scratch[..63], lookup, color).is_none());
        }
    }
}

fn backing_store(
    files: &BTreeMap<String, Vec<u8>>,
    replacement: Option<(&str, &[u8])>,
) -> MemoryAssets {
    let mut store = MemoryAssets::default();
    for (path, bytes) in files {
        let data = match replacement {
            Some((target, replacement)) if target == path => replacement,
            _ => bytes,
        };
        store.insert(path.clone(), data.to_vec()).unwrap();
    }
    store
}

#[test]
fn authored_sprite_pack_loads_distinct_frame_kinds_and_retains_short_cursor_tails() {
    let files = authored_sprite_resources();
    let atlas = test_fixtures::battlefield().atlas;
    let sprites = Sprites::load(&backing_store(&files, None), &atlas).unwrap();
    assert_eq!(sprites.slots.len(), SLOT_COUNT);
    assert_eq!(sprites.slots[64].kind, SpriteKind::Portrait);
    assert!(sprites.slots[64].frame.is_none());
    assert_eq!(sprites.slots[109].kind, SpriteKind::Embedded);
    assert_eq!(
        sprites.slots[109].frame.as_ref().unwrap().source_header,
        0xa479
    );
    assert_eq!(sprites.slots[178].kind, SpriteKind::Dynamic);
    assert_eq!(sprites.slots[178].graphic.as_ref().unwrap().first, 662);
    assert_eq!(sprites.placement_cursors.len(), 16);
    assert_eq!(sprites.cursor_extent(8), Some((35, 15)));
    assert_eq!(sprites.rough_offsets[0], (-21, 17));
    assert_eq!(sprites.cursor_palettes, [2, 0, 3]);
    assert_eq!(
        sprites.cursor_image_tile(8, 5).unwrap().as_slice(),
        &files["battlefield/sprites/cursor-short-tails.4bpp"][32..64]
    );
    assert!(sprites.cursor_image_tile(1, 5).is_none());
    assert!(sprites.cursor_image_tile(8, 8).is_none());
}

#[test]
fn authored_sprite_pack_rejects_invalid_slots_tiles_and_palettes() {
    let files = authored_sprite_resources();
    let atlas = test_fixtures::battlefield().atlas;
    for (path, bytes, expected) in bad_sprite_resources(&files) {
        let error = Sprites::load(&backing_store(&files, Some((path, &bytes))), &atlas)
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{path}: {error}");
    }
}

#[test]
fn authored_sprite_pack_requires_portrait_dynamic_and_directional_banks() {
    let files = authored_sprite_resources();
    let atlas = test_fixtures::battlefield().atlas;
    for name in [
        "battlefield/sprites/064.4bpp",
        "battlefield/sprites/178.4bpp",
        "battlefield/sprites/secondary.frames",
        "battlefield/sprites/alternate.frames",
    ] {
        let mut incomplete = files.clone();
        assert!(incomplete.remove(name).is_some());
        let error = Sprites::load(&backing_store(&incomplete, None), &atlas)
            .unwrap_err()
            .to_string();
        assert!(error.contains("missing asset"));
        assert!(error.contains(name));
    }
}

#[test]
fn priority_key_preserves_class_order_and_wrapping_vertical_coordinates() {
    let lower_class = SpritePriority::new(2, 34, -53);
    let higher_class = SpritePriority::new(3, 65540, -2);
    assert_eq!(lower_class.key(), (2 << 16) | 65517);
    assert_eq!(higher_class.key(), (3 << 16) | 2);
    assert!(lower_class.key() < higher_class.key());
}

#[test]
fn sprite_raster_and_tank_frames_reject_out_of_range_selectors() {
    let battlefield = test_fixtures::battlefield();
    let frame = test_fixtures::sprite_frame(39);
    let piece = frame.pieces[0];
    assert!(piece
        .rgba_animated(&battlefield.atlas, None, Some(3), [None, Some(2)])
        .is_some());
    assert!(piece
        .rgba_animated(&battlefield.atlas, None, Some(4), [None, None])
        .is_none());
    assert!(piece
        .rgba_animated(&battlefield.atlas, None, None, [None, Some(3)])
        .is_none());
    let sprites = &battlefield.sprites;
    assert!(sprites.tank_frame(10, true, 7, 7).is_some());
    assert!(sprites.tank_frame(10, true, 8, 7).is_none());
    assert!(sprites.tank_frame(10, true, 7, 8).is_none());
    assert!(sprites.tank_frame(11, true, 7, 7).is_none());
}
