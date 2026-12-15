//! Manage 73 map-object records.
//!
//! The reset at 0x00B7FE clears 0x1BF2 bytes starting at 0xFF4EB8.
//! Allocation at 0x00B906 clears a 98-byte slot, sets its initial words,
//! increments the active count at 0xFFD318 and appends a pointer at 0xFFD31C.
//! The caller at 0x00E580 handles the remaining initialization.

use crate::cartridge::RomError;

use crate::ram::RamError;
use std::fmt;

/// The possible map object pool error values used by map object pool.
#[derive(Debug)]
pub enum MapObjectPoolError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
}
impl fmt::Display for MapObjectPoolError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(err) => write!(f, "{err}"),
            Self::Ram(err) => write!(f, "{err}"),
        }
    }
}
impl From<RomError> for MapObjectPoolError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed map object pool error.
    fn from(value: RomError) -> Self {
        Self::Rom(value)
    }
}
impl From<RamError> for MapObjectPoolError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed map object pool error.
    fn from(value: RamError) -> Self {
        Self::Ram(value)
    }
}
