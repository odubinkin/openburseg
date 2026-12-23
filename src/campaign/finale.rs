//! Campaign finale, using the extracted scene, palette ramps and credits.
//! Display ticks are independent of the completed mission's clock.
use crate::{
    assets::{AssetError, Result},
    mission::House,
    pause::{Controller, Key},
    screens::{FinaleAssets, ScreenAssets},
};

/// Credit columns used by finale.
pub const CREDIT_COLUMNS: usize = 40;
/// Credit rows used by finale.
pub const CREDIT_ROWS: usize = 32;

/// The possible origin values used by finale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The victory alternative for origin.
    Victory,
    /// The password alternative for origin.
    Password,
}

/// The possible fade values used by finale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fade {
    /// The victory prelude black alternative for fade.
    VictoryPreludeBlack,
    /// The black before scene alternative for fade.
    BlackBeforeScene,
    /// The scene alternative for fade.
    Scene,
    /// The white alternative for fade.
    White,
    /// The house alternative for fade.
    House,
    /// The black after credits alternative for fade.
    BlackAfterCredits,
}

/// Stages of the phase sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The fade stage of the sequence.
    Fade {
        /// The phase stored for this fade.
        phase: Fade,
        /// The waits left stored for this fade.
        waits_left: u16,
    },
    /// The scene loading stage of the sequence.
    SceneLoading {
        /// The remaining stored for this scene loading.
        remaining: usize,
    },
    /// The scene hold stage of the sequence.
    SceneHold {
        /// The remaining stored for this scene hold.
        remaining: u16,
    },
    /// The house hold stage of the sequence.
    HouseHold {
        /// The remaining stored for this house hold.
        remaining: u16,
    },
    /// The credits stage of the sequence.
    Credits,
    /// The reset requested stage of the sequence.
    ResetRequested,
}

/// The possible sound values used by finale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    /// The music alternative for sound.
    Music(u16),
    /// The classified alternative for sound.
    Classified(u8),
}

/// The credit line used by the finale module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditLine {
    /// The offset from the start of the relevant region or record.
    pub offset: usize,
    /// The row to read or update.
    pub row: usize,
    /// The column to read or update.
    pub column: usize,
    /// The glyphs stored for this credit line.
    pub glyphs: Vec<u16>,
}

/// The credits used by the finale module.
#[derive(Debug, Clone)]
pub struct Credits {
    /// The line stored for this credits.
    pub line: CreditLine,
    /// The scroll stored for this credits.
    pub scroll: u16,
    /// The pixels left stored for this credits.
    pub pixels_left: u8,
    /// The waits left stored for this credits.
    pub waits_left: u8,
    /// Whether can exit applies to this credits.
    pub can_exit: bool,
    /// The rows stored for this credits.
    pub rows: [[u16; CREDIT_COLUMNS]; CREDIT_ROWS],
    /// The current pointer position or cursor state.
    cursor: usize,
    /// The color stored for this credits.
    color: u8,
}
impl Credits {
    /// Obtain the begin for the credits.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    fn begin(assets: &FinaleAssets) -> Result<Self> {
        let mut credits = Self {
            line: CreditLine {
                offset: 0,
                row: 28,
                column: 0,
                glyphs: Vec::new(),
            },
            scroll: 0,
            pixels_left: 8,
            waits_left: 3,
            can_exit: false,
            rows: [[0; CREDIT_COLUMNS]; CREDIT_ROWS],
            cursor: 0,
            color: 3,
        };
        credits.draw(assets, 28)?;
        Ok(credits)
    }

    /// Obtain the draw for the credits.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `row` The row to read or update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn draw(&mut self, assets: &FinaleAssets, row: usize) -> Result<()> {
        // The source clears all 40 cells of the incoming row before
        // drawing. At NUL the same row is cleared and drawn again.
        self.rows[row].fill(0);
        for _ in 0..2 {
            let offset = self.cursor;
            let mut glyphs = Vec::new();
            loop {
                let ch = *assets
                    .credits
                    .get(self.cursor)
                    .ok_or_else(|| AssetError::invalid("credits cursor outside stream"))?;
                self.cursor += 1;
                match ch {
                    0 => {
                        self.can_exit = true;
                        self.cursor = assets.repeat_offset;
                        break;
                    }
                    10 => {
                        if glyphs.len() > CREDIT_COLUMNS {
                            return Err(AssetError::invalid("credits line too wide"));
                        }
                        let column = (CREDIT_COLUMNS - glyphs.len()) / 2;
                        self.rows[row][column..column + glyphs.len()].copy_from_slice(&glyphs);
                        self.line = CreditLine {
                            offset,
                            row,
                            column,
                            glyphs,
                        };
                        return Ok(());
                    }
                    255 => {
                        self.color = *assets
                            .credits
                            .get(self.cursor)
                            .filter(|&&v| v <= 3)
                            .ok_or_else(|| AssetError::invalid("invalid credits color"))?;
                        self.cursor += 1;
                    }
                    32..=126 => glyphs.push(0x480 | u16::from(ch) | (u16::from(self.color) << 13)),
                    _ => return Err(AssetError::invalid("invalid credits glyph")),
                }
            }
        }
        Err(AssetError::invalid("credits repeat has no line"))
    }

    /// Step the credits.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn step(&mut self, assets: &FinaleAssets) -> Result<()> {
        self.waits_left -= 1;
        if self.waits_left == 0 {
            self.waits_left = 3;
            self.scroll = self.scroll.wrapping_add(1);
            self.pixels_left -= 1;
            if self.pixels_left == 0 {
                self.pixels_left = 8;
                self.draw(assets, (self.line.row + 1) % CREDIT_ROWS)?;
            }
        }
        Ok(())
    }
}

/// The finale used by the finale module.
#[derive(Debug, Clone)]
pub struct Finale {
    /// The house selected for this operation.
    pub house: House,
    /// The origin relative to which coordinates are interpreted.
    pub origin: Origin,
    /// The phase stored for this finale.
    pub phase: Phase,
    /// The color palette used for selection or rendering.
    pub palette: [u16; 64],
    /// The current credit amount.
    pub credits: Option<Credits>,
    /// Whether scene visible applies to this finale.
    pub scene_visible: bool,
    /// The selected entity, cell, or other target.
    target: [u16; 64],
    /// The displayed fade palette associated with this finale, when present.
    displayed_fade_palette: Option<[u16; 64]>,
    /// Whether equal before applies to this finale.
    equal_before: bool,
    /// The delay stored for this finale.
    delay: u16,
    /// The controller stored for this finale.
    controller: Controller,
}
impl Finale {
    /// The native mission entry has no retained startup palette selector.
    /// Both callers finish the preceding screen in black; the victory
    /// caller performs the additional black prelude before the scene.
    /// The controller keeps the preceding screen's last poll through the
    /// fade and the entire first credits roll.
    ///
    /// - `house` The house selected for this operation.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `previous_buttons` The previous buttons for this update.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn begin(house: House, origin: Origin, previous_buttons: u8) -> Result<Self> {
        house.campaign_code()?;
        let mut state = Self {
            house,
            origin,
            phase: Phase::ResetRequested,
            palette: [0; 64],
            credits: None,
            scene_visible: false,
            target: [0; 64],
            displayed_fade_palette: None,
            equal_before: false,
            delay: 3,
            controller: Controller::new(previous_buttons),
        };
        state.fade(
            if origin == Origin::Victory {
                Fade::VictoryPreludeBlack
            } else {
                Fade::BlackBeforeScene
            },
            [0; 64],
        );
        Ok(state)
    }

    /// Apply the fade operation to the finale.
    ///
    /// - `phase` Current stage of the state machine.
    /// - `target` The selected entity, cell, or other target.
    fn fade(&mut self, phase: Fade, target: [u16; 64]) {
        self.target = target;
        self.pass(phase);
    }

    /// Apply the pass operation to the finale.
    ///
    /// - `phase` Current stage of the state machine.
    fn pass(&mut self, phase: Fade) {
        self.equal_before =
            crate::presentation::palette::palette_pass(&mut self.palette, &self.target);
        self.phase = Phase::Fade {
            phase,
            waits_left: self.delay,
        };
    }

    /// Apply the ramp operation to the finale.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `group` The group used by this operation.
    /// - `phase` Current stage of the state machine.
    fn ramp(&mut self, assets: &FinaleAssets, group: usize, phase: Fade) {
        let mut target = self.palette;
        let start = group * 10;
        target[1..10].copy_from_slice(&assets.palette_ramps[start + 1..start + 10]);
        self.displayed_fade_palette = Some(self.palette);
        self.fade(phase, target);
    }

    /// Display the palette.
    ///
    /// Returns the palette.
    pub fn display_palette(&self) -> &[u16; 64] {
        self.displayed_fade_palette
            .as_ref()
            .unwrap_or(&self.palette)
    }

    /// Advance one logical display observation. The first complete credits
    /// stream cannot be skipped; only subsequent input samples can exit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `buttons` The packed controller button state.
    ///
    /// Returns the step if available, or an error if the operation fails.
    pub fn step(&mut self, assets: &ScreenAssets, buttons: u8) -> Result<Option<Sound>> {
        match self.phase {
            Phase::Fade { phase, waits_left } => {
                if let Some(displayed) = &mut self.displayed_fade_palette {
                    *displayed = self.palette;
                }
                if waits_left > 1 {
                    self.phase = Phase::Fade {
                        phase,
                        waits_left: waits_left - 1,
                    };
                } else if !self.equal_before {
                    self.pass(phase);
                } else {
                    match phase {
                        Fade::VictoryPreludeBlack => self.fade(Fade::BlackBeforeScene, [0; 64]),
                        Fade::BlackBeforeScene => {
                            let selector = &assets.screens[8];
                            // The credits font has a separate wait before the
                            // scene's tiles, background map and palette.
                            let remaining = 1 + assets.tiles[&selector.tile_bank].chunks.len() + 2;
                            self.phase = Phase::SceneLoading { remaining };
                        }
                        Fade::Scene => {
                            self.phase = Phase::SceneHold { remaining: 150 };
                            return Ok(Some(Sound::Music(33)));
                        }
                        Fade::White => self.ramp(&assets.finale, self.house.id() + 1, Fade::House),
                        Fade::House => {
                            self.displayed_fade_palette = None;
                            self.palette[45..48].copy_from_slice(&[0xee, 0x66, 0]);
                            self.palette[61..64].copy_from_slice(&[0xeee, 0x666, 0]);
                            self.phase = Phase::HouseHold { remaining: 50 };
                        }
                        Fade::BlackAfterCredits => self.phase = Phase::ResetRequested,
                    }
                }
            }
            Phase::SceneLoading { remaining } => {
                if remaining > 1 {
                    self.phase = Phase::SceneLoading {
                        remaining: remaining - 1,
                    };
                } else {
                    let palette = assets
                        .palettes
                        .get(&7)
                        .ok_or_else(|| AssetError::invalid("finale palette"))?;
                    self.palette = palette
                        .as_slice()
                        .try_into()
                        .map_err(|_| AssetError::invalid("finale palette size"))?;
                    self.scene_visible = true;
                    self.fade(Fade::Scene, self.palette);
                }
            }
            Phase::SceneHold { remaining } => {
                if remaining > 1 {
                    self.phase = Phase::SceneHold {
                        remaining: remaining - 1,
                    };
                } else {
                    self.delay = 7;
                    self.ramp(&assets.finale, 0, Fade::White);
                    return Ok(Some(Sound::Classified(24)));
                }
            }
            Phase::HouseHold { remaining } => {
                if remaining > 1 {
                    self.phase = Phase::HouseHold {
                        remaining: remaining - 1,
                    };
                } else {
                    self.credits = Some(Credits::begin(&assets.finale)?);
                    self.phase = Phase::Credits;
                }
            }
            Phase::Credits => {
                let credits = self.credits.as_mut().expect("credits phase");
                if credits.can_exit && self.controller.sample(buttons, 0xf0) != Key::Idle {
                    // The exit queues its first black pass after the last
                    // credits publication. Hold those colors until VBlank.
                    self.displayed_fade_palette = Some(self.palette);
                    self.fade(Fade::BlackAfterCredits, [0; 64]);
                } else {
                    credits.step(&assets.finale)?;
                }
            }
            Phase::ResetRequested => {}
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_credits_report_draw_and_repeat_errors() {
        let mut assets = crate::test_fixtures::assets().screens.finale;
        let mut wide = vec![b'W'; CREDIT_COLUMNS + 1];
        wide.push(b'\n');
        assets.repeat_offset = 0;
        for (stream, message) in [
            (wide, "credits line too wide"),
            (vec![1], "invalid credits glyph"),
            (vec![0], "credits repeat has no line"),
        ] {
            assets.credits = stream;
            assert!(Credits::begin(&assets)
                .unwrap_err()
                .to_string()
                .contains(message));
        }
    }

    #[test]
    fn completed_finale_is_stable_across_additional_steps() {
        let assets = crate::test_fixtures::assets();
        let mut finale = Finale::begin(House::Atreides, Origin::Victory, 0).unwrap();
        finale.phase = Phase::ResetRequested;
        assert_eq!(finale.step(&assets.screens, 0).unwrap(), None);
        assert!(matches!(finale.phase, Phase::ResetRequested));
    }
}
