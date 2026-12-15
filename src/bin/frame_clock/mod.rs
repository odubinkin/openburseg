//! Fixed-step timing for the graphical host's independently paced screens.

/// Tick micros used by mod.
const TICK_MICROS: u64 = 20_000;
/// Max frame seconds used by mod.
const MAX_FRAME_SECONDS: f32 = 0.1;

/// The frame clock maintained across observations.
#[derive(Default)]
pub(super) struct FrameClock {
    /// The pending micros stored for this frame clock.
    pending_micros: u64,
}

impl FrameClock {
    /// Add the frame.
    ///
    /// - `seconds` The seconds used by this operation.
    pub(super) fn add_frame(&mut self, seconds: f32) {
        // Round at the host boundary so a reported 20 ms frame delivers one
        // whole tick even when the f32 value is just below the exact duration.
        let micros = f64::from(seconds.clamp(0.0, MAX_FRAME_SECONDS)) * 1_000_000.0;
        self.pending_micros += micros.round() as u64;
    }

    /// Take the tick.
    ///
    /// Returns whether the tick test or action succeeded.
    pub(super) fn take_tick(&mut self) -> bool {
        if self.pending_micros < TICK_MICROS {
            return false;
        }
        self.pending_micros -= TICK_MICROS;
        true
    }

    /// Clear the frame clock.
    pub(super) fn clear(&mut self) {
        self.pending_micros = 0;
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
    fn a_slow_frame_delivers_at_most_five_ticks() {
        let mut clock = FrameClock::default();
        clock.add_frame(0.019);
        clock.add_frame(1.0);
        for _ in 0..5 {
            assert!(clock.take_tick());
        }
        assert!(!clock.take_tick());
        clock.add_frame(0.001);
        assert!(clock.take_tick());
        assert!(!clock.take_tick());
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
