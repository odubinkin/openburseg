//! RAM pool for family-7 scenario records.
//!
//! Pool reset (0x02DE28), allocation (0x02DEFE), context initialization
//! (0x016E78), and legacy direct-write diagnostic. The dynamic child
//! module executes 0x02DFB4 through its actual 0x016E9C context return
//! using caller-supplied TEAM.EMC metadata.
//!
//! The pool contains 16 slots of 84 bytes each, pointer at RAM 0xFFDCA0,
//! active count at RAM 0xFFDC5C and BE32 pointer array at RAM 0xFFDC60.
//! Caller-supplied RAM outside explicit write ranges is never inferred.
//!
//! "Family-7" is an identifier from original mission script records;
//! no unverified game rule or object classification is implied.

use crate::cartridge::RomError;

use crate::ram::RamError;

use crate::rom_cpu::OriginalCpuError;
use std::fmt;

/// The possible family7 pool error values used by family7 pool.
#[derive(Debug)]
pub enum Family7PoolError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
}
impl fmt::Display for Family7PoolError {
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
impl From<RomError> for Family7PoolError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed family7 pool error.
    fn from(e: RomError) -> Self {
        Self::Rom(e)
    }
}
impl From<RamError> for Family7PoolError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed family7 pool error.
    fn from(e: RamError) -> Self {
        Self::Ram(e)
    }
}

impl From<OriginalCpuError> for Family7PoolError {
    /// Convert the supplied value into this type.
    ///
    /// - `error` The source error to convert or report.
    ///
    /// Returns the constructed family7 pool error.
    fn from(error: OriginalCpuError) -> Self {
        match error {
            OriginalCpuError::Rom(e) => Self::Rom(e),
            OriginalCpuError::Ram(e) => Self::Ram(e),
        }
    }
}
