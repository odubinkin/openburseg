//! Logical hit areas for Settings, its confirmation prompt, and the password keyboard.

use super::*;

impl PauseMenu {
    /// Apply pointer selection to the interactive screen before polling buttons.
    /// - `assets` Menu assets and navigation geometry.
    /// - `simulation` The paused mission receiving selection feedback.
    /// - `point` The pointer in logical screen coordinates.
    pub(super) fn point_at(
        &mut self, assets: &GameAssets, simulation: &mut MissionSimulation, point: (i32, i32),
    ) {
        if self.confirmation_wait.is_some() || self.password.accepted_wait != 0 {
            return;
        }
        let (x, y) = point;
        match self.screen {
            Screen::Options if (12..308).contains(&x) => {
                let count = if self.startup { 6 } else { 8 };
                let offsets = assets.screens.menu.scroll.iter().scan(36, |row, &gap| {
                    *row += gap as i16;
                    Some(*row)
                });
                if let Some((index, row)) = std::iter::once(36)
                    .chain(offsets)
                    .take(count)
                    .enumerate()
                    .filter(|&(_, row)| (i32::from(row) - 4..i32::from(row) + 12).contains(&y))
                    .min_by_key(|&(_, row)| i32::from(row).abs_diff(y))
                {
                    self.option = index as u8;
                    self.cursor_y = row;
                    self.option_motion = 0;
                }
            }
            Screen::Confirmation(_) if (104..240).contains(&x) && (123..151).contains(&y) => {
                let target = if x < 172 { 112 } else { 180 };
                if self.confirmation_x != target {
                    self.confirmation_x = target;
                    self.confirmation_motion = 0;
                    simulation.pause_cue(assets, Cue::Direct(25));
                }
            }
            Screen::Password if (76..236).contains(&x) && (44..92).contains(&y) => {
                let row = ((y - 44) / 16) as u8;
                let column = ((x - 76) / 16) as u8;
                if self.password.point_at(row, column) {
                    simulation.pause_cue(assets, Cue::Direct(25));
                }
            }
            _ => {}
        }
    }
}
