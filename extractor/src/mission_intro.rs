//! Read the initial scenario records in order using caller-supplied RAM.
//!
//! - Read header fields 0..8 at 0x016418.
//! - Retain count-word pointers for leading 0x0142 and 0x0146 records.
//! - For the first 0x0153 record, write the sign-extended map selector to
//!   0xFFC064, load terrain at 0x01B1D4, and derive the two big-endian
//!   words at 0xFFC238 and 0xFFC23C.
//! - Stop at 0x016590 before the 0x005A7A call.

use crate::cartridge::RomError;

use crate::ram::RamError;

use crate::terrain_map::TerrainError;
use std::fmt;

pub mod display_setup;

/// The possible mission intro error values used by mission intro.
#[derive(Debug)]
pub enum MissionIntroError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
    /// Failure caused by terrain.
    Terrain(TerrainError),
    /// The input failed validation.
    Invalid(&'static str),
}
impl fmt::Display for MissionIntroError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(e) => write!(f, "{e}"),
            Self::Ram(e) => write!(f, "{e}"),
            Self::Terrain(e) => write!(f, "{e}"),
            Self::Invalid(e) => write!(f, "{e}"),
        }
    }
}
impl From<RomError> for MissionIntroError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed mission intro error.
    fn from(e: RomError) -> Self {
        Self::Rom(e)
    }
}
impl From<RamError> for MissionIntroError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed mission intro error.
    fn from(e: RamError) -> Self {
        Self::Ram(e)
    }
}
impl From<TerrainError> for MissionIntroError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed mission intro error.
    fn from(e: TerrainError) -> Self {
        Self::Terrain(e)
    }
}
impl From<crate::rom_cpu::OriginalCpuError> for MissionIntroError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed mission intro error.
    fn from(e: crate::rom_cpu::OriginalCpuError) -> Self {
        use crate::rom_cpu::OriginalCpuError::*;
        match e {
            Rom(e) => Self::Rom(e),
            Ram(e) => Self::Ram(e),
        }
    }
}
