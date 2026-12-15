//! Authored minimap tables and images for native loader checks.

use super::*;
use crate::test_fixtures;
use std::{collections::BTreeMap, fmt::Write};

const ON: &str = "ui/hud/radar/on.tsv";
const OFF: &str = "ui/hud/radar/off.tsv";
const EDGE: &str = "ui/hud/minimap/edge-colors.bin";

fn animation_table(count: usize, offset: usize) -> Vec<u8> {
    let mut table = String::from("ticks\tframe\n");
    for record in 0..count {
        writeln!(table, "{}\t{}", 3 + record * 4, (offset + record * 7) % 12).unwrap();
    }
    table.into_bytes()
}

pub(crate) fn radar_resources() -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::from([
        (ON.into(), animation_table(19, 8)),
        (OFF.into(), animation_table(18, 5)),
        (EDGE.into(), vec![12, 3, 10, 7, 9, 14]),
        (
            "ui/hud/minimap/owner-colors.bin".into(),
            vec![9, 11, 7, 14, 12, 5, 2, 13],
        ),
        (
            "ui/hud/minimap/border-palettes.bin".into(),
            vec![39, 87, 69, 123, 107, 161],
        ),
        (
            "ui/hud/minimap/border-patterns.bin".into(),
            (0..12).map(|i| 0x17 + i * 7).collect(),
        ),
        (
            "ui/hud/minimap/initial-border-patterns.bin".into(),
            (0..12).map(|i| 0x29 + i * 11).collect(),
        ),
        (
            "ui/hud/minimap/terrain-colors.i8".into(),
            (0..360).map(|i| (5 + i * 3) as u8 & 15).collect(),
        ),
    ]);
    for frame in 0..12 {
        let mut pixels = Vec::with_capacity(512);
        for tile_x in 0..4 {
            for tile_y in 0..4 {
                for y in tile_y * 8..tile_y * 8 + 8 {
                    for x in (tile_x * 8..tile_x * 8 + 8).step_by(2) {
                        let left = test_fixtures::radar_pixel(frame, x, y);
                        let right = test_fixtures::radar_pixel(frame, x + 1, y);
                        pixels.push(left << 4 | right);
                    }
                }
            }
        }
        files.insert(format!("ui/hud/radar/{frame:02}.4bpp"), pixels);
    }
    files
}

pub(crate) fn bad_radar_resources() -> Vec<(&'static str, Vec<u8>, &'static str)> {
    vec![
        (
            ON,
            b"practice-delay\tpractice-image\n61\t2\n".to_vec(),
            "on",
        ),
        (ON, b"ticks\tframe\n129\t2\n".to_vec(), "on"),
        (OFF, b"ticks\tframe\n61\t12\n".to_vec(), "off"),
        (OFF, animation_table(17, 5), "off"),
        (EDGE, vec![14, 11, 8, 5, 2], "minimap/edge-colors.bin"),
    ]
}

#[test]
fn radar_loader_decodes_authored_images_and_validates_animation_tables() {
    use crate::{assets::MemoryAssets, test_fixtures::ReplacedResource};

    let mut source = MemoryAssets::default();
    for (path, bytes) in radar_resources() {
        source.insert(path, bytes).unwrap();
    }
    let radar = RadarAssets::load(&source).unwrap();
    assert_eq!(radar.palettes, [1, 2, 3]);
    assert_eq!(radar.on[0], Step { ticks: 3, image: 8 });
    assert_eq!(
        radar.off[17],
        Step {
            ticks: 71,
            image: 4
        }
    );
    for frame in 0..12 {
        for y in 0..32 {
            let expected = std::array::from_fn(|x| test_fixtures::radar_pixel(frame, x, y));
            assert_eq!(radar.image_row(frame, y), &expected);
        }
    }
    for (path, bytes, message) in bad_radar_resources() {
        let error = RadarAssets::load(&ReplacedResource {
            base: &source,
            path,
            bytes: &bytes,
        })
        .unwrap_err();
        assert!(
            error
                .to_string()
                .ends_with(&format!("radar resource: {message}")),
                "{error}" // coverage-exclude: This diagnostic runs only when the test fails.
        );
    }
}

#[test]
fn enabling_a_previously_active_radar_observes_unpolled_power_loss() {
    use crate::{audio::dispatch::Cue, battlefield::sprites::SpriteImageUpdate};

    let assets = test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let power = &mut world.houses[house.id()];
    power.technology |= 1 << 18;
    power.power_used = 37;
    power.power_produced = 40;
    assert!(world.update_radar());
    world.advance_radar(&assets.radar, 1);
    assert!(world.radar.animation.unwrap().on);
    world.map.take_sprite_images();
    world.sound_cues.clear();

    world.set_radar_enabled(false);
    world.houses[house.id()].power_produced = 36;
    assert!(world.radar_active);
    world.set_radar_enabled(true);
    assert!(!world.radar_active);
    assert!(!world.radar.animation.unwrap().on);
    assert_eq!(world.radar.animation.unwrap().next, 0);
    assert!(world.radar.rows.is_none());
    assert_eq!(world.sound_cues, [Cue::Effect(62)]);
    assert_eq!(
        world.map.take_sprite_images(),
        [SpriteImageUpdate::RadarClear(house)]
    );
    assert!(!world.update_radar());
    assert_eq!(world.sound_cues, [Cue::Effect(62)]);
}
