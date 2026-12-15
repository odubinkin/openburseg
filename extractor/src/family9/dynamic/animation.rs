//! Source animation-node pool: list operations and initial map tile
//! painting. The actual sprite renderer remains outside this model.
use super::guard;

use super::Error;
use crate::cartridge::Cartridge;

// Source frame pointers keep the raw 32-bit cursor; reads resolve on
// the 24-bit mapped bus. The word fetch must be aligned.

/// B4F8 loads a long at B52C + signed(4*house). The sixth stock
/// house reads across the five-long table into the next entry's code;
/// retain the resulting tile words, not executable bytes, in native assets.
///
/// - `rom` The cartridge image from which to read.
/// - `house` The house selected for this operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub fn original_building_marker_words(rom: &Cartridge, house: u16) -> Result<[u32; 2], Error> {
    guard(
        rom,
        0xb3e0,
        0xb530,
        "ca75b4b835d68913d18d0e83855d135804a09f5bc36a0bded60bf70738fbb90d",
    )?;
    let mask =
        rom.long(0xb52cusize.wrapping_add_signed(isize::from(house.wrapping_shl(2) as i16)))?;
    Ok([0x02be02bf | mask, 0x02c002c1 | mask])
}

/// D1EA's two destruction waves consume a single advancing source
/// footprint cursor, including the zero padding and words in the next
/// footprint row. They are not two copies of the placement footprint.
///
/// - `rom` The cartridge image from which to read.
/// - `shape` The shape used by this operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub fn original_demolition_wave_offsets(
    rom: &Cartridge,
    shape: u16,
) -> Result<[Vec<u16>; 2], Error> {
    guard(
        rom,
        0x6b738,
        0x6b834,
        "1186ba57ad630a8da177588919d22118321391ea128b75d48a846996f59ae853",
    )?;
    if shape >= 7 {
        return Err(Error::Invalid("invalid demolition shape"));
    }
    let count = usize::from(rom.word(0x6b826 + 2 * usize::from(shape))?);
    if count > 9 {
        return Err(Error::Invalid("invalid demolition footprint"));
    }
    let base = 0x6b738 + 18 * usize::from(shape);
    let read = |start: usize| -> Result<Vec<u16>, Error> {
        (start..start + count)
            .map(|i| Ok(rom.word(base + 2 * i)?))
            .collect()
    };
    Ok([read(0)?, read(count)?])
}

// The five original stack words are kept in their source order.
