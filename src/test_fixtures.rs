//! Authored resources for exercising the engine without an extracted game pack.
use crate::{
    battlefield::{
        animation::{Animations, Clip, Direction, Directions, FieldVisual, Footprint, Keyframe},
        sprites::{SpriteFrame, SpritePiece, Sprites},
        Atlas, BattlefieldAssets, BuildingMarkerFrames, MapTemplate, TileChunk, TileRef,
    },
    catalog::FIELD_COUNT,
    mission::{Cell, House, MissionConditions, MissionDefinition, Region, Setup},
};

mod presentation;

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
use std::collections::BTreeMap;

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

pub(crate) const RADAR_ON: [(u16, usize); 2] = [(3, 0), (5, 1)];
pub(crate) const RADAR_OFF: [(u16, usize); 2] = [(4, 2), (2, 3)];

pub(crate) fn radar_pixel(frame: usize, x: usize, y: usize) -> u8 {
    (1 + (frame + x * 3 + y * 7) % 15) as u8
}

pub(crate) fn palette() -> [u16; 64] {
    std::array::from_fn(|i| {
        let i = i as u16;
        ((i & 7) << 9) | (((i / 3) & 7) << 5) | (((i / 5) & 7) << 1)
    })
}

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
            0x0800 + i as u16,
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

fn team_tags() -> TeamTags {
    let mut source = MemoryAssets::default();
    source
        .insert("gameplay/team-actions.bin".into(), b"JQLPV".to_vec())
        .unwrap();
    source
        .insert("gameplay/team-movements.bin".into(), b"MZRAAB".to_vec())
        .unwrap();
    TeamTags::load(&source).unwrap()
}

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
        battlefield: battlefield(),
        screens: presentation::screens(),
        campaign: CampaignAssets::synthetic(),
        live: LiveAssets::synthetic(),
        radar: RadarAssets::synthetic(),
    }
}
