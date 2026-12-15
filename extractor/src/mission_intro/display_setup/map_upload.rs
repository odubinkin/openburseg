//! Read the border patterns for the 64-row map upload.
//!
//! The setup at 0x50D2 uses 0x4F7C to fill a 32-byte scratch buffer for
//! each call to 0x504A. Pattern lookup leaves the VDP and RAM untouched.

use crate::cartridge::Cartridge;
use crate::mission_intro::MissionIntroError;

/// Original rows program counter in the relevant memory or resource layout.
pub const ORIGINAL_ROWS_PC: usize = 0x004f7c;

/// ROM pattern table used by map upload.
const ROM_PATTERN_TABLE: usize = 0x004fae;

/// The three longword patterns embedded in the 004F7C source. This is
/// a data reader shared by the reference renderer and standalone exporter.
///
/// - `rom` The cartridge image from which to read.
/// - `house` The house selected for this operation.
///
/// Returns the resulting 32-bit value, or an error if the operation cannot complete.
pub(crate) fn original_initial_border_pattern(
    rom: &Cartridge,
    house: u16,
) -> Result<u32, MissionIntroError> {
    if !rom.matches_region(
        ORIGINAL_ROWS_PC,
        118,
        "8ae5e5632dea338763329e52bb147698be489e24ddf18dcd91f5737c333d2323",
    )?
    {
        return Err(MissionIntroError::Invalid(
            "source-ROM 64-row uploader instructions changed",
        ));
    }
    if house > 2 {
        return Err(MissionIntroError::Invalid(
            "ROM inline pattern table supports original house indexes 0..2",
        ));
    }
    Ok(rom.long(ROM_PATTERN_TABLE + usize::from(house) * 4)?)
}
