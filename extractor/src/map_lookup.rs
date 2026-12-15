//! Errors during map-cell lookup at 0x01A96E and 0x00BAFE.
//!
//! The pointer at 0x04AA1C identifies a RAM table of 4096 four-byte cells.
//! When bit 5 of byte 2 is set, byte 3 selects one of 73 object pointers
//! in the table at 0x04A716. The index starts at one.

use crate::cartridge::RomError;

use crate::ram::RamError;
use std::fmt;

/// The possible map lookup error values used by map lookup.
#[derive(Debug)]
pub enum MapLookupError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
}
impl fmt::Display for MapLookupError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(e) => write!(f, "{e}"),
            Self::Ram(e) => write!(f, "{e}"),
        }
    }
}
impl From<RomError> for MapLookupError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed map lookup error.
    fn from(e: RomError) -> Self {
        Self::Rom(e)
    }
}
impl From<RamError> for MapLookupError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed map lookup error.
    fn from(e: RamError) -> Self {
        Self::Ram(e)
    }
}
