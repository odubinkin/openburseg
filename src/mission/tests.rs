use super::*;
use crate::assets::{AssetSource, FileAssets, MemoryAssets};
use std::{cell::RefCell, path::Path};

#[test]
fn scaled_health_matches_repeated_halving_at_every_boundary() {
    // provenance: Integer edge cases around powers of two, with 999 as an odd divisor.
    for maximum in [
        0, 1, 2, 3, 127, 128, 255, 256, 257, 511, 512, 513, 999, 32767, 32768, 65534, 65535,
    ] {
        for health in 0..=u16::MAX {
            assert_eq!(
                HealthRatio::scaled_fraction(maximum, health),
                repeated_fraction(maximum, health),
                "{maximum}, {health}"
            );
        }
    }
    assert_eq!(HealthRatio::scaled_fraction(257, 256), 254);
}

fn repeated_fraction(divisor: u16, value: u16) -> u16 {
    let mut divisor = u32::from(divisor);
    let mut value = u32::from(value) * 256;
    while value > u32::from(u16::MAX) {
        value = (value + 1) / 2;
        divisor = (divisor + 1) / 2;
    }
    value
        .checked_div(divisor)
        .map_or(u16::MAX, |quotient| quotient as u16)
}

fn record(key: u16, values: &[u16]) -> ScenarioRecord {
    ScenarioRecord {
        key,
        values: values.to_vec(),
    }
}

const TEST_TAGS: TeamTags = TeamTags {
    actions: *b"JQLPV",
    movements: *b"MZRAAB",
};

#[test]
fn team_tags_require_complete_uppercase_lists_and_preserve_duplicates() {
    let source = |actions: &[u8], movements: &[u8]| {
        let mut pack = MemoryAssets::default();
        pack.insert("gameplay/team-actions.bin".into(), actions.to_vec())
            .unwrap();
        pack.insert("gameplay/team-movements.bin".into(), movements.to_vec())
            .unwrap();
        pack
    };
    let TeamTags { actions, movements } = TEST_TAGS;
    assert_eq!(
        TeamTags::load(&source(&actions, &movements)).unwrap(),
        TEST_TAGS
    );
    assert!(TeamTags::load(&source(&actions[..4], &movements)).is_err());
    assert!(TeamTags::load(&source(&actions, &movements[..5])).is_err());
    assert!(TeamTags::load(&source(&actions, b"MZR!AB")).is_err());
    let error = TeamTags::load(&MemoryAssets::default())
        .unwrap_err()
        .to_string();
    assert!(error.contains("team-actions.bin") && error.contains("openburseg-extractor"));
}

fn sample() -> Scenario {
    Scenario {
        strings: [
            b"LOSS\0padding".to_vec(),
            b"WIN\0".to_vec(),
            b"INTRO\0".to_vec(),
        ],
        scalars: [0, 1, 65, 65, 4, 6],
        records: vec![
            record(0x0142, &[2, 1, 64]),
            record(0x0153, &[11]),
            record(0x0351, &[1379]),
            record(0x0343, &[427]),
            record(0x0342, &[b'H' as u16]),
            record(0x034d, &[17]),
            record(0x060d, &[5]),
            record(0x0701, &[1, b'V' as u16, b'A' as u16, 2, 7]),
            record(0x0801, &[1, 13, 128, 65, 224, 3]),
            record(0x0947, &[66, 1, 0]),
            record(0x0949, &[1, 1, 8, 128, 67]),
            record(0x0a01, &[1, 7, 6, 0x082b]),
        ],
    }
}

#[test]
fn semantic_record_decoding_preserves_source_order_and_rules() {
    let s = MissionDefinition::decode(House::Atreides, 1, &sample(), &TEST_TAGS).unwrap();
    assert_eq!(s.legacy_labels, ["LOSS", "WIN", "INTRO"]);
    assert_eq!(s.initial_cells, [Cell { x: 17, y: 17 }; 2]);
    assert_eq!(s.map_id, 11);
    assert_eq!(s.region, Region::Centered);
    assert_eq!(
        s.conditions,
        MissionConditions {
            victory_flags: 4,
            ending_flags: 6
        }
    );
    assert_eq!(
        s.setup,
        vec![
            Setup::GroundPatch(vec![Cell { x: 17, y: 16 }, Cell { x: 16, y: 17 }]),
            Setup::Map(11),
            Setup::House(HouseSetup {
                house: House::Atreides,
                human: true,
                initial_credits: 427,
                credit_goal: 1379,
                unit_limit: 17
            }),
            Setup::StarportStock {
                kind: FieldKind(13),
                quantity: Some(5)
            },
            Setup::Team(TeamSpawn {
                owner: House::Atreides,
                script_entry: 4,
                movement_class: 3,
                min_members: 2,
                max_members: 7
            }),
            Setup::Unit(UnitSpawn {
                owner: House::Atreides,
                kind: FieldKind(13),
                health: HealthRatio(128),
                cell: Cell { x: 17, y: 17 },
                heading: Heading(224),
                order: Order::AreaGuard
            }),
            Setup::Structure(StructureSpawn {
                owner: House::Atreides,
                kind: BuildingKind(0),
                cell: Cell { x: 18, y: 17 },
                mode: StructureMode::Direct
            }),
            Setup::Structure(StructureSpawn {
                owner: House::Atreides,
                kind: BuildingKind(8),
                cell: Cell { x: 19, y: 17 },
                mode: StructureMode::FindOrCreate {
                    scenario_id: 1,
                    declared_health: HealthRatio(128)
                }
            }),
            Setup::Reinforcement(Reinforcement {
                slot: 1,
                owner: House::Atreides,
                kind: FieldKind(7),
                location_code: 6,
                delay_passes: 49,
                repeat: true
            }),
        ]
    );
    assert_eq!(HealthRatio(128).initial_health(101), 50);
    assert_eq!(HealthRatio(256).initial_health(101), 101);
    assert_eq!(Heading(224).octant(), 7);
    assert_eq!(Heading(224).turns(), 0.875);
}

#[test]
fn auxiliary_records_preserve_words_outside_the_cell_index_range() {
    let mut scenario = sample();
    scenario.records[0] = record(0x0146, &[2, 4207, 65211]);
    let mission = MissionDefinition::decode(House::Atreides, 1, &scenario, &TEST_TAGS).unwrap();
    assert_eq!(mission.setup[0], Setup::AuxiliaryList(vec![4207, 65211]));
}

#[test]
fn invalid_records_are_not_silently_interpreted() {
    let mut scenario = sample();
    scenario.records[8].values[1] = 27;
    assert!(MissionDefinition::decode(House::Atreides, 1, &scenario, &TEST_TAGS).is_err());
    let mut scenario = sample();
    scenario.records[4].key = 0x0343;
    assert!(MissionDefinition::decode(House::Atreides, 1, &scenario, &TEST_TAGS).is_err());
    assert!(MissionDefinition::decode(House::Harkonnen, 1, &sample(), &TEST_TAGS).is_err());
    let mut scenario = sample();
    scenario.records[7].values[1] = b'X' as u16;
    let mission = MissionDefinition::decode(House::Atreides, 1, &scenario, &TEST_TAGS).unwrap();
    assert!(!mission.setup.iter().any(|v| matches!(v, Setup::Team(_))));
    let mut scenario = sample();
    scenario.records[0].values[0] = 3;
    assert!(MissionDefinition::decode(House::Atreides, 1, &scenario, &TEST_TAGS).is_err());
}

#[test]
fn scenario_errors_identify_the_rejected_header_or_record() {
    let error = owner_group(&[], 6, &[None; 6]).unwrap_err();
    assert!(error.to_string().contains("unknown owner group"));

    let decode = |stage, scenario: &Scenario| {
        MissionDefinition::decode(House::Atreides, stage, scenario, &TEST_TAGS)
            .unwrap_err()
            .to_string()
    };
    assert!(decode(10, &sample()).contains("invalid campaign stage"));

    let mut scenario = sample();
    scenario.scalars[1] = 2;
    assert!(decode(1, &scenario).contains("unknown scenario region"));
    scenario.scalars[1] = 1;
    scenario.scalars[2] = 4096;
    assert!(decode(1, &scenario).contains("invalid scenario cell index"));

    let mut scenario = sample();
    scenario.strings[0] = b"unfinished label".to_vec();
    assert!(decode(1, &scenario).contains("unterminated header label"));
    scenario.strings[0] = b"wrong\x17label\0".to_vec();
    assert!(decode(1, &scenario).contains("invalid header label"));

    for (index, replacement, message) in [
        (0, record(0x0142, &[]), "empty counted list"),
        (0, record(0x0153, &[18]), "invalid or repeated map selector"),
        (
            3,
            record(0x03f1, &[4]),
            "unexpected value for owner subtype",
        ),
        (
            8,
            record(0x0801, &[1, 13, 128, 65, 256, 3]),
            "invalid direction",
        ),
        (9, record(0x0947, &[66, 1, 200]), "invalid building type"),
        (
            11,
            record(0x0a01, &[1, 7, 6, 0x802b]),
            "invalid reinforcement delay",
        ),
        (11, record(0x0b01, &[]), "unsupported scenario record"),
    ] {
        let mut scenario = sample();
        scenario.records[index] = replacement;
        assert!(decode(1, &scenario).contains(message), "{message}");
    }
}

#[test]
fn mission_loading_checks_scenario_presence_and_map_geometry() {
    let mut assets = crate::test_fixtures::assets();
    let name = crate::assets::scenario_name('A', 1).unwrap();
    let mut scenario = assets.scenarios.remove(&name).unwrap();
    let failure = |assets: &GameAssets| {
        MissionDefinition::from_assets(assets, House::Atreides, 1)
            .unwrap_err()
            .to_string()
    };
    assert!(failure(&assets).contains("missing campaign scenario"));
    let mission =
        MissionDefinition::decode(House::Atreides, 1, &scenario, &assets.team_tags).unwrap();
    scenario.scalars[1] = u16::from(mission.region == Region::Full);
    scenario.scalars[2..4].copy_from_slice(&[88, 152]);
    assets.scenarios.insert(name, scenario);
    assert!(failure(&assets).contains("map dimensions differ from scenario region"));
    assets.battlefield.maps.clear();
    assert!(failure(&assets).contains("missing map"));
}

#[test]
fn injected_asset_sources_enforce_named_resource_boundaries() {
    use crate::assets::{read, MAX_ASSET_BYTES};
    let mut source = MemoryAssets::default();
    source.insert("data/example".into(), vec![1, 2]).unwrap();
    assert_eq!(read(&source, "data/example").unwrap().as_ref(), [1, 2]);
    assert!(source.insert("data/example".into(), vec![3]).is_err());
    assert_eq!(read(&source, "data/example").unwrap().as_ref(), [1, 2]);
    for invalid in ["", "../escape", "/absolute", "x//y", "x/./y", "x\\y", "C:x"] {
        assert!(source.insert(invalid.into(), vec![]).is_err());
        assert!(read(&source, invalid).is_err());
    }
    assert!(source
        .insert("oversize".into(), vec![0; MAX_ASSET_BYTES + 1])
        .is_err());
    struct Oversize;
    impl AssetSource for Oversize {
        fn resource(&self, _: &str) -> Result<Vec<u8>> {
            Ok(vec![0; MAX_ASSET_BYTES + 1])
        }
    }
    assert!(read(&Oversize, "data").is_err());
    let error = read(&source, "missing.bin").unwrap_err().to_string();
    assert!(error.contains("missing.bin") && error.contains("openburseg-extractor"));
}

/// Stock extracted assets are deliberately not checked in. Run this test
/// explicitly on a local verified asset pack; it never reads the cartridge.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn stock_assets_memory_parity() {
    struct Capture<'a> {
        files: FileAssets<'a>,
        captured: RefCell<MemoryAssets>,
    }
    impl AssetSource for Capture<'_> {
        fn resource(&self, name: &str) -> Result<Vec<u8>> {
            if let Ok(bytes) = self.captured.borrow().resource(name) {
                return Ok(bytes);
            }
            let bytes = self.files.resource(name)?;
            self.captured
                .borrow_mut()
                .insert(name.to_owned(), bytes.clone())?;
            Ok(bytes)
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let capture = Capture {
        files: FileAssets(&root),
        captured: RefCell::new(MemoryAssets::default()),
    };
    let files = GameAssets::load_from(&capture).unwrap();
    let memory = GameAssets::load_from(&capture.captured.into_inner()).unwrap();
    // All decoded resource families have deterministic Debug representations.
    // Compare the entire result, not only file counts or successful decoding.
    assert_eq!(format!("{files:?}"), format!("{memory:?}"));
    let mut counts = [0; 4];
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        for stage in 1..=9 {
            let mission = MissionDefinition::from_assets(&files, house, stage).unwrap();
            assert_eq!(
                mission,
                MissionDefinition::from_assets(&memory, house, stage).unwrap()
            );
            for item in mission.setup {
                match item {
                    Setup::Unit(_) => counts[0] += 1,
                    Setup::Structure(_) => counts[1] += 1,
                    Setup::Team(_) => counts[2] += 1,
                    Setup::Reinforcement(_) => counts[3] += 1,
                    _ => {}
                }
            }
        }
    }
    assert_eq!(counts, [634, 2881, 142, 143]);
}
