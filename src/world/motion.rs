//! Entity-local direction, speed and candidate movement. These operations
//! are independent of collision effects and actual occupancy transactions.
use super::{
    geometry::{Direction, Displacement, Geometry, Position},
    route::RouteCache,
};
use crate::mission::{Heading, HealthRatio};

/// The orientation used by the motion module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct Orientation {
    /// The current stored for this orientation.
    pub current: Heading,
    /// The desired stored for this orientation.
    pub desired: Heading,
    /// Signed angular change per turn pass, in 1/256-turn units.
    pub step: i16,
}

impl Orientation {
    /// Construct the orientation with the supplied initial state.
    ///
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the constructed orientation.
    pub const fn new(heading: Heading) -> Self {
        Self {
            current: heading,
            desired: heading,
            step: 0,
        }
    }

    /// Apply the request operation to the orientation.
    ///
    /// - `desired` The desired used by this operation.
    /// - `immediate` Whether immediate applies to this operation.
    /// - `turn_rate_base` The turn rate base used by this operation.
    pub fn request(&mut self, desired: Heading, immediate: bool, turn_rate_base: u16) {
        self.request_word(u16::from(desired.units()), immediate, turn_rate_base);
    }

    /// 047E1C stores the low byte, but compares/subtracts the full EMC
    /// word before choosing the sign of the turn step.
    ///
    /// - `desired` The desired used by this operation.
    /// - `immediate` Whether immediate applies to this operation.
    /// - `turn_rate_base` The turn rate base used by this operation.
    pub fn request_word(&mut self, desired: u16, immediate: bool, turn_rate_base: u16) {
        self.desired = Heading::from_byte(desired as u8);
        self.step = 0;
        if immediate {
            self.current = self.desired;
            return;
        }
        let current = u16::from(self.current.units());
        if current == desired {
            return;
        }
        let difference = desired.wrapping_sub(current) as i16;
        let rate = i16::try_from(turn_rate_base * 4).expect("validated stock turn rate");
        // The two exact half-turn cases choose the positive direction.
        self.step = if (-127..0).contains(&difference) || difference > 128 {
            -rate
        } else {
            rate
        };
    }

    /// Advance the orientation.
    ///
    /// Returns the advance.
    pub fn advance(&mut self) -> TurnUpdate {
        if self.step == 0 {
            return TurnUpdate::default();
        }
        let old = self.current;
        let current = old.units();
        let desired = self.desired.units();
        let distance = current
            .wrapping_sub(desired)
            .min(desired.wrapping_sub(current));
        if u16::from(distance) <= self.step.unsigned_abs() {
            self.current = self.desired;
            self.step = 0;
        } else {
            self.current =
                Heading::from_byte((i16::from(old.units()) + self.step).rem_euclid(256) as u8);
        }
        let sector = |heading: Heading| (usize::from(heading.units()) + 8) / 16 % 16;
        TurnUpdate {
            changed: old != self.current,
            sector_changed: sector(old) != sector(self.current)
                || old.octant() != self.current.octant(),
        }
    }
}

/// The turn update used by the motion module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TurnUpdate {
    /// Whether changed applies to this turn update.
    pub changed: bool,
    /// Whether sector changed applies to this turn update.
    pub sector_changed: bool,
}

/// Speed tuning separates a cadence (fractional step probability), a
/// logical travel stride, and the residual progress of previous passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, save_derive::Save)]
pub struct Speed {
    /// The throttle stored for this speed.
    pub throttle: u8,
    /// The cadence stored for this speed.
    pub cadence: u8,
    /// The phase stored for this speed.
    pub phase: u8,
    /// The stride stored for this speed.
    pub stride: u8,
}

impl Speed {
    /// Obtain the tune for the speed.
    ///
    /// - `coefficient` The coefficient used by this operation.
    /// - `throttle` The throttle used by this operation.
    ///
    /// Returns the constructed speed.
    pub fn tune(coefficient: u16, throttle: u16) -> Self {
        if !(1..=255).contains(&throttle) {
            return Self::default();
        }
        let scaled = HealthRatio::from_raw(throttle).initial_health(coefficient);
        let coarse = scaled / 16;
        let (cadence, stride) = if coarse == 0 {
            ((scaled * 16) as u8, 1)
        } else {
            (255, coarse.min(255) as u8)
        };
        Self {
            throttle: throttle as u8,
            cadence,
            phase: 0,
            stride,
        }
    }

    /// Return a travel pulse only when the accumulated cadence completes
    /// one step. The remaining phase carries over to the next pass.
    ///
    /// Returns the pulse if it is available.
    pub fn pulse(&mut self) -> Option<u16> {
        if self.stride == 0 {
            return None;
        }
        let progress = u16::from(self.phase) + u16::from(self.cadence);
        self.phase = (progress % 256) as u8;
        (progress >= 256).then_some(u16::from(self.stride) * 16)
    }
}

/// The motion state maintained across observations.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct MotionState {
    /// The primary stored for this motion state.
    pub primary: Orientation,
    /// The secondary stored for this motion state.
    pub secondary: Orientation,
    /// The speed stored for this motion state.
    pub speed: Speed,
    /// The current short step target, not the final order target.
    pub destination: Option<Position>,
    /// The ground vector stored for this motion state.
    pub ground_vector: Displacement,
    /// The previous distance associated with this motion state, when present.
    pub previous_distance: Option<u32>,
    /// The route stored for this motion state.
    pub route: RouteCache,
    /// The history stored for this motion state.
    pub history: [Option<Position>; 2],
    /// Whether rough applies to this motion state.
    pub rough: bool,
    /// Source rough-terrain movement sample, retained for presentation.
    pub rough_offset: u8,
}

/// The possible motion proposal values used by motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionProposal {
    /// No operation is active.
    Idle,
    /// The turned alternative for motion proposal.
    Turned(TurnUpdate),
    /// The move alternative for motion proposal.
    Move {
        /// The from stored for this move.
        from: Position,
        /// The to stored for this move.
        to: Position,
        /// The magnitude stored for this move.
        magnitude: u16,
    },
}

impl MotionState {
    /// Construct the motion state with the supplied initial state.
    ///
    /// - `heading` The heading used by this operation.
    ///
    /// Returns the constructed motion state.
    pub fn new(heading: Heading) -> Self {
        Self {
            primary: Orientation::new(heading),
            secondary: Orientation::new(heading),
            speed: Speed::default(),
            destination: None,
            ground_vector: Displacement::default(),
            previous_distance: Some(0),
            route: RouteCache::default(),
            history: [None; 2],
            rough: false,
            rough_offset: 0,
        }
    }

    /// The first part of source step preparation always aligns both axes,
    /// even when the caller subsequently rejects the next cell.
    ///
    /// - `geometry` The geometry used by this operation.
    /// - `position` The position at which to perform the operation.
    /// - `turn_rate_base` The turn rate base used by this operation.
    ///
    /// Returns the align step.
    pub fn align_step(
        &mut self,
        geometry: &Geometry,
        position: Position,
        turn_rate_base: u16,
    ) -> Position {
        let direction = Direction::from_heading(self.primary.current);
        self.primary
            .request(direction.heading(), true, turn_rate_base);
        self.secondary
            .request(direction.heading(), false, turn_rate_base);
        self.previous_distance = None;
        geometry.adjacent(position, direction.heading())
    }

    /// Commit the kinematic part of a permitted step. Reservations,
    /// temporary-control expiration and collision effects are caller work.
    ///
    /// - `geometry` The geometry used by this operation.
    /// - `destination` The destination used by this operation.
    /// - `coefficient` The coefficient used by this operation.
    /// - `throttle` The throttle used by this operation.
    pub fn begin_step(
        &mut self,
        geometry: &Geometry,
        destination: Position,
        coefficient: u16,
        throttle: u8,
    ) {
        self.speed = Speed::tune(coefficient, u16::from(throttle));
        self.destination = Some(destination);
        let direction = Direction::from_heading(self.primary.current);
        let magnitude = if direction.diagonal() { 40 } else { 32 };
        self.ground_vector = geometry.scalar_displacement(magnitude, self.primary.current);
    }

    /// Advance only the source accumulator/turn gate and propose a move.
    /// This does NOT change the unit position, occupancy, health or links.
    /// A world transaction must accept or reject the candidate and dispatch
    /// any resulting game events before it commits a complete movement pass.
    ///
    /// - `geometry` The geometry used by this operation.
    /// - `position` The position at which to perform the operation.
    /// - `movement_class` The movement class used by this operation.
    ///
    /// Returns the propose tick.
    pub fn propose_tick(
        &mut self,
        geometry: &Geometry,
        position: Position,
        movement_class: u16,
    ) -> MotionProposal {
        if matches!(movement_class, 0 | 1) && self.primary.current != self.primary.desired {
            return MotionProposal::Turned(self.primary.advance());
        }
        let Some(pulse) = self.speed.pulse() else {
            return MotionProposal::Idle;
        };
        let distance = position
            .source_word_distance(self.destination.unwrap_or_default())
            .wrapping_add(16);
        let magnitude = pulse.min(distance);
        let to = if movement_class == 4 {
            geometry.fixed_motion(position, magnitude, self.primary.current)
        } else {
            position.wrapped_translation(self.ground_vector)
        };
        MotionProposal::Move {
            from: position,
            to,
            magnitude,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_advance_uses_the_shortest_wrapping_magnitude() {
        let sector = |heading: u8| (u16::from(heading) + 8) / 16 % 16;
        for current in 0..=u8::MAX {
            for desired in 0..=u8::MAX {
                let mut distance = i16::from(desired) - i16::from(current);
                if distance > 128 {
                    distance -= 256;
                } else if distance < -128 {
                    distance += 256;
                }
                let magnitude = distance.abs();
                for step in [0, 1, -1, magnitude, -magnitude, 127, -128, i16::MIN] {
                    let mut orientation = Orientation {
                        current: Heading::from_byte(current),
                        desired: Heading::from_byte(desired),
                        step,
                    };
                    let update = orientation.advance();
                    let (next, next_step) = if step == 0 {
                        (current, 0)
                    } else if magnitude as u16 <= step.unsigned_abs() {
                        (desired, 0)
                    } else {
                        (current.wrapping_add(step as u8), step)
                    };
                    assert_eq!(
                        (orientation.current.units(), orientation.step),
                        (next, next_step)
                    );
                    assert_eq!(update.changed, next != current);
                    assert_eq!(
                        update.sector_changed,
                        sector(current) != sector(next)
                            || Heading::from_byte(current).octant()
                                != Heading::from_byte(next).octant()
                    );
                }
            }
        }
    }

    #[test]
    fn half_turn_ties_and_cadence_are_deterministic() {
        let mut orientation = Orientation::new(Heading::from_byte(128));
        orientation.request(Heading::from_byte(0), false, 2);
        assert_eq!(orientation.step, 8);
        for _ in 0..16 {
            orientation.advance();
        }
        assert_eq!(orientation.current, Heading::from_byte(0));
        assert_eq!(orientation.step, 0);
        let mut speed = Speed::tune(8, 255);
        assert_eq!(speed.pulse(), None);
        assert_eq!(speed.pulse(), Some(16));
        assert_eq!(speed.phase, 0);
        assert_eq!(Speed::tune(8, 0).pulse(), None);
    }
}
