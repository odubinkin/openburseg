//! Campaign result resources and acknowledgement states.
//! No ROM or memory-image dependency: all maps, glyphs and sprite frames
//! are the individually exported resources.
mod result;
pub use result::{
    ending_music, BannerState, BannerTransition, CampaignEnding, MissionReport, ResultPhase,
    Transition,
};

pub mod briefing;
mod ceremony;
pub mod finale;
mod statistics;
#[cfg(test)]
pub(crate) mod tests;
use crate::{
    assets::{read, text, AssetError, AssetSource, GameAssets, Result},
    battlefield::sprites::SpriteFrame,
    mission::House,
    presentation::palette::{Palette, PaletteFade, MISSION_FADE_DELAY},
    screens::{PaletteSource, ScreenAssets},
    world::{control::Control, economy::MissionOutcome, scheduler::MissionSimulation, World},
};
pub use ceremony::{Ceremony, FlagAssets, FlagMotion};
pub(crate) use statistics::match_window;
pub use statistics::{
    bar_increment, elapsed_registers, scroll_samples, StatisticsProgress, StatisticsScreen,
};
use std::collections::BTreeMap;

/// Obtain the bad for the campaign.
///
/// - `s` Text supplied to the bad operation.
///
/// Returns the bad.
fn bad(s: &str) -> AssetError {
    AssetError::invalid(format!("campaign: {s}"))
}
/// Obtain the exact for the campaign.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
/// - `len` The number of elements to read or process.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
fn exact(root: &dyn AssetSource, path: &str, len: usize) -> Result<Vec<u8>> {
    let bytes = read(root, path)?;
    if bytes.len() != len {
        return Err(bad(path));
    }
    Ok(bytes.into_owned())
}
/// Obtain the words for the campaign.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
/// - `len` The number of elements to read or process.
///
/// Returns the resulting collection of `u16` records, or an error if the operation cannot complete.
fn words(root: &dyn AssetSource, path: &str, len: usize) -> Result<Vec<u16>> {
    Ok(exact(root, path, len * 2)?
        .chunks_exact(2)
        .map(|p| u16::from_be_bytes([p[0], p[1]]))
        .collect())
}
/// Obtain the palette for the campaign.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `path` The path to the file or directory.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn palette(root: &dyn AssetSource, path: &str) -> Result<[u16; 64]> {
    let values = words(root, path, 64)?;
    if values.iter().any(|&v| v & !0x0eee != 0) {
        return Err(bad(path));
    }
    Ok(values.try_into().unwrap())
}
/// Map width used by campaign.
pub const MAP_WIDTH: usize = 64;
/// Map height used by campaign.
pub const MAP_HEIGHT: usize = 28;
/// Map words used by campaign.
pub const MAP_WORDS: usize = MAP_WIDTH * MAP_HEIGHT;

/// Loaded banner resources used by this subsystem.
#[derive(Debug)]
pub struct BannerAssets {
    /// The maps stored for this banner assets.
    pub maps: [Vec<u16>; 4],
    /// The sprite tiles stored for this banner assets.
    pub sprite_tiles: Vec<u8>,
    /// The frame to render, decode, or advance.
    pub frame: SpriteFrame,
    /// The sprite palette stored for this banner assets.
    pub sprite_palette: [u16; 16],
    /// The fade palette stored for this banner assets.
    pub fade_palette: [u16; 16],
    /// The screen selector stored for this banner assets.
    pub screen_selector: u8,
}

impl BannerAssets {
    /// Load the observations.
    ///
    /// - `screens` The screens used by this operation.
    ///
    /// Returns the observations.
    fn load_observations(&self, screens: &ScreenAssets) -> u16 {
        let selector = screens.screens[usize::from(self.screen_selector)];
        // Each compressed chunk is published before its scratch is reused,
        // followed by one background map and one background palette.
        screens.tiles[&selector.tile_bank].chunks.len() as u16 + 2
    }

    /// Obtain the background palette for the banner assets.
    ///
    /// - `screens` The screens used by this operation.
    ///
    /// Returns the indexed color palette, or an error if the operation cannot complete.
    pub(crate) fn background_palette(&self, screens: &ScreenAssets) -> Result<Palette> {
        let selector = screens.screens[usize::from(self.screen_selector)];
        let PaletteSource::Fixed(bank) = selector.palette else {
            return Err(bad("banner background palette"));
        };
        screens
            .palettes
            .get(&bank)
            .and_then(|colors| colors.as_slice().try_into().ok())
            .ok_or_else(|| bad("banner background colors"))
    }
}

/// The possible special password values used by campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpecialPassword {
    /// The finale alternative for special password.
    Finale,
    /// The reveal alternative for special password.
    Reveal,
    /// The credits alternative for special password.
    Credits,
    /// The debug alternative for special password.
    Debug,
    /// The version alternative for special password.
    Version,
}

/// Loaded campaign resources used by this subsystem.
#[derive(Debug)]
pub struct CampaignAssets {
    /// The briefing stored for this campaign assets.
    pub briefing: briefing::BriefingAssets,
    /// The banners stored for this campaign assets.
    pub banners: [BannerAssets; 2],
    /// The flag stored for this campaign assets.
    pub flag: FlagAssets,
    /// The statistics tiles stored for this campaign assets.
    pub statistics_tiles: Vec<u8>,
    /// The statistics backgrounds stored for this campaign assets.
    pub statistics_backgrounds: [Vec<u16>; 3],
    /// The statistics window stored for this campaign assets.
    pub statistics_window: Vec<u16>,
    /// The password window stored for this campaign assets.
    pub password_window: Vec<u16>,
    /// The statistics palette stored for this campaign assets.
    pub statistics_palette: [u16; 64],
    /// The ranks stored for this campaign assets.
    ranks: Vec<(u16, [u8; 17])>,
    /// The final rank stored for this campaign assets.
    final_rank: [u8; 17],
    /// The passwords stored for this campaign assets.
    passwords: BTreeMap<(u16, u8), [u8; 10]>,
    /// The special passwords stored for this campaign assets.
    special_passwords: BTreeMap<[u8; 10], SpecialPassword>,
    /// The house labels stored for this campaign assets.
    pub house_labels: [[u8; 9]; 3],
}
impl CampaignAssets {
    /// Load the campaign assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the campaign assets on success, or the error that prevented it from being created.
    pub fn load(root: &dyn AssetSource) -> Result<Self> {
        let load_banner = |won: bool| -> Result<BannerAssets> {
            let name = if won { "victory" } else { "defeat" };
            let selector = if won { 11 } else { 9 };
            let dir = format!("campaign/result/{name}");
            let mut maps = vec![words(
                root,
                &format!("ui/screens/maps/{selector:02}.bin"),
                2048,
            )?];
            for i in 1..4 {
                maps.push(words(root, &format!("{dir}/map-{i}.bin"), 2048)?);
            }
            for map in &mut maps {
                map.truncate(MAP_WORDS);
            }
            let frame = SpriteFrame::decode(&read(root, &format!("{dir}/banner.frame"))?, false)?;
            for piece in &frame.pieces {
                let start = usize::from(piece.tile.id());
                if start < 1408 || start + piece.columns() * piece.rows() > 1436 {
                    return Err(bad("banner sprite range"));
                }
            }
            let colors = read(root, &format!("{dir}/palette.bin"))?;
            let (visible, retained) = match colors.len() {
                64 => colors.split_at(32),
                128 => (&colors[..32], &colors[96..]),
                _ => return Err(bad("banner palette length")),
            };
            let color_line = |bytes: &[u8]| {
                std::array::from_fn(|i| {
                    u16::from_be_bytes([bytes[2 * i], bytes[2 * i + 1]]) & 0x0eee
                })
            };
            Ok(BannerAssets {
                maps: maps.try_into().unwrap(),
                sprite_tiles: exact(root, &format!("{dir}/banner.4bpp"), 896)?,
                frame,
                sprite_palette: color_line(visible),
                fade_palette: color_line(retained),
                screen_selector: selector,
            })
        };
        let dir = "campaign/statistics";
        let mut statistics_tiles = Vec::new();
        for i in 0..7 {
            statistics_tiles.extend(exact(root, &format!("{dir}/tiles-{i}.4bpp"), 4096)?);
        }
        let mut backgrounds = Vec::new();
        for i in 0..3 {
            backgrounds.push(words(
                root,
                &format!("{dir}/background-{i}.bin"),
                MAP_WORDS,
            )?);
        }
        let mut ranks = Vec::new();
        let mut final_rank = None;
        let rank_text = text(root, &format!("{dir}/ranks.tsv"))?;
        for line in rank_text.lines().skip(1) {
            let (limit, label) = line.split_once('\t').ok_or_else(|| bad("rank row"))?;
            let label: [u8; 17] = label
                .as_bytes()
                .try_into()
                .map_err(|_| bad("rank label width"))?;
            if limit == "campaign-victory" {
                final_rank = Some(label);
            } else {
                ranks.push((limit.parse::<u16>().map_err(|_| bad("rank limit"))?, label));
            }
        }
        if ranks.len() != 8
            || ranks.windows(2).any(|w| w[0].0 >= w[1].0)
            || ranks.last().is_none_or(|r| r.0 != u16::MAX)
        {
            return Err(bad("rank thresholds"));
        }
        let mut passwords = BTreeMap::new();
        let mut special_passwords = BTreeMap::new();
        let password_text = text(root, &format!("{dir}/passwords.tsv"))?;
        for line in password_text.lines().skip(1) {
            let row: Vec<_> = line.split('\t').collect();
            if row.len() != 4 {
                return Err(bad("password row"));
            }
            let code: [u8; 10] = row[0]
                .as_bytes()
                .try_into()
                .map_err(|_| bad("password width"))?;
            if !code.iter().all(u8::is_ascii_uppercase) {
                return Err(bad("password characters"));
            }
            if row[1] != "campaign" {
                let action = match row[1] {
                    "finale" => SpecialPassword::Finale,
                    "reveal" => SpecialPassword::Reveal,
                    "credits" => SpecialPassword::Credits,
                    "debug" => SpecialPassword::Debug,
                    "version" => SpecialPassword::Version,
                    _ => return Err(bad("password effect")),
                };
                if row[2] != "-"
                    || row[3] != "-"
                    || special_passwords.insert(code, action).is_some()
                {
                    return Err(bad("special password entry"));
                }
                continue;
            }
            let house = row[2].parse::<u16>().map_err(|_| bad("password house"))?;
            let stage = row[3].parse::<u8>().map_err(|_| bad("password stage"))?;
            if house >= 3
                || !(2..=9).contains(&stage)
                || !code.iter().all(u8::is_ascii_uppercase)
                || passwords.insert((house, stage), code).is_some()
            {
                return Err(bad("password entry"));
            }
        }
        if passwords.len() != 24
            || special_passwords.len() != 5
            || special_passwords
                .values()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != 5
            || passwords
                .values()
                .any(|code| special_passwords.contains_key(code))
            || passwords
                .values()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != 24
        {
            return Err(bad("password table size or uniqueness"));
        }
        let labels = exact(root, &format!("{dir}/house-labels.bin"), 27)?;
        Ok(Self {
            briefing: briefing::BriefingAssets::load(root)?,
            banners: [load_banner(false)?, load_banner(true)?],
            flag: FlagAssets::load(root)?,
            statistics_tiles,
            statistics_backgrounds: backgrounds.try_into().unwrap(),
            statistics_window: words(root, &format!("{dir}/window.bin"), MAP_WORDS)?,
            password_window: words(root, &format!("{dir}/password-window.bin"), MAP_WORDS)?,
            statistics_palette: palette(root, &format!("{dir}/palette.bin"))?,
            ranks,
            final_rank: final_rank.ok_or_else(|| bad("final rank"))?,
            passwords,
            special_passwords,
            house_labels: std::array::from_fn(|i| labels[i * 9..i * 9 + 9].try_into().unwrap()),
        })
    }
    /// Obtain the rank for the campaign assets.
    ///
    /// - `score` The score used by this operation.
    /// - `won` Whether won applies to this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    pub fn rank(&self, score: u16, won: bool, stage: u8) -> Result<[u8; 17]> {
        if won && stage == 9 {
            return Ok(self.final_rank);
        }
        self.ranks
            .iter()
            .find(|(limit, _)| score < *limit)
            .map(|(_, r)| *r)
            .ok_or_else(|| bad("score outside source rank table"))
    }
    /// Obtain the special password for the campaign assets.
    ///
    /// - `code` The code used by this operation.
    ///
    /// Returns the special password if it is available.
    pub fn special_password(&self, code: &[u8; 10]) -> Option<SpecialPassword> {
        self.special_passwords.get(code).copied()
    }
    /// Inverse of the extracted campaign password table. No code is generated.
    ///
    /// - `code` The code used by this operation.
    ///
    /// Returns the password destination if it is available.
    pub fn password_destination(&self, code: &[u8; 10]) -> Option<(House, u8)> {
        self.passwords
            .iter()
            .find_map(|(&(house, stage), candidate)| {
                (candidate == code)
                    .then(|| (House::from_id(house).expect("validated house"), stage))
            })
    }
    /// Obtain the password for the campaign assets.
    ///
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the password if it is available.
    pub fn password(&self, house: House, stage: u8) -> Option<[u8; 10]> {
        self.passwords.get(&(house.id() as u16, stage)).copied()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl CampaignAssets {
    /// Construct authored campaign graphics and settings.
    ///
    /// Returns the in-memory campaign assets.
    pub(crate) fn synthetic() -> Self {
        use crate::test_fixtures::{
            palette, sprite_frame, CREDITS_TRIAL_CODE, DEBUG_TRIAL_CODE, END_TRIAL_CODE,
            REVEAL_TRIAL_CODE, VERSION_TRIAL_CODE,
        };

        let colors = palette();
        Self {
            briefing: briefing::BriefingAssets::synthetic(),
            banners: std::array::from_fn(|index| BannerAssets {
                maps: std::array::from_fn(|i| vec![1 + (index + i) as u16; MAP_WORDS]),
                sprite_tiles: vec![0x25 + index as u8; 32],
                frame: sprite_frame(1408),
                sprite_palette: colors[..16].try_into().unwrap(),
                fade_palette: colors[16..32].try_into().unwrap(),
                screen_selector: 0,
            }),
            flag: FlagAssets {
                frames: std::array::from_fn(|i| sprite_frame(2000 + i as u16)),
                positions: [[32, 16], [40, 24], [56, 20], [64, 28]],
                velocities: [[2, 1], [-3, 1], [1, -2], [3, -1]],
                palettes: [1, 2, 3, 1, 2, 3],
            },
            statistics_tiles: vec![0x46; 3 * 32],
            statistics_backgrounds: std::array::from_fn(|i| vec![i as u16; MAP_WORDS]),
            statistics_window: vec![1; MAP_WORDS],
            password_window: vec![1; MAP_WORDS],
            statistics_palette: colors,
            ranks: vec![(u16::MAX, *b"NOVICE          \0")],
            final_rank: *b"EXPERT          \0",
            passwords: [((House::Ordos.id() as u16, 5), *b"TESTORDOSE")].into(),
            special_passwords: [
                (END_TRIAL_CODE, SpecialPassword::Finale),
                (REVEAL_TRIAL_CODE, SpecialPassword::Reveal),
                (CREDITS_TRIAL_CODE, SpecialPassword::Credits),
                (VERSION_TRIAL_CODE, SpecialPassword::Version),
                (DEBUG_TRIAL_CODE, SpecialPassword::Debug),
            ]
            .into(),
            house_labels: [*b"RED    \0\0", *b"BLUE   \0\0", *b"GREEN  \0\0"],
        }
    }
}
