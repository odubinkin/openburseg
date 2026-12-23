//! Territory decoder coverage using independently generated shapes and images.

use super::*;
use crate::{assets::MemoryAssets, test_fixtures};
use std::{collections::BTreeMap, fmt::Write};

pub(crate) fn authored_territory() -> BTreeMap<String, Vec<u8>> {
    let mut shapes = String::from("shape\tcolumns\trows\n");
    for shape in 0..16 {
        writeln!(shapes, "{shape}\t1\t1").unwrap();
    }
    let mut zoom = String::from("region\tstep\tx\ty\tscale\tcolumns\trows\n");
    for region in 0..10 {
        for step in 0..21 {
            writeln!(
                zoom,
                "{region}\t{step}\t11\t17\t{}\t9\t7",
                57_000 - 71 * step
            )
            .unwrap();
        }
    }
    let mut fixtures = BTreeMap::from([
        ("shapes.tsv".into(), shapes.into_bytes()),
        (
            "interior-modes.bin".into(),
            (0..10u16).flat_map(|i| (i % 4).to_be_bytes()).collect(),
        ),
        (
            "owner-colors.bin".into(),
            test_fixtures::palette()[7..31]
                .iter()
                .copied()
                .flat_map(u16::to_be_bytes)
                .collect(),
        ),
        ("zoom.tsv".into(), zoom.into_bytes()),
        (
            "remap.bin".into(),
            (0..=255u8).map(|i| i.wrapping_mul(19)).collect(),
        ),
        (
            "pixel-mask.bin".into(),
            (0..=255u8).map(|i| (i % 4) * 0x33).collect(),
        ),
        (
            "palette-normal.bin".into(),
            test_fixtures::palette()
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        ),
        (
            "palette-final.bin".into(),
            test_fixtures::palette()
                .into_iter()
                .rev()
                .flat_map(u16::to_be_bytes)
                .collect(),
        ),
    ]);
    for (label, counts, base) in [("interior", [29, 25], 313), ("outline", [58, 56], 401)] {
        for region in 0..10 {
            let count = counts[usize::from(region == 9)];
            let mut parts = String::from("x\ty\tshape\tfirst_tile\n");
            for index in 0..count {
                let x = 24 + (index % 25) * 8;
                let y = 48 + (region + index / 25) * 8;
                writeln!(parts, "{x}\t{y}\t{}\t{index}", (region + index) % 16).unwrap();
            }
            fixtures.insert(format!("{region:02}/{label}.tsv"), parts.into_bytes());
            let graphic = test_fixtures::tiles(base + 17 * region as u16, count);
            fixtures.insert(format!("{region:02}/{label}.4bpp"), graphic.bytes);
        }
    }
    for index in 0..4 {
        let tiles = test_fixtures::tiles(577 + 13 * index, 9);
        fixtures.insert(format!("indicator-{index}.4bpp"), tiles.bytes);
    }
    fixtures
}

fn load(fixtures: BTreeMap<String, Vec<u8>>) -> Result<TerritoryArt> {
    let mut files = MemoryAssets::default();
    for (name, data) in fixtures {
        files.insert(format!("campaign/territory/{name}"), data)?;
    }
    TerritoryArt::load(&files)
}

pub(crate) fn authored_briefing_resources() -> BTreeMap<String, Vec<u8>> {
    let art = |seed, size: usize| test_fixtures::tiles(seed, size / 32).bytes;
    let words = |data: &[u16]| data.iter().copied().flat_map(u16::to_be_bytes).collect();
    let mut files: BTreeMap<_, _> = authored_territory()
        .into_iter()
        .map(|(path, bytes)| (format!("campaign/territory/{path}"), bytes))
        .collect();
    files.insert(
        "campaign/mentat/layout.bin".into(),
        (0..41u16)
            .flat_map(|i| [142 + i, 0x100, 401 + i, 151 + i])
            .flat_map(u16::to_be_bytes)
            .collect(),
    );
    files.insert(
        "campaign/mentat/house-offsets.bin".into(),
        words(&[4, 9, 7, 8, 12, 10, 3, 13, 16, 15, 11, 17]),
    );
    let mut campaign = String::from(
        "house\tstage\tregion\tscroll_x\tscroll_y\tindicator\tfocus_x\tfocus_y\towners\n",
    );
    let mut final_backdrops = String::from("house\tstage\traw_region\tscroll_x\tscroll_y\traw_indicator_offset\taligned_indicator_offset\towners\n");
    for house in 0..3u16 {
        let mentat = format!("campaign/mentat/{house}");
        let text = format!("campaign/text/{house}");
        let tag = 533 + house * 29;
        for (index, count) in [(0, 4032), (1, 4032), (2, 2304)] {
            files.insert(
                format!("{mentat}/base-{index}.4bpp"),
                art(tag + index, count),
            );
        }
        for index in 0..5 {
            files.insert(
                format!("{mentat}/primary-{index}.4bpp"),
                art(tag + 7 + index, 576),
            );
            files.insert(
                format!("{mentat}/speech-{index}.4bpp"),
                art(tag + 13 + index, 1120),
            );
        }
        files.insert(format!("{mentat}/layout-index.bin"), vec![5, 5, 3]);
        for (family, count) in [(0, 5), (1, 5), (2, 3)] {
            files.insert(
                format!("{mentat}/layout-{family}.bin"),
                (0..count)
                    .flat_map(|i| [2 + i + house, 3 + family, 2, 4])
                    .flat_map(u16::to_be_bytes)
                    .collect(),
            );
        }
        files.insert(
            format!("{mentat}/palette.bin"),
            words(&test_fixtures::palette()),
        );
        files.insert(
            format!("{text}/introduction.txt"),
            format!("PRACTICE GROUP {house}.").into_bytes(),
        );
        for stage in 1..=9 {
            for topic in ["briefing", "details", "victory", "defeat"] {
                files.insert(
                    format!("{text}/{stage:02}-{topic}.txt"),
                    format!("PRACTICE {} {house} {stage}.", topic.to_ascii_uppercase())
                        .into_bytes(),
                );
            }
            let region = (stage + 2 * house) % 10;
            writeln!(
                campaign,
                "{house}\t{stage}\t{region}\t31\t27\t1\t38\t51\t0,3,2,1,0,1,3,0,2,1"
            )
            .unwrap();
        }
        writeln!(
            final_backdrops,
            "{house}\t10\t9\t44\t59\t33\t32\t1,0,3,2,0,1,2,3,1,0"
        )
        .unwrap();
        files.insert(
            format!("campaign/territory/victory-final-{house}.4bpp"),
            art(tag + 23, 288),
        );
    }
    files.insert(
        "campaign/territory/campaign.tsv".into(),
        campaign.into_bytes(),
    );
    files.insert(
        "campaign/territory/victory-final.tsv".into(),
        final_backdrops.into_bytes(),
    );
    for (item, seed, size) in [
        ("choice-marker", 601, 640),
        ("mission-buttons", 697, 1280),
        ("house-buttons", 733, 1280),
    ] {
        files.insert(format!("campaign/mentat/{item}.4bpp"), art(seed, size));
    }
    files
}

pub(crate) fn invalid_briefing_resources() -> Vec<(&'static str, Vec<u8>, &'static str)> {
    const CAMPAIGN: &str =
        "house\tstage\tregion\tscroll_x\tscroll_y\tindicator\tfocus_x\tfocus_y\towners\n";
    const FINAL: &str = "house\tstage\traw_region\tscroll_x\tscroll_y\traw_indicator_offset\taligned_indicator_offset\towners\n";
    vec![
        (
            "campaign/mentat/layout.bin",
            vec![0xa3; 328],
            "briefing sprite position",
        ),
        (
            "campaign/mentat/0/layout-index.bin",
            vec![9, 11, 3],
            "portrait layout count",
        ),
        (
            "campaign/mentat/0/layout-0.bin",
            vec![0x71; 40],
            "portrait update geometry",
        ),
        (
            "campaign/mentat/1/layout-1.bin",
            vec![0x36; 37],
            "campaign/mentat/1/layout-1.bin",
        ),
        (
            "campaign/territory/owner-colors.bin",
            vec![0x79; 48],
            "territory zoom or owner palette",
        ),
        (
            "campaign/territory/campaign.tsv",
            b"practice empty layout\n".to_vec(),
            "briefing table header",
        ),
        (
            "campaign/territory/campaign.tsv",
            format!("{CAMPAIGN}0\t17\n").into_bytes(),
            "territory campaign row",
        ),
        (
            "campaign/territory/campaign.tsv",
            format!("{CAMPAIGN}0\t1\t0\t31\t29\t9\t39\t49\t0,3,2,1,0,1,3,0,2,1\n").into_bytes(),
            "territory campaign identity",
        ),
        (
            "campaign/territory/campaign.tsv",
            format!("{CAMPAIGN}0\t1\t0\t31\t29\t3\t39\t49\t0,3,2,1,0,1,3,0,2,1\n").into_bytes(),
            "territory campaign count",
        ),
        (
            "campaign/territory/victory-final.tsv",
            format!("{FINAL}1\t10\t7\t41\t33\t33\t32\t1,0,3,2,0,1,2,3,1,0\n").into_bytes(),
            "final victory backdrop identity",
        ),
        (
            "campaign/territory/victory-final.tsv",
            format!("{FINAL}0\t10\t7\t41\t33\t33\t34\t1,0,3,2,0,1,2,3,1,0\n").into_bytes(),
            "final victory backdrop data",
        ),
    ]
}

#[test]
fn briefing_loading_checks_campaign_records_and_portrait_geometry() {
    let load = |files: BTreeMap<String, Vec<u8>>| {
        let mut assets = MemoryAssets::default();
        for (name, bytes) in files {
            assets.insert(name, bytes).unwrap();
        }
        BriefingAssets::load(&assets)
    };
    let files = authored_briefing_resources();
    let briefing = load(files.clone()).unwrap();
    let house = House::Atreides;
    assert_eq!(briefing.record(house, 6).unwrap().region, 8);
    assert_eq!(
        briefing.phrases(house, 6, TextKind::Briefing).unwrap(),
        [b"PRACTICE BRIEFING 1 6.".to_vec()]
    );
    assert_eq!(
        briefing.final_backdrop(house).unwrap().raw_indicator_offset,
        33
    );
    assert_ne!(
        briefing.backdrop_colors(house, 8).unwrap(),
        briefing.backdrop_colors(house, 9).unwrap()
    );
    assert_eq!(
        briefing.territory.owner_colors(1),
        test_fixtures::palette()[13..19]
    );
    for (file, value, expected) in invalid_briefing_resources() {
        let mut bad = files.clone();
        bad.insert(file.into(), value);
        assert_eq!(
            load(bad).unwrap_err().to_string(),
            format!("campaign: {expected}"),
            "{file}" // coverage-exclude: This diagnostic runs only when the test fails.
        );
    }
}

#[test]
fn territory_loader_composes_the_authored_layout_and_rejects_invalid_owner_modes() {
    let territory = load(authored_territory()).unwrap();
    let mut owners = [1; 10];
    let composed = territory.compose_mask(owners, 1).unwrap();
    assert_eq!(composed.tiles[0].len(), BANK_BYTES);
    assert!(composed.tiles[0].iter().any(|&byte| byte != 0));
    let blank = territory.compose_mask(owners, 0).unwrap();
    assert!(blank
        .tiles
        .iter()
        .all(|layer| layer.iter().all(|&byte| byte == 0)));
    owners[7] = 5;
    assert!(territory
        .compose(owners)
        .unwrap_err()
        .to_string()
        .ends_with("territory owner mode"));
    assert_eq!(territory.indicators[3].len(), 288);
    assert_eq!(territory.zoom[9][20].scale, 55_580);
}

#[test]
fn authored_final_mission_deployment_reveals_the_final_palette_and_completes_its_zoom() {
    use super::super::{Deployment, DeploymentPhase};

    let mut art = load(authored_territory()).unwrap();
    let house = House::Atreides;
    let owners = [house.id() as u8; 10];
    let region = 6;
    let record = MapRecord {
        house,
        stage: 9,
        region,
        scroll: [0, 0],
        indicator: 0,
        focus: [128, 96],
        owners,
    };
    let banks = art.compose(owners).unwrap();
    let mut deployment = Deployment::new(record.clone(), banks.clone(), [0; 64], [0; 64], 0, 0);
    assert!((0..1000).any(|_| {
        if matches!(deployment.phase, DeploymentPhase::InitialWait { .. }) {
            return true;
        }
        assert!(!deployment.step(&art).unwrap());
        false
    }));
    assert_eq!(deployment.colors[..32], art.final_palette[..32]);
    assert!((0..1000).any(|_| deployment.step(&art).unwrap()));
    assert_eq!(deployment.phase, DeploymentPhase::Returned);
    assert_eq!(deployment.colors, [0; 64]);
    let saved_ticks = deployment.ticks;
    assert!(deployment.step(&art).unwrap());
    assert_eq!(deployment.ticks, saved_ticks);

    let mut wide = Deployment::new(record, banks, [0; 64], [0; 64], 0, 0);
    art.zoom[usize::from(region)][0] = ZoomParameters {
        columns: 33,
        rows: 14,
        scale: 65_536,
        scroll_delta: [0, 0],
    };
    let error = (0..1000).find_map(|_| wide.step(&art).err()).unwrap();
    assert!(error.to_string().contains("zoom sample bounds"));
    assert_eq!(wide.phase, DeploymentPhase::Finish { remaining: 1 });
}

#[test]
fn territory_zoom_rejects_a_short_destination_before_sampling() {
    use super::super::scale_region;

    let art = load(authored_territory()).unwrap();
    let mut tiles = [0; 32];
    let error = scale_region(&[], &mut tiles, art.zoom_parameters(0, 0)).unwrap_err();
    assert!(error.to_string().contains("invalid zoom surface"));
    assert_eq!(tiles, [0; 32]);
}

#[test]
fn territory_loader_rejects_gaps_and_overflows_in_shape_and_tile_ranges() {
    let fixtures = authored_territory();
    for (file, value, expected) in [
        (
            "shapes.tsv",
            &b"shape\tcolumns\trows\n0\t5\t2\n"[..],
            "territory shape dimensions",
        ),
        (
            "shapes.tsv",
            &b"shape\tcolumns\trows\n1\t1\t3\n"[..],
            "territory shape ID",
        ),
        (
            "shapes.tsv",
            &b"shape\tcolumns\trows\n0\t2\t3\n"[..],
            "territory shape count",
        ),
        (
            "interior-modes.bin",
            &[0xf7; 20][..],
            "territory interior mode",
        ),
        (
            "zoom.tsv",
            &b"region\tstep\tx\ty\tscale\tcolumns\trows\n0\t2\t11\t16\t57101\t7\t9\n"[..],
            "territory zoom identity",
        ),
        (
            "zoom.tsv",
            &b"region\tstep\tx\ty\tscale\tcolumns\trows\n0\t0\t11\t16\t21937\t7\t9\n"[..],
            "territory zoom dimensions",
        ),
        (
            "00/interior.tsv",
            &b"x\ty\tshape\tfirst_tile\n32\t56\t0\t1\n"[..],
            "territory piece tile range",
        ),
        (
            "00/interior.tsv",
            &b"x\ty\tshape\tfirst_tile\n29\t56\t0\t0\n"[..],
            "territory alignment",
        ),
        (
            "00/interior.tsv",
            &b"x\ty\tshape\tfirst_tile\n288\t56\t0\t0\n"[..],
            "territory piece bounds",
        ),
        (
            "00/interior.tsv",
            &b"x\ty\tshape\tfirst_tile\n"[..],
            "territory group size",
        ),
        ("palette-normal.bin", &[0x71; 128][..], "briefing palette"),
    ] {
        let mut bad = fixtures.clone();
        bad.insert(file.into(), value.to_vec());
        let error = load(bad).unwrap_err();
        assert!(error.to_string().ends_with(expected), "{file}: {error}");
    }
    let mut missing_tile = fixtures;
    let key = "09/interior.tsv";
    let rows = std::str::from_utf8(&missing_tile[key]).unwrap();
    let (prefix, _) = rows.trim_end().rsplit_once('\n').unwrap();
    let shortened = format!("{prefix}\n").into_bytes();
    missing_tile.insert(key.into(), shortened);
    let tiles = &mut missing_tile.get_mut("09/interior.4bpp").unwrap();
    tiles.truncate(tiles.len() - 32);
    let error = load(missing_tile).unwrap_err();
    assert!(error.to_string().ends_with("territory tile count"));
}

#[test]
fn briefing_render_reports_invalid_fonts_and_missing_indicator_tiles() {
    use crate::{
        campaign::briefing::{BriefingFlow, Deployment, DeploymentPhase, MentatText, Phase},
        presentation::briefing::briefing,
        world::{scheduler::MissionSimulation, scripts::GameRandom, World},
    };

    let mut assets = test_fixtures::assets();
    let house = House::Atreides;
    let world = World::from_assets(&assets, house, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([18, 151, 79]), 0, u64::MAX);
    let mut flow = BriefingFlow::begin(&assets, &mut sim, house, 1, false, 0).unwrap();
    flow.phase = Phase::Text;
    let mut long_line = vec![b'R'; 39];
    long_line.push(b'.');
    flow.text = MentatText::new(vec![long_line], 0).unwrap();
    flow.text.shown = 1;
    briefing(&assets, &flow).unwrap();

    let font = std::mem::take(&mut assets.screens.title.font);
    assert!(briefing(&assets, &flow)
        .unwrap_err()
        .to_string()
        .contains("missing tile"));
    assets.screens.title.font = font;
    let record = *assets.campaign.briefing.record(house, 1).unwrap();
    let indicator = usize::from(record.indicator);
    let mut deployment =
        Deployment::new(record, flow.banks.clone(), flow.colors, flow.colors, 0, 0);
    let tiles = std::mem::take(&mut assets.campaign.briefing.territory.indicators[indicator]);
    flow.deployment = Some(deployment.clone());
    let art = &mut assets.campaign.briefing.houses[house.id()];
    let base_piece = art.pieces[0];
    art.pieces.resize(41, base_piece);
    art.pieces[40].tile = TileRef(0xc700);
    assert!(briefing(&assets, &flow)
        .unwrap_err()
        .to_string()
        .contains("missing tile"));
    deployment.phase = DeploymentPhase::MapReveal;
    flow.deployment = Some(deployment);
    assert!(briefing(&assets, &flow)
        .unwrap_err()
        .to_string()
        .contains("missing tile"));
    assets.campaign.briefing.territory.indicators[indicator] = tiles;

    flow.deployment = None;
    let art = &mut assets.campaign.briefing.houses[house.id()];
    art.pieces[39].tile = TileRef(661);
    assert!(briefing(&assets, &flow)
        .unwrap_err()
        .to_string()
        .contains("Mentat base sprite range"));
}

#[test]
fn deployment_publishes_partial_tiles_and_switches_zoom_on_the_following_observation() {
    use super::super::{Deployment, DeploymentPhase::*};

    let art = load(authored_territory()).unwrap();
    let owners = std::array::from_fn(|i| 1 + (i % 3) as u8);
    let record = MapRecord {
        house: House::Ordos,
        stage: 4,
        region: 5,
        scroll: [0, 0],
        indicator: 0,
        focus: [125, 92],
        owners,
    };
    let mut state = Deployment::new(record, art.compose(owners).unwrap(), [0; 64], [0; 64], 0, 0);
    let mut last_map = state.banks.clone();
    let mut redraw_target = last_map.clone();
    let mut map_slices = 0usize;
    let mut redraws = 0;
    let mut focus_clears = 0;
    let mut zoom_slices = 0;
    let mut zoom_waits = 0;
    let mut overlaps = false;
    let mut special_region = false;
    for _ in 0..1000 {
        let phase = state.phase;
        let done = state.step(&art).unwrap();
        overlaps |= state
            .published
            .iter()
            .flatten()
            .filter(|region| region.moving)
            .count()
            > 1;
        match phase {
            RegionUpload { next, slot } => {
                redraws += 1;
                if next == 7 {
                    assert_eq!(slot, 2);
                    special_region = true;
                }
                last_map = state.banks.clone();
                redraw_target = art.compose_mask(owners, state.mask).unwrap();
                map_slices = 0;
            }
            Position { remaining: 1 } => {
                focus_clears += 1;
                last_map = state.banks.clone();
                redraw_target = TerritoryBanks {
                    tiles: std::array::from_fn(|_| vec![0; BANK_BYTES]),
                };
                map_slices = 0;
            }
            Redraw { .. } | FocusClear => {
                map_slices += 1;
                let cursor = map_slices * 4_488;
                for bank in 0..2 {
                    let published = cursor.saturating_sub(bank * BANK_BYTES).min(BANK_BYTES);
                    assert_eq!(
                        state.banks.tiles[bank][..published],
                        redraw_target.tiles[bank][..published]
                    );
                    assert_eq!(
                        state.banks.tiles[bank][published..],
                        last_map.tiles[bank][published..]
                    );
                }
                let finished = !matches!(state.phase, Redraw { .. } | FocusClear);
                assert_eq!(finished, cursor >= 2 * BANK_BYTES);
            }
            InitialZoomUpload => {
                zoom_slices += 1;
                let zoom = state.zoom.as_ref().unwrap();
                let published = (zoom_slices * 4_488).min(BANK_BYTES);
                assert_eq!(
                    zoom.displayed_tiles()[..published],
                    zoom.tiles[0][..published]
                );
                assert!(zoom.displayed_tiles()[published..]
                    .iter()
                    .all(|&value| value == 0));
                assert_eq!(zoom.displayed_step, None);
                assert_eq!(
                    matches!(state.phase, InitialZoomUpload),
                    published < BANK_BYTES
                );
            }
            Zoom { step } => {
                zoom_waits += 1;
                let zoom = state.zoom.as_ref().unwrap();
                let published = zoom_waits % 5 == 0;
                assert_eq!(state.phase == phase, !published);
                let displayed = if published {
                    Some(step - 1)
                } else {
                    step.checked_sub(2)
                };
                assert_eq!(zoom.displayed_step, displayed);
                if published {
                    assert_eq!(zoom.displayed_tiles(), zoom.tiles[zoom.displayed]);
                }
            }
            _ => {}
        }
        if done {
            break;
        }
    }
    assert_eq!(state.phase, Returned);
    assert_eq!(redraws, 9);
    assert_eq!(focus_clears, 1);
    assert_eq!(zoom_waits, 16 * 5);
    assert!(overlaps && special_region);
}
