//! Synthetic screen and tutorial resources for integration tests.
use super::{palette, sprite_frame, tiles};
use crate::{
    screens::{
        ChunkLength, FinaleAssets, LogoAssets, MapBank, MenuAssets, PaletteSource, Plane, Screen,
        ScreenAssets, TileBank, TitleAssets, TitlePosition, TitleScene, MAP_BANKS, PALETTE_BANKS,
        SCREEN_COUNT, TILE_BANKS,
    },
    tutorial::{Caption, Command, FrameSeed, Glyph, Scene, TutorialAssets},
};
use std::collections::BTreeMap;

/// Build graphical menus and title art from generated tiles.
///
/// Returns a complete fixture screen set.
pub(super) fn screens() -> ScreenAssets {
    let colors = palette();
    let bank = |seed| TileBank {
        bytes: tiles(seed, 128).bytes,
        chunks: vec![ChunkLength {
            declared: 4096,
            decoded: 4096,
        }],
    };
    let text = |len| (0..len).map(|i| format!("Option {}", i + 1)).collect();
    let font = || tiles(24, 128).bytes;
    ScreenAssets {
        screens: vec![
            Screen {
                tile_bank: 0,
                map: Some((0, Plane::Window)),
                palette: PaletteSource::Fixed(0),
                shared_font: true,
            };
            SCREEN_COUNT
        ],
        tiles: TILE_BANKS
            .into_iter()
            .map(|i| (i, bank(u16::from(i))))
            .collect(),
        maps: MAP_BANKS
            .into_iter()
            .map(|i| {
                (
                    i,
                    MapBank {
                        words: (0..128 * 32).map(|j| 1 + j % 32).collect(),
                        declared_words: 128 * 32,
                    },
                )
            })
            .collect(),
        palettes: PALETTE_BANKS
            .into_iter()
            .map(|i| (i, colors.to_vec()))
            .collect(),
        shared_font: font(),
        logo: LogoAssets {
            tiles: bank(4),
            map: (0..128 * 32).map(|i| 1 + i % 32).collect(),
            palette: colors.to_vec(),
            sweep: colors[1..32].to_vec(),
        },
        title: TitleAssets {
            scenes: (0..5)
                .map(|scene| TitleScene {
                    frames: vec![sprite_frame(790 + scene)],
                    positions: (0..30)
                        .map(|x| TitlePosition {
                            frame: 0,
                            x: 20 + x,
                            y: 36,
                        })
                        .collect(),
                })
                .collect(),
            cursor: sprite_frame(0x482),
            font: font(),
            choreography: bank(5),
            labels: text(4),
            reveal_colors: colors[16..].to_vec(),
            steady_colors: colors[16..].to_vec(),
        },
        menu: MenuAssets {
            settings_font: font(),
            confirmation_font: font(),
            settings_palette: colors.to_vec(),
            confirmation_colors: colors[16..24].to_vec(),
            confirmation_tiles: tiles(9, 3).bytes,
            settings_labels: text(14),
            confirmation_labels: text(3),
            keyboard_labels: text(3),
            version_label: "LOCAL TEST".into(),
            settings_frame: sprite_frame(1027),
            settings_cursor: sprite_frame(1980),
            confirmation_frame: sprite_frame(1104),
            password_frame: sprite_frame(1031),
            password_cursor: sprite_frame(1980),
            password_small_cursor: sprite_frame(1981),
            scroll: [4, 12, 20, 32, 20, 24, 16],
            keyboard: *b"QWERTYUIOPASDFGHJKLZXCVBNM<>!!",
        },
        finale: FinaleAssets {
            credits: (0..231)
                .flat_map(|line| format!("Exercise team member {line}\n").into_bytes())
                .chain([0])
                .collect(),
            repeat_offset: 0,
            palette_ramps: colors[..40].to_vec(),
        },
    }
}

/// Build an authored tutorial with one scene and a short caption.
///
/// Returns the scene, cursor art, and text assets.
pub(super) fn tutorial() -> TutorialAssets {
    TutorialAssets {
        scenes: vec![Scene {
            id: 0,
            commands: vec![
                Command::Palette(0),
                Command::Cursor(96, 72, 0),
                Command::Tick,
                Command::Caption(0),
                Command::Tick,
                Command::End,
            ],
        }],
        sets: BTreeMap::new(),
        palettes: vec![palette()],
        captions: vec![Caption {
            text: "Practice".into(),
            glyphs: (0..8)
                .map(|i| Glyph {
                    index: 20 + i,
                    column: u16::from(i),
                    row: 0,
                })
                .collect(),
        }],
        caption_pieces: sprite_frame(0).pieces,
        cursor_tiles: tiles(3, 16).bytes,
        cursor_seed: FrameSeed::default(),
        cursor_shapes: (0..4).map(|i| sprite_frame(715 + i).encode()).collect(),
        glyph_tiles: tiles(42, 128).bytes,
    }
}

#[cfg(test)]
pub(crate) fn tutorial_compositor_assets() -> TutorialAssets {
    use crate::{
        battlefield::{
            sprites::{SpriteFrame, SpritePiece},
            TileRef,
        },
        tutorial::{Delta, GraphicSet, Stream},
    };

    let mut assets = tutorial();
    assets.sets.insert(
        41,
        GraphicSet {
            tiles: None,
            seed: FrameSeed::default(),
            streams: [
                Some(Stream {
                    frames: vec![Delta {
                        changes: vec![(0, 0x8000 | 715), (1, 1799)],
                    }],
                }),
                None,
            ],
        },
    );
    assets.scenes[0].commands = vec![
        Command::Load(41),
        Command::Frame(0),
        Command::Palette(0),
        Command::Cursor(0, 0, 0),
        Command::Caption(0),
        Command::Tick,
        Command::End,
    ];
    assets.palettes[0][0..5].copy_from_slice(&[0, 0x00e, 0x0e0, 0xe00, 0x0ee]);
    assets.cursor_tiles[..32].fill(0x44);
    assets.cursor_tiles[32..64].fill(0x22);
    assets.cursor_tiles[64..96].fill(0x33);
    assets.cursor_tiles[35] = 0x02;
    let piece = |x, tile| SpritePiece {
        x,
        y: 0,
        size: 0,
        tile: TileRef(tile),
        cull_width: 8,
        cull_height: 8,
    };
    assets.cursor_shapes[0] = SpriteFrame {
        source_header: 3,
        pieces: vec![
            piece(-4, 716),
            piece(4, 716),
            piece(4, 717),
            piece(320, 716),
        ],
    }
    .encode();
    assets.captions[0].glyphs.push(Glyph {
        index: 200,
        column: 32,
        row: 0,
    });
    assets
}
