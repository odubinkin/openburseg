//! Campaign table validation using authored resources.

use super::*;

#[test]
fn elapsed_registers_preserve_legacy_overflow_on_both_tick_rates() {
    let reference = |ticks, rate| {
        let divide = |value: u32, divisor| {
            let quotient = value / divisor;
            let low_word = if quotient > u32::from(u16::MAX) {
                value
            } else {
                quotient
            };
            low_word as i16 as i32 as u32
        };
        let hours = divide(divide(ticks, rate), 60);
        let consumed = u32::from((hours as u16).wrapping_mul(60)) * rate;
        (hours, divide(ticks.wrapping_sub(consumed), rate))
    };
    for (pal, rate) in [(true, 3000), (false, 3600)] {
        for minute in [0u32, 1, 59, 60, 61, 32767, 32768, 65535, 65536] {
            let boundary = minute * rate;
            for tick in [boundary.saturating_sub(1), boundary, boundary + rate - 1] {
                assert_eq!(
                    elapsed_registers(tick, pal),
                    reference(tick, rate),
                    "{pal}, {tick}"
                );
            }
        }
        assert_eq!(elapsed_registers(u32::MAX, pal), reference(u32::MAX, rate));
    }
}

use crate::{
    assets::{FileAssets, MemoryAssets},
    test_fixtures::ReplacedResource,
};

const RANKS: &str = "campaign/statistics/ranks.tsv";
const PASSWORDS: &str = "campaign/statistics/passwords.tsv";
const FULL_BANNER_PALETTE: &str = "campaign/result/defeat/palette.bin";

#[test]
fn result_bars_switch_to_scaled_steps_above_the_display_width() {
    assert_eq!(bar_increment(168, 122), 1);
    assert_eq!(bar_increment(122, 169), 2);
    assert_eq!(bar_increment(337, 211), 3);
    assert_eq!(bar_increment(90, u16::MAX), 65000 / 168 + 1);
}

pub(crate) fn authored_campaign_tables() -> Vec<(String, Vec<u8>)> {
    let mut tables = Vec::new();
    for index in 0..7 {
        let tiles = (0..4096)
            .map(|pixel| ((pixel * 17 + pixel / 29 + index * 31) & 255) as u8)
            .collect();
        tables.push((format!("campaign/statistics/tiles-{index}.4bpp"), tiles));
    }
    for index in 0..3 {
        let map = (0..MAP_WORDS)
            .flat_map(|cell| (37 + ((cell * 17 + index * 83) % 512) as u16).to_be_bytes())
            .collect();
        tables.push((format!("campaign/statistics/background-{index}.bin"), map));
    }
    let mut ranks = String::from("limit\tlabel\n");
    for limit in [80, 250, 560, 1000, 1900, 3100, 4200, u16::MAX] {
        ranks.push_str(&format!("{limit}\t{:<17}\n", format!("Trial rank {limit}")));
    }
    ranks.push_str("campaign-victory\tOUTPOST COMMANDER\n");
    tables.push((RANKS.into(), ranks.into_bytes()));
    tables.push((
        FULL_BANNER_PALETTE.into(),
        crate::test_fixtures::palette()
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect(),
    ));
    tables
}

pub(crate) fn malformed_campaign_resources() -> Vec<(&'static str, Vec<u8>, &'static str)> {
    let mut resources = Vec::new();
    for (row, message) in [
        ("5\tTOO SHORT", "rank label width"),
        ("5\tOUTPOST COMMANDER", "rank thresholds"),
    ] {
        resources.push((
            RANKS,
            format!("limit\tlabel\n{row}\n").into_bytes(),
            message,
        ));
    }
    for (row, message) in [
        ("DAYBREAKQZ\tcampaign\t0", "password row"),
        ("DAYBREAKqZ\tcampaign\t0\t3", "password characters"),
        ("DAYBREAKQZ\tunknown\t-\t-", "password effect"),
        ("DAYBREAKQZ\tfinale\t0\t-", "special password entry"),
        ("DAYBREAKQZ\tcampaign\t2\t1", "password entry"),
        (
            "DAYBREAKQZ\tcampaign\t2\t3",
            "password table size or uniqueness",
        ),
    ] {
        resources.push((
            PASSWORDS,
            format!("code\teffect\thouse\tstage\n{row}\n").into_bytes(),
            message,
        ));
    }
    resources.extend([
        (
            "campaign/result/defeat/banner.frame",
            [0u16, 11, 15, 3, 0, 1379, 7]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
            "banner sprite range",
        ),
        (
            "campaign/result/defeat/palette.bin",
            vec![0xd1; 68],
            "banner palette length",
        ),
        (
            "campaign/statistics/palette.bin",
            vec![0x93; 128],
            "campaign/statistics/palette.bin",
        ),
        (
            "ui/screens/maps/09.bin",
            vec![0x27; 41],
            "ui/screens/maps/09.bin",
        ),
        (
            "campaign/statistics/background-1.bin",
            vec![0x52; 27],
            "campaign/statistics/background-1.bin",
        ),
    ]);
    resources
}

#[test]
fn malformed_campaign_tables_fail_at_the_relevant_schema_boundary() {
    let mut base = MemoryAssets::default();
    for (name, bytes) in authored_campaign_tables() {
        base.insert(name, bytes).unwrap();
    }
    for (path, bytes, message) in malformed_campaign_resources() {
        let source = ReplacedResource {
            base: &base,
            path,
            bytes: &bytes,
        };
        let error = match path {
            RANKS | PASSWORDS => CampaignAssets::load(&source).unwrap_err(),
            "campaign/statistics/palette.bin" => palette(&source, path).unwrap_err(),
            _ => continue,
        };
        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
#[ignore = "requires locally extracted campaign artwork and statistics data"]
fn campaign_loading_rejects_malformed_banner_graphics() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let base = FileAssets(&root);
    for (path, bytes, message) in
        malformed_campaign_resources()
            .into_iter()
            .filter(|(path, _, _)| {
                path.starts_with("campaign/result/")
                    || path.starts_with("ui/screens/maps/")
                    || path.starts_with("campaign/statistics/background-")
            })
    {
        let error = CampaignAssets::load(&ReplacedResource {
            base: &base,
            path,
            bytes: &bytes,
        })
        .unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
    let (_, palette) = authored_campaign_tables()
        .into_iter()
        .find(|(path, _)| path == FULL_BANNER_PALETTE)
        .unwrap();
    let campaign = CampaignAssets::load(&ReplacedResource {
        base: &base,
        path: FULL_BANNER_PALETTE,
        bytes: &palette,
    })
    .unwrap();
    let colors = crate::test_fixtures::palette();
    assert_eq!(campaign.banners[0].sprite_palette, colors[..16]);
    assert_eq!(campaign.banners[0].fade_palette, colors[48..]);
}

#[test]
fn result_banner_requires_an_installed_fixed_palette() {
    let mut assets = crate::test_fixtures::assets();
    let banner = &assets.campaign.banners[0];
    let index = usize::from(banner.screen_selector);
    assets.screens.screens[index].palette = PaletteSource::Caller;
    let error = banner.background_palette(&assets.screens).unwrap_err();
    assert!(error.to_string().contains("banner background palette"));

    let bank = u8::MAX;
    assets.screens.screens[index].palette = PaletteSource::Fixed(bank);
    let error = banner.background_palette(&assets.screens).unwrap_err();
    assert!(error.to_string().contains("banner background colors"));
    let colors = crate::test_fixtures::palette();
    assets.screens.palettes.insert(bank, colors.to_vec());
    assert_eq!(banner.background_palette(&assets.screens).unwrap(), colors);
}
