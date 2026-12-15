//! Manage six-byte linked-list nodes in caller-supplied RAM.
//!
//! Initialization at 0x020608 sets up 200 nodes at 0xFFD720..0xFFDBCF
//! and six 32-bit list heads at 0xFFDBD4. Allocation at 0x0204E4 returns
//! some unit types unchanged. For other types, the relationship check at
//! 0x023720 selects which of two lists receives a free node.
//!
//! Nodes store only the low 16 bits of each pointer. List heads and the
//! return value use full 32-bit RAM pointers. All accesses are bounds-checked.

use crate::cartridge::Cartridge;
use crate::cartridge::RomError;

use crate::ram::RamError;

use std::fmt;

/// Relation table ROM used by linked nodes.
pub const RELATION_TABLE_ROM: usize = 0x023750;
/// The possible linked nodes error values used by linked nodes.
#[derive(Debug)]
pub enum LinkedNodesError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
    /// The input failed validation.
    Invalid(&'static str),
}
impl fmt::Display for LinkedNodesError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(e) => write!(f, "{e}"),
            Self::Ram(e) => write!(f, "{e}"),
            Self::Invalid(s) => write!(f, "{s}"),
        }
    }
}
impl From<RomError> for LinkedNodesError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed linked nodes error.
    fn from(e: RomError) -> Self {
        Self::Rom(e)
    }
}
impl From<RamError> for LinkedNodesError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed linked nodes error.
    fn from(e: RamError) -> Self {
        Self::Ram(e)
    }
}

/// Verify the relation.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn verify_relation(rom: &Cartridge) -> Result<(), LinkedNodesError> {
    // The lookup table sits between the two return paths of the classifier.
    if !rom.matches_region(
        0x23720,
        58,
        "c9b83c1df3ccaf2891a2373fceec57012335dccfcfaeca84ddf1c5ea89854a25",
    )?
    {
        return Err(LinkedNodesError::Invalid(
            "relationship classifier or table differs",
        ));
    }
    Ok(())
}

/// Classify a relationship at 0x23720. Negative indices fail immediately.
/// Equal nonnegative indices match. Otherwise, use the signed byte sum
/// at the two table positions, including positions past the table boundary.
///
/// - `rom` The cartridge image from which to read.
/// - `unit_house` The unit house used by this operation.
/// - `current_house` The current house for this update.
/// - `selected_house` The selected house used by this operation.
///
/// Returns whether the requested condition held or the state transition completed, or an error if the operation cannot complete.
pub fn original_relation(
    rom: &Cartridge,
    unit_house: u16,
    current_house: u16,
    selected_house: u16,
) -> Result<bool, LinkedNodesError> {
    verify_relation(rom)?;
    if (unit_house as i16) < 0 || (current_house as i16) < 0 {
        return Ok(false);
    }
    if unit_house == current_house {
        return Ok(true);
    }
    let a = rom.slice(RELATION_TABLE_ROM + usize::from(unit_house), 1)?[0] as i8;
    let b = rom.slice(RELATION_TABLE_ROM + usize::from(current_house), 1)?[0] as i8;
    // Widen before addition to preserve the sign across signed byte overflow.
    let sum = i16::from(a) + i16::from(b);
    if sum > 0 {
        return Ok(true);
    }
    if sum as u8 == 0 {
        return Ok(false);
    }
    Ok(unit_house != selected_house && current_house != selected_house)
}
