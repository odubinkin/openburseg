//! House selection during startup and campaign transitions.

use super::*;

/// The actual first house-selection screen. The subsequent mentat
/// introduction remains a separate campaign boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HouseChooser {
    /// The horizontal coordinate.
    pub x: i16,
    /// The motion stored for this house chooser.
    pub motion: i16,
    /// The logical tick at which to perform the operation.
    pub tick: u16,
    /// Whether cursor visible applies to this house chooser.
    cursor_visible: bool,
    /// The controller stored for this house chooser.
    controller: Controller,
    /// The record to process.
    pub(crate) entry: Option<HouseChooserEntry>,
    /// Whether retained mission callback applies to this house chooser.
    retained_mission_callback: bool,
}

/// The possible house chooser entry values used by house.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HouseChooserEntry {
    /// The fading alternative for house chooser entry.
    Fading(RasterFade),
    /// The opening black alternative for house chooser entry.
    OpeningBlack(u16),
    /// The cursor black alternative for house chooser entry.
    CursorBlack(u16),
    /// The cursor upload alternative for house chooser entry.
    CursorUpload,
    /// The screen upload alternative for house chooser entry.
    ScreenUpload(usize),
    /// The reveal alternative for house chooser entry.
    Reveal(u16),
}

impl HouseChooser {
    /// First horizontal coordinate used by house chooser.
    pub const FIRST_X: i16 = 32;

    /// Construct the house chooser with the supplied initial state.
    ///
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the constructed house chooser.
    pub fn new(held: u8) -> Self {
        Self {
            x: Self::FIRST_X,
            motion: 0,
            tick: 0,
            cursor_visible: false,
            controller: Controller::new(held),
            entry: None,
            retained_mission_callback: false,
        }
    }
    /// Obtain the begin for the house chooser.
    ///
    /// - `held` The controller buttons currently held.
    /// - `outgoing` The outgoing, if supplied.
    ///
    /// Returns the constructed house chooser.
    pub fn begin(held: u8, outgoing: Option<(Raster, Palette)>) -> Self {
        let mut chooser = Self::new(held);
        chooser.entry = Some(match outgoing {
            Some((raster, palette)) => {
                HouseChooserEntry::Fading(RasterFade::new(raster, palette, FadeDirection::Black))
            }
            None => HouseChooserEntry::OpeningBlack(MISSION_FADE_DELAY),
        });
        chooser
    }

    /// Begin the from mission.
    ///
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the constructed house chooser.
    pub fn begin_from_mission(held: u8) -> Self {
        let mut chooser = Self::begin(held, None);
        chooser.retained_mission_callback = true;
        chooser
    }

    /// Step the house chooser.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the step if it is available.
    pub fn step(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        held: u8,
    ) -> Option<House> {
        self.step_with_pointer(assets, simulation, held, None)
    }

    /// Advance the house chooser with an optional pointer position.
    /// - `assets` The loaded game assets.
    /// - `simulation` The simulation receiving chooser display ticks.
    /// - `held` The controller buttons currently held.
    /// - `pointer` The new pointer position in logical screen coordinates.
    /// Returns the confirmed house, if any.
    pub fn step_with_pointer(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        held: u8,
        pointer: Option<(i32, i32)>,
    ) -> Option<House> {
        use HouseChooserEntry::*;
        if let Some(entry) = self.entry.take() {
            if self.retained_mission_callback {
                simulation.retained_gameplay_display_tick();
            } else {
                simulation.pause_interrupt();
            }
            self.entry = match entry {
                Fading(mut fade) => {
                    if fade.observe() {
                        simulation.pause_cue(assets, Cue::DirectUngated(41));
                        Some(CursorBlack(MISSION_FADE_DELAY))
                    } else {
                        Some(Fading(fade))
                    }
                }
                OpeningBlack(1) => {
                    simulation.pause_cue(assets, Cue::DirectUngated(41));
                    Some(CursorBlack(MISSION_FADE_DELAY))
                }
                OpeningBlack(remaining) => Some(OpeningBlack(remaining - 1)),
                CursorBlack(1) => Some(CursorUpload),
                CursorBlack(remaining) => Some(CursorBlack(remaining - 1)),
                CursorUpload => {
                    self.retained_mission_callback = false;
                    simulation.house_choice_music(assets);
                    let screen = assets.screens.screens[0];
                    // The display is disabled for the selector's tile,
                    // map, palette and shared font publications.
                    let loads = assets.screens.tiles[&screen.tile_bank].chunks.len()
                        + 2
                        + usize::from(screen.shared_font);
                    Some(ScreenUpload(loads))
                }
                ScreenUpload(1) => Some(Reveal(MISSION_FADE_DELAY)),
                ScreenUpload(remaining) => Some(ScreenUpload(remaining - 1)),
                Reveal(1) => None,
                Reveal(remaining) => Some(Reveal(remaining - 1)),
            };
            return None;
        }
        if let Some((x, _)) =
            pointer.filter(|&(x, y)| (24..288).contains(&x) && (40..192).contains(&y))
        {
            let target = Self::FIRST_X + ((x - 24) / 88) as i16 * 88;
            if self.x != target {
                self.x = target;
                self.motion = 0;
                simulation.pause_cue(assets, Cue::Direct(25));
            }
        }
        // The chooser examines the raw direction/action mask, not the
        // general menu key priority. Horizontal motion wins over A/B/C;
        // Start alone and vertical direction bits never select a house.
        let buttons = self.controller.sample_buttons(held, 0xf0);
        let mut selected = None;
        if buttons & 12 != 0 && self.motion != 0 {
            // Keep the in-flight move; do not start a second one.
        } else if buttons & 4 != 0 && self.x > 32 {
            self.motion = -88;
        } else if buttons & 4 == 0 && buttons & 8 != 0 && self.x < 200 {
            self.motion = 88;
        } else if buttons & 0x70 != 0 {
            selected = match self.x {
                32 => Some(House::Atreides),
                120 => Some(House::Ordos),
                208 => Some(House::Harkonnen),
                _ => None,
            };
        }
        if self.motion != 0 {
            let delta = self.motion.signum() * 4;
            self.x += delta;
            self.motion -= delta;
            if self.motion == 0 {
                simulation.pause_cue(assets, Cue::Direct(25));
            }
        }
        self.tick = self.tick.wrapping_add(1);
        self.cursor_visible = true;
        simulation.pause_interrupt();
        if selected.is_some() {
            simulation.retain_house_chooser_ticks(self.tick);
            // The source queues acceptance after the chooser's interrupt.
            simulation.pause_cue(assets, Cue::Effect(38));
        }
        selected
    }
    /// Check the cursor visible condition for the house chooser.
    ///
    /// Returns whether the cursor visible test or action succeeded.
    pub(crate) fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }
    /// Obtain the cursor color for the house chooser.
    ///
    /// Returns the cursor color.
    pub fn cursor_color(&self) -> u8 {
        (((self.tick & 31) >> 3) as u8 + 1) * 17
    }
}
