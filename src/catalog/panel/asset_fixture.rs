//! Independently authored resources for the production panel loader.

use super::*;
use crate::{
    catalog::{BUILDING_COUNT, FIELD_COUNT},
    test_fixtures,
};
use std::{collections::BTreeMap, fmt::Write};

const INDEX: &str = "ui/panels/index.txt";
const CARD: &str = "ui/panels/cards/00.bin";
const ICON: &str = "ui/panels/icons/00.4bpp";

fn panel_index(header: &str, change: Option<(&str, usize, &str)>, trailing: bool) -> Vec<u8> {
    let mut index = header.to_string();
    for (row, count) in [
        ("field-cards", 33),
        ("building-cards", 19),
        ("field-icons", 33),
        ("building-icons", 25),
        ("starport-icons", 33),
        ("field-labels", 3),
        ("building-labels", 3),
    ] {
        write!(index, "\n{row}").unwrap();
        for slot in 0..count {
            let id = match row {
                "field-cards" if slot == 6 || (18..=27).contains(&slot) => "-",
                "field-icons" if matches!(slot - 5, 22 | 23 | 24 | 26) => "-",
                "starport-icons" if matches!(slot, 22 | 23 | 24 | 26) => "-",
                "field-labels" | "building-labels" => "1",
                _ => "0",
            };
            let id = change
                .filter(|&(name, column, _)| name == row && column == slot as usize)
                .map_or(id, |(_, _, replacement)| replacement);
            write!(index, " {id}").unwrap();
        }
    }
    if trailing {
        index.push_str("\npractice-tail row");
    }
    index.push('\n');
    index.into_bytes()
}

pub(crate) fn panel_resources() -> BTreeMap<String, Vec<u8>> {
    let words = |values: &[u16]| values.iter().flat_map(|word| word.to_be_bytes()).collect();
    let mut card = b"D2CARD1\n".to_vec();
    card.extend(words(&[32, 32]));
    card.extend(words(&test_fixtures::palette()[..16]));
    card.extend(words(&[0x0800; CARD_COLUMNS * CARD_ROWS]));
    card.extend(test_fixtures::tiles(243, 1).bytes);
    let mut files = BTreeMap::from([
        (INDEX.into(), panel_index("DUNE2-PANELS 1", None, false)),
        (CARD.into(), card),
        (ICON.into(), test_fixtures::tiles(251, 12).bytes),
        (
            "ui/panels/icons/01.4bpp".into(),
            test_fixtures::tiles(259, 4).bytes,
        ),
    ]);
    let sample = ProductionAssets::synthetic();
    for (name, background) in [("product", sample.product), ("starport", sample.starport)] {
        for (file, bytes) in [
            ("tiles.4bpp", background.tiles),
            ("window.bin", words(&background.window_map)),
            ("font.4bpp", background.font),
            ("palette.bin", words(&background.palette)),
        ] {
            files.insert(format!("ui/panels/{name}/{file}"), bytes);
        }
    }
    for (family, power_column, count) in [
        ("field", "word_84", FIELD_COUNT),
        ("building", "word_58", BUILDING_COUNT),
    ] {
        let mut rows = format!("id\tword_32\t{power_column}\tword_60\n");
        for id in 0..count {
            writeln!(
                rows,
                "{id}\t{}\t{}\t{}",
                (id + 2) * 256,
                id * 13 + 71,
                (id + 3) % 7
            )
            .unwrap();
        }
        files.insert(
            format!("gameplay/{family}-attributes.tsv"),
            rows.into_bytes(),
        );
    }
    files
}

pub(crate) fn malformed_panel_resources() -> Vec<(&'static str, Vec<u8>, &'static str)> {
    vec![
        (
            INDEX,
            panel_index("Practice index 9", None, false),
            "index version",
        ),
        (
            INDEX,
            panel_index("DUNE2-PANELS 1", None, true),
            "extra index rows",
        ),
        (
            INDEX,
            panel_index("DUNE2-PANELS 1", Some(("field-cards", 6, "0")), false),
            "field card presence",
        ),
        (
            INDEX,
            panel_index("DUNE2-PANELS 1", Some(("field-icons", 0, "-")), false),
            "field/Starport icon presence",
        ),
        (
            INDEX,
            panel_index("DUNE2-PANELS 1", Some(("building-labels", 1, "-")), false),
            "required building/label slot",
        ),
        (
            CARD,
            b"Practice card with a missing header.".to_vec(),
            "card header",
        ),
        (ICON, test_fixtures::tiles(253, 11).bytes, "icon size"),
    ]
}

#[test]
fn generated_panel_index_maps_cards_and_icons_and_rejects_invalid_resources() {
    use crate::{assets::MemoryAssets, test_fixtures::ReplacedResource};

    let mut files = MemoryAssets::default();
    for (name, bytes) in panel_resources() {
        files.insert(name, bytes).unwrap();
    }
    let panel = ProductionAssets::load_from(&files).unwrap();
    assert_eq!((panel.card_count(), panel.icon_count()), (1, 2));
    assert!(panel.card(Family::Field, 6).is_none());
    let card = panel.card(Family::Field, 9).unwrap();
    assert_eq!(card.tiles(), test_fixtures::tiles(243, 1).bytes);
    assert_eq!(
        panel.icon(Panel::Field, -5).unwrap(),
        test_fixtures::tiles(251, 12).bytes
    );
    assert_eq!(
        panel.label_icon(Family::Building, 1).unwrap(),
        test_fixtures::tiles(259, 4).bytes
    );
    assert_eq!(panel.metadata(Family::Building, 4).unwrap().power, -123);
    assert_eq!(panel.starport.tiles.len(), 16384);

    for (path, bytes, message) in malformed_panel_resources() {
        let error = ProductionAssets::load_from(&ReplacedResource {
            base: &files,
            path,
            bytes: &bytes,
        })
        .unwrap_err();
        assert!(error.to_string().ends_with(message), "{error}");
    }

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let error = ProductionAssets::load(&file).unwrap_err();
    assert!(error.to_string().contains(INDEX));
}
