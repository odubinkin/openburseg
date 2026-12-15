//! Password character selection, editing, and campaign destination validation.

use super::*;

/// The password editor used by the password module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PasswordEditor {
    /// The buffer stored for this password editor.
    pub buffer: [u8; 10],
    /// The current pointer position or cursor state.
    pub cursor: u8,
    /// The column to read or update.
    pub column: u8,
    /// The row to read or update.
    pub row: u8,
    /// The accepted wait stored for this password editor.
    pub accepted_wait: u8,
    /// Whether version visible applies to this password editor.
    pub version_visible: bool,
    /// The repeat stored for this password editor.
    repeat: u8,
    /// The previous key stored for this password editor.
    previous_key: Key,
    /// The accepted associated with this password editor, when present.
    accepted: Option<Outcome>,
}
impl PasswordEditor {
    /// Obtain the character for the password editor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the character.
    pub fn character(&self, assets: &GameAssets) -> u8 {
        assets.screens.menu.keyboard[usize::from(self.row) * 10 + usize::from(self.column)]
    }
    /// Submit the selected.
    ///
    /// Returns whether the selected test or action succeeded.
    pub fn submit_selected(&self) -> bool {
        self.row == 2 && self.column >= 8
    }
    /// Apply the normalize operation to the password editor.
    fn normalize(&mut self) {
        if self.submit_selected() {
            self.column = 8;
        }
    }
    /// Move the cursor.
    ///
    /// - `key` The input key whose action is being handled.
    ///
    /// Returns whether the cursor test or action succeeded.
    pub fn move_cursor(&mut self, key: Key) -> bool {
        match key {
            Key::Up if self.row > 0 => self.row -= 1,
            Key::Down if self.row < 2 => self.row += 1,
            Key::Left if self.column == 0 => {
                self.column = 9;
                self.row = (self.row + 2) % 3;
            }
            Key::Left => self.column -= 1,
            Key::Right if self.submit_selected() => {
                self.column = 0;
                self.row = 0;
            }
            Key::Right if self.column == 9 => {
                self.column = 0;
                if self.row == 2 {
                    return false;
                }
                self.row += 1;
            }
            Key::Right => self.column += 1,
            _ => return false,
        }
        self.normalize();
        true
    }
    /// The source cursor can edit inside the existing buffer. A left
    /// arrow does not discard the characters to its right.
    ///
    /// - `character` The character used by this operation.
    ///
    /// Returns whether the edit test or action succeeded.
    pub fn edit(&mut self, character: u8) -> bool {
        let i = usize::from(self.cursor);
        let changed = match character {
            b'<' if i != 0 => {
                self.cursor -= 1;
                true
            }
            b'>' if i < 10 && self.buffer[i] != 0 => {
                self.cursor += 1;
                true
            }
            b'A'..=b'Z' if i < 10 => {
                self.buffer[i] = character;
                self.cursor += 1;
                if self.cursor == 10 {
                    self.row = 2;
                    self.column = 8;
                }
                true
            }
            _ => false,
        };
        if i < 10 || character == b'<' {
            self.version_visible = false;
        }
        changed
    }
    /// Apply the submit operation to the password editor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `startup` Whether startup applies to this operation.
    fn submit(&mut self, assets: &GameAssets, simulation: &mut MissionSimulation, startup: bool) {
        self.accepted = assets
            .campaign
            .password_destination(&self.buffer)
            .map(|(house, stage)| Outcome::Reload { house, stage });
        if self.accepted.is_none() {
            match assets.campaign.special_password(&self.buffer) {
                Some(SpecialPassword::Reveal) => {
                    if let Some(world) = simulation.world_mut() {
                        world.hide_shroud = !world.hide_shroud;
                    }
                }
                Some(SpecialPassword::Credits) if !startup => {
                    if let Some(world) = simulation.world_mut() {
                        world.houses[world.mission.house.id()].credits = 25000;
                        world.credit_floor = 25000;
                    }
                }
                Some(SpecialPassword::Version) => self.version_visible = true,
                Some(SpecialPassword::Finale) if !startup => {
                    // A live mission has the selected owner required by the source.
                    self.accepted = Some(Outcome::EnterFinale);
                }
                Some(SpecialPassword::Debug) => simulation.toggle_debug(),
                Some(SpecialPassword::Finale | SpecialPassword::Credits) | None => {}
            }
        }
        if self.accepted.is_some() {
            self.accepted_wait = 50;
        }
        let draw = simulation.pause_random();
        let sound = match (self.accepted.is_some(), draw == 0) {
            (true, true) => 68,
            (true, false) => 67,
            (false, true) => 26,
            (false, false) => 76,
        };
        simulation.pause_cue(assets, Cue::Direct(sound));
    }
    /// Step the password editor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `key` The input key whose action is being handled.
    /// - `startup` Whether startup applies to this operation.
    ///
    /// Returns the step.
    pub(super) fn step(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        key: Key,
        startup: bool,
    ) -> Outcome {
        if self.accepted_wait != 0 {
            self.accepted_wait -= 1;
            if self.accepted_wait == 0 {
                return self.accepted.expect("accepted password");
            }
            return Outcome::Active;
        }
        match key {
            Key::Accept => {
                let character = self.character(assets);
                if character == b'!' {
                    self.submit(assets, simulation, startup);
                } else if character != 0 {
                    let changed = self.edit(character);
                    simulation.pause_cue(assets, Cue::Direct(if changed { 40 } else { 26 }));
                }
            }
            Key::Start => return Outcome::Resume,
            key if key.direction() => {
                if self.repeat == 0 {
                    if self.move_cursor(key) {
                        simulation.pause_cue(assets, Cue::Direct(25));
                        self.repeat = if key == self.previous_key { 8 } else { 25 };
                    }
                } else {
                    self.repeat -= 1;
                }
            }
            _ => self.repeat = 0,
        }
        self.previous_key = key;
        self.normalize();
        Outcome::Active
    }
}
