//! Errors during the unit status check and early returns at 0xE580.
//!
//! The check at 0x010BA2 reads type data and caller-supplied RAM. Its result
//! selects 100 or zero for byte 0x55 of the 98-byte map object.
//!
//! After the write of 0xFFFF at offset 0x52 by 0xE66C, the check at 0xFA84
//! returns zero for a null object or a clear flag bit 1 (0xFACE to 0xFE4C).
//! With the flag set, D3 = 0xFFFD clears offset 0x5A and returns zero.
//! The 0xE580 path uses D3 = 0xFFFE and stops before 0xFE58.

use crate::cartridge::RomError;

use crate::ram::RamError;

use crate::unit_metadata::UnitMetadataError;

use std::fmt;

/// The possible predicate error values used by unit predicate.
#[derive(Debug)]
pub enum PredicateError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
    /// Failure caused by metadata.
    Metadata(UnitMetadataError),
}
impl fmt::Display for PredicateError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(e) => write!(f, "{e}"),
            Self::Ram(e) => write!(f, "{e}"),
            Self::Metadata(e) => write!(f, "{e}"),
        }
    }
}
impl From<RomError> for PredicateError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed predicate error.
    fn from(e: RomError) -> Self {
        Self::Rom(e)
    }
}
impl From<RamError> for PredicateError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed predicate error.
    fn from(e: RamError) -> Self {
        Self::Ram(e)
    }
}
impl From<UnitMetadataError> for PredicateError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed predicate error.
    fn from(e: UnitMetadataError) -> Self {
        Self::Metadata(e)
    }
}

impl From<crate::rom_cpu::OriginalCpuError> for PredicateError {
    /// Convert the supplied value into this type.
    ///
    /// - `error` The source error to convert or report.
    ///
    /// Returns the constructed predicate error.
    fn from(error: crate::rom_cpu::OriginalCpuError) -> Self {
        match error {
            crate::rom_cpu::OriginalCpuError::Rom(e) => Self::Rom(e),
            crate::rom_cpu::OriginalCpuError::Ram(e) => Self::Ram(e),
        }
    }
}
