//! Fixed-step timing for the graphical host's independently paced screens.

/// Tick micros used by mod.
const TICK_MICROS: u64 = 20_000;
/// Work limit for one presentation frame, regardless of the queued time.
const MAX_TICKS_PER_FRAME: u8 = 5;
/// Cap on remembered wall-clock time after a long stall or tab suspension.
const MAX_PENDING_MICROS: u64 = 250_000;

/// The frame clock maintained across observations.
#[derive(Default)]
pub(super) struct FrameClock {
    /// The pending micros stored for this frame clock.
    pending_micros: u64,
    /// Remaining simulation ticks available in the current host frame.
    tick_budget: u8,
}

impl FrameClock {
    /// Add the frame.
    ///
    /// - `seconds` The seconds used by this operation.
    pub(super) fn add_frame(&mut self, seconds: f32) {
        // Round at the host boundary so a reported 20 ms frame delivers one
        // whole tick even when the f32 value is just below the exact duration.
        let micros = (f64::from(seconds.max(0.0)) * 1_000_000.0).round() as u64;
        self.pending_micros = self
            .pending_micros
            .saturating_add(micros)
            .min(MAX_PENDING_MICROS);
        self.tick_budget = MAX_TICKS_PER_FRAME;
    }

    /// Take the tick.
    ///
    /// Returns whether the tick test or action succeeded.
    pub(super) fn take_tick(&mut self) -> bool {
        if self.tick_budget == 0 || self.pending_micros < TICK_MICROS {
            return false;
        }
        self.tick_budget -= 1;
        self.pending_micros -= TICK_MICROS;
        true
    }

    /// Clear the frame clock.
    pub(super) fn clear(&mut self) {
        self.pending_micros = 0;
        self.tick_budget = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::FrameClock;

    #[test]
    fn a_nominal_frame_delivers_exactly_one_tick() {
        let mut clock = FrameClock::default();
        for _ in 0..50 {
            clock.add_frame(0.02);
            assert!(clock.take_tick());
            assert!(!clock.take_tick());
        }
    }

    #[test]
    fn draining_ticks_preserves_the_fraction_for_the_next_frame() {
        let mut clock = FrameClock::default();
        clock.add_frame(0.013);
        assert!(!clock.take_tick());
        clock.add_frame(0.031);
        assert!(clock.take_tick());
        assert!(clock.take_tick());
        assert!(!clock.take_tick());
        clock.add_frame(0.016);
        assert!(clock.take_tick());
        assert!(!clock.take_tick());
    }

    #[test]
    fn a_slow_frame_drains_its_backlog_over_several_presentations() {
        let mut clock = FrameClock::default();
        clock.add_frame(0.019);
        clock.add_frame(0.120);
        for _ in 0..5 {
            assert!(clock.take_tick());
        }
        assert!(!clock.take_tick());
        clock.add_frame(0.001);
        for _ in 0..2 {
            assert!(clock.take_tick());
        }
        assert!(!clock.take_tick());
    }

    #[test]
    fn resuming_after_a_long_pause_keeps_only_bounded_pending_time() {
        let mut clock = FrameClock::default();
        for (elapsed, expected) in [(5.0, 5), (0.0, 5), (0.0, 2), (0.010, 1)] {
            clock.add_frame(elapsed);
            for _ in 0..expected {
                assert!(clock.take_tick());
            }
            assert!(!clock.take_tick());
        }
    }

    #[test]
    fn clearing_on_transition_discards_whole_ticks_and_the_fraction() {
        let mut clock = FrameClock::default();
        clock.add_frame(0.095);
        assert!(clock.take_tick());
        clock.clear();
        assert!(!clock.take_tick());
        clock.add_frame(0.019);
        assert!(!clock.take_tick());
        clock.add_frame(0.001);
        assert!(clock.take_tick());
        assert!(!clock.take_tick());
    }
}
