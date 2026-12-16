//! Terrain template loading and normalization at 0x01B1D4..0x01B274.
//!
//! The loader populates two independent RAM regions.
//! - 0xFF6C98 holds 4096 terrain IDs on a 64 by 64 grid.
//! - 0xFF7D9C holds 4096 four-byte map cells.
//!
//! Bit 31 of the template pointer selects a centered 32 by 32 region
//! for templates 1, 2, 10, 11, 19 and 20. The other 21 cover the grid.
//! Only the low 24 bits of the pointer address the cartridge.
//!
//! Across the whole grid the loader maps 0xB0 to 0x7F and 0xC0 to 0xBF.
//! It copies each resulting terrain ID into the second byte of its cell.
//! To seed the high byte, rotate the 16-bit value at 0xFFC224 right by
//! seven bits and take the high byte of the result.

use crate::cartridge::Cartridge;
use crate::cartridge::RomError;
use crate::ram::RamError;
use std::fmt;

/// Terrain width used by terrain map.
pub const TERRAIN_WIDTH: usize = 64;
/// Terrain height used by terrain map.
pub const TERRAIN_HEIGHT: usize = 64;
/// Terrain count used to bound this operation.
pub const TERRAIN_COUNT: usize = TERRAIN_WIDTH * TERRAIN_HEIGHT;

/// Map pointer table ROM used by terrain map.
pub const MAP_POINTER_TABLE_ROM: usize = 0x01b276;
/// Map pointer count used to bound this operation.
pub const MAP_POINTER_COUNT: usize = 27;

/// The possible terrain error values used by terrain map.
#[derive(Debug)]
pub enum TerrainError {
    /// Failure caused by ROM.
    Rom(RomError),
    /// Failure caused by RAM.
    Ram(RamError),
    /// The input failed validation.
    Invalid(&'static str),
}
impl fmt::Display for TerrainError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rom(err) => write!(f, "{err}"),
            Self::Ram(err) => write!(f, "{err}"),
            Self::Invalid(reason) => write!(f, "{reason}"),
        }
    }
}
impl From<RomError> for TerrainError {
    /// Convert the supplied value into this type.
    ///
    /// - `err` The err used by this operation.
    ///
    /// Returns the constructed terrain error.
    fn from(err: RomError) -> Self {
        Self::Rom(err)
    }
}
impl From<RamError> for TerrainError {
    /// Convert the supplied value into this type.
    ///
    /// - `err` The err used by this operation.
    ///
    /// Returns the constructed terrain error.
    fn from(err: RamError) -> Self {
        Self::Ram(err)
    }
}

/// The possible original map shape values used by terrain map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginalMapShape {
    /// The centered32 alternative for original map shape.
    Centered32,
    /// The full64 alternative for original map shape.
    Full64,
}

/// The original map template used by the terrain map module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalMapTemplate {
    /// The level word stored for this original map template.
    pub level_word: u16,
    /// Source ROM offset recorded for this original map template.
    pub source_rom_offset: usize,
    /// The tagged source pointer stored for this original map template.
    pub tagged_source_pointer: u32,
    /// The shape stored for this original map template.
    pub shape: OriginalMapShape,
    /// The source bytes stored for this original map template.
    pub source_bytes: usize,
}

/// Verify the terrain loader and its adjacent template pointer table.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn verify_original_loader(rom: &Cartridge) -> Result<(), TerrainError> {
    // Check the loader and the adjoining table of 27 tagged pointers together.
    if !rom.matches_region(
        0x1b1d4,
        270,
        "1f2a22507e4657a2650a4f72dcba9a29e9d09a245aec4ab0395a3eb64f7e235a",
    )?
    {
        return Err(TerrainError::Invalid(
            "map loader or template pointer table changed",
        ));
    }
    Ok(())
}

/// Resolve one of the 27 source templates selected by the original
/// signed-extended 0x0153 mission word. The marker bit is not a memory
/// address bit; the 68000 uses it only to choose its 32x32 branch.
///
/// - `rom` The cartridge image from which to read.
/// - `level_word` The level word used by this operation.
///
/// Returns the resulting `OriginalMapTemplate`, or an error if the operation cannot complete.
pub fn original_map_template(
    rom: &Cartridge,
    level_word: u16,
) -> Result<OriginalMapTemplate, TerrainError> {
    verify_original_loader(rom)?;
    read_template(rom, level_word)
}

/// Resolve a template pointer in the cartridge's terrain table.
///
/// - `rom` The cartridge containing the pointer table and template data.
/// - `level_word` The one-based table index.
///
/// Returns the template bounds or an error for an invalid index or data range.
fn read_template(rom: &Cartridge, level_word: u16) -> Result<OriginalMapTemplate, TerrainError> {
    if !(1..=MAP_POINTER_COUNT as u16).contains(&level_word) {
        return Err(TerrainError::Invalid(
            "original 68000 map level outside ROM template table",
        ));
    }
    let table_address = MAP_POINTER_TABLE_ROM + usize::from(level_word - 1) * 4;
    let tagged_source_pointer = rom.long(table_address)?;
    let centered = tagged_source_pointer & 0x8000_0000 != 0;
    let shape = if centered {
        OriginalMapShape::Centered32
    } else {
        OriginalMapShape::Full64
    };
    let source_bytes = if centered { 32 * 32 } else { TERRAIN_COUNT };
    let source_rom_offset = (tagged_source_pointer & 0x00ff_ffff) as usize;
    rom.slice(source_rom_offset, source_bytes)?;
    Ok(OriginalMapTemplate {
        level_word,
        source_rom_offset,
        tagged_source_pointer,
        shape,
        source_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template(side: usize) -> Vec<u8> {
        (0..side * side)
            .map(|i| ((i / side) * 37 + (i % side) * 13 + side) as u8)
            .collect()
    }

    #[test]
    fn decodes_tagged_and_untagged_template_pointers_and_checks_their_ranges() {
        let full_offset = 0x400usize;
        let centered_offset = 0x1600usize;
        let mut image = vec![0; MAP_POINTER_TABLE_ROM + MAP_POINTER_COUNT * 4];
        image[full_offset..full_offset + TERRAIN_COUNT].copy_from_slice(&template(64));
        image[centered_offset..centered_offset + 32 * 32].copy_from_slice(&template(32));
        let centered_pointer = 0x8000_0000 | centered_offset as u32;
        let truncated_pointer = u32::try_from(image.len() - 1).unwrap();
        for (index, pointer) in [full_offset as u32, centered_pointer, truncated_pointer]
            .into_iter()
            .enumerate()
        {
            let start = MAP_POINTER_TABLE_ROM + index * 4;
            image[start..start + 4].copy_from_slice(&pointer.to_be_bytes());
        }
        let rom = Cartridge::from_test_bytes(image);
        let full = read_template(&rom, 1).unwrap();
        assert_eq!(full.shape, OriginalMapShape::Full64);
        assert_eq!(full.source_rom_offset, full_offset);
        assert_eq!(full.source_bytes, TERRAIN_COUNT);
        let centered = read_template(&rom, 2).unwrap();
        assert_eq!(centered.shape, OriginalMapShape::Centered32);
        assert_eq!(centered.tagged_source_pointer, centered_pointer);
        assert_eq!(centered.source_rom_offset, centered_offset);
        assert_eq!(centered.source_bytes, 32 * 32);
        assert!(matches!(
            read_template(&rom, 3),
            Err(TerrainError::Rom(RomError::OutOfBounds { .. }))
        ));
        for level in [0, 28, u16::MAX] {
            let error = read_template(&rom, level).unwrap_err();
            assert_eq!(
                error.to_string(),
                "original 68000 map level outside ROM template table"
            );
        }
        assert_eq!(
            original_map_template(&rom, 1).unwrap_err().to_string(),
            "map loader or template pointer table changed"
        );
    }

    #[test]
    #[ignore = "requires the locally extracted stock asset manifest to audit fixture bytes"]
    fn generated_templates_are_distinct_from_stock_resources() {
        crate::cartridge::assert_distinct_from_stock([template(32), template(64)]);
    }
}
