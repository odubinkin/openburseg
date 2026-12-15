//! Rebuild the three active pointer queues from source slot order.
use super::*;

/// A longword bus fetch is two aligned 16-bit reads; each uses the
/// source 24-bit mapping independently, including wrap at FFFFFE.
///
/// - `rom` The cartridge image from which to read.
/// - `r` A `GenesisRam` value supplied to the source long operation.
/// - `address` The memory address to read, write, or resolve.
///
/// Returns the resulting 32-bit value, or an error if the operation cannot complete.
pub(super) fn source_long(rom: &Cartridge, r: &GenesisRam, address: u32) -> Result<u32, Error> {
    Ok(u32::from(mapped_word(rom, r, address)?) << 16
        | u32::from(mapped_word(rom, r, address.wrapping_add(2))?))
}
