//! Deadlines for construction, house updates, displayed credits, and mission outcomes.

use super::*;

/// The possible deadline order values used by clocks.
#[derive(Clone, Copy)]
pub(in crate::world) enum DeadlineOrder {
    /// The unsigned alternative for deadline order.
    Unsigned,
    /// The signed alternative for deadline order.
    Signed,
    /// The strict unsigned alternative for deadline order.
    StrictUnsigned,
}

/// Actor deadlines use the wrapping mission clock, whose signed and
/// unsigned comparisons differ even on adjacent scheduler gates.
///
/// - `now` The current tick on this operation's clock.
/// - `next` The next to update.
/// - `period` The period used by this operation.
/// - `order` The order to assign or inspect.
///
/// Returns whether the deadline test or action succeeded.
pub(in crate::world) fn deadline(
    now: u64,
    next: &mut u64,
    period: u64,
    order: DeadlineOrder,
) -> bool {
    let now = now as u32;
    let previous = *next as u32;
    let due = match order {
        DeadlineOrder::Unsigned => now >= previous,
        DeadlineOrder::Signed => (now as i32) >= previous as i32,
        DeadlineOrder::StrictUnsigned => now > previous,
    };
    if due {
        *next = u64::from(now.wrapping_add(period as u32));
    }
    due
}

/// The building clock maintained across observations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct BuildingClock {
    /// The deadlines stored for this building clock.
    pub(super) deadlines: [u64; 4],
}
/// The building due used by the clocks module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingDue {
    /// Whether economy applies to this building due.
    pub economy: bool,
    /// Whether foundation applies to this building due.
    pub foundation: bool,
    /// Whether scripts applies to this building due.
    pub scripts: bool,
    /// Whether palace applies to this building due.
    pub palace: bool,
}
impl BuildingClock {
    /// Periods used by building clock.
    pub const PERIODS: [u64; 4] = [30, 10800, 5, 60];
    /// Read the deadlines recorded in the building clock.
    ///
    /// Returns the deadlines values in the order shown by the signature.
    pub fn deadlines(self) -> [u64; 4] {
        self.deadlines
    }
    /// Advance the building clock.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the advance.
    pub fn advance(&mut self, now: u64, stage: u8) -> BuildingDue {
        use DeadlineOrder::{Signed, Unsigned};
        let d = &mut self.deadlines;
        BuildingDue {
            economy: deadline(now, &mut d[0], Self::PERIODS[0], Unsigned),
            foundation: stage > 2 && deadline(now, &mut d[1], Self::PERIODS[1], Unsigned),
            scripts: deadline(now, &mut d[2], Self::PERIODS[2], Signed),
            palace: deadline(now, &mut d[3], Self::PERIODS[3], Signed),
        }
    }
}

/// The house clock maintained across observations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct HouseClock {
    /// The deadlines stored for this house clock.
    pub(super) deadlines: [u64; 6],
    /// Stock deadline on the clock that advances this house clock.
    pub stock_deadline: u64,
}
/// The house due used by the clocks module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HouseDue {
    /// Whether maintenance applies to this house due.
    pub maintenance: bool,
    /// Whether upkeep applies to this house due.
    pub upkeep: bool,
    /// Whether starport applies to this house due.
    pub starport: bool,
    /// Whether reinforcements applies to this house due.
    pub reinforcements: bool,
    /// Whether reserved gate applies to this house due.
    pub reserved_gate: bool,
    /// Whether palace applies to this house due.
    pub palace: bool,
    /// Whether stock applies to this house due.
    pub stock: bool,
}
impl HouseClock {
    /// Periods used by house clock.
    pub const PERIODS: [u64; 6] = [900, 10800, 60, 600, 5, 60];
    /// Read the deadlines recorded in the house clock.
    ///
    /// Returns the deadlines values in the order shown by the signature.
    pub fn deadlines(self) -> [u64; 6] {
        self.deadlines
    }
    /// Advance the house clock.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `upkeep_start` The upkeep start used by this operation.
    ///
    /// Returns the advance.
    pub fn advance(&mut self, now: u64, upkeep_start: u64) -> HouseDue {
        use DeadlineOrder::{Signed, StrictUnsigned, Unsigned};
        let d = &mut self.deadlines;
        HouseDue {
            maintenance: deadline(now, &mut d[0], Self::PERIODS[0], Unsigned),
            upkeep: (now as i32) >= upkeep_start as i32
                && deadline(now, &mut d[1], Self::PERIODS[1], StrictUnsigned),
            starport: deadline(now, &mut d[2], Self::PERIODS[2], Unsigned),
            reinforcements: deadline(now, &mut d[3], Self::PERIODS[3], Signed),
            reserved_gate: deadline(now, &mut d[4], Self::PERIODS[4], Signed),
            palace: deadline(now, &mut d[5], Self::PERIODS[5], Signed),
            stock: deadline(now, &mut self.stock_deadline, 1800, Signed),
        }
    }
}

/// The stock indicator uses a signed word delta and an eighth-credit
/// accumulator; displayed and rounded text values are distinct.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct CreditCounter {
    /// The displayed stored for this credit counter.
    pub displayed: u32,
    /// The integer stored for this credit counter.
    pub integer: u32,
    /// The fraction stored for this credit counter.
    pub fraction: i32,
    /// The next update stored for this credit counter.
    pub next_update: u64,
    /// The sound cadence stored for this credit counter.
    pub sound_cadence: u16,
    // Last requested glyph value. A forced market debit publishes its
    // integer text without discarding the fractional accumulator.
    /// The glyphs stored for this credit counter.
    glyphs: u32,
}
/// The credit change used by the clocks module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreditChange {
    /// The displayed stored for this credit change.
    pub displayed: u32,
    /// The rounded stored for this credit change.
    pub rounded: u32,
    /// The sound associated with this credit change, when present.
    pub sound: Option<u16>,
}
impl CreditCounter {
    /// Construct the credit counter with the supplied initial state.
    ///
    /// - `initial` The initial used by this operation.
    ///
    /// Returns the constructed credit counter.
    pub fn new(initial: u32) -> Self {
        Self {
            displayed: initial,
            integer: initial,
            fraction: 0,
            next_update: 0,
            sound_cadence: 0,
            glyphs: initial,
        }
    }

    /// The credit clock retains its own unsigned, wrapping deadline even
    /// when the enclosing simulation counts observations in a wider type.
    ///
    /// - `now` The current tick on this operation's clock.
    ///
    /// Returns whether the due test or action succeeded.
    fn due(&self, now: u64) -> bool {
        now as u32 >= self.next_update as u32
    }

    /// Set the next update.
    ///
    /// - `now` The current tick on this operation's clock.
    fn set_next_update(&mut self, now: u64) {
        self.next_update = u64::from((now as u32).wrapping_add(1));
    }

    /// Mode two forces a fresh integer accumulator, but retains the
    /// fractional history and sound cadence across a scenario reload.
    /// It executes a normal delta step; it does not snap to the balance.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `credits` The current credit amount.
    ///
    /// Returns the loader if it is available.
    pub(super) fn initialize_loader(&mut self, now: u64, credits: u32) -> Option<CreditChange> {
        self.set_next_update(now);
        self.displayed = credits;
        if credits == u32::from(u16::MAX) {
            return None;
        }
        self.integer = 0;
        Some(self.apply_delta(credits))
    }

    /// Obtain the rounded for the credit counter.
    ///
    /// Returns the rounded.
    pub fn rounded(self) -> u32 {
        self.integer.wrapping_add(u32::from(self.fraction > 0))
    }

    /// Read the glyphs recorded in the credit counter.
    ///
    /// Returns the glyphs.
    pub fn glyphs(self) -> u32 {
        self.glyphs
    }

    /// Warning work shares the credit deadline, including the no-change
    /// return where there is no glyph upload or sound request.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `credits` The current credit amount.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `warning` The warning to update.
    ///
    /// Returns the resulting `CreditChange` when available.
    pub fn advance_with_warning(
        &mut self,
        now: u64,
        credits: u32,
        elapsed: u16,
        warning: &mut CreditWarning,
    ) -> Option<CreditChange> {
        if self.due(now) {
            warning.observe(self.displayed, credits, elapsed);
        }
        let change = self.advance(now, credits)?;
        warning.credit_text_changed(change.rounded);
        Some(change)
    }

    /// The Starport mode-three call occurs before the actual owner debit.
    /// It bypasses the normal deadline and publishes the clamped displayed
    /// amount without altering the fractional history or sound cadence.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `price` The credit amount charged for the selection.
    /// - `balance` The balance used by this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    /// - `warning` The warning to update.
    pub fn market_debit(
        &mut self,
        now: u64,
        price: u32,
        balance: u32,
        elapsed: u16,
        warning: &mut CreditWarning,
    ) {
        self.displayed = self.displayed.saturating_sub(price);
        self.set_next_update(now);
        warning.observe(self.displayed, balance, elapsed);
        if self.displayed != balance {
            self.integer = self.displayed;
            self.glyphs = self.displayed;
            warning.credit_text_changed(self.glyphs);
        }
    }

    /// Mode-zero counter arithmetic. The warning-aware entry point also
    /// handles the independent notice gate. Sound is dispatched by the caller.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `credits` The current credit amount.
    ///
    /// Returns the advance if it is available.
    pub fn advance(&mut self, now: u64, credits: u32) -> Option<CreditChange> {
        if !self.due(now) {
            return None;
        }
        self.set_next_update(now);
        if self.displayed == credits || self.integer == credits {
            return None;
        }
        Some(self.apply_delta(credits))
    }

    /// Apply the change.
    ///
    /// - `credits` The current credit amount.
    ///
    /// Returns the change.
    fn apply_delta(&mut self, credits: u32) -> CreditChange {
        let delta = credits.wrapping_sub(self.integer) as u16 as i16;
        let step = if delta == 0 {
            0
        } else {
            let quarter = delta >> 2;
            (if quarter == 0 { 1 } else { quarter }).clamp(-128, 128)
        };
        let mut fraction = if delta == 0 {
            0
        } else {
            self.fraction.wrapping_add(i32::from(step))
        };
        if fraction < 0 && self.integer == 0 {
            fraction = 0;
        }
        let mut integer = self.integer.wrapping_add((fraction >> 3) as u32);
        if fraction < 0 {
            integer = integer.wrapping_add(1);
            fraction |= 0xfff8;
        } else if fraction > 0 {
            fraction &= 7;
        }
        if (integer as i32) < 0 {
            integer = 0;
        }
        self.integer = integer;
        self.fraction = fraction;
        self.displayed = if fraction < 0 {
            integer.saturating_sub(1)
        } else {
            integer
        };
        let sound = (self.sound_cadence & 3 == 0).then_some(if step > 0 { 52 } else { 53 });
        self.sound_cadence = self.sound_cadence.wrapping_add(1);
        self.glyphs = self.rounded();
        CreditChange {
            displayed: self.displayed,
            rounded: self.rounded(),
            sound,
        }
    }
}

/// The outcome clock maintained across observations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct OutcomeClock {
    /// The next poll stored for this outcome clock.
    pub next_poll: u64,
}
impl OutcomeClock {
    /// Apply the defer operation to the outcome clock.
    ///
    /// - `now` The current tick on this operation's clock.
    pub(super) fn defer(&mut self, now: u32) {
        self.next_poll = u64::from(now.wrapping_add(300));
    }

    /// Strict comparison: the source does not poll at the deadline itself.
    /// An ending does not move the deadline.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `conditions` The conditions used by this operation.
    /// - `input` The input to interpret or dispatch.
    ///
    /// Returns the poll if it is available.
    pub fn poll(
        &mut self,
        now: u64,
        conditions: crate::mission::MissionConditions,
        input: OutcomeInput,
    ) -> Option<MissionOutcome> {
        let now = now as u32;
        if now <= self.next_poll as u32 {
            return None;
        }
        let result = outcome(conditions, input);
        if result == MissionOutcome::Running {
            self.defer(now);
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::MissionConditions;

    #[test]
    fn deadlines_distinguish_equality_and_signed_order_and_rearm_on_wrap() {
        let mut next = 3;
        assert!(!deadline(3, &mut next, 5, DeadlineOrder::StrictUnsigned));
        assert_eq!(next, 3);
        assert!(deadline(3, &mut next, 5, DeadlineOrder::Unsigned));
        assert_eq!(next, 8);

        let sign_bit = 1u64 << 31;
        assert!(!deadline(sign_bit, &mut next, 5, DeadlineOrder::Signed));
        assert_eq!(next, 8);
        assert!(deadline(sign_bit, &mut next, 5, DeadlineOrder::Unsigned));
        assert_eq!(next, sign_bit + 5);
        assert!(deadline(
            u64::from(u32::MAX),
            &mut next,
            5,
            DeadlineOrder::Unsigned
        ));
        assert_eq!(next, 4);
        assert!(!deadline(
            (1 << 32) + 3,
            &mut next,
            5,
            DeadlineOrder::Unsigned
        ));
        assert!(deadline(
            (1 << 32) + 4,
            &mut next,
            5,
            DeadlineOrder::Unsigned
        ));
        assert_eq!(next, 9);
    }

    #[test]
    fn building_and_house_gates_only_rearm_after_eligible_work() {
        let mut buildings = BuildingClock::default();
        let early = buildings.advance(10, 2);
        assert!(early.economy && early.scripts && early.palace);
        assert!(!early.foundation);
        assert_eq!(buildings.deadlines(), [40, 0, 15, 70]);
        let later = buildings.advance(10, 3);
        assert!(later.foundation);
        assert!(!(later.economy || later.scripts || later.palace));
        assert_eq!(buildings.deadlines(), [40, 10_810, 15, 70]);

        let mut houses = HouseClock::default();
        assert!(!houses.advance(49, 50).upkeep);
        assert_eq!(houses.deadlines()[1], 0);
        assert!(houses.advance(50, 50).upkeep);
        assert_eq!(houses.deadlines()[1], 10_850);
        assert!(!houses.advance(10_850, 50).upkeep);
        assert!(houses.advance(10_851, 50).upkeep);
    }

    #[test]
    fn credit_counter_applies_word_deltas_without_displaying_negative_balances() {
        let mut counter = CreditCounter::new(0);
        counter.fraction = 3;
        let change = counter.advance(1, 0x1_0000).unwrap();
        assert_eq!(
            (counter.fraction, change.displayed, change.rounded),
            (0, 0, 0)
        );
        let change = counter.advance(2, 0xffe0).unwrap();
        assert_eq!(
            (counter.fraction, change.displayed, change.rounded),
            (0, 0, 0)
        );

        let mut counter = CreditCounter::new(i32::MAX as u32);
        let change = counter.advance(1, 0x8000_003f).unwrap();
        assert_eq!(
            (counter.integer, change.displayed, change.rounded),
            (0, 0, 0)
        );
    }

    #[test]
    fn outcome_poll_rearms_only_while_running_and_waits_past_deadline() {
        let mut clock = OutcomeClock::default();
        clock.defer(u32::MAX - 10);
        assert_eq!(clock.next_poll, 289);
        let conditions = MissionConditions {
            victory_flags: 1,
            ending_flags: 0,
        };
        let mut input = OutcomeInput {
            stage: 2,
            own_buildings: 1,
            other_buildings: 1,
            displayed_credits: None,
            credit_goal: 0,
            elapsed_ticks: 0,
            deadline: 0,
        };
        let epoch = 1 << 32;
        assert_eq!(clock.poll(epoch + 289, conditions, input), None);
        assert_eq!(
            clock.poll(epoch + 290, conditions, input),
            Some(MissionOutcome::Running)
        );
        assert_eq!(clock.next_poll, 590);
        input.other_buildings = 0;
        assert_eq!(clock.poll(epoch + 590, conditions, input), None);
        assert_eq!(
            clock.poll(epoch + 591, conditions, input),
            Some(MissionOutcome::Victory)
        );
        assert_eq!(clock.next_poll, 590);
    }

    #[test]
    fn credit_updates_are_once_per_tick_and_market_debit_retains_fraction() {
        let mut credits = CreditCounter::new(100);
        let gain = credits.advance(0, 101).unwrap();
        assert_eq!(
            (gain.displayed, gain.rounded, gain.sound),
            (100, 101, Some(52))
        );
        let before = credits;
        assert_eq!(credits.advance(0, 200), None);
        assert_eq!(credits, before);

        let mut warning = CreditWarning::default();
        credits.market_debit(10, 150, 4, 1, &mut warning);
        assert_eq!((credits.displayed, credits.glyphs()), (0, 0));
        assert_eq!(
            (credits.fraction, credits.sound_cadence),
            (before.fraction, before.sound_cadence)
        );
        assert_eq!(credits.advance(10, 200), None);
        assert!(credits.advance(11, 200).is_some());

        let loss = CreditCounter::new(100).advance(0, 0).unwrap();
        assert_eq!(
            (loss.displayed, loss.rounded, loss.sound),
            (96, 97, Some(53))
        );
    }
}
