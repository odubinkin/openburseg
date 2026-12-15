//! Reset the campaign field-unit pool at 0x04313C.
//!
//! The caller at 0x016C6C passes 0xFF1000 to 0x04313C, whose own
//! code stores the base at FFDE58 and calls original memset 0x049CD4
//! for 0x37C8 bytes. This is a bounded RAM effect, not object creation
//! or a claim that the rest of the console startup has been executed.

use crate::cartridge::RomError;
use crate::ram::RamError;
use std::fmt;

/// The possible field pool error values used by field unit pool.
#[derive(Debug)]
pub enum FieldPoolError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
    /// The input failed validation.
    Invalid(&'static str),
}
impl fmt::Display for FieldPoolError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(e) => write!(f, "{e}"),
            Self::Ram(e) => write!(f, "{e}"),
            Self::Invalid(message) => write!(f, "{message}"),
        }
    }
}
impl From<RomError> for FieldPoolError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed field pool error.
    fn from(value: RomError) -> Self {
        Self::Rom(value)
    }
}
impl From<RamError> for FieldPoolError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed field pool error.
    fn from(value: RamError) -> Self {
        Self::Ram(value)
    }
}

pub mod creation;
