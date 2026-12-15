//! Initialize the first fields of a map object.
//!
//! 0x00E580 selects a 98-byte record through 0x00B906. The next stage
//! at 0x00E5BA..0x00E5EE increments a type counter and updates A3.
//! The linked_nodes module handles the call at 0x00E5F0 to 0x000204E4
//! and stores the result at object offset 0x60.

use crate::cartridge::RomError;

use crate::map_object_pool::MapObjectPoolError;

use crate::ram::RamError;
use std::fmt;

/// The possible unit creation error values used by unit creation.
#[derive(Debug)]
pub enum UnitCreationError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
    /// Failure caused by pool.
    Pool(MapObjectPoolError),
}
impl fmt::Display for UnitCreationError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(e) => write!(f, "{e}"),
            Self::Ram(e) => write!(f, "{e}"),
            Self::Pool(e) => write!(f, "{e}"),
        }
    }
}
impl From<RomError> for UnitCreationError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed unit creation error.
    fn from(value: RomError) -> Self {
        Self::Rom(value)
    }
}
impl From<RamError> for UnitCreationError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed unit creation error.
    fn from(value: RamError) -> Self {
        Self::Ram(value)
    }
}
impl From<MapObjectPoolError> for UnitCreationError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed unit creation error.
    fn from(value: MapObjectPoolError) -> Self {
        Self::Pool(value)
    }
}
