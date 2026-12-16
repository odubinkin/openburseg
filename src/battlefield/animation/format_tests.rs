//! Authored animation clips and construction geometry.

use super::*;
use crate::{assets::MemoryAssets, test_fixtures::ReplacedResource};
use std::collections::BTreeMap;

fn words(data: impl IntoIterator<Item = u16>) -> Vec<u8> {
    data.into_iter().flat_map(u16::to_be_bytes).collect()
}

pub(crate) fn authored_animation_resources() -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut add = |name: &str, bytes: Vec<u8>| {
        assert!(files.insert(format!("battlefield/{name}"), bytes).is_none());
    };
    add(
        "animation/tile-index.bin",
        (0..64u16)
            .map(|slot| ((13 + slot * 11) % 37) as u8)
            .collect(),
    );
    for id in 0..37 {
        add(
            &format!("animation/tile-{id:02}.bin"),
            words([171 + id, 7, 413, 0xfffe, 281 + id, 19, 421, 0]),
        );
    }
    for id in 0..24 {
        add(
            &format!("animation/sprite-{id:02}.bin"),
            words([117 + id, 13 + id, 339, 0xffff]),
        );
    }
    add(
        "animation/overlay-flags.bin",
        (0..128).map(|i| (39 + i * 17) as u8).collect(),
    );
    let mut directions = words((0..32).flat_map(|i| [29 + i, (i * 3 + 1) % 4]));
    directions.extend([0xfb, 7, 0xfd, 11]);
    directions.extend(words((0..16).map(|i| 131 + 3 * i)));
    add("directions.bin", directions);
    add(
        "field-visuals.bin",
        words((0..27).flat_map(|i| {
            let secondary = if i % 2 == 0 { 217 + i } else { u16::MAX };
            [77 + i, secondary, (i + 3) % 6]
        })),
    );
    add(
        "placement-bounds.bin",
        words((0..7).flat_map(|i| [19 + i * 4, 27 + i * 5])),
    );
    add(
        "placement-selectors.bin",
        words((0..21).map(|i| 101 + i * 2)),
    );
    for id in 0..7 {
        add(
            &format!("footprints/{id}.bin"),
            words([2, 31 + id, 43 + id * 2, 1, 0, 66]),
        );
    }
    files
}

pub(crate) fn malformed_animation_resources(
    files: &BTreeMap<String, Vec<u8>>,
) -> Vec<(&'static str, Vec<u8>, &'static str)> {
    let change_word = |path: &str, index: usize, value: u16| {
        let mut bytes = files[path].clone();
        bytes[index * 2..index * 2 + 2].copy_from_slice(&value.to_be_bytes());
        bytes
    };
    let slots = "battlefield/animation/tile-index.bin";
    let tile = "battlefield/animation/tile-00.bin";
    let sprite = "battlefield/animation/sprite-00.bin";
    let directions = "battlefield/directions.bin";
    let field = "battlefield/field-visuals.bin";
    let selectors = "battlefield/placement-selectors.bin";
    let footprint = "battlefield/footprints/0.bin";
    let mut missing_slot = files[slots].clone();
    missing_slot
        .iter_mut()
        .filter(|id| **id == 13)
        .for_each(|id| *id = 14);
    vec![
        (slots, missing_slot, "invalid tile animation IDs"),
        (tile, vec![0x97], "invalid animation clip length"),
        (
            tile,
            words([171, 7, 413, 9]),
            "invalid animation frame or terminator",
        ),
        (
            tile,
            change_word(tile, 0, u16::MAX),
            "invalid animation frame or terminator",
        ),
        (
            sprite,
            words([117, 0xfffe, 118, 13, 339, 0]),
            "early sprite clip terminator",
        ),
        (
            sprite,
            words([119, 17, 337, 41]),
            "invalid animation frame or terminator",
        ),
        (
            directions,
            change_word(directions, 1, 7),
            "invalid direction table",
        ),
        (
            field,
            change_word(field, 2, 11),
            "invalid field visual selector",
        ),
        (
            selectors,
            change_word(selectors, 3, SLOT_COUNT as u16),
            "invalid placement cursor selector",
        ),
        (footprint, words([2, 31, 43]), "short footprint"),
        (
            footprint,
            change_word(footprint, 0, 3),
            "invalid footprint count",
        ),
        (
            footprint,
            change_word(footprint, 5, 192),
            "invalid footprint offset",
        ),
        (
            footprint,
            change_word(footprint, 5, 0),
            "duplicate footprint cell",
        ),
    ]
}

fn store(files: &BTreeMap<String, Vec<u8>>) -> MemoryAssets {
    let mut source = MemoryAssets::default();
    for (path, bytes) in files {
        source.insert(path.clone(), bytes.clone()).unwrap();
    }
    source
}

#[test]
fn authored_animation_tables_preserve_variants_directions_and_placement_geometry() {
    let files = authored_animation_resources();
    let sprites = crate::test_fixtures::battlefield().sprites;
    let tables = Animations::load(&store(&files), &sprites).unwrap();
    let clip = &tables.tile_clips[13];
    assert_eq!(tables.tile_slots[0], 13);
    assert_eq!(
        clip.variant(0),
        Some(
            &[
                Keyframe {
                    id: 184,
                    duration: 7
                },
                Keyframe {
                    id: 413,
                    duration: -2
                }
            ][..]
        )
    );
    assert_eq!(
        clip.variant(2),
        Some(
            &[
                Keyframe {
                    id: 294,
                    duration: 19
                },
                Keyframe {
                    id: 421,
                    duration: 0
                }
            ][..]
        )
    );
    assert_eq!(clip.variant(4), None);
    assert_eq!(
        tables.sprite_clips[23].frames[0],
        Keyframe {
            id: 140,
            duration: 36
        }
    );
    assert_eq!(tables.directions.animation_delta, [-5, 7, -3, 11]);
    assert_eq!(
        tables.directions.sectors[15],
        Direction {
            variant: 60,
            flips: 2
        }
    );
    assert_eq!(tables.directions.sonic[15], 176);
    assert_eq!(
        tables.fields[1],
        FieldVisual {
            base: 78,
            secondary: None,
            mode: 4
        }
    );
    assert_eq!(
        tables.footprints[6],
        Footprint {
            cells: vec![(0, 0), (2, 1)],
            center_x: 55,
            center_y: 37,
            animation_count: 1,
            placement_bounds: [43, 57],
            placement_selectors: [113, 127],
            hover_selector: 141,
        }
    );
}

#[test]
fn authored_animation_tables_reject_malformed_clips_selectors_and_footprints() {
    let files = authored_animation_resources();
    let root = store(&files);
    let sprites = crate::test_fixtures::battlefield().sprites;
    for (path, bytes, expected) in malformed_animation_resources(&files) {
        let replaced = ReplacedResource {
            base: &root,
            path,
            bytes: &bytes,
        };
        let error = Animations::load(&replaced, &sprites)
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{path}: {error}");
    }
}
