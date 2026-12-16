//! Validation against independently authored gameplay tables.

use super::*;
use std::{collections::BTreeMap, fmt::Write};

fn number_rows(columns: &str, count: usize, mut row: impl FnMut(usize) -> String) -> Vec<u8> {
    let mut data = format!("id\t{columns}\n");
    for index in 0..count {
        writeln!(data, "{index}\t{}", row(index)).unwrap();
    }
    data.into_bytes()
}

pub(crate) fn authored_rules() -> BTreeMap<&'static str, Vec<u8>> {
    let mut groups = String::from("group\tmetatiles\n");
    for index in 0..25 {
        let start = 57 + 2 * index;
        let count = if index == 7 { 16 } else { 3 };
        let tiles = (start..start + count)
            .map(|tile| tile.to_string())
            .collect::<Vec<_>>();
        writeln!(groups, "{index}\t{}", tiles.join(",")).unwrap();
    }

    let mut relations = String::from("selected\towner\tother\trelated\n");
    for index in 0..216 {
        let [selected, owner, other] = [index / 36, (index / 6) % 6, index % 6];
        let related = u8::from(selected == other || owner == other);
        writeln!(relations, "{selected}\t{owner}\t{other}\t{related}").unwrap();
    }

    let mut waves = String::from("shape\twave\tordinal\toffset\n");
    for shape in 0..7 {
        for (wave, offset) in [shape - 71, shape + 58].into_iter().enumerate() {
            writeln!(waves, "{shape}\t{wave}\t0\t{offset}").unwrap();
        }
    }

    let mut missiles = String::from("index\tdx\tdy\n");
    for index in 0..17 {
        writeln!(missiles, "{index}\t{}\t{}", 57 * index, -31 * index).unwrap();
    }

    BTreeMap::from([
        ("field-marker-types.bin", (0..FIELD_COUNT).map(|i| (i % 3 == 0) as u8).collect()),
        ("field-list-types.bin", (0..FIELD_COUNT).map(|i| (i % 5 == 0) as u8).collect()),
        (
            "field-attributes.tsv",
            number_rows(
                "word_18\tword_58\tword_66\tword_64\tword_40\tword_74\tword_46\tword_48\tword_14\tword_76",
                FIELD_COUNT,
                |i| format!("9\t{}\t197\t47\t3\t4\t23\t41\t17\t2", i + 5),
            ),
        ),
        (
            "building-attributes.tsv",
            number_rows(
                "word_18\tword_56\tword_62\tword_52\tword_54\tword_46\tword_48\tword_14\tword_96\tword_98\tword_100",
                BUILDING_COUNT,
                |i| format!("4\t{}\t5\t9\t7\t29\t47\t19\t3\t5\t7", 81 + i),
            ),
        ),
        (
            "terrain-rules.tsv",
            number_rows(
                "speed_0\tspeed_1\tspeed_2\tspeed_3\tspeed_4\tspeed_5\tword_10\tword_14\tword_12\tword_16",
                15,
                |i| format!("{}\t95\t106\t57\t74\t219\t1\t0\t1\t0", i + 41),
            ),
        ),
        ("construction/wall-mask-table.bin", (0..=255).map(|b: u8| b.wrapping_mul(19)).collect()),
        ("construction/wall-mask-remap.bin", (91..165).collect()),
        ("terrain-groups.tsv", groups.into_bytes()),
        ("house-relations.tsv", relations.into_bytes()),
        (
            "houses.tsv",
            number_rows("word_08\tword_06\tword_10\tword_14\tword_16\tword_20", 6, |i| {
                format!("103\t95\t{}\t53\t79\t{}", 17 + i, (i + 2) % 3 + 1)
            }),
        ),
        ("effects/scatter-offsets.bin", (-40i16..-32).flat_map(i16::to_be_bytes).collect()),
        (
            "effects/missile-impact-offsets.tsv",
            missiles.into_bytes(),
        ),
        ("effects/terrain-impact-gates.tsv", number_rows("allowed", 15, |i| (i % 2).to_string())),
        ("construction/placement-weights.bin", vec![37, 43, 89, 113]),
        ("construction/placement-neighbors.bin", (91..139).collect()),
        ("construction/demolition-wave-offsets.tsv", waves.into_bytes()),
        ("construction/building-tiles.bin", (145u16..152).flat_map(u16::to_be_bytes).collect()),
        ("effects/fremen-types.bin", [5u16, 5, 5, 3].into_iter().flat_map(u16::to_be_bytes).collect()),
        ("effects/fremen-counts.bin", (0..16).map(|i| (3 * i + 1) % 5).collect()),
        (
            "construction/animation-tiles.bin",
            (0..48u16).map(|i| 79 + i * 5 % 127).flat_map(u16::to_be_bytes).collect(),
        ),
        ("construction/marker-offsets.bin", [128i16, 0, 128, 128, 0, 64, 128].into_iter().flat_map(i16::to_be_bytes).collect()),
        ("construction/marker-tile-words.tsv", number_rows("tile0\ttile1\ttile2\ttile3", 6, |i| format!("{}\t190\t191\t192", 173 + i))),
    ])
}

struct Fixture(BTreeMap<&'static str, Vec<u8>>);

impl AssetSource for Fixture {
    fn resource(&self, path: &str) -> Result<Vec<u8>> {
        let path = path.strip_prefix("gameplay/").unwrap();
        self.0.get(path).cloned().ok_or_else(|| invalid(path))
    }
}

fn malformed_rule_headers_and_fog() -> Vec<(&'static str, Vec<u8>, &'static str)> {
    let groups = authored_rules().remove("terrain-groups.tsv").unwrap();
    let raw = String::from_utf8(groups).unwrap();
    vec![
        (
            "terrain-groups.tsv",
            raw.replacen("7\t71,72,", "7\t71,71,", 1).into_bytes(),
            "fog variants",
        ),
        (
            "house-relations.tsv",
            b"selected\tother\towner\trelated\n".to_vec(),
            "relation header",
        ),
        (
            "effects/missile-impact-offsets.tsv",
            b"index\trow\tcolumn\n".to_vec(),
            "missile offsets header",
        ),
        (
            "construction/demolition-wave-offsets.tsv",
            b"footprint\twave\tordinal\toffset\n".to_vec(),
            "demolition header",
        ),
        (
            "construction/marker-tile-words.tsv",
            Vec::new(),
            "missing header",
        ),
    ]
}

pub(crate) fn audited_rules() -> impl Iterator<Item = (&'static str, Vec<u8>)> {
    authored_rules().into_iter().chain(
        malformed_rule_headers_and_fog()
            .into_iter()
            .map(|(name, bytes, _)| (name, bytes)),
    )
}

#[test]
fn malformed_rule_headers_and_fog_fail_before_consuming_dependent_tables() {
    let mut fixture = Fixture(authored_rules());
    for (path, bytes, expected) in malformed_rule_headers_and_fog() {
        let original = fixture.0.insert(path, bytes).unwrap();
        let error = WorldRules::load(&fixture).unwrap_err();
        fixture.0.insert(path, original);
        assert_eq!(error.to_string(), format!("world rules: {expected}"));
    }
}

#[test]
fn authored_gameplay_rules_decode_packed_values_and_signed_offsets() {
    let rules = WorldRules::load(&Fixture(authored_rules())).unwrap();
    assert!(rules.field_sprite_markers[3]);
    assert_eq!(rules.fields[3].width, 8);
    assert_eq!(rules.fields[4].target_weight, 64);
    assert_eq!(rules.buildings[8].allowed_cargo, 9 * 65536 + 7);
    assert_eq!(rules.terrain[8].speed[0], 49);
    assert_eq!(rules.wall_variants[95], 4);
    assert_eq!(rules.fog[0], 71);
    assert_eq!(rules.turret_bases, [105, 107]);
    assert_eq!(rules.scatter_offsets[3].x, -33);
    assert_eq!(rules.scatter_offsets[3].y, -34);
    assert_eq!(rules.missile_offsets[7].y, -217);
    assert!(!rules.terrain_impact_allowed[6]);
    assert!(rules.terrain_impact_allowed[7]);
    assert_eq!(rules.demolition_waves[6], [vec![-65], vec![64]]);
    assert_eq!(rules.foundation_decay[5], 23);
    assert_eq!(rules.building_marker_tiles[3][0], TileRef(176));
}

#[test]
fn invalid_gameplay_rule_sections_fail_at_their_own_boundary() {
    let mut fixture = Fixture(authored_rules());
    for (path, bytes, expected) in [
        (
            "field-marker-types.bin",
            &b""[..],
            "field sprite marker types",
        ),
        ("field-list-types.bin", &b""[..], "field list types"),
        ("field-attributes.tsv", &b""[..], "missing header"),
        (
            "field-attributes.tsv",
            &b"id\tbogus\n"[..],
            "missing metadata column",
        ),
        (
            "terrain-groups.tsv",
            &b"bad header\n"[..],
            "terrain groups header",
        ),
        (
            "terrain-groups.tsv",
            &b"group\tmetatiles\n1\t71\n"[..],
            "terrain group ID",
        ),
        (
            "terrain-groups.tsv",
            &b"group\tmetatiles\n0\t460\n"[..],
            "terrain group tile",
        ),
        (
            "terrain-groups.tsv",
            &b"group\tmetatiles\n"[..],
            "terrain group absent",
        ),
        (
            "house-relations.tsv",
            &b"selected\towner\tother\trelated\n0\t1\t0\t0\n"[..],
            "relation order",
        ),
        (
            "house-relations.tsv",
            &b"selected\towner\tother\trelated\n"[..],
            "relation count",
        ),
        (
            "effects/missile-impact-offsets.tsv",
            &b"index\tdx\tdy\n1\t9\t-8\n"[..],
            "missile offset row",
        ),
        (
            "effects/missile-impact-offsets.tsv",
            &b"index\tdx\tdy\n"[..],
            "missile offsets count",
        ),
        (
            "effects/terrain-impact-gates.tsv",
            &b"id\tallowed\n0\t2\n"[..],
            "impact gate",
        ),
        (
            "construction/demolition-wave-offsets.tsv",
            &b"shape\twave\tordinal\toffset\n0\t0\n"[..],
            "demolition row",
        ),
        (
            "construction/demolition-wave-offsets.tsv",
            &b"shape\twave\tordinal\toffset\n0\t0\t1\t41\n"[..],
            "demolition ordinal",
        ),
        (
            "construction/demolition-wave-offsets.tsv",
            &b"shape\twave\tordinal\toffset\n"[..],
            "demolition length",
        ),
        ("effects/fremen-counts.bin", &[7; 16][..], "Fremen table"),
        (
            "construction/marker-offsets.bin",
            &[0x03; 14][..],
            "building marker offset",
        ),
    ] {
        let original = fixture.0.insert(path, bytes.to_vec()).unwrap();
        let result = WorldRules::load(&fixture);
        fixture.0.insert(path, original);
        assert_eq!(
            result.unwrap_err().to_string(),
            format!("world rules: {expected}")
        );
    }
}

#[test]
fn gameplay_rules_reject_invalid_rows_and_geometry_after_accepting_their_headers() {
    let mut fixture = Fixture(authored_rules());
    for (path, column, value, expected) in [
        ("field-attributes.tsv", 0, "12", "metadata row"),
        ("field-attributes.tsv", 1, "65", "field geometry"),
        ("building-attributes.tsv", 3, "64", "building geometry"),
        ("terrain-rules.tsv", 1, "256", "terrain speed"),
        ("house-relations.tsv", 3, "2", "relation order"),
        ("houses.tsv", 6, "93", "palace weapon"),
        ("effects/missile-impact-offsets.tsv", 2, "bad", "missile y"),
        (
            "construction/demolition-wave-offsets.tsv",
            0,
            "7",
            "demolition index",
        ),
    ] {
        let original = fixture.0.get(path).unwrap();
        let raw = std::str::from_utf8(original).unwrap();
        let mut lines = raw.lines();
        let header = lines.next().unwrap();
        let mut cells: Vec<_> = lines.next().unwrap().split('\t').collect();
        cells[column] = value;
        let replacement = format!(
            "{header}\n{}\n{}\n",
            cells.join("\t"),
            lines.collect::<Vec<_>>().join("\n"),
        );
        let original = fixture.0.insert(path, replacement.into_bytes()).unwrap();
        let error = WorldRules::load(&fixture).unwrap_err();
        fixture.0.insert(path, original);
        assert_eq!(error.to_string(), format!("world rules: {expected}"));
    }
}

#[test]
fn gameplay_rule_tables_check_lengths_before_decoding_binary_records() {
    let mut fixture = Fixture(authored_rules());
    for (path, len, expected) in [
        ("construction/wall-mask-remap.bin", 73, "wall remap size"),
        ("effects/scatter-offsets.bin", 15, "scatter offsets length"),
        ("construction/building-tiles.bin", 15, "rubble selectors"),
        (
            "construction/animation-tiles.bin",
            94,
            "building animation table length",
        ),
    ] {
        let original = fixture.0.insert(path, vec![0x81; len]).unwrap();
        let error = WorldRules::load(&fixture).unwrap_err();
        fixture.0.insert(path, original);
        assert_eq!(error.to_string(), format!("world rules: {expected}"));
    }
    let out_of_range = (403u16..451).flat_map(u16::to_be_bytes).collect();
    fixture
        .0
        .insert("construction/animation-tiles.bin", out_of_range);
    assert_eq!(
        WorldRules::load(&fixture).unwrap_err().to_string(),
        "world rules: building animation tile"
    );
}
