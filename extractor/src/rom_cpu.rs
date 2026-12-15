//! Bounded Motorola 68000 operations for the extractor.
//!
//! These routines run against an explicitly provided ROM and RAM snapshot.
//! They do not supply a fake game event loop, CPU bus, VDP, sound device,
//! or assumed initial RAM state. Unsupported non-RAM writes are errors.

use crate::cartridge::RomError;
use crate::ram::RamError;
use std::fmt;

/// The possible original CPU error values used by ROM CPU.
#[derive(Debug)]
pub enum OriginalCpuError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
}
impl fmt::Display for OriginalCpuError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(error) => write!(f, "{error}"),
            Self::Ram(error) => write!(f, "{error}"),
        }
    }
}
impl From<RomError> for OriginalCpuError {
    /// Convert the supplied value into this type.
    ///
    /// - `error` The source error to convert or report.
    ///
    /// Returns the constructed original CPU error.
    fn from(error: RomError) -> Self {
        Self::Rom(error)
    }
}
impl From<RamError> for OriginalCpuError {
    /// Convert the supplied value into this type.
    ///
    /// - `error` The source error to convert or report.
    ///
    /// Returns the constructed original CPU error.
    fn from(error: RamError) -> Self {
        Self::Ram(error)
    }
}
