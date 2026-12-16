//! Versioned deterministic gameplay byte stream and its inclusive range mapping.

/// A per-session SplitMix64 stream with explicit seed and byte order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct GameRandom {
    /// SplitMix64 state before the next word is generated.
    state: u64,
    /// Unread bytes of the current word, with the next byte in the low bits.
    buffered: u64,
    /// Number of bytes remaining in the buffer.
    unread: u8,
    /// Authored byte source for search and rollback tests.
    #[cfg(any(test, feature = "test-support"))]
    #[transient]
    controlled: Option<ControlledBytes>,
}

/// An authored byte source with an independent draw counter.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ControlledBytes {
    /// Byte repeated at the start of each cycle.
    first: u8,
    /// Length of the repeated prefix.
    first_count: u32,
    /// Byte returned after the prefix or explicit sequence.
    other: u8,
    /// Cycle length, when the repeated prefix should restart.
    period: Option<std::num::NonZeroU32>,
    /// Draws consumed by this copy of the test stream.
    consumed: u32,
    /// Explicit bytes supplied in place of the repeated prefix.
    sequence: Option<&'static [u8]>,
}

impl GameRandom {
    /// Stream layout and algorithm used for native replay snapshots.
    pub const STREAM_VERSION: u8 = 1;

    /// Construct the cold-start stream using the existing three-byte seed.
    ///
    /// Returns the constructed game random.
    pub fn cold_start() -> Self {
        Self::new([0x9f, 0x28, 0x5a])
    }

    /// Construct a stream from three seed bytes in little-endian order.
    /// The high bytes of the 64-bit seed are zero.
    ///
    /// - `seed` The seed used by this operation.
    ///
    /// Returns the constructed game random.
    pub fn new(seed: [u8; 3]) -> Self {
        Self {
            state: u64::from(u32::from_le_bytes([seed[0], seed[1], seed[2], 0])),
            buffered: 0,
            unread: 0,
            #[cfg(any(test, feature = "test-support"))]
            controlled: None,
        }
    }

    /// Construct a scripted stream for gameplay and host tests.
    /// - `first` The byte used for the prefix.
    /// - `first_count` The length of the prefix.
    /// - `other` The constant byte after the prefix.
    /// Returns the controlled test stream.
    #[cfg(any(test, feature = "test-support"))]
    pub fn controlled(first: u8, first_count: u32, other: u8) -> Self {
        Self {
            controlled: Some(ControlledBytes {
                first,
                first_count,
                other,
                period: None,
                consumed: 0,
                sequence: None,
            }),
            ..Self::new([0; 3])
        }
    }

    #[cfg(test)]
    pub(crate) fn controlled_sequence(bytes: &'static [u8], tail: u8) -> Self {
        let mut random = Self::controlled(tail, 0, tail);
        random.controlled.as_mut().unwrap().sequence = Some(bytes);
        random
    }

    #[cfg(test)]
    pub(crate) fn controlled_period(
        first: u8,
        first_count: u32,
        other: u8,
        other_count: u32,
    ) -> Self {
        let mut random = Self::controlled(first, first_count, other);
        random.controlled.as_mut().unwrap().period =
            std::num::NonZeroU32::new(first_count + other_count);
        random
    }

    #[cfg(test)]
    pub(crate) fn controlled_draws(self) -> u32 {
        self.controlled.expect("authored byte source").consumed
    }
    /// Encode the complete gameplay stream state in an explicit order.
    ///
    /// Returns the version, unread count, little-endian generator state,
    /// and little-endian buffered word.
    pub fn state(self) -> [u8; 18] {
        let mut snapshot = [0; 18];
        snapshot[0] = Self::STREAM_VERSION;
        snapshot[1] = self.unread;
        snapshot[2..10].copy_from_slice(&self.state.to_le_bytes());
        snapshot[10..18].copy_from_slice(&self.buffered.to_le_bytes());
        snapshot
    }

    /// Draw one byte from the low end of the current SplitMix64 word.
    ///
    /// Returns the next byte in little-endian word order.
    pub fn next_byte(&mut self) -> u8 {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(controlled) = &mut self.controlled {
            let draw = controlled.period.map_or(controlled.consumed, |period| {
                controlled.consumed % period.get()
            });
            controlled.consumed = controlled.consumed.saturating_add(1);
            if let Some(sequence) = controlled.sequence {
                return sequence
                    .get(draw as usize)
                    .copied()
                    .unwrap_or(controlled.other);
            }
            return if draw < controlled.first_count {
                controlled.first
            } else {
                controlled.other
            };
        }
        if self.unread == 0 {
            self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut word = self.state;
            word = (word ^ (word >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            self.buffered = word ^ (word >> 31);
            self.unread = 8;
        }
        let byte = self.buffered as u8;
        self.buffered >>= 8;
        self.unread -= 1;
        byte
    }

    /// Select a value in an inclusive byte range using one draw from [`Self::next_byte`].
    ///
    /// Clear successive high bits of the same byte until the offset fits the range.
    /// Keep this nonuniform mapping when replacing the generator because it materially
    /// affects gameplay. For example, with uniform input bytes, `range(0, 26)` selects
    /// each starport stock index from 11 through 15 twice as often as each other index.
    /// Uniform sampling would also change how often idle units turn.
    ///
    /// - `lower` Inclusive start of the wrapping range.
    /// - `upper` Inclusive end of the wrapping range.
    ///
    /// Returns `lower` plus the masked offset. A span of 256 wraps to zero in
    /// byte arithmetic, so `range(0, 255)` always returns zero and still consumes a byte.
    pub fn range(&mut self, lower: u8, upper: u8) -> u8 {
        range_from_byte(self.next_byte(), lower, upper)
    }
    /// Next team scheduling deadline; the time base is provided by the game.
    ///
    /// - `now` The current tick on this operation's clock.
    ///
    /// Returns the team deadline.
    pub fn team_deadline(&mut self, now: u64) -> u64 {
        u64::from((now as u32).wrapping_add(u32::from(self.next_byte() & 7) + 5))
    }
}

/// Apply the inclusive wrapping range mapping to an already drawn byte.
///
/// - `value` One sampled byte.
/// - `lower` The inclusive start bound.
/// - `upper` The inclusive end bound.
///
/// Returns the masked offset added to the lower bound.
fn range_from_byte(mut value: u8, lower: u8, upper: u8) -> u8 {
    let size = upper.wrapping_sub(lower).wrapping_add(1);
    let mut mask = u8::MAX;
    while value >= size && value != 0 {
        mask >>= 1;
        value &= mask;
    }
    lower.wrapping_add(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_one_emits_splitmix_words_in_little_endian_order() {
        let vectors = [
            (
                [231, 57, 119],
                // provenance: SplitMix64 version-one output from the authored seed above.
                [
                    247, 129, 233, 200, 2, 221, 251, 57, 109, 7, 106, 22, 153, 83, 60, 218, 215,
                    14, 107, 247, 82, 26, 74, 144,
                ],
            ),
            (
                [0, 0, 0],
                // provenance: SplitMix64 version-one output from the zero seed.
                [
                    175, 205, 29, 123, 57, 168, 32, 226, 244, 101, 185, 161, 106, 158, 120, 110,
                    79, 69, 9, 128, 24, 93, 196, 6,
                ],
            ),
        ];
        for (seed, expected) in vectors {
            let mut stream = GameRandom::new(seed);
            let actual: [u8; 24] = std::array::from_fn(|_| stream.next_byte());
            assert_eq!(actual, expected);
            assert_eq!(stream.state()[..2], [1, 0]);
            stream.next_byte();
            assert_eq!(stream.state()[..2], [1, 7]);
        }
    }

    #[test]
    fn new_stream_samples_the_existing_range_weights() {
        let mut stock = [0u32; 27];
        let mut mid_prices = 0u32;
        let mut total_prices = 0u32;
        let mut idle_turns = 0u32;
        const SAMPLES: u32 = 32 * 8192;
        for seed in 0..32u8 {
            let mut stream = GameRandom::new([seed, seed.wrapping_mul(19), 175 - seed]);
            for _ in 0..8192 {
                stock[usize::from(stream.range(0, 26))] += 1;
                let price = 60 + u32::from(stream.range(0, 50)) + u32::from(stream.range(0, 50));
                total_prices += price;
                mid_prices += u32::from((100..=120).contains(&price));
                idle_turns += u32::from(stream.range(0, 10) <= 2);
            }
        }
        for (slot, hits) in stock.into_iter().enumerate() {
            let weight = if (11..=15).contains(&slot) { 2 } else { 1 };
            assert!(hits.abs_diff(SAMPLES * weight / 32) < SAMPLES / 400);
        }
        let price_share = f64::from(mid_prices) / f64::from(SAMPLES);
        let price_mean = f64::from(total_prices) / f64::from(SAMPLES);
        let turn_share = f64::from(idle_turns) / f64::from(SAMPLES);
        assert!((0.402..0.414).contains(&price_share));
        assert!((109.8..110.2).contains(&price_mean));
        assert!((0.182..0.193).contains(&turn_share));
        eprintln!(
            "new stream price band={price_share:.5}, mean={price_mean:.3}, idle turns={turn_share:.5}"
        );
    }

    #[test]
    fn byte_range_mapping_matches_all_bounds_and_samples() {
        for lower in 0..=u8::MAX {
            for upper in 0..=u8::MAX {
                let span = (256 + u16::from(upper) - u16::from(lower) + 1) % 256;
                for byte in 0..=u8::MAX {
                    let mut period = 256;
                    let byte_word = u16::from(byte);
                    while period > 1 && byte_word % period >= span {
                        period /= 2;
                    }
                    let expected = lower.wrapping_add((byte_word % period) as u8);
                    assert_eq!(
                        range_from_byte(byte, lower, upper),
                        expected,
                        "{lower}, {upper}, {byte}"
                    );
                }
            }
        }
    }

    #[test]
    fn logical_range_consumes_exactly_one_byte_even_for_degenerate_bounds() {
        let mut random = GameRandom::new([58, 174, 109]);
        let mut expected = random;
        assert_eq!(random.range(86, 86), 86);
        expected.next_byte();
        assert_eq!(random, expected);
        assert_eq!(random.range(0, 255), 0);
        expected.next_byte();
        assert_eq!(random, expected);
        assert_eq!(random.range(1, 0), 1);
        expected.next_byte();
        assert_eq!(random, expected);
        for (start, end) in [(250, 7), (0, 26), (9, 127), (231, 252)] {
            let byte = expected.next_byte();
            assert_eq!(random.range(start, end), range_from_byte(byte, start, end));
            assert_eq!(random, expected);
        }
    }
}
