//! High-level film state machine. All data is validated by TutorialAssets
//! before construction. The player only sees resource IDs and values.
use super::{Command, TutorialAssets, FRAME_WORDS};
use crate::{
    assets::{AssetError, Result},
    audio::dispatch::Preferences,
    pause::Controller,
};

/// Tile publication bytes used by player.
const TILE_PUBLICATION_BYTES: usize = 128 * 32;

/// The possible wait values used by player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// The input alternative for wait.
    Input(u16),
    /// The fixed alternative for wait.
    Fixed(u16),
    /// The slide alternative for wait.
    Slide {
        /// The remaining stored for this slide.
        remaining: u16,
        /// The change stored for this slide.
        delta: i16 },
    /// The fade alternative for wait.
    Fade {
        /// The remaining stored for this fade.
        remaining: u16 },
    /// The tiles alternative for wait.
    Tiles {
        /// The remaining stored for this tiles.
        remaining: u16,
        /// The set associated with this tiles, when present.
        set: Option<u8> },
    /// The commands alternative for wait.
    Commands,
    /// The operation completed.
    Complete,
    /// The aborted alternative for wait.
    Aborted,
}
/// The possible sound event values used by player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEvent {
    /// The music alternative for sound event.
    Music(u8),
    /// The effect alternative for sound event.
    Effect(u8),
}
/// The cursor maintained across observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// The horizontal coordinate.
    pub x: u16,
    /// The vertical coordinate.
    pub y: u16,
    /// The entity, resource, or operation type.
    pub kind: u8,
}

/// A projected tutorial overlay, retained until the next explicit projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    /// The cursor alternative for overlay.
    Cursor(Cursor),
    /// The caption alternative for overlay.
    Caption(usize),
}

/// The possible role values used by player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// The cursor alternative for role.
    Cursor,
    /// The caption alternative for role.
    Caption,
}

/// The player used by the player module.
#[derive(Debug, Clone)]
pub struct Player<'a> {
    /// The loaded game assets and tables used for this operation.
    assets: &'a TutorialAssets,
    /// The scene stored for this player.
    scene: usize,
    /// The program counter at the operation.
    pc: usize,
    /// The wait stored for this player.
    wait: Wait,
    /// The color palette used for selection or rendering.
    palette: [u16; 64],
    /// The displayed palette stored for this player.
    displayed_palette: [u16; 64],
    /// The goal stored for this player.
    goal: [u16; 64],
    /// Whether equal applies to this player.
    equal: bool,
    /// Whether started applies to this player.
    started: bool,
    /// The sound stored for this player.
    sound: Preferences,
    /// The controller stored for this player.
    controller: Controller,
    /// The bookmark associated with this player, when present.
    bookmark: Option<usize>,
    /// The repetitions associated with this player, when present.
    repetitions: Option<u16>,
    /// The last frame stored for this player.
    last_frame: u16,
    /// The set associated with this player, when present.
    set: Option<u8>,
    /// The graphics associated with this player, when present.
    graphics: Option<u8>,
    /// The tiles stored for this player.
    tiles: Vec<u8>,
    /// The offsets stored for this player.
    offsets: [usize; 2],
    /// The scratch stored for this player.
    scratch: [[u16; FRAME_WORDS]; 2],
    /// The published stored for this player.
    published: [[u16; FRAME_WORDS]; 2],
    /// The current pointer position or cursor state.
    cursor: Option<Cursor>,
    /// The cursor kind associated with this player, when present.
    cursor_kind: Option<u8>,
    /// The cursor position stored for this player.
    cursor_position: (u16, u16),
    /// The caption associated with this player, when present.
    caption: Option<usize>,
    /// The roles stored for this player.
    roles: Vec<Role>,
    /// The first role associated with this player, when present.
    first_role: Option<Role>,
    /// The projected stored for this player.
    projected: Vec<Overlay>,
    /// The sounds stored for this player.
    sounds: Vec<SoundEvent>,
    /// The number of logical ticks.
    ticks: u32,
    /// The commands stored for this player.
    commands: u32,
    /// The decoded stored for this player.
    decoded: u32,
}
impl<'a> Player<'a> {
    /// Construct the player with the supplied initial state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `music_enabled` Whether music enabled applies to this operation.
    /// - `palette` The color palette used for selection or rendering.
    ///
    /// Returns the player on success, or the error that prevented it from being created.
    pub fn new(
        assets: &'a TutorialAssets,
        music_enabled: bool,
        palette: [u16; 64],
    ) -> Result<Self> {
        Self::with_preferences(assets, Preferences { mode: Default::default(), music: music_enabled, effects: true }, palette)
    }

    /// Construct or update the player with the supplied preferences.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sound` The sound used by this operation.
    /// - `palette` The color palette used for selection or rendering.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn with_preferences(
        assets: &'a TutorialAssets,
        sound: Preferences,
        palette: [u16; 64],
    ) -> Result<Self> {
        if palette.iter().any(|v| v & !0xeee != 0) {
            return Err(AssetError::invalid("invalid initial palette"));
        }
        let mut s = Self {
            assets,
            scene: 0,
            pc: 0,
            wait: Wait::Commands,
            palette,
            displayed_palette: palette,
            goal: [0; 64],
            equal: false,
            started: false,
            sound,
            controller: Controller::default(),
            bookmark: None,
            repetitions: None,
            last_frame: 0,
            set: None,
            graphics: None,
            tiles: vec![0; 715 * 32],
            offsets: [0; 2],
            scratch: [[0; FRAME_WORDS]; 2],
            published: [[0; FRAME_WORDS]; 2],
            cursor: None,
            cursor_kind: None,
            cursor_position: (0, 0),
            caption: None,
            roles: vec![],
            first_role: None,
            projected: vec![],
            sounds: vec![],
            ticks: 0,
            commands: 0,
            decoded: 0,
        };
        s.fade([0; 64]);
        Ok(s)
    }
    /// Read the wait recorded in the player.
    ///
    /// Returns the wait.
    pub fn wait(&self) -> Wait {
        self.wait
    }
    /// Obtain the scene for the player.
    ///
    /// Returns the scene.
    pub fn scene(&self) -> u8 {
        self.assets.scenes[self.scene].id
    }
    /// Obtain the instruction for the player.
    ///
    /// Returns the instruction.
    pub fn instruction(&self) -> usize {
        self.pc
    }
    /// Read the ticks recorded in the player.
    ///
    /// Returns the ticks.
    pub fn ticks(&self) -> u32 {
        self.ticks
    }
    /// Obtain the command count for the player.
    ///
    /// Returns the command count.
    pub fn command_count(&self) -> u32 {
        self.commands
    }
    /// Obtain the frame count for the player.
    ///
    /// Returns the frame count.
    pub fn frame_count(&self) -> u32 {
        self.decoded
    }
    /// Obtain the palette for the player.
    ///
    /// Returns the palette.
    pub fn palette(&self) -> &[u16; 64] {
        &self.palette
    }
    /// Display the palette.
    ///
    /// Returns the palette.
    pub fn display_palette(&self) -> &[u16; 64] {
        &self.displayed_palette
    }
    /// Publish the pending palette.
    pub(crate) fn publish_pending_palette(&mut self) {
        self.displayed_palette = self.palette;
    }
    /// Obtain the plane for the player.
    ///
    /// - `i` The index of the item to process.
    ///
    /// Returns the plane if it is available.
    pub fn plane(&self, i: usize) -> Option<&[u16]> {
        self.published.get(i).map(|x| x.as_slice())
    }
    /// Obtain the scratch for the player.
    ///
    /// - `i` The index of the item to process.
    ///
    /// Returns the scratch if it is available.
    pub fn scratch(&self, i: usize) -> Option<&[u16]> {
        self.scratch.get(i).map(|x| x.as_slice())
    }
    /// Obtain the graphic set for the player.
    ///
    /// Returns the graphic set if it is available.
    pub fn graphic_set(&self) -> Option<u8> {
        self.graphics
    }
    /// Obtain the tiles for the player.
    ///
    /// Returns the tiles.
    pub fn tiles(&self) -> &[u8] {
        &self.tiles
    }
    /// Read the cursor recorded in the player.
    ///
    /// Returns the cursor if it is available.
    pub fn cursor(&self) -> Option<Cursor> {
        self.cursor
    }
    /// Obtain the caption for the player.
    ///
    /// Returns the caption if it is available.
    pub fn caption(&self) -> Option<&super::Caption> {
        self.caption.map(|i| &self.assets.captions[i])
    }
    /// Obtain the overlays for the player.
    ///
    /// Returns the overlays.
    pub fn overlays(&self) -> &[Overlay] {
        &self.projected
    }
    /// Obtain the last polled buttons for the player.
    ///
    /// Returns the last polled buttons.
    pub fn last_polled_buttons(&self) -> u8 {
        self.controller.last_polled_buttons()
    }
    /// Take the sounds.
    ///
    /// Returns the collection of sounds.
    pub fn take_sounds(&mut self) -> Vec<SoundEvent> {
        std::mem::take(&mut self.sounds)
    }

    /// Apply the fade operation to the player.
    ///
    /// - `goal` The goal used by this operation.
    fn fade(&mut self, goal: [u16; 64]) {
        self.goal = goal;
        self.fade_pass();
    }
    /// Apply the fade pass operation to the player.
    fn fade_pass(&mut self) {
        self.equal = crate::presentation::palette::palette_pass(&mut self.palette, &self.goal);
        self.wait = Wait::Fade { remaining: 5 };
    }
    /// Obtain the frame for the player.
    ///
    /// - `p` A byte supplied to the frame operation.
    /// - `publish` Whether to publish.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn frame(&mut self, p: u8, publish: bool) -> Result<()> {
        let i = usize::from(p);
        let set = self
            .set
            .ok_or_else(|| AssetError::invalid("frame before graphics set"))?;
        let stream = &self.assets.sets[&set].streams[i];
        self.last_frame = 0;
        let Some(stream) = stream else {
            return Ok(());
        };
        let Some(delta) = stream.frames.get(self.offsets[i]) else {
            self.last_frame = 0xffff;
            return Ok(());
        };
        delta.apply(&mut self.scratch[i]);
        self.offsets[i] += 1;
        self.decoded += 1;
        if publish {
            self.published[i] = self.scratch[i];
        }
        Ok(())
    }
    /// Apply the position operation to the player.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    fn position(&mut self, x: u16, y: u16) {
        self.cursor_position = (x, y);
        if let Some(cursor) = &mut self.cursor {
            cursor.x = x;
            cursor.y = y;
        }
    }
    /// Apply the slide operation to the player.
    ///
    /// - `delta` The change used by this operation.
    fn slide(&mut self, delta: i16) {
        self.position(
            self.cursor_position.0,
            self.cursor_position.1.wrapping_add(delta as u16),
        );
        self.project_overlays();
    }
    /// Apply the admit operation to the player.
    ///
    /// - `role` The role used by this operation.
    fn admit(&mut self, role: Role) {
        if self.roles.contains(&role) {
            return;
        }
        if self.first_role.is_none() {
            self.first_role = Some(role);
        }
        self.roles.push(role);
    }
    /// Release the player.
    ///
    /// - `role` The role used by this operation.
    fn release(&mut self, role: Role) {
        self.roles.retain(|r| *r != role);
        if self.first_role == Some(role) {
            self.first_role = None;
        }
    }
    /// Project the overlays.
    fn project_overlays(&mut self) {
        // The cinematic caller projects from the first admitted role when
        // it remains active, otherwise from the active list's head.
        let start = self
            .first_role
            .and_then(|r| self.roles.iter().position(|x| *x == r))
            .unwrap_or(0);
        self.projected = self.roles[start..]
            .iter()
            .filter_map(|role| match role {
                Role::Cursor => self.cursor.map(Overlay::Cursor),
                Role::Caption => self.caption.map(Overlay::Caption),
            })
            .collect();
    }
    /// Reset the cursor.
    fn reset_cursor(&mut self) {
        self.cursor = None;
        self.cursor_kind = None;
        self.roles.clear();
        self.first_role = None;
        self.assets.cursor_seed.apply(&mut self.scratch);
    }
    /// Obtain the commands for the player.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn commands(&mut self) -> Result<()> {
        for _ in 0..512 {
            let cmd = *self.assets.scenes[self.scene]
                .commands
                .get(self.pc)
                .ok_or_else(|| AssetError::invalid("instruction outside scene"))?;
            self.pc += 1;
            if cmd == Command::End {
                if self.scene + 1 == self.assets.scenes.len() {
                    self.wait = Wait::Complete;
                    return Ok(());
                }
                self.scene += 1;
                self.pc = 0;
                self.bookmark = None;
                self.repetitions = None;
                self.last_frame = 0;
                continue;
            }
            self.commands += 1;
            match cmd {
                Command::Wait(n) => self.wait = Wait::Input(n),
                Command::Load(id) => {
                    if let Some(tiles) = &self.assets.sets[&id].tiles {
                        if tiles.len() > self.tiles.len() {
                            return Err(AssetError::invalid("tutorial graphics exceed plane bank"));
                        }
                        self.wait = Wait::Tiles {
                            remaining: tiles.len().div_ceil(TILE_PUBLICATION_BYTES) as u16,
                            set: Some(id),
                        };
                    } else {
                        self.set = Some(id);
                        self.offsets = [0; 2];
                    }
                }
                Command::Frame(p) => self.frame(p, true)?,
                Command::Mark => self.bookmark = Some(self.pc),
                Command::Until(status) => {
                    if self.last_frame != status {
                        self.pc = self
                            .bookmark
                            .ok_or_else(|| AssetError::invalid("missing frame-loop mark"))?;
                    }
                }
                Command::Jump(p) => self.pc = p,
                Command::Black => self.fade([0; 64]),
                Command::Fade(p) => self.fade(self.assets.palettes[p]),
                Command::Repeat(n) => {
                    self.repetitions = Some(n);
                    self.bookmark = Some(self.pc);
                }
                Command::EndRepeat => {
                    let left = self
                        .repetitions
                        .ok_or_else(|| AssetError::invalid("missing counted loop"))?
                        .checked_sub(1)
                        .ok_or_else(|| AssetError::invalid("counted loop underflow"))?;
                    self.repetitions = Some(left);
                    if left != 0 {
                        self.pc = self
                            .bookmark
                            .ok_or_else(|| AssetError::invalid("missing counted-loop mark"))?;
                    }
                }
                Command::Batch(p, n) => {
                    for _ in 0..n {
                        self.frame(p, false)?;
                    }
                }
                Command::Sound(n) => {
                    if self.sound.effects {
                        self.sounds.push(SoundEvent::Effect(n));
                    }
                }
                Command::RewindBoth => self.offsets = [0; 2],
                Command::Rewind(p) => self.offsets[usize::from(p)] = 0,
                Command::ResetCursor => {
                    self.wait = Wait::Tiles {
                        remaining: self.assets.cursor_tiles.len().div_ceil(TILE_PUBLICATION_BYTES) as u16,
                        set: None,
                    };
                }
                Command::Cursor(x, y, k) => {
                    if self.cursor_kind != Some(k) {
                        self.release(Role::Cursor);
                        self.cursor_kind = Some(k);
                        self.cursor = Some(Cursor { x, y, kind: k });
                        self.admit(Role::Cursor);
                    }
                    self.position(x, y);
                    self.project_overlays();
                }
                Command::HideCursor => {
                    self.cursor = None;
                    self.position(0xffff, 0xffff);
                    self.roles.clear();
                    self.first_role = None;
                    // Removing the roles does not publish an empty frame.
                    // The previous projection survives the fixed wait.
                    self.wait = Wait::Fixed(1);
                }
                Command::MoveCursor(x, y) => {
                    self.position(x, y);
                    self.project_overlays();
                }
                Command::Slide(delta) => {
                    self.slide(delta);
                    self.wait = Wait::Slide {
                        remaining: 32,
                        delta,
                    };
                }
                Command::Palette(p) => self.palette = self.assets.palettes[p],
                Command::Tick => self.wait = Wait::Fixed(1),
                Command::Caption(i) => {
                    self.caption = Some(i);
                    self.admit(Role::Caption);
                    self.project_overlays();
                }
                Command::HideCaption => {
                    if self.caption.take().is_some() {
                        self.release(Role::Caption);
                        self.project_overlays();
                    }
                }
                Command::ClearSecond => {
                    for row in self.published[1].chunks_exact_mut(super::frames::STRIDE) {
                        row[..super::frames::WIDTH].fill(0);
                    }
                }
                // coverage-exclude-start: End is handled before command dispatch and always returns or continues the loop.
                Command::End => unreachable!(),
                // coverage-exclude-end
            }
            if self.wait != Wait::Commands {
                return Ok(());
            }
        }
        Err(AssetError::invalid("tutorial instruction budget exceeded"))
    }
    /// One external input observation. Only Input waits poll buttons;
    /// the other waits are noninterruptible. A/B/C end the local wait,
    /// Start aborts the film. Error leaves all state unchanged.
    ///
    /// - `buttons` The packed controller button state.
    ///
    /// Returns the resulting `Wait`, or an error if the operation cannot complete.
    pub fn step(&mut self, buttons: Option<u8>) -> Result<Wait> {
        let mut next = self.clone();
        next.advance(buttons)?;
        *self = next;
        Ok(self.wait)
    }
    /// Observe the display.
    fn observe_display(&mut self) {
        self.ticks += 1;
        self.publish_pending_palette();
    }
    /// Advance the player.
    ///
    /// - `buttons` The packed controller button state.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn advance(&mut self, buttons: Option<u8>) -> Result<()> {
        match self.wait {
            Wait::Complete | Wait::Aborted => return Ok(()),
            // coverage-exclude-start: Construction starts a fade, and each step runs commands within the same observation until a wait or error.
            Wait::Commands => (),
            // coverage-exclude-end
            Wait::Input(n) => {
                let held = buttons
                    .ok_or_else(|| AssetError::invalid("tutorial requires a controller sample"))?;
                let edge = self.controller.sample_buttons(held, 0xf0);
                if edge & 0x80 != 0 {
                    self.wait = Wait::Aborted;
                    return Ok(());
                }
                if edge & 0x70 == 0 {
                    self.observe_display();
                    if n > 1 {
                        self.wait = Wait::Input(n - 1);
                        return Ok(());
                    }
                }
            }
            Wait::Fixed(n) => {
                self.observe_display();
                if n > 1 {
                    // coverage-exclude-start: Both commands that publish a fixed wait set its duration to one observation.
                    self.wait = Wait::Fixed(n - 1);
                    return Ok(());
                    // coverage-exclude-end
                }
            }
            Wait::Slide { remaining, delta } => {
                self.observe_display();
                if remaining > 1 {
                    self.slide(delta);
                    self.wait = Wait::Slide {
                        remaining: remaining - 1,
                        delta,
                    };
                    return Ok(());
                }
            }
            Wait::Fade { remaining } => {
                self.observe_display();
                if remaining > 1 {
                    self.wait = Wait::Fade {
                        remaining: remaining - 1,
                    };
                    return Ok(());
                }
                if !self.equal {
                    self.fade_pass();
                    return Ok(());
                }
                if !self.started {
                    let remaining = self.assets.cursor_tiles.len().div_ceil(TILE_PUBLICATION_BYTES);
                    if remaining != 0 {
                        self.wait = Wait::Tiles { remaining: remaining as u16, set: None };
                        return Ok(());
                    }
                    self.finish_cursor_load();
                }
            }
            Wait::Tiles { remaining, set } => {
                self.observe_display();
                if let Some(id) = set {
                    let tiles = self.assets.sets[&id].tiles.as_ref().expect("validated graphics set");
                    let chunk = tiles.len().div_ceil(TILE_PUBLICATION_BYTES) - usize::from(remaining);
                    let start = chunk * TILE_PUBLICATION_BYTES;
                    let end = (start + TILE_PUBLICATION_BYTES).min(tiles.len());
                    self.tiles[start..end].copy_from_slice(&tiles[start..end]);
                }
                if remaining > 1 {
                    self.wait = Wait::Tiles { remaining: remaining - 1, set };
                    return Ok(());
                }
                if let Some(id) = set {
                    self.set = Some(id);
                    self.graphics = Some(id);
                    self.offsets = [0; 2];
                    self.assets.sets[&id].seed.apply(&mut self.scratch);
                } else {
                    self.finish_cursor_load();
                }
            }
        }
        self.wait = Wait::Commands;
        self.commands()
    }

    /// Finish the cursor load.
    fn finish_cursor_load(&mut self) {
        self.reset_cursor();
        if !self.started {
            self.started = true;
            if self.sound.music {
                self.sounds.push(SoundEvent::Music(5));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tutorial::{GraphicSet, Scene};

    fn until(player: &mut Player<'_>, expected: Wait) {
        for _ in 0..240 {
            if player.wait() == expected {
                return;
            }
            player.step(None).unwrap();
        }
        // coverage-exclude-start: The fixture's wait is reached within the test's observation budget.
        assert_eq!(player.wait(), expected);
        // coverage-exclude-end
    }

    #[test]
    fn authored_tutorial_publishes_two_tile_chunks_before_repeating_and_waiting_for_input() {
        let mut assets = crate::test_fixtures::assets();
        let bytes = (0..TILE_PUBLICATION_BYTES + 64)
            .map(|i| ((i * 37 + i / 97 + 83) % 251) as u8)
            .collect::<Vec<_>>();
        assets.tutorial.sets.insert(
            41,
            GraphicSet {
                tiles: Some(bytes.clone()),
                streams: [None, None],
                seed: Default::default(),
            },
        );
        assets.tutorial.cursor_tiles.clear();
        assets.tutorial.scenes = vec![
            Scene {
                id: 73,
                commands: vec![
                    Command::Load(41),
                    Command::Repeat(2),
                    Command::Sound(27),
                    Command::EndRepeat,
                    Command::Cursor(81, 93, 2),
                    Command::MoveCursor(86, 99),
                    Command::Caption(0),
                    Command::Caption(0),
                    Command::Batch(0, 2),
                    Command::Tick,
                    Command::HideCaption,
                    Command::HideCursor,
                    Command::Wait(3),
                    Command::End,
                ],
            },
            Scene {
                id: 74,
                commands: vec![Command::Wait(1), Command::End],
            },
        ];
        let mut player = Player::new(&assets.tutorial, true, [0; 64]).unwrap();
        until(
            &mut player,
            Wait::Tiles {
                remaining: 2,
                set: Some(41),
            },
        );
        assert_eq!(player.graphic_set(), None);
        assert_eq!(
            player.step(None).unwrap(),
            Wait::Tiles {
                remaining: 1,
                set: Some(41)
            }
        );
        assert!(player.tiles()[..TILE_PUBLICATION_BYTES] == bytes[..TILE_PUBLICATION_BYTES]);
        assert!(player.tiles()[TILE_PUBLICATION_BYTES..bytes.len()]
            .iter()
            .all(|&byte| byte == 0));
        assert_eq!(player.step(None).unwrap(), Wait::Fixed(1));
        assert_eq!(player.graphic_set(), Some(41));
        assert!(player.tiles()[..bytes.len()] == bytes);
        let cursor = Cursor {
            x: 86,
            y: 99,
            kind: 2,
        };
        assert_eq!(player.cursor(), Some(cursor));
        assert_eq!(player.caption().unwrap().text, "Practice");
        assert_eq!(
            player.overlays(),
            [Overlay::Cursor(cursor), Overlay::Caption(0)]
        );
        assert_eq!(
            player.take_sounds(),
            [
                SoundEvent::Music(5),
                SoundEvent::Effect(27),
                SoundEvent::Effect(27)
            ]
        );

        assert_eq!(player.step(None).unwrap(), Wait::Fixed(1));
        assert_eq!(player.cursor(), None);
        assert_eq!(player.caption().map(|caption| &caption.text), None);
        assert_eq!(player.overlays(), [Overlay::Cursor(cursor)]);
        assert_eq!(player.step(None).unwrap(), Wait::Input(3));
        let ticks = player.ticks();
        let instruction = player.instruction();
        assert!(player
            .step(None)
            .unwrap_err()
            .to_string()
            .contains("controller sample"));
        assert_eq!(player.ticks(), ticks);
        assert_eq!(player.instruction(), instruction);
        assert_eq!(player.step(Some(0)).unwrap(), Wait::Input(2));
        assert_eq!(player.step(Some(64)).unwrap(), Wait::Input(1));
        assert_eq!(player.scene(), 74);
        assert_eq!(player.step(Some(128)).unwrap(), Wait::Aborted);
        assert_eq!(player.step(None).unwrap(), Wait::Aborted);
    }

    #[test]
    fn a_muted_slide_keeps_its_cursor_projection_and_ignores_buttons_until_input_resumes() {
        let mut assets = crate::test_fixtures::assets();
        assets.tutorial.sets.insert(
            63,
            GraphicSet {
                tiles: None,
                streams: [None, None],
                seed: Default::default(),
            },
        );
        assets.tutorial.scenes = vec![Scene {
            id: 27,
            commands: vec![
                Command::ResetCursor,
                Command::Load(63),
                Command::Sound(41),
                Command::Cursor(112, 170, 4),
                Command::Slide(-3),
                Command::Wait(2),
                Command::End,
            ],
        }];
        let mut player = Player::with_preferences(
            &assets.tutorial,
            Preferences {
                mode: Default::default(),
                music: false,
                effects: false,
            },
            [0; 64],
        )
        .unwrap();
        until(
            &mut player,
            Wait::Slide {
                remaining: 32,
                delta: -3,
            },
        );
        assert_eq!(player.cursor().unwrap().y, 167);
        assert_eq!(player.set, Some(63));
        assert_eq!(player.graphic_set(), None);
        for remaining in (1..=32).rev() {
            assert_eq!(
                player.wait(),
                Wait::Slide {
                    remaining,
                    delta: -3
                }
            );
            player.step(Some(128)).unwrap();
        }
        let cursor = Cursor {
            x: 112,
            y: 74,
            kind: 4,
        };
        assert_eq!(player.overlays(), [Overlay::Cursor(cursor)]);
        assert!(player.take_sounds().is_empty());
        assert_eq!(player.wait(), Wait::Input(2));
        assert_eq!(player.step(Some(0)).unwrap(), Wait::Input(1));
        assert_eq!(player.step(Some(0)).unwrap(), Wait::Complete);
        assert_eq!(player.step(Some(128)).unwrap(), Wait::Complete);
    }

    #[test]
    fn malformed_tutorial_loop_does_not_advance_the_clock_or_instruction() {
        let mut assets = crate::test_fixtures::assets();
        assets.tutorial.scenes[0].commands =
            vec![Command::Wait(1), Command::Until(4), Command::End];
        assert!(Player::new(&assets.tutorial, true, [1; 64])
            .unwrap_err()
            .to_string()
            .contains("initial palette"));
        let mut player = Player::new(&assets.tutorial, false, [0; 64]).unwrap();
        until(&mut player, Wait::Input(1));
        assert!(player.take_sounds().is_empty());
        let clock = player.ticks();
        let pc = player.instruction();
        for _ in 0..2 {
            assert!(player
                .step(Some(0))
                .unwrap_err()
                .to_string()
                .contains("missing frame-loop mark"));
            assert_eq!(player.ticks(), clock);
            assert_eq!(player.instruction(), pc);
            assert_eq!(player.wait(), Wait::Input(1));
        }
    }

    #[test]
    fn tutorial_scene_jumps_past_a_cue_and_rewinds_both_animation_streams() {
        use crate::tutorial::frames::{Delta, Stream};

        let mut assets = crate::test_fixtures::assets();
        let stream = |value| Some(Stream { frames: vec![Delta { changes: vec![(0, value)] }] });
        assets.tutorial.sets.insert(81, GraphicSet {
            tiles: None,
            streams: [stream(127), stream(231)],
            seed: Default::default(),
        });
        assets.tutorial.scenes[0].commands = vec![
            Command::Load(81),
            Command::Frame(0),
            Command::Frame(1),
            Command::Jump(5),
            Command::Sound(47),
            Command::RewindBoth,
            Command::Frame(0),
            Command::Frame(1),
            Command::Wait(1),
            Command::End,
        ];
        let mut player = Player::new(&assets.tutorial, true, [0; 64]).unwrap();
        until(&mut player, Wait::Input(1));
        assert_eq!(player.frame_count(), 4);
        assert_eq!(player.plane(0).unwrap()[0], 127);
        assert_eq!(player.plane(1).unwrap()[0], 231);
        assert_eq!(player.take_sounds(), [SoundEvent::Music(5)]);
    }

    #[test]
    fn tutorial_rejects_oversized_graphics_and_a_waitless_jump_without_partial_progress() {
        let mut assets = crate::test_fixtures::assets();
        assets.tutorial.sets.insert(81, GraphicSet {
            tiles: Some(crate::test_fixtures::oversized_tutorial_tiles()),
            streams: [None, None],
            seed: Default::default(),
        });
        for (command, error) in [
            (Command::Load(81), "tutorial graphics exceed plane bank"),
            (Command::Jump(1), "tutorial instruction budget exceeded"),
        ] {
            assets.tutorial.scenes[0].commands = vec![Command::Wait(1), command, Command::End];
            let mut player = Player::new(&assets.tutorial, false, [0; 64]).unwrap();
            until(&mut player, Wait::Input(1));
            let before = (player.ticks(), player.instruction(), player.command_count());
            assert_eq!(player.step(Some(0)).unwrap_err().to_string(), error);
            assert_eq!((player.ticks(), player.instruction(), player.command_count()), before);
            assert!(player.tiles().iter().all(|&byte| byte == 0));
            assert_eq!(player.wait(), Wait::Input(1));
        }
    }
}
