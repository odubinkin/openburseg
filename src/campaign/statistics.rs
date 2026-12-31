//! 026CE4..027330 logical statistics screen and password continuation.
//! Source tile numbers are retained, while addresses are normalized to
//! logical map rows and columns.
use super::{CampaignAssets, MissionReport, MAP_WIDTH, MAP_WORDS};

/// Obtain the bar increment for the statistics.
///
/// - `a` The first operand.
/// - `b` The second operand.
///
/// Returns the bar increment.
pub fn bar_increment(a: u16, b: u16) -> u16 {
    let max = a.max(b).min(65000);
    if max <= 168 {
        1
    } else {
        max / 168 + 1
    }
}
/// Obtain the elapsed registers for the statistics.
///
/// - `ticks` The number of logical ticks.
/// - `pal` Whether pal applies to this operation.
///
/// Returns the elapsed registers values in the order shown by the signature.
#[inline]
pub fn elapsed_registers(ticks: u32, pal: bool) -> (u32, u32) {
    let rate = if pal { 3000 } else { 3600 };
    let minutes = ticks / rate;
    if minutes < 32768 {
        return (minutes / 60, minutes % 60);
    }
    elapsed_registers_overflow(ticks, rate)
}

/// Reproduce the word overflow and sign extension of unusually long missions.
///
/// - `ticks` The number of logical ticks.
/// - `rate` The number of ticks per minute.
///
/// Returns the legacy hours and minutes words, sign-extended to 32 bits.
#[cold]
fn elapsed_registers_overflow(ticks: u32, rate: u32) -> (u32, u32) {
    let divu_ext = |value: u32, divisor: u32| {
        let q = value / divisor;
        let low = if q > 0xffff { value as u16 } else { q as u16 };
        low as i16 as i32 as u32
    };
    let hours = divu_ext(divu_ext(ticks, rate), 60);
    let product = (u32::from(hours as u16) * 60) as u16;
    let remaining = ticks.wrapping_sub(u32::from(product) * rate);
    (hours, divu_ext(remaining, rate))
}
/// Scroll the samples.
///
/// Returns the collection of samples.
pub fn scroll_samples() -> Vec<u16> {
    let (mut velocity, mut position) = (0x10000u32, 0u32);
    let mut out = Vec::new();
    while position < 0x700000 {
        out.push((position >> 16) as u16);
        velocity += 0x2000;
        position += velocity.min(0x100000);
    }
    while position < 0xe00000 {
        out.push((position >> 16) as u16);
        velocity -= 0x2000;
        position += velocity.max(0x10000);
    }
    out.push(224);
    out
}
/// Bar rows used by statistics.
const BAR_ROWS: [usize; 6] = [13, 14, 18, 19, 23, 24];
/// Apply the digits operation to the statistics.
///
/// - `map` The map to update.
/// - `row` The row to read or update.
/// - `col` The col used by this operation.
/// - `value` The value supplied for conversion or assignment.
/// - `width` The width of the requested area.
/// - `zeroes` Whether zeroes applies to this operation.
fn digits(map: &mut [u16], row: usize, col: usize, mut value: u16, width: usize, zeroes: bool) {
    for i in (0..width).rev() {
        map[row * MAP_WIDTH + col + i] = 0x4530 + value % 10;
        value /= 10;
        if !zeroes && value == 0 {
            break;
        }
    }
}
/// Apply the text operation to the statistics.
///
/// - `map` The map to update.
/// - `row` The row to read or update.
/// - `col` The col used by this operation.
/// - `bytes` The byte sequence to read, copy, or interpret.
fn text(map: &mut [u16], row: usize, col: usize, bytes: &[u8]) {
    for (i, &b) in bytes.iter().enumerate() {
        map[row * MAP_WIDTH + col + i] = 0x4500 + u16::from(b);
    }
}
/// Apply the count operation to the statistics.
///
/// - `map` The map to update.
/// - `index` The zero-based index into the relevant sequence.
/// - `value` The value supplied for conversion or assignment.
fn count(map: &mut [u16], index: u8, value: u16) {
    digits(map, BAR_ROWS[usize::from(index)], 32, value, 5, false);
}
/// Apply the bar operation to the statistics.
///
/// - `map` The map to update.
/// - `index` The zero-based index into the relevant sequence.
/// - `width` The width of the requested area.
/// - `value` The value supplied for conversion or assignment.
fn bar(map: &mut [u16], index: u8, width: u16, value: u16) {
    let style = if index.is_multiple_of(2) {
        0x500
    } else {
        0x2500
    };
    let offset = BAR_ROWS[usize::from(index)] * MAP_WIDTH + 10;
    bar_tiles(&mut map[offset..], style, width);
    count(map, index, value);
}

/// Full and fractional tiles shared by both statistics screens.
/// - `row` Destination tiles starting at the left of the bar.
/// - `style` Tile attributes for the house.
/// - `width` Visible bar width in pixels.
fn bar_tiles(row: &mut [u16], style: u16, width: u16) {
    let full = usize::from(width / 8);
    row[..full].fill(style + 0x17);
    row[full] = style + 0x18 + (width & 7);
}

/// Draw each house against a common scale for this metric. Keep space for
/// - `map` Destination statistics tile map.
/// - `assets` Campaign house labels.
/// - `houses` House indices in display order.
/// - `first` First row of the comparison.
/// - `values` Metric totals indexed by house.
/// - `ticks` Elapsed animation ticks.
/// the exact total even when it exceeds the campaign's five-digit field.
fn comparison(
    map: &mut [u16],
    assets: &CampaignAssets,
    houses: &[u8],
    first: usize,
    values: [u64; 3],
    ticks: u32,
) {
    /// Time in ticks for a bar to reach its final width.
    const DURATION: u32 = 36;
    let maximum = houses
        .iter()
        .map(|&h| values[h as usize])
        .max()
        .unwrap_or(0);
    let digits = maximum.checked_ilog10().unwrap_or(0) as usize + 1;
    let pixels = (26 - digits.max(5)) * 8;
    for (index, &id) in houses.iter().enumerate() {
        let house = usize::from(id);
        let row = first + index;
        text(map, row, 1, &assets.house_labels[house]);
        let value = values[house];
        let elapsed = u128::from(ticks.min(DURATION));
        let scaled = u128::from(value) * elapsed;
        let shown = scaled / u128::from(DURATION);
        let width = (scaled * pixels as u128)
            .div_ceil(u128::from(maximum.max(1)) * u128::from(DURATION)) as u16;
        if width != 0 {
            bar_tiles(
                &mut map[row * MAP_WIDTH + 11..],
                0x500 + (u16::from(id) << 13),
                width,
            );
        }
        let number = shown.to_string();
        text(map, row, 38 - number.len(), number.as_bytes());
    }
}

/// Reserve an additional row per group when three houses compete.
/// - `assets` Campaign statistics graphics and labels.
/// - `view` Filtered observation containing final house totals.
/// - `ticks` Elapsed ticks since the window opened.
/// Returns the statistics tile map when final totals are available.
pub(crate) fn match_window(
    assets: &CampaignAssets,
    view: &crate::network::PlayerWorldView,
    ticks: u32,
) -> Option<Vec<u16>> {
    use crate::network::{DRAW, EMPTY};
    let totals = view.status.totals.as_ref()?;
    let winner = view.status.winner?;
    let houses: Vec<_> = view
        .settings
        .houses
        .iter()
        .copied()
        .filter(|&h| h != EMPTY)
        .collect();
    let mut map = vec![0; MAP_WORDS];
    let outcome: &[u8] = if winner == DRAW {
        b"DRAW"
    } else if winner == view.identity.seat {
        b"VICTORY"
    } else {
        b"DEFEAT"
    };
    text(&mut map, 3, 3, outcome);
    let seconds = view
        .tick
        .saturating_mul(if view.settings.fast { 16 } else { 20 })
        / 1000;
    let time = format!("TIME  {:02}:{:02}", seconds / 60, seconds % 60);
    text(&mut map, 3, 37 - time.len(), time.as_bytes());
    let title = if winner == DRAW {
        "NO WINNER".to_string()
    } else {
        let house = view.settings.houses[winner as usize] as usize;
        format!(
            "{} WINS",
            String::from_utf8_lossy(&assets.house_labels[house]).trim_end_matches([' ', '\0'])
        )
    };
    let (winner_row, headings) = if houses.len() == 3 {
        (5, [8, 14, 20])
    } else {
        (7, [11, 16, 21])
    };
    text(
        &mut map,
        winner_row,
        (40 - title.len()) / 2,
        title.as_bytes(),
    );
    // Preserve the original spice caption.
    let spice = headings[0] * MAP_WIDTH;
    map[spice..spice + 40]
        .copy_from_slice(&assets.statistics_window[11 * MAP_WIDTH..11 * MAP_WIDTH + 40]);
    // Older recordings contain victim totals and cannot identify attackers.
    let captions = if view.settings.rules >= crate::network::KILL_RULES {
        ["UNITS DESTROYED BY", "STRUCTURES DESTROYED BY"]
    } else {
        ["UNITS LOST BY", "STRUCTURES LOST BY"]
    };
    for (row, caption) in headings[1..].iter().copied().zip(captions) {
        for (i, b) in caption.bytes().enumerate() {
            map[row * MAP_WIDTH + (40 - caption.len()) / 2 + i] = 0x6500 + u16::from(b);
        }
    }
    for (group, values) in [
        totals.each_ref().map(|h| h.income),
        totals.each_ref().map(|h| u64::from(h.unit_kills)),
        totals.each_ref().map(|h| u64::from(h.structure_kills)),
    ]
    .into_iter()
    .enumerate()
    {
        comparison(
            &mut map,
            assets,
            &houses,
            headings[group] + 2,
            values,
            ticks.saturating_sub(group as u32 * 42),
        );
    }
    Some(map)
}

/// The possible statistics progress values used by statistics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatisticsProgress {
    /// The revealing alternative for statistics progress.
    Revealing {
        /// Whether password applies to this revealing.
        password: bool,
        /// The zero-based index into the relevant sequence.
        index: u16,
    },
    /// The bar alternative for statistics progress.
    Bar {
        /// The zero-based index into the relevant sequence.
        index: u8,
        /// The tiles stored for this bar.
        tiles: u16,
        /// The displayed stored for this bar.
        displayed: u16,
    },
    /// The bar pause alternative for statistics progress.
    BarPause {
        /// The zero-based index into the relevant sequence.
        index: u8,
        /// The waits left stored for this bar pause.
        waits_left: u8,
    },
    /// The copy pause alternative for statistics progress.
    CopyPause,
    /// The waiting for acknowledgement alternative for statistics progress.
    WaitingForAcknowledgement,
    /// The password alternative for statistics progress.
    Password,
    /// The returned alternative for statistics progress.
    Returned,
}
/// The statistics screen used by the statistics module.
#[derive(Debug, Clone)]
pub struct StatisticsScreen {
    /// The accumulated report of the operation.
    pub report: MissionReport,
    /// The progress stored for this statistics screen.
    pub progress: StatisticsProgress,
    /// The background stored for this statistics screen.
    pub background: Vec<u16>,
    /// The window stored for this statistics screen.
    pub window: Vec<u16>,
    /// The foreground stored for this statistics screen.
    pub foreground: Vec<u16>,
    /// The scroll vertical coordinate stored for this statistics screen.
    pub scroll_y: u16,
    /// The displayed counts stored for this statistics screen.
    pub displayed_counts: [Option<u16>; 6],
    /// The bar widths stored for this statistics screen.
    pub bar_widths: [Option<u16>; 6],
    /// Whether password visible applies to this statistics screen.
    pub password_visible: bool,
    /// The samples stored for this statistics screen.
    samples: Vec<u16>,
    /// The accumulator stored for this statistics screen.
    accumulator: u16,
    /// The sound counter stored for this statistics screen.
    sound_counter: u16,
}
impl StatisticsScreen {
    /// Obtain the begin for the statistics screen.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `report` The accumulated report of the operation.
    ///
    /// Returns the constructed statistics screen.
    pub fn begin(assets: &CampaignAssets, report: MissionReport) -> Self {
        let mut window = assets.statistics_window.clone();
        digits(&mut window, 3, 9, report.score, 5, false);
        digits(&mut window, 3, 30, report.hours, 2, false);
        digits(&mut window, 3, 33, report.minutes, 2, true);
        text(&mut window, 7, 12, &report.rank);
        Self {
            background: assets.statistics_backgrounds[usize::from(report.stage % 3)].clone(),
            report,
            progress: StatisticsProgress::Revealing {
                password: false,
                index: 0,
            },
            window,
            foreground: vec![0; MAP_WORDS],
            scroll_y: 0,
            displayed_counts: [None; 6],
            bar_widths: [None; 6],
            password_visible: false,
            samples: scroll_samples(),
            accumulator: 0,
            sound_counter: 0,
        }
    }
    /// One observed display tick. Returns the original bar sound request.
    /// Input is accepted only at the two acknowledgement gates.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `ack` Whether ack applies to this operation.
    ///
    /// Returns whether the step test or action succeeded.
    pub fn step(&mut self, assets: &CampaignAssets, ack: bool) -> bool {
        let mut sound = false;
        self.progress = match self.progress {
            StatisticsProgress::Revealing { password, index } => {
                self.scroll_y = self.samples[usize::from(index)];
                let next = index + 1;
                if usize::from(next) < self.samples.len() {
                    StatisticsProgress::Revealing {
                        password,
                        index: next,
                    }
                } else if password {
                    StatisticsProgress::Password
                } else {
                    StatisticsProgress::Bar {
                        index: 0,
                        tiles: 0,
                        displayed: 0,
                    }
                }
            }
            StatisticsProgress::Bar { index, tiles, .. } => {
                let i = usize::from(index);
                let target = self.report.counts[i];
                let displayed = self.accumulator;
                bar(&mut self.window, index, tiles, displayed);
                self.bar_widths[i] = Some(tiles);
                self.displayed_counts[i] = Some(displayed);
                self.sound_counter = self.sound_counter.wrapping_add(1);
                sound = self.sound_counter & 3 == 0;
                self.accumulator = self.accumulator.wrapping_add(self.report.increments[i / 2]);
                if target > self.accumulator {
                    StatisticsProgress::Bar {
                        index,
                        tiles: tiles.wrapping_add(1),
                        displayed,
                    }
                } else {
                    count(&mut self.window, index, target);
                    self.displayed_counts[i] = Some(target);
                    StatisticsProgress::BarPause {
                        index,
                        waits_left: 11,
                    }
                }
            }
            StatisticsProgress::BarPause { index, waits_left } if waits_left > 1 => {
                StatisticsProgress::BarPause {
                    index,
                    waits_left: waits_left - 1,
                }
            }
            StatisticsProgress::BarPause { index: 5, .. } => {
                self.foreground.copy_from_slice(&self.window);
                StatisticsProgress::CopyPause
            }
            StatisticsProgress::CopyPause => {
                self.scroll_y = 0;
                StatisticsProgress::WaitingForAcknowledgement
            }
            StatisticsProgress::BarPause { index, .. } => {
                self.accumulator = 0;
                self.sound_counter = 0;
                StatisticsProgress::Bar {
                    index: index + 1,
                    tiles: 0,
                    displayed: 0,
                }
            }
            StatisticsProgress::WaitingForAcknowledgement if ack => {
                if let Some(password) = self.report.next_password {
                    self.window.clone_from(&assets.password_window);
                    text(&mut self.window, 12, 15, &password);
                    text(
                        &mut self.window,
                        8,
                        16,
                        &assets.house_labels[self.report.house.id()],
                    );
                    digits(
                        &mut self.window,
                        10,
                        22,
                        u16::from(self.report.stage),
                        1,
                        false,
                    );
                    self.password_visible = true;
                    StatisticsProgress::Revealing {
                        password: true,
                        index: 0,
                    }
                } else {
                    StatisticsProgress::Returned
                }
            }
            StatisticsProgress::Password if ack => StatisticsProgress::Returned,
            other => other,
        };
        sound
    }
}

#[cfg(test)]
mod match_tests {
    use super::*;

    #[test]
    fn bars_use_house_colors_common_scale_and_exact_counts() {
        let assets = crate::test_fixtures::assets();
        let render = |values, tick| {
            let mut rows = vec![0; MAP_WORDS];
            comparison(&mut rows, &assets.campaign, &[2, 0, 1], 0, values, tick);
            rows
        };
        let values = [100, 0, 200];
        let half = render(values, 18);
        let full = render(values, 36);
        assert_eq!(half[11 + 10], 0x451c);
        assert_eq!(full[11 + 20], 0x4517);
        assert_eq!(full[MAP_WIDTH + 11 + 10], 0x51c);
        assert_eq!(full[2 * MAP_WIDTH + 11], 0);
        assert_eq!(full[2 * MAP_WIDTH + 37], 0x4530);
        let large = render([0, 0, u64::MAX], u32::MAX);
        let number: Vec<_> = large[18..38].iter().map(|word| *word as u8).collect();
        assert_eq!(number, u64::MAX.to_string().as_bytes());
        assert_eq!(large[17], 0x4518);
    }
}
