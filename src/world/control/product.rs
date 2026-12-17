//! Ordinary product window: logical input, cursor animation and source
//! idle timers. No device descriptors or memory addresses are retained.
use crate::{
    pause::Controller,
    world::{
        scripts::GameRandom,
        starport::{Direction, MarketAnimation},
    },
};

/// The possible action values used by product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// No value has been selected.
    None,
    /// The confirm alternative for action.
    Confirm(i16),
}

/// The observation used by the product module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    /// The action stored for this observation.
    pub action: Action,
    /// Completed outer poll (rather than an intermediate movement wait).
    pub settled: bool,
    /// Whether moved applies to this observation.
    pub moved: bool,
}

/// The product modal used by the product module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductModal {
    /// The selection stored for this product modal.
    pub selection: usize,
    /// The current pointer position or cursor state.
    pub cursor: (i32, i32),
    /// The clock stored for this product modal.
    pub clock: u32,
    /// The timers stored for this product modal.
    pub timers: [u8; 3],
    /// The map frames stored for this product modal.
    pub map_frames: [Option<usize>; 3],
    /// The blink stored for this product modal.
    pub blink: u16,
    /// The blink frame associated with this product modal, when present.
    pub blink_frame: Option<usize>,
    /// Last visible building power shape; an upgrade card retains it.
    pub power: Option<u8>,
    /// Card selection publishes repair visibility before cursor motion;
    /// the product navigation tail additionally checks the settled position.
    pub damage_visible: bool,
    /// Whether market purchase returned applies to this product modal.
    pub(crate) market_purchase_returned: bool,
    /// A desktop dismissal waits for the next input-enabled observation.
    exit_requested: bool,
    /// The motion associated with this product modal, when present.
    motion: Option<(Direction, (i32, i32))>,
    /// The controller stored for this product modal.
    controller: Controller,
}
impl ProductModal {
    /// Construct the product modal with the supplied initial state.
    ///
    /// - `clock` The clock used by this operation.
    /// - `held` The controller buttons currently held.
    /// - `cursor` The current pointer position or cursor state.
    ///
    /// Returns the constructed product modal.
    pub fn new(clock: u32, held: u8, cursor: (i32, i32)) -> Self {
        Self {
            selection: 0,
            cursor,
            clock,
            timers: [0; 3],
            map_frames: [None; 3],
            blink: 0,
            blink_frame: None,
            power: None,
            damage_visible: false,
            market_purchase_returned: false,
            exit_requested: false,
            motion: None,
            controller: Controller::new(held),
        }
    }
    /// Queue the exit card even during loading or cursor motion.
    pub fn request_exit(&mut self) {
        self.exit_requested = true;
    }

    /// Check the moving condition for the product modal.
    ///
    /// Returns whether the moving test or action succeeded.
    pub fn moving(&self) -> bool {
        self.motion.is_some()
    }
    /// Check the market purchase returned condition for the product modal.
    ///
    /// Returns whether the market purchase returned test or action succeeded.
    pub fn market_purchase_returned(&self) -> bool {
        self.market_purchase_returned
    }
    /// Apply the idle operation to the product modal.
    ///
    /// - `rng` The random number generator from which to draw.
    pub fn idle(&mut self, rng: &mut GameRandom) {
        for (i, (lo, hi, mask)) in [(7, 27, 3), (4, 11, 1), (7, 17, 1)].into_iter().enumerate() {
            if self.timers[i] == 0 {
                self.timers[i] = rng.range(lo, hi);
                self.map_frames[i] = Some(self.clock as usize & mask);
            } else {
                self.timers[i] -= 1;
            }
        }
    }
    /// Apply the blink operation to the product modal.
    fn blink(&mut self) {
        self.blink = self.blink.wrapping_add(1);
        self.blink_frame = Some(usize::from((self.blink & 31) >> 3));
    }
    /// Select a card before moving the cursor, exactly as the source does.
    /// An absolute native pointer may select an available grid position
    /// without inventing a controller direction.
    ///
    /// - `slot` The slot index to inspect or use.
    /// - `positions` The positions used by this operation.
    /// - `grid` The grid used by this operation.
    pub fn pointer_select(&mut self, slot: usize, positions: &[(i32, i32)], grid: &[i16]) {
        if !self.moving() && grid.get(slot).is_some() && positions.get(slot).is_some() {
            self.selection = slot;
            self.cursor = positions[slot];
            self.damage_visible = slot == 1 || matches!(grid[slot], 29 | 31);
        }
    }

    /// One observed display interval. Idle/boundary navigation invokes
    /// the animation child twice; intermediate cursor waits invoke it once
    /// *after* the display observation. No input is sampled during motion.
    ///
    /// - `held` The controller buttons currently held.
    /// - `grid` The grid used by this operation.
    /// - `positions` The positions used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the step.
    pub fn step(
        &mut self,
        held: u8,
        grid: &[i16],
        positions: &[(i32, i32)],
        rng: &mut GameRandom,
    ) -> Observation {
        self.step_with(held, grid, positions, rng, |_, _| {})
    }

    /// The enclosing scheduler services music and the credit counter
    /// between navigation and the final idle child, on the shared RNG.
    ///
    /// - `held` The controller buttons currently held.
    /// - `grid` The grid used by this operation.
    /// - `positions` The positions used by this operation.
    /// - `rng` The random number generator from which to draw.
    /// - `before_idle` The before idle used by this operation.
    ///
    /// Returns the with.
    pub(crate) fn step_with(
        &mut self,
        held: u8,
        grid: &[i16],
        positions: &[(i32, i32)],
        rng: &mut GameRandom,
        before_idle: impl FnOnce(&mut GameRandom, Observation),
    ) -> Observation {
        self.step_mode(
            held,
            grid,
            positions,
            rng,
            6,
            |state, rng| state.idle(rng),
            before_idle,
        )
    }

    /// Step the market.
    ///
    /// - `held` The controller buttons currently held.
    /// - `grid` The grid used by this operation.
    /// - `positions` The positions used by this operation.
    /// - `rng` The random number generator from which to draw.
    /// - `animation` The animation state or sequence to use.
    ///
    /// Returns the market.
    pub fn step_market(
        &mut self,
        held: u8,
        grid: &[i16],
        positions: &[(i32, i32)],
        rng: &mut GameRandom,
        animation: &mut MarketAnimation,
    ) -> Observation {
        self.step_market_with(held, grid, positions, rng, animation, |_, _| {})
    }

    /// Step the market with.
    ///
    /// - `held` The controller buttons currently held.
    /// - `grid` The grid used by this operation.
    /// - `positions` The positions used by this operation.
    /// - `rng` The random number generator from which to draw.
    /// - `animation` The animation state or sequence to use.
    /// - `before_idle` The before idle used by this operation.
    ///
    /// Returns the market with.
    pub(crate) fn step_market_with(
        &mut self,
        held: u8,
        grid: &[i16],
        positions: &[(i32, i32)],
        rng: &mut GameRandom,
        animation: &mut MarketAnimation,
        before_idle: impl FnOnce(&mut GameRandom, Observation),
    ) -> Observation {
        self.blink = animation.cursor_blink;
        let result = self.step_mode(
            held,
            grid,
            positions,
            rng,
            4,
            |state, rng| animation.idle_at(state.clock, rng),
            before_idle,
        );
        animation.cursor_blink = self.blink;
        animation.clock = self.clock;
        result
    }

    /// Step the mode.
    ///
    /// - `held` The controller buttons currently held.
    /// - `grid` The grid used by this operation.
    /// - `positions` The positions used by this operation.
    /// - `rng` The random number generator from which to draw.
    /// - `rows` The rows used by this operation.
    /// - `idle` The idle used by this operation.
    /// - `before_idle` The before idle used by this operation.
    ///
    /// Returns the mode.
    fn step_mode(
        &mut self,
        held: u8,
        grid: &[i16],
        positions: &[(i32, i32)],
        rng: &mut GameRandom,
        rows: usize,
        mut idle: impl FnMut(&mut Self, &mut GameRandom),
        before_idle: impl FnOnce(&mut GameRandom, Observation),
    ) -> Observation {
        let mut action = Action::None;
        let mut navigated = self.motion.is_some();
        let mut moved = false;
        if self.motion.is_none() {
            let mut edge = self.controller.sample_buttons(held, 0xf0);
            if std::mem::take(&mut self.exit_requested) {
                // Both grids start with Exit. Use the normal confirmation path
                // so the suspended gameplay call resumes after the reveal.
                self.pointer_select(0, positions, grid);
                edge = 0x40;
            }
            // Source priority: Start precedes A, B and C. B/C do not
            // dismiss the panel; the signed exit card is the source exit.
            if edge & 0x80 == 0 && edge & 0x40 != 0 {
                if let Some(&v) = grid.get(self.selection) {
                    action = Action::Confirm(v);
                }
            } else if edge & 0x80 != 0 || edge & 0x30 == 0 {
                navigated = true;
                match Direction::from_mask(edge)
                    .and_then(|d| d.candidate(self.selection, rows).map(|i| (d, i)))
                {
                    Some((direction, i)) if i < grid.len() && i < positions.len() => {
                        self.selection = i;
                        self.damage_visible = if rows == 4 {
                            matches!(grid[i], 29 | 31)
                        } else {
                            matches!(grid[i], -2 | -4)
                        };
                        self.motion = Some((direction, positions[i]));
                    }
                    Some(_) => {
                        if rows == 6 {
                            self.damage_visible = self.selection == 1;
                        }
                    } // blank slot: no first idle call
                    None => idle(self, rng),
                }
            }
        }
        if let Some((direction, target)) = self.motion {
            if direction.cursor_step(&mut self.cursor, target) {
                self.clock = self.clock.wrapping_add(1);
                let observation = Observation {
                    action: Action::None,
                    settled: false,
                    moved: false,
                };
                before_idle(rng, observation);
                idle(self, rng);
                return observation;
            }
            self.motion = None;
            if rows == 6 {
                self.damage_visible = self.selection == 1;
            }
            moved = true;
        }
        if navigated {
            self.blink();
        }
        let observation = Observation {
            action,
            settled: true,
            moved,
        };
        before_idle(rng, observation);
        idle(self, rng);
        self.clock = self.clock.wrapping_add(1);
        observation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_cursor_uses_one_idle_step_for_a_blank_slot_and_two_at_a_boundary() {
        let positions = [(20, 32), (39, 32), (62, 32)];
        let cards = [-1, -4];
        let mut random = GameRandom::new([67, 149, 193]);
        let mut modal = ProductModal::new(24, 0, positions[0]);
        modal.pointer_select(1, &positions, &cards);
        assert!(modal.damage_visible);
        modal.pointer_select(2, &positions, &cards);
        assert_eq!(modal.selection, 1);
        assert_eq!(modal.cursor, positions[1]);

        let mut expected = modal.clone();
        let mut expected_rng = random;
        expected.idle(&mut expected_rng);
        let blank = modal.step(8, &cards, &positions, &mut random);
        assert_eq!(
            blank,
            Observation {
                action: Action::None,
                settled: true,
                moved: false
            }
        );
        assert_eq!(modal.selection, 1);
        assert!(modal.damage_visible);
        assert_eq!(modal.timers, expected.timers);
        assert_eq!(random, expected_rng);

        let mut expected = modal.clone();
        expected.idle(&mut expected_rng);
        expected.idle(&mut expected_rng);
        let boundary = modal.step(1, &cards, &positions, &mut random);
        assert_eq!(boundary, blank);
        assert_eq!(modal.timers, expected.timers);
        assert_eq!(random, expected_rng);
        let ignored = modal.step(0x20, &cards, &positions, &mut random);
        assert_eq!(ignored, blank);
        assert_eq!(modal.selection, 1);
        assert_eq!(
            modal.step(0x40, &cards, &positions, &mut random).action,
            Action::Confirm(-4)
        );
    }

    #[test]
    fn market_cursor_ignores_input_during_motion_and_preserves_start_priority() {
        let positions = [(29, 36), (49, 36), (70, 36)];
        let cards = [28, 29, 10];
        let mut random = GameRandom::new([81, 175, 63]);
        let mut market = MarketAnimation::default();
        let mut modal = ProductModal::new(31, 0, positions[0]);
        let moving = modal.step_market(8, &cards, &positions, &mut random, &mut market);
        assert!(!moving.settled);
        assert_eq!(modal.selection, 1);
        assert!(modal.damage_visible);
        assert_eq!(market.clock, modal.clock);
        modal.pointer_select(2, &positions, &cards);
        assert_eq!(modal.selection, 1);
        for _ in 0..12 {
            let wait = modal.step_market(0x40, &cards, &positions, &mut random, &mut market);
            assert_eq!(wait.action, Action::None);
            if wait.settled {
                assert!(wait.moved);
                break;
            }
        }
        assert!(!modal.moving());
        assert_eq!(modal.cursor, positions[1]);
        let start = modal.step_market(0xc0, &cards, &positions, &mut random, &mut market);
        assert_eq!(start.action, Action::None);
        modal.step_market(0, &cards, &positions, &mut random, &mut market);
        let confirm = modal.step_market(0x40, &cards, &positions, &mut random, &mut market);
        assert_eq!(confirm.action, Action::Confirm(29));
        assert_eq!(market.clock, modal.clock);
    }
}
