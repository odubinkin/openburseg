//! Direct CRAM write receipts and 0F56 palette-shadow publication.
use super::*;

/// Palette RAM used by palette.
pub const PALETTE_RAM: u32 = 0xffe2b4;

/// Guard the palette.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard_palette(rom: &Cartridge) -> Result<(), Error> {
    guard(
        rom,
        0x000f56,
        0x000f78,
        "6662e1eac6da1429f3b92c8e491944052665c4b2fb5642976b8ffc3d16f41e2f",
    )
}
/// Copy the shadow.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `source` The source record or origin of the operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn copy_shadow(rom: &Cartridge, r: &mut GenesisRam, source: u32) -> Result<(), Error> {
    guard_palette(rom)?;
    // Compare the full sign-extended pointer before applying address wrapping.
    if source == 0xffffe2b4 {
        return Ok(());
    }
    if source & 1 != 0 {
        return Err(Error::Invalid("odd original palette pointer"));
    }
    for i in 0..32u32 {
        // Read each four-byte group before writing it. Later reads can
        // observe earlier writes when the source and destination overlap.
        let address = source.wrapping_add(4 * i);
        // Two aligned bus reads preserve 24-bit address wrapping.
        let hi = mapped_word(rom, r, address)?;
        let lo = mapped_word(rom, r, address.wrapping_add(2))?;
        r.write_word(PALETTE_RAM + 4 * i, hi)?;
        r.write_word(PALETTE_RAM + 4 * i + 2, lo)?;
    }
    Ok(())
}

/// Source 0F56 copy half for the retained logical adapters. Does not
/// assert the subsequent queue submission or a DMA observation.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `source` The source record or origin of the operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub fn original_palette_shadow(
    rom: &Cartridge,
    r: &mut GenesisRam,
    source: u32,
) -> Result<(), Error> {
    let mut t = r.clone();
    copy_shadow(rom, &mut t, source)?;
    *r = t;
    Ok(())
}

/// Direct 0F56 entry, used by C7DA6 without the 43CE wrapper.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `source` The source record or origin of the operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
pub(crate) fn original_palette_publish_core(
    rom: &Cartridge,
    r: &mut GenesisRam,
    source: u32,
) -> Result<usize, Error> {
    let mut t = r.clone();
    copy_shadow(rom, &mut t, source)?;
    let count = submit_original_descriptor_ram(rom, &mut t, 0x0102, 64, 0xffffe2b4, 0)?;
    *r = t;
    Ok(count)
}
