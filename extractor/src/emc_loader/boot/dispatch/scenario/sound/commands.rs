//! Sound command routing at 0x02DDC4, 0x02DDD6 and 0x02DD1E.
//!
//! A command uses either the three-byte Z80 bus event queue or the two-byte
//! work RAM fallback. Neither path plays audio during extraction.

/// Base address of the command classification bytes. The lookup at 0x2DD1E
/// uses a signed 16-bit argument relative to this table. The table address
/// uses 0x2DD24 as the displacement base.
pub const ORIGINAL_SOUND_CLASSIFIER_TABLE_BASE: usize = 0x02dd54;

// The fixed request passes command 41 to 0x167A. After 0x1596, event
// 0x12 uses the shared transport at 0x166A through 0x15DE and 0x15EA.
// The classifier selects immediate delivery at 0x1664 or a pending
// command byte at 0xFFF800.
