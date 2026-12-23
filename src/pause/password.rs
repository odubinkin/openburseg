//! Password character selection, editing, and campaign destination validation.

use super::*;

/// The password editor used by the password module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PasswordEditor {
    /// Whether Back has focus instead of a keyboard key.
    pub(crate) back_selected: bool,
    /// Whether physical Enter should submit the typed password.
    pub(super) typed: bool,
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
    /// Top-left of the Back label, centered below the password field.
    pub(crate) const BACK_ORIGIN: (usize, usize) = (148, 136);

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
        !self.back_selected && self.row == 2 && self.column >= 8
    }
    /// Apply the normalize operation to the password editor.
    fn normalize(&mut self) {
        if self.submit_selected() {
            self.column = 8;
        }
    }
    /// Highlight a password key, including either half of the wide submit key.
    /// - `row` The logical keyboard row.
    /// - `column` The logical keyboard column.
    /// Returns whether the selected key changed.
    pub(super) fn point_at(&mut self, row: u8, column: u8) -> bool {
        let previous = (self.back_selected, self.row, self.column);
        self.back_selected = false;
        (self.row, self.column) = (row, column);
        self.normalize();
        self.repeat = 0;
        previous != (self.back_selected, self.row, self.column)
    }
    /// Move the cursor.
    ///
    /// - `key` The input key whose action is being handled.
    ///
    /// Returns whether the cursor test or action succeeded.
    pub fn move_cursor(&mut self, key: Key) -> bool {
        match key {
            Key::Up if self.back_selected => self.back_selected = false,
            _ if self.back_selected => return false,
            Key::Up if self.row > 0 => self.row -= 1,
            Key::Down if self.row < 2 => self.row += 1,
            Key::Down => self.back_selected = true,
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
                self.row += 1;
            }
            Key::Right => self.column += 1,
            _ => return false,
        }
        self.typed = false;
        self.normalize();
        true
    }
    /// Apply text from a physical keyboard to the password buffer.
    ///
    /// - `characters` Characters received from the platform text input queue.
    /// - `erase` Whether Backspace was pressed.
    /// Returns whether the displayed password changed.
    pub(super) fn type_text(
        &mut self,
        characters: impl IntoIterator<Item = char>,
        erase: bool,
    ) -> bool {
        let mut changed = false;
        if erase && self.cursor != 0 {
            self.cursor -= 1;
            let cursor = usize::from(self.cursor);
            self.buffer.copy_within(cursor + 1.., cursor);
            self.buffer[9] = 0;
            self.version_visible = false;
            changed = true;
        }
        for character in characters {
            if character.is_ascii_alphabetic() {
                changed |= self.edit(character.to_ascii_uppercase() as u8);
            }
        }
        if changed {
            self.typed = true;
            self.back_selected = false;
        }
        changed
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
            Key::Accept if self.back_selected => return Outcome::Resume,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        self, CREDITS_TRIAL_CODE, DEBUG_TRIAL_CODE, REVEAL_TRIAL_CODE, VERSION_TRIAL_CODE,
    };
    use crate::world::{scripts::GameRandom, World};

    #[test]
    fn password_special_actions_use_authored_codes_and_only_award_credits_during_a_mission() {
        let assets = test_fixtures::assets();
        let house = House::Atreides;
        let world = World::from_assets(&assets, house, 1).unwrap();
        let mut sim = MissionSimulation::new(world, GameRandom::new([47, 195, 39]), 0, u64::MAX);
        let mut editor = PasswordEditor::default();
        let original = sim.world().houses[house.id()].credits;
        editor.buffer = CREDITS_TRIAL_CODE;
        editor.submit(&assets, &mut sim, true);
        assert_eq!(sim.world().houses[house.id()].credits, original);
        editor.submit(&assets, &mut sim, false);
        assert_eq!(sim.world().houses[house.id()].credits, 25000);

        editor.buffer = REVEAL_TRIAL_CODE;
        let visibility = sim.world().hide_shroud;
        editor.submit(&assets, &mut sim, false);
        assert_ne!(sim.world().hide_shroud, visibility);
        editor.submit(&assets, &mut sim, false);
        assert_eq!(sim.world().hide_shroud, visibility);

        editor.buffer = DEBUG_TRIAL_CODE;
        assert!(!sim.debug_enabled());
        editor.submit(&assets, &mut sim, false);
        assert!(sim.debug_enabled());

        editor.buffer = VERSION_TRIAL_CODE;
        editor.cursor = 10;
        editor.submit(&assets, &mut sim, false);
        assert!(editor.version_visible);
        assert!(editor.edit(b'<'));
        assert!(!editor.version_visible);
        assert_eq!(editor.accepted_wait, 0);
    }

    #[test]
    fn keyboard_wraps_through_submit_and_repeats_without_discarding_the_edited_suffix() {
        let mut assets = test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut sim = MissionSimulation::new(world, GameRandom::new([71, 49, 182]), 0, u64::MAX);
        let mut editor = PasswordEditor::default();
        assert!(!editor.back_selected);
        assert!(!editor.move_cursor(Key::Up));
        assert!(editor.move_cursor(Key::Left));
        assert_eq!((editor.column, editor.row), (8, 2));
        assert!(editor.submit_selected());
        assert!(editor.move_cursor(Key::Down));
        assert!(editor.back_selected);
        assert_eq!(
            editor.step(&assets, &mut sim, Key::Accept, false),
            Outcome::Resume
        );
        assert!(editor.move_cursor(Key::Up));
        assert!(editor.move_cursor(Key::Right));
        assert_eq!((editor.column, editor.row), (0, 0));
        assert!(editor.move_cursor(Key::Down));
        assert_eq!((editor.column, editor.row), (0, 1));
        assert!(editor.move_cursor(Key::Up));
        for _ in 0..10 {
            assert!(editor.move_cursor(Key::Right));
        }
        assert_eq!((editor.column, editor.row), (0, 1));
        assert!(editor.move_cursor(Key::Up));

        editor.step(&assets, &mut sim, Key::Right, false);
        assert_eq!(editor.column, 1);
        assert_eq!(editor.repeat, 25);
        for _ in 0..25 {
            editor.step(&assets, &mut sim, Key::Right, false);
        }
        assert_eq!(editor.column, 1);
        editor.step(&assets, &mut sim, Key::Right, false);
        assert_eq!(editor.column, 2);
        assert_eq!(editor.repeat, 8);
        assert!(editor.move_cursor(Key::Left));
        assert_eq!(editor.column, 1);
        editor.repeat = 0;
        editor.step(&assets, &mut sim, Key::Up, false);
        assert_eq!((editor.row, editor.repeat), (0, 0));
        let before = editor.buffer;
        assets.screens.menu.keyboard[1] = 0;
        assert_eq!(
            editor.step(&assets, &mut sim, Key::Accept, false),
            Outcome::Active
        );
        assert_eq!(editor.buffer, before);

        for letter in VERSION_TRIAL_CODE {
            assert!(editor.edit(letter));
        }
        assert!(!editor.edit(b'A'));
        assert!(editor.edit(b'<'));
        assert!(editor.edit(b'<'));
        assert!(editor.edit(b'M'));
        assert!(editor.edit(b'>'));
        let mut expected = VERSION_TRIAL_CODE;
        expected[8] = b'M';
        assert_eq!(editor.buffer, expected);
        assert_eq!(
            editor.step(&assets, &mut sim, Key::Start, false),
            Outcome::Resume
        );
    }

    #[test]
    fn password_confirmation_holds_the_destination_and_uses_both_success_cues() {
        use crate::audio::dispatch::{Command, Preferences};

        let assets = test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        for (byte, cue) in [(0, 68), (1, 67)] {
            let random = GameRandom::controlled(byte, 0, byte);
            let mut sim = MissionSimulation::new(world.clone(), random, 0, u64::MAX);
            sim.enable_sound(Preferences::default());
            let mut editor = PasswordEditor::default();
            assert_eq!(
                editor.step(&assets, &mut sim, Key::Accept, false),
                Outcome::Active
            );
            assert_eq!(editor.buffer[0], assets.screens.menu.keyboard[0]);
            assert_eq!(editor.cursor, 1);
            editor.buffer = assets.campaign.password(House::Ordos, 5).unwrap();
            editor.column = 8;
            editor.row = 2;
            assert_eq!(
                editor.step(&assets, &mut sim, Key::Accept, false),
                Outcome::Active
            );
            assert!(sim.take_sound_commands().contains(&Command::Start(cue)));
            for _ in 0..49 {
                assert_eq!(
                    editor.step(&assets, &mut sim, Key::Accept, false),
                    Outcome::Active
                );
            }
            assert_eq!(
                editor.step(&assets, &mut sim, Key::Idle, false),
                Outcome::Reload {
                    house: House::Ordos,
                    stage: 5
                },
            );
        }
    }
}
