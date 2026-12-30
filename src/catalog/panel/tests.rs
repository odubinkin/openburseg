use super::*;
use crate::assets::MemoryAssets;

#[test]
fn local_tile_renderer_flips_and_expands_channels() {
    let mut bytes = b"D2CARD1\n".to_vec();
    bytes.extend_from_slice(&[0, 32, 0, 32]);
    for color in [0u16, 0x000e, 0x00e0, 0x0e00].into_iter().chain([0; 12]) {
        bytes.extend_from_slice(&color.to_be_bytes());
    }
    for i in 0..84 {
        let entry: u16 = match i {
            1 => 0x0800,
            2 => 0x1000,
            3 => 0x1800,
            _ => 0,
        };
        bytes.extend_from_slice(&entry.to_be_bytes());
    }
    let mut tile = [0; 32];
    tile[0] = 0x12;
    tile[28] = 0x30;
    bytes.extend_from_slice(&tile);
    let image = CardArt::decode(&bytes).unwrap().render_rgb();
    assert_eq!(&image[..6], &[255, 0, 0, 0, 255, 0]);
    assert_eq!(&image[15 * 3..16 * 3], &[255, 0, 0]);
    assert_eq!(&image[16 * 3..17 * 3], &[0, 0, 255]);
    assert_eq!(&image[31 * 3..32 * 3], &[0, 0, 255]);
    bytes[45] = 1; // one tile exists; local ID 1 is invalid.
    assert!(CardArt::decode(&bytes).is_err());
    bytes[45] = 0;
    assert!(CardArt::decode(&bytes[..bytes.len() - 1]).is_err());
    bytes[12] = 0x10;
    assert!(CardArt::decode(&bytes).is_err());
}

#[test]
fn partial_card_upload_leaves_unpublished_pixels_from_the_previous_card() {
    let start = CardArt::SHARED_TAIL_START;
    let end = start + CardArt::SHARED_TAIL_BYTES;
    let mut card = CardArt {
        declared_upload_bytes: (start + 6) as u16,
        palette: crate::test_fixtures::palette()[..16].try_into().unwrap(),
        map: [0; CARD_COLUMNS * CARD_ROWS],
        tiles: crate::test_fixtures::tiles(137, end / 32).bytes,
    };
    let mut retained = [0xc7; CardArt::SHARED_TAIL_BYTES];
    card.retain_shared_pixels(&mut retained);
    assert_eq!(&retained[..6], &card.tiles[start..start + 6]);
    assert_eq!(&retained[6..], &[0xc7; 14]);
    assert!(matches!(card.modal_tiles(&retained), Cow::Borrowed(_)));

    card.declared_upload_bytes = start as u16;
    let published = card.modal_tiles(&retained);
    assert_eq!(&published[..start], &card.tiles[..start]);
    assert_eq!(&published[start..], &retained);
    assert_ne!(&published[start..], &card.tiles[start..]);
}

#[test]
fn production_panel_rejects_stale_projections_and_missing_icons() {
    use crate::{
        mission::{Cell, House},
        presentation::live::{
            modal_piece_trace, production_panel_frame_observed, projection::SpriteTimeline,
            ModalProjection,
        },
        test_fixtures,
        world::{control::product::ProductModal, World},
    };

    let mut assets = test_fixtures::mission_return_assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let power = world.map.at(Cell { x: 30, y: 27 }).building.unwrap();
    let mut demolished = world.clone();
    demolished.demolish_building(&assets, power).unwrap();
    assert!(assets
        .live
        .product_grid(&assets, &demolished, power)
        .is_empty());
    let mut projection =
        ModalProjection::new(&assets, &world, yard, &SpriteTimeline::default()).unwrap();
    let stale = production_panel_frame_observed(
        &assets,
        &world,
        power,
        0,
        300,
        None,
        None,
        Some((&mut projection, 0)),
    );
    assert!(stale
        .unwrap_err()
        .to_string()
        .contains("stale modal projection"));

    let grid = assets.live.product_grid(&assets, &world, yard);
    let detail = world.product_detail(&assets, yard, grid[0]).unwrap();
    assets.production.building_cards[usize::from(detail.picture)] = None;
    assert!(production_panel_frame_observed(
        &assets,
        &world,
        yard,
        0,
        300,
        None,
        None,
        Some((&mut projection, 0)),
    )
    .is_ok());

    assets.production.building_icons[(grid[0] + 5) as usize] = None;
    let modal = ProductModal::new(0, 0, assets.live.modal_positions(false)[0]);
    let missing = modal_piece_trace(&assets, &world, yard, 0, 300, &modal, &mut projection, 0);
    assert!(missing
        .unwrap_err()
        .to_string()
        .contains("missing modal icon"));
}

#[test]
fn malformed_panel_descriptors_report_the_field_that_failed() {
    for (row, reason) in [
        ("", "missing index row"),
        ("bad-name 0 -", "index row name"),
        ("cards typo -", "resource ID"),
        ("cards 2 -", "resource ID range"),
        ("cards 0", "slot count"),
    ] {
        let err = slots(&mut row.lines(), "cards", 2, 2).unwrap_err();
        assert!(err.to_string().ends_with(reason), "{err}");
    }
    for ids in [[None, None], [Some(0), Some(2)]] {
        let err = count_ids(&[&ids]).unwrap_err();
        assert!(err.to_string().ends_with("noncontiguous resource IDs"));
    }
    let ids = slots(&mut "cards 0 -".lines(), "cards", 2, 2).unwrap();
    assert_eq!(ids, [Some(0), None]);
    assert_eq!(count_ids(&[&ids, &[Some(1), Some(0)]]).unwrap(), 2);

    for (value, reason) in [
        ("", "product metadata header"),
        ("id\tword_32", "product metadata column"),
        (
            "id\tword_32\tword_58\tword_60\nwrong\t771\t52\t5",
            "product metadata value",
        ),
        (
            "id\tword_32\tword_58\tword_60\n3\t771\t52\t5",
            "product metadata ID order",
        ),
        (
            "id\tword_32\tword_58\tword_60\n0\t771\t52\t7",
            "product power shape",
        ),
        (
            "id\tword_32\tword_58\tword_60\n0\t771\t52\t5",
            "product metadata count",
        ),
    ] {
        let mut files = MemoryAssets::default();
        files
            .insert(
                "gameplay/building-attributes.tsv".into(),
                value.as_bytes().to_vec(),
            )
            .unwrap();
        let err = metadata(&files, Family::Building).unwrap_err();
        assert!(err.to_string().ends_with(reason), "{err}");
    }
}

#[test]
fn panel_background_enforces_tiles_map_font_and_palette_lengths() {
    for (tile_count, map_len, font_len, reason) in [
        (479, 3584, 4096, "background tiles"),
        (480, 3582, 4096, "window or font length"),
        (480, 3584, 4095, "window or font length"),
        (480, 3584, 4096, "palette length"),
    ] {
        let mut files = MemoryAssets::default();
        for (name, bytes) in authored_background_parts(tile_count, map_len, font_len) {
            files
                .insert(format!("ui/panels/product/{name}"), bytes)
                .unwrap();
        }
        let err = Background::load(&files, false).unwrap_err();
        assert!(err.to_string().ends_with(reason), "{err}");
    }
}
