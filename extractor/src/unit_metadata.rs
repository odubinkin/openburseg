//! Errors while reading unit metadata during initialization at 0xE580.
//!
//! Slot selection at 0xB906, the setup at 0xE5BA..0xE5EE and the list operation
//! at 0x204E4 precede the metadata reads at 0x00E5FA..0x00E654. The cartridge
//! holds 19 unit records. Types 15 and 16 also use a second table at the
//! read sites 0xE600 and 0xE61A.
//!
//! Flag bit 1 selects the call at 0x010BA2, where the value at object offset
//! 0x55 depends on the result. The other path writes 0xFFFF at offset 0x52
//! and continues at 0x00FA84.

use crate::cartridge::RomError;

use crate::ram::RamError;

use std::fmt;

/// The possible unit metadata error values used by unit metadata.
#[derive(Debug)]
pub enum UnitMetadataError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
}
impl fmt::Display for UnitMetadataError {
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
impl From<RomError> for UnitMetadataError {
    /// Convert the supplied value into this type.
    ///
    /// - `err` The err used by this operation.
    ///
    /// Returns the constructed unit metadata error.
    fn from(err: RomError) -> Self {
        Self::Rom(err)
    }
}
impl From<RamError> for UnitMetadataError {
    /// Convert the supplied value into this type.
    ///
    /// - `err` The err used by this operation.
    ///
    /// Returns the constructed unit metadata error.
    fn from(err: RamError) -> Self {
        Self::Ram(err)
    }
}
