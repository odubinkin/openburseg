//! EMC resource loading and entry validation.
//!
//! The loader handles a bounded set of resource requests. The engine runs
//! the decoded scripts separately.

use crate::cartridge::Cartridge;
use crate::cartridge::RomError;
use crate::ram::RamError;
use std::fmt;

/// The possible EMC loader error values used by EMC loader.
#[derive(Debug)]
pub enum EmcLoaderError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
    /// The input failed validation.
    Invalid(&'static str),
}

impl fmt::Display for EmcLoaderError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(err) => write!(f, "{err}"),
            Self::Ram(err) => write!(f, "{err}"),
            Self::Invalid(reason) => write!(f, "invalid original EMC loader state: {reason}"),
        }
    }
}
impl From<RomError> for EmcLoaderError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed EMC loader error.
    fn from(value: RomError) -> Self {
        Self::Rom(value)
    }
}
impl From<RamError> for EmcLoaderError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed EMC loader error.
    fn from(value: RamError) -> Self {
        Self::Ram(value)
    }
}

/// Check a loader routine against its reference digest.
///
/// - `rom` The cartridge image from which to read.
/// - `pc` The program counter at the operation.
/// - `length` Number of bytes to check.
/// - `expected` SHA-256 digest for the supported revision.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard_code(
    rom: &Cartridge,
    pc: usize,
    length: usize,
    expected: &str,
) -> Result<(), EmcLoaderError> {
    if !rom.matches_region(pc, length, expected)? {
        return Err(EmcLoaderError::Invalid(
            "original EMC routine opcode bytes changed",
        ));
    }
    Ok(())
}

pub mod boot;
