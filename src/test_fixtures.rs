//! Authored resources for exercising the engine without an extracted game pack.
use crate::{
    battlefield::{
        animation::{Animations, Clip, Direction, Directions, FieldVisual, Footprint, Keyframe},
        sprites::{SpriteFrame, SpritePiece, Sprites},
        Atlas, BattlefieldAssets, BuildingMarkerFrames, MapTemplate, TileChunk, TileRef,
    },
    catalog::FIELD_COUNT,
    mission::House,
};

#[cfg(test)]
use crate::{
    assets::AssetSource,
    mission::{Cell, MissionConditions, MissionDefinition, Region, Setup},
};

mod presentation;
#[cfg(test)]
pub(crate) use presentation::tutorial_compositor_assets;

/// Invented action tags accepted by the fixture scenarios.
const TEAM_ACTIONS: &[u8] = b"JQLPV";
/// Invented movement tags accepted by the fixture scenarios.
const TEAM_MOVEMENTS: &[u8] = b"MZRAAB";

use crate::{
    assets::{scenario_name, GameAssets, MemoryAssets, SCRIPT_NAMES},
    audio::{AudioAssets, Delivery, MusicChoice, Preview, SoundMaps},
    campaign::CampaignAssets,
    catalog::{
        panel::ProductionAssets, BuildingType, FieldType, TypeCatalog, TypeStats, BUILDING_COUNT,
    },
    emc::{Module, Program},
    mission::{Order, TeamTags},
    presentation::live::LiveAssets,
    resources::{EmcScript, Scenario, ScenarioRecord},
    world::{geometry::Geometry, radar::RadarAssets, rules::WorldRules},
};

#[cfg(test)]
pub(crate) struct ReplacedResource<'a> {
    pub(crate) base: &'a dyn AssetSource,
    pub(crate) path: &'a str,
    pub(crate) bytes: &'a [u8],
}

#[cfg(test)]
impl AssetSource for ReplacedResource<'_> {
    fn resource(&self, path: &str) -> crate::assets::Result<Vec<u8>> {
        if path == self.path {
            Ok(self.bytes.to_vec())
        } else {
            self.base.resource(path)
        }
    }
}
use std::collections::BTreeMap;

/// Make a frame containing one eight-pixel sprite piece.
///
/// - `tile` The first tile of the piece.
///
/// Returns the authored sprite descriptor.
pub(crate) fn sprite_frame(tile: u16) -> SpriteFrame {
    SpriteFrame {
        source_header: 0,
        pieces: vec![SpritePiece {
            cull_width: 8,
            cull_height: 8,
            y: 0,
            size: 0,
            tile: TileRef(tile),
            x: 0,
        }],
    }
}

/// Durations and images for the authored radar reveal.
pub(crate) const RADAR_ON: [(u16, usize); 2] = [(3, 0), (5, 1)];
/// Durations and images for the authored radar shutdown.
pub(crate) const RADAR_OFF: [(u16, usize); 2] = [(4, 2), (2, 3)];

/// Generate a nonzero radar color index.
///
/// - `frame` The fixture animation frame.
/// - `x` The column within the image.
/// - `y` The row within the image.
///
/// Returns the generated palette index.
pub(crate) fn radar_pixel(frame: usize, x: usize, y: usize) -> u8 {
    (1 + (frame + x * 3 + y * 7) % 15) as u8
}

/// Generate a composite palette with visible channel variation.
///
/// Returns 64 authored colors.
pub(crate) fn palette() -> [u16; 64] {
    std::array::from_fn(|i| {
        let i = i as u16;
        ((i & 7) << 9) | (((i / 3) & 7) << 5) | (((i / 5) & 7) << 1)
    })
}

/// Build column-independent test tile patterns.
///
/// - `first` The first tile index.
/// - `count` The number of tiles to generate.
///
/// Returns the patterned tile range.
pub(crate) fn tiles(first: u16, count: usize) -> TileChunk {
    let bytes = (0..count * 32)
        .map(|i| {
            let i = i + usize::from(first) * 32;
            let pixel = 1 + (i / 3 + i / 32) % 15;
            ((pixel << 4) | (16 - pixel)) as u8
        })
        .collect();
    TileChunk { first, bytes }
}

/// Assemble the authored battlefield art and animation rules.
///
/// Returns the fixtures for map, terrain, and actor rendering.
pub(crate) fn battlefield() -> BattlefieldAssets {
    let ground_clip = Clip {
        frames: vec![
            Keyframe {
                id: 17,
                duration: 7,
            },
            Keyframe {
                id: 23,
                duration: 9,
            },
            Keyframe { id: 0, duration: 0 },
        ],
    };
    let direction = |i| Direction {
        variant: i as u16,
        flips: 0,
    };
    BattlefieldAssets {
        maps: vec![MapTemplate {
            side: 64,
            cells: (0..64 * 64)
                .map(|i| {
                    let (x, y) = (i % 64, i / 64);
                    if (18..22).contains(&x) && (19..23).contains(&y) {
                        81 + (x * 2 + y) as u8 % 4
                    } else {
                        5 + ((x / 7 + y / 11) % 3) as u8
                    }
                })
                .collect(),
        }],
        atlas: Atlas {
            terrain: tiles(0, 2048),
            common: Vec::new(),
            periodic: (0..3)
                .flat_map(|phase| {
                    [1785, 1206, 1215, 1224]
                        .into_iter()
                        .enumerate()
                        .map(move |(bank, first)| {
                            let count = if bank == 0 { 6 } else { 9 };
                            let mut chunk = tiles(first, count);
                            chunk.bytes.rotate_left(phase * 7);
                            chunk
                        })
                })
                .collect(),
            building_markers: BuildingMarkerFrames::synthetic(),
            palette: palette(),
        },
        metatiles: (0..256)
            .map(|i| std::array::from_fn(|j| TileRef(((16 * i + j) % 2048) as u16)))
            .collect(),
        classes: (0..512)
            .map(|i| match i {
                38..=42 => 11,
                100 => 6,
                143 => 14,
                81..=84 | 176..=191 => 8,
                85..=88 | 192..=207 => 9,
                _ => 0,
            })
            .collect(),
        sprites: Sprites::synthetic(),
        animations: Animations {
            tile_slots: [0; 64],
            tile_clips: vec![ground_clip],
            sprite_clips: (0..128)
                .map(|i| Clip {
                    frames: vec![
                        Keyframe {
                            id: i + 1,
                            duration: 3,
                        },
                        Keyframe {
                            id: i + 2,
                            duration: 5,
                        },
                        Keyframe { id: 0, duration: 0 },
                    ],
                })
                .collect(),
            overlay_flags: std::array::from_fn(|i| u8::from(!matches!(i, 24 | 33))),
            directions: Directions {
                infantry: std::array::from_fn(direction),
                octants: std::array::from_fn(direction),
                sectors: std::array::from_fn(direction),
                animation_delta: [0, 1, 2, 1],
                sonic: std::array::from_fn(|i| 100 + i as u16),
            },
            fields: (0..FIELD_COUNT)
                .map(|i| FieldVisual {
                    base: if i == 6 { 0x12d } else { 1 + 8 * i as u16 },
                    secondary: (i == 16).then_some(161),
                    mode: if matches!(i, 0 | 1 | 6..=8 | 11..=17) {
                        1
                    } else {
                        0
                    },
                })
                .collect(),
            footprints: (0..7)
                .map(|i| {
                    let width = if i == 0 { 1 } else { 2 };
                    Footprint {
                        cells: (0..width)
                            .flat_map(|y| (0..width).map(move |x| (x, y)))
                            .collect(),
                        center_x: u16::from(width) * 128,
                        center_y: u16::from(width) * 128,
                        animation_count: width * width,
                        placement_bounds: [u16::from(width) * 32; 2],
                        placement_selectors: [1, 2],
                        hover_selector: 3,
                    }
                })
                .collect(),
        },
    }
}

#[cfg(test)]
pub(crate) fn mission(house: House, stage: u8, setup: Vec<Setup>) -> MissionDefinition {
    MissionDefinition {
        house,
        stage,
        region: Region::Full,
        map_id: 1,
        initial_cells: [Cell { x: 24, y: 24 }; 2],
        legacy_labels: [
            "Trial loss".into(),
            "Trial win".into(),
            "Trial briefing".into(),
        ],
        header_option: 0,
        conditions: MissionConditions {
            victory_flags: 0,
            ending_flags: 0,
        },
        setup,
    }
}

/// Define the authored actor and building types.
///
/// Returns the fixture catalog with invented cost and health values.
fn catalog() -> TypeCatalog {
    let stats = |id, family| TypeStats {
        id: id as u16,
        name: format!("Practice {family} {id}"),
        flags: match family {
            "structure" if matches!(id, 3..=5 | 7 | 8 | 10 | 11) => 2,
            "structure" if matches!(id, 12 | 13) => 16,
            "actor" if matches!(id, 2..=17) => 0x100,
            _ => 0,
        },
        max_health: 180 + id as u16 * 7,
        cost: 25 + id as u16 * 3,
        build_duration: 16 + id as u16,
        minimum_technology: 0,
        prerequisites: 0,
        required_upgrade: 0,
        house_mask: 0x3f,
    };
    TypeCatalog {
        fields: (0..FIELD_COUNT)
            .map(|id| FieldType {
                stats: stats(id, "actor"),
                movement_flags: if matches!(id, 18..=24) {
                    2
                } else {
                    0x8040 | if matches!(id, 7..=10) { 0x20 } else { 0 }
                },
                movement_class: match id {
                    0 | 1 | 26 => 4,
                    2..=5 => 0,
                    _ => 1,
                },
                turn_rate_base: 3,
                reload_base: 13,
                attack_range: 4,
                attack_strength: 17,
                impact_effect: Some(if id == 20 { 10 } else { 2 }),
                projectile: Some(match id {
                    9 | 10 => 23,
                    12 => 20,
                    _ => 19,
                }),
                attack_sound: Some(3),
            })
            .collect(),
        buildings: (0..BUILDING_COUNT)
            .map(|id| BuildingType {
                stats: stats(id, "structure"),
                power_consumption: if id == 9 { -150 } else { 12 },
                footprint_id: if matches!(id, 0 | 14) { 0 } else { 3 },
                products: match id {
                    8 => [
                        Some(0),
                        Some(9),
                        Some(12),
                        Some(14),
                        Some(15),
                        Some(18),
                        None,
                        None,
                        None,
                        None,
                    ],
                    _ => [
                        Some(7),
                        Some(9),
                        Some(10),
                        Some(13),
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                    ],
                },
            })
            .collect(),
    }
}

/// Assemble one authored mission setup.
///
/// - `house` The house selected by the player.
/// - `stage` The mission number used to vary the setup.
///
/// Returns the scenario records and starting conditions.
fn scenario(house: House, stage: u8) -> Scenario {
    let mut records = Vec::new();
    let mut add = |key, values: &[u16]| {
        records.push(ScenarioRecord {
            key,
            values: values.to_vec(),
        })
    };
    let rival = if house == House::Harkonnen {
        House::Ordos
    } else {
        House::Harkonnen
    };
    let cell = |x: u16, y: u16| y * 64 + x;
    let family = |owner: House| (2 + owner.id() as u16) << 8;
    add(0x0153, &[1]);
    for (owner, human) in [(house, true), (rival, false)] {
        let family = family(owner);
        add(family | 0x42, &[u16::from(if human { b'H' } else { b'C' })]);
        add(family | 0x43, &[2800]);
        add(family | 0x4d, &[40]);
        add(family | 0x51, &[4300]);
    }
    for (i, (owner, kind, x, y)) in [
        (house, 8, 27, 24),
        (rival, 8, 45, 43),
        (house, 9, 30, 27),
        (house, 12, 37, 30),
        (house, 15, 34, 27),
    ]
    .into_iter()
    .enumerate()
    {
        if stage >= 4 || i < 2 {
            add(
                0x0949,
                &[i as u16, owner.id() as u16, kind, 256, cell(x, y)],
            );
        }
    }
    for (i, (owner, kind, x, y)) in [
        (house, 9, 23, 26),
        (house, 10, 24, 26),
        (house, 7, 21, 27),
        (rival, 9, 45, 37),
    ]
    .into_iter()
    .enumerate()
    {
        add(
            0x0801 + i as u16,
            &[
                owner.id() as u16,
                kind,
                256,
                cell(x, y),
                64,
                Order::Guard as u16,
            ],
        );
    }
    if stage == 4 {
        add(0x0a01, &[House::Sardaukar.id() as u16, 3, 6, 0x022b]);
    }
    if stage >= 5 {
        add(
            0x0701,
            &[rival.id() as u16, u16::from(b'J'), u16::from(b'M'), 1, 3],
        );
        add(
            0x0702,
            &[rival.id() as u16, u16::from(b'Q'), u16::from(b'R'), 2, 4],
        );
    }
    for kind in [7, 9, 10, 13] {
        add(0x0600 + kind, &[4]);
    }
    Scenario {
        strings: [
            b"Trial loss\0".to_vec(),
            b"Trial win\0".to_vec(),
            b"Trial briefing\0".to_vec(),
        ],
        scalars: [0, 0, cell(24, 24), cell(25, 24), 0, 0],
        records,
    }
}

/// Parse the invented tags shared by the scenario records.
///
/// Returns the fixture's team tag table.
fn team_tags() -> TeamTags {
    let mut source = MemoryAssets::default();
    source
        .insert("gameplay/team-actions.bin".into(), TEAM_ACTIONS.to_vec())
        .unwrap();
    source
        .insert(
            "gameplay/team-movements.bin".into(),
            TEAM_MOVEMENTS.to_vec(),
        )
        .unwrap();
    TeamTags::load(&source).unwrap()
}

/// Authored password for the reveal trial.
pub(crate) const REVEAL_TRIAL_CODE: [u8; 10] = *b"LITTRIALXY";
/// Authored password for the credits trial.
pub(crate) const CREDITS_TRIAL_CODE: [u8; 10] = *b"PAYTRIALXY";
/// Authored password for the version trial.
pub(crate) const VERSION_TRIAL_CODE: [u8; 10] = *b"VERTRIALXY";
/// Authored password for the debug trial.
pub(crate) const DEBUG_TRIAL_CODE: [u8; 10] = *b"DBGTRIALXY";
/// Authored password for the finale trial.
pub(crate) const END_TRIAL_CODE: [u8; 10] = *b"ENDTRIALZZ";

// provenance: Authored score covers control operand widths and the range boundary.
#[cfg(test)]
pub(crate) const SCORE_CONTROLS: &[u8] = &[
    0x81, 0x85, 0xc7, 0x61, 3, 0x62, 4, 0x66, 1, 0x68, 232, 0x6a, 23, 0x6c, 71, 254, 0x6d, 0x6e, 6,
    0x72, 4, 13, 0x72, 5, 19, 0x64, 2, 49, 0x63, 0x65, 0x60,
];
#[cfg(test)]
pub(crate) const SCORE_LOOP: &[u8] = &[0xcb, 0x64, 127, 42, 0x65, 0x60];

/// Compose the fixture's sounds and selector maps.
///
/// Returns synthetic title and mission audio.
fn audio() -> AudioAssets {
    let (mut game, tuning) = crate::audio::synth::audio_fixture();
    let tracks = game.sequences[0].clone();
    game.sequences.resize(84, tracks);
    AudioAssets {
        title: game.clone(),
        game,
        maps: SoundMaps {
            music: vec![
                MusicChoice {
                    sequence: Some(0),
                    deadline: Some(73)
                };
                12
            ],
            voices: (0..128).map(|i| Some(i % 84)).collect(),
            events: (0..128).map(|i| Some(i % 84)).collect(),
            delivery: vec![Delivery::Direct; 84],
            music_previews: vec![Preview {
                sequence: 5,
                label: "PRACTICE SONG".into(),
            }],
            effect_previews: vec![Preview {
                sequence: 11,
                label: "PRACTICE SOUND".into(),
            }],
        },
        tuning,
    }
}

/// Assemble an authored asset set without filesystem reads.
///
/// Returns all assets needed to run the synthetic scenarios.
pub(crate) fn assets() -> GameAssets {
    let mut scripts = BTreeMap::new();
    let mut programs = BTreeMap::new();
    for name in SCRIPT_NAMES {
        let module = Module::from_name(name).unwrap();
        // Every entry returns to its caller. Tests that exercise script work
        // install their own small programs with the required callbacks.
        let script = EmcScript {
            order: vec![
                0;
                match module {
                    Module::Unit => FIELD_COUNT,
                    Module::Build => BUILDING_COUNT,
                    _ => 5,
                }
            ],
            bytecode: vec![0x48, 0x01],
        };
        programs.insert(module, Program::decode(module, &script).unwrap());
        scripts.insert(name.into(), script);
    }
    let scenarios = ['A', 'H', 'O']
        .into_iter()
        .zip([House::Atreides, House::Harkonnen, House::Ordos])
        .flat_map(|(code, house)| {
            (1..=9).map(move |stage| (scenario_name(code, stage).unwrap(), scenario(house, stage)))
        })
        .collect();
    GameAssets {
        scenarios,
        team_tags: team_tags(),
        scripts,
        programs,
        configs: BTreeMap::new(),
        tutorial: presentation::tutorial(),
        catalog: catalog(),
        world_rules: WorldRules::synthetic(),
        geometry: Geometry::synthetic(),
        production: ProductionAssets::synthetic(),
        audio: audio(),
        battlefield: {
            let mut data = battlefield();
            data.maps.resize(27, data.maps[0].clone());
            data
        },
        screens: presentation::screens(),
        campaign: CampaignAssets::synthetic(),
        live: LiveAssets::synthetic(),
        radar: RadarAssets::synthetic(),
    }
}

#[cfg(test)]
pub(crate) fn campaign_retry_assets() -> GameAssets {
    let mut assets = assets();
    for (code, house) in [
        ('A', House::Atreides),
        ('H', House::Harkonnen),
        ('O', House::Ordos),
    ] {
        let name = scenario_name(code, 1).unwrap();
        let scenario = assets.scenarios.get_mut(&name).unwrap();
        for (slot, kind) in [(6, 7), (7, 10)] {
            scenario.records.push(ScenarioRecord {
                key: 0x0a00 | slot,
                values: vec![house.id() as u16, kind, 6, 0x6033],
            });
        }
    }
    assets
}

#[cfg(test)]
pub(crate) fn harvest_wait_assets() -> GameAssets {
    let mut assets = assets();
    for tile in &mut assets.battlefield.maps[0].cells {
        if (81..=84).contains(tile) {
            *tile = 5;
        }
    }
    assets
}

/// Add patterned tile banks used during the return to gameplay.
///
/// Returns authored assets with enough art for both gameplay and its transitions.
pub(crate) fn mission_return_assets() -> GameAssets {
    use crate::screens::ChunkLength;

    let mut assets = assets();
    let terrain = assets.screens.tiles.get_mut(&4).unwrap();
    terrain.bytes = tiles(43, 784).bytes;
    terrain.chunks = terrain
        .bytes
        .chunks(4096)
        .map(|bytes| {
            let len = u16::try_from(bytes.len()).unwrap();
            ChunkLength {
                declared: len,
                decoded: len,
            }
        })
        .collect();
    assets.battlefield.atlas.common = vec![tiles(790, 2)];
    assets.battlefield.sprites.frigate_variants = (0..4)
        .map(|variant| {
            let mut graphic = tiles(1069, 8);
            graphic.bytes.rotate_left(13 * variant);
            graphic
        })
        .collect();
    assets
}

#[cfg(test)]
pub(crate) fn tutorial_resources() -> BTreeMap<String, Vec<u8>> {
    use crate::{
        battlefield::{
            sprites::{SpriteFrame, SpritePiece},
            TileRef,
        },
        tutorial::{INDEX_HEADER, SCENE_HEADER, SCENE_IDS, SET_HEADER, SET_IDS},
    };

    let mut files = BTreeMap::new();
    let mut add = |name: &str, bytes: Vec<u8>| {
        assert!(files.insert(format!("tutorial/{name}"), bytes).is_none());
    };
    let seed = |value: u16| {
        [2, value, value + 1, 2, value + 2, value + 3]
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect::<Vec<_>>()
    };
    add(
        "index.txt",
        format!("{INDEX_HEADER}\npalettes 1\ncaptions 1\n").into_bytes(),
    );
    add(
        "palettes/00.bin",
        palette().into_iter().flat_map(u16::to_be_bytes).collect(),
    );
    add(
        "captions/00.txt",
        b"Practice geometry\nReview the marker".to_vec(),
    );
    add(
        "glyph-map.bin",
        (0..128).map(|i| ((7 * i + 3) % 16) as u8).collect(),
    );
    add("glyphs.4bpp", tiles(37, 16).bytes);
    add("cursor/tiles.4bpp", tiles(81, 7).bytes);
    add("cursor/frame-seed.bin", seed(7));
    for id in 0..6 {
        add(
            &format!("cursor/shape-{id}.bin"),
            (0..0xf2)
                .map(|i| (i as u8).wrapping_mul(13).wrapping_add(id * 11 + 19))
                .collect(),
        );
    }
    let pieces = (0..36)
        .map(|i| SpritePiece {
            cull_width: 8,
            cull_height: 8,
            x: 8 * (i % 12) + 4,
            y: 8 * (i / 12),
            size: 0,
            tile: TileRef((i + 5) as u16),
        })
        .collect();
    add(
        "caption.frame",
        SpriteFrame {
            source_header: 35,
            pieces,
        }
        .encode(),
    );
    for id in SET_IDS {
        let set = format!("sets/{id:02}");
        let flags = if id == 0 { "1  1   0" } else { "0  0   0" };
        add(
            &format!("{set}/index.txt"),
            format!("{SET_HEADER}\n\t{flags}\t  \n").into_bytes(),
        );
        if id == 0 {
            add(&format!("{set}/tiles.4bpp"), tiles(97, 12).bytes);
            add(&format!("{set}/frame-seed.bin"), seed(4));
            let mut encoded = 3u16.to_be_bytes().to_vec();
            encoded.extend([41, 0, 7]);
            encoded.extend(u16::MAX.to_be_bytes());
            add(&format!("{set}/plane-0.frames"), encoded);
        }
    }
    for id in SCENE_IDS {
        let source = if id == 0 {
            format!("{SCENE_HEADER}\n  load 0\n frame 0\n caption 0\n wait 37\nend\n")
        } else {
            format!(
                "{SCENE_HEADER}\n\t end\t{}\n",
                " ".repeat(usize::from(id) + 14)
            )
        };
        add(&format!("scene-{id}.txt"), source.into_bytes());
    }
    files
}

#[cfg(test)]
pub(crate) fn oversized_tutorial_tiles() -> Vec<u8> {
    (0..716 * 32)
        .map(|i| ((i * 29 + i / 41 + 97) % 251) as u8)
        .collect()
}

#[cfg(test)]
pub(crate) fn bad_tutorial_resources(
    files: &BTreeMap<String, Vec<u8>>,
) -> Vec<(&'static str, Vec<u8>, &'static str)> {
    use crate::tutorial::{INDEX_HEADER, SCENE_HEADER, SET_HEADER};
    let baseline_palette = &files["tutorial/palettes/00.bin"];
    let mut bad_palette = baseline_palette.clone();
    bad_palette[1] |= 1;
    let long_scene = format!("{SCENE_HEADER}\n{}end\n", "  wait 37\n".repeat(4096));
    vec![
        (
            "tutorial/index.txt",
            b"Training version 47\n".to_vec(),
            "invalid tutorial index version",
        ),
        (
            "tutorial/sets/00/plane-0.frames",
            vec![0x45],
            "truncated frame header",
        ),
        (
            "tutorial/scene-0.txt",
            format!("{SCENE_HEADER}\n jump 291\nend\n").into_bytes(),
            "invalid command operand",
        ),
        (
            "tutorial/index.txt",
            format!("{INDEX_HEADER}\npalettes 0\ncaptions 1\n").into_bytes(),
            "count outside bounds",
        ),
        (
            "tutorial/index.txt",
            format!("{INDEX_HEADER}\npages 1\ncaptions 1\n").into_bytes(),
            "unexpected tutorial index key",
        ),
        (
            "tutorial/index.txt",
            format!("{INDEX_HEADER}\npalettes 1\ncaptions 1\nwords 43\n").into_bytes(),
            "unexpected tutorial index lines",
        ),
        (
            "tutorial/palettes/00.bin",
            baseline_palette[..124].to_vec(),
            "invalid palette length",
        ),
        (
            "tutorial/palettes/00.bin",
            bad_palette,
            "invalid palette color bits",
        ),
        (
            "tutorial/glyph-map.bin",
            vec![67; 128],
            "invalid glyph resources",
        ),
        (
            "tutorial/captions/00.txt",
            b"Practice title\nSecond marker\nThird marker".to_vec(),
            "caption outside two visible lines",
        ),
        (
            "tutorial/captions/00.txt",
            b"\n\n\n\n\n".to_vec(),
            "empty caption",
        ),
        (
            "tutorial/cursor/tiles.4bpp",
            vec![0x86; 213],
            "invalid tile data",
        ),
        (
            "tutorial/cursor/shape-0.bin",
            vec![0xa7; 238],
            "invalid cursor shape length",
        ),
        (
            "tutorial/sets/00/index.txt",
            b"Practice graphics index\n1 1 0\n".to_vec(),
            "invalid graphics set version",
        ),
        (
            "tutorial/sets/00/index.txt",
            format!("{SET_HEADER}\n1 1 3 0\n").into_bytes(),
            "invalid graphics set flags",
        ),
        (
            "tutorial/scene-0.txt",
            format!("{SCENE_HEADER}\n load 143\nend\n").into_bytes(),
            "invalid command operand",
        ),
        (
            "tutorial/scene-0.txt",
            format!("{SCENE_HEADER}\n wait several\nend\n").into_bytes(),
            "invalid asset operand",
        ),
        (
            "tutorial/scene-0.txt",
            long_scene.into_bytes(),
            "tutorial script exceeds command limit",
        ),
    ]
}

#[cfg(test)]
mod provenance;
