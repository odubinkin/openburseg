//! Map and atlas formats with generated terrain, marker, and animation banks.

use super::*;
use crate::{assets::MemoryAssets, test_fixtures};
use std::collections::BTreeMap;

const PERIODIC_INDEX: &str = "battlefield/periodic/index.bin";

fn authored_periodic_layout() -> [(u16, u16); 4] {
    let dust_count = DUST_TILES.len() as u16;
    let terrain_count = (TERRAIN_ANIMATION_TILES.len() / 3) as u16;
    // Independent starts for a deliberately invalid bank, with valid file sizes.
    [
        (1440, dust_count),
        (982, terrain_count),
        (1041, terrain_count),
        (1097, terrain_count),
    ]
}

pub(crate) fn authored_atlas_resources() -> BTreeMap<String, Vec<u8>> {
    let mut resources = BTreeMap::new();
    let mut add = |name: &str, bytes: Vec<u8>| {
        assert!(resources
            .insert(format!("battlefield/{name}"), bytes)
            .is_none());
    };
    add(
        "terrain.4bpp",
        test_fixtures::tiles(97, TERRAIN_TILE_COUNT).bytes,
    );
    add(
        "palette.bin",
        test_fixtures::palette()
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    );
    add(
        "building-marker-frames.4bpp",
        BuildingMarkerFrames::synthetic().frames.concat(),
    );
    for id in 1..=MAP_COUNT {
        let side = if matches!(id, 1 | 2 | 10 | 11 | 19 | 20) {
            32
        } else {
            64
        };
        add(
            &format!("maps/{id:02}.bin"),
            (0..side * side)
                .map(|i| (17 + (i / side * 5 + i % side * 7 + id * 3) % 127) as u8)
                .collect(),
        );
    }
    let mut index = Vec::new();
    for slot in 0..COMMON_CHUNKS {
        let start = 951 + slot as u16 * 7;
        index.extend([start, 2].into_iter().flat_map(u16::to_be_bytes));
        add(
            &format!("common/{slot:02}.4bpp"),
            test_fixtures::tiles(start + 73, 2).bytes,
        );
    }
    add("common/index.bin", index);
    for phase in 0..3 {
        for (slot, (start, count)) in authored_periodic_layout().into_iter().enumerate() {
            let graphic = test_fixtures::tiles(start + phase * 67 + 83, usize::from(count));
            add(
                &format!("periodic/{:02}.4bpp", phase * 4 + slot as u16),
                graphic.bytes,
            );
        }
    }
    resources
}

pub(crate) fn malformed_battlefield_tables() -> [(&'static str, Vec<u8>, &'static str); 3] {
    let metatiles = |first| {
        std::iter::once(first)
            .chain((1..METATILE_COUNT * 16).map(|i| (41 + i * 23) as u16 % 877))
            .flat_map(u16::to_be_bytes)
            .collect()
    };
    let mut classes: Vec<_> = (0..METATILE_COUNT)
        .map(|i| (1 + i * 11) as u8 % 15)
        .collect();
    classes[63] = 31;
    [
        ("battlefield/metatiles.bin", metatiles(137), ""),
        (
            "battlefield/metatiles.bin",
            metatiles(1459),
            "metatile refers outside terrain atlas",
        ),
        ("battlefield/classes.bin", classes, "invalid terrain class"),
    ]
}

pub(crate) fn bad_atlas_resources(
    resources: &BTreeMap<String, Vec<u8>>,
) -> Vec<(&'static str, Vec<u8>, &'static str)> {
    let common = "battlefield/common/index.bin";
    let palette = "battlefield/palette.bin";
    let mut overlap = resources[common].clone();
    overlap[..2].copy_from_slice(&37u16.to_be_bytes());
    let mut out_of_range = resources[common].clone();
    out_of_range[..2].copy_from_slice(&2047u16.to_be_bytes());
    let mut invalid_color = resources[palette].clone();
    invalid_color[7] |= 1;
    vec![
        (common, overlap, "overlapping static tile chunks"),
        (
            PERIODIC_INDEX,
            incompatible_periodic_index(),
            "invalid periodic tile layout",
        ),
        (common, out_of_range, "invalid tile range"),
        (palette, invalid_color, "invalid battlefield palette word"),
    ]
}

fn incompatible_periodic_index() -> Vec<u8> {
    std::iter::repeat_n(authored_periodic_layout(), 3)
        .flatten()
        .flat_map(|(start, count)| [start, count])
        .flat_map(u16::to_be_bytes)
        .collect()
}

fn store(resources: BTreeMap<String, Vec<u8>>) -> MemoryAssets {
    let mut store = MemoryAssets::default();
    for (name, bytes) in resources {
        store.insert(name, bytes).unwrap();
    }
    store
}

#[test]
#[ignore = "requires the locally extracted periodic tile index whose valid byte layout is fixed"]
fn generated_atlas_selects_the_two_animation_banks_independently() {
    let extracted = FileAssets(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")));
    let index = extracted.resource(PERIODIC_INDEX).unwrap();
    let mut files = authored_atlas_resources();
    files.insert(PERIODIC_INDEX.into(), index);
    let source = store(files.clone());
    let atlas = Atlas::load(&source).unwrap();
    assert_eq!(atlas.terrain.count(), TERRAIN_TILE_COUNT);
    assert_eq!(atlas.common.len(), COMMON_CHUNKS);
    for (id, phases, path) in [
        (1785, [Some(2), Some(0)], "battlefield/periodic/08.4bpp"),
        (1206, [Some(2), Some(0)], "battlefield/periodic/01.4bpp"),
        (951, [Some(2), Some(0)], "battlefield/common/00.4bpp"),
    ] {
        assert_eq!(
            atlas.animated_tile(id, phases).unwrap().as_slice(),
            &files[path][..TILE_BYTES]
        );
    }
    assert!(atlas.tile(1785, Some(3)).is_none());
    let marker = BuildingMarkerFrames::FIRST;
    assert_eq!(
        atlas.building_markers.tile(0, marker).unwrap().as_slice(),
        &files["battlefield/building-marker-frames.4bpp"][..TILE_BYTES]
    );
    assert!(atlas.building_markers.tile(0, marker + 4).is_none());
    let (path, bytes, expected) = bad_atlas_resources(&files)
        .into_iter()
        .find(|(path, _, _)| *path == "battlefield/palette.bin")
        .unwrap();
    files.insert(path.into(), bytes);
    let error = Atlas::load(&store(files)).unwrap_err().to_string();
    assert!(error.contains(expected));
}

#[test]
fn generated_map_templates_load_both_map_sizes() {
    let files = authored_atlas_resources();
    let source = store(files.clone());
    for (id, side) in [(1, 32), (3, 64)] {
        let map = MapTemplate::load(&source, id).unwrap();
        assert_eq!(map.side, side);
        assert_eq!(map.cells.len(), side * side);
        assert_eq!(map.cells, files[&format!("battlefield/maps/{id:02}.bin")]);
    }
}

#[test]
fn generated_atlas_rejects_overlapping_or_incompatible_tile_banks() {
    let files = authored_atlas_resources();
    for (name, bytes, expected) in bad_atlas_resources(&files) {
        if name == "battlefield/palette.bin" {
            continue;
        }
        let mut malformed = files.clone();
        malformed.insert(PERIODIC_INDEX.into(), incompatible_periodic_index());
        malformed.insert(name.into(), bytes);
        let error = Atlas::load(&store(malformed)).unwrap_err().to_string();
        assert!(error.contains(expected), "{name}: {error}");
    }
}

#[test]
#[ignore = "requires the local periodic index, whose valid byte layout is fixed"]
fn battlefield_loading_rejects_an_out_of_range_metatile_or_terrain_class() {
    let extracted = FileAssets(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")));
    let mut files = authored_atlas_resources();
    files.insert(
        PERIODIC_INDEX.into(),
        extracted.resource(PERIODIC_INDEX).unwrap(),
    );
    let [valid_metatiles, invalid_metatiles, invalid_classes] = malformed_battlefield_tables();
    for (path, bytes, message) in [invalid_metatiles, invalid_classes] {
        let mut pack = files.clone();
        pack.insert(valid_metatiles.0.into(), valid_metatiles.1.clone());
        pack.insert(path.into(), bytes);
        let error = BattlefieldAssets::load_from(&store(pack))
            .unwrap_err()
            .to_string();
        assert!(error.contains(message), "{path}: {error}");
    }
}

#[test]
fn battlefield_filesystem_loader_reports_the_first_map_when_the_root_is_invalid() {
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"));
    let error = BattlefieldAssets::load(root).unwrap_err().to_string();
    assert!(error.contains("battlefield/maps/01.bin"), "{error}");
}

#[test]
fn an_unused_periodic_phase_falls_back_to_terrain_and_marker_animation_is_optional() {
    let battlefield = test_fixtures::battlefield();
    let atlas = &battlefield.atlas;
    assert_eq!(atlas.tile(271, Some(2)), atlas.terrain.tile(271));
    let marker = BuildingMarkerFrames::FIRST;
    assert_eq!(
        atlas.map_tile(marker, [Some(2), None], None),
        atlas.terrain.tile(marker)
    );
    assert_eq!(
        atlas.map_tile(marker, [Some(2), None], Some(1)),
        atlas.building_markers.tile(1, marker),
    );
    assert!(battlefield.cell_patterns(105, 127).is_some());
    assert!(battlefield.cell_patterns(105, 128).is_none());
}
