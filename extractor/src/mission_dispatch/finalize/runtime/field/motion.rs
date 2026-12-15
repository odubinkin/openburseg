//! 0x047FBA movement accumulator and 0x04607C bounded move transaction.
//! Source impacts share the damage and terrain transaction.
use super::*;

/// Ordered signed coordinate offsets used by the type-18 missile impact.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub fn original_missile_offsets(rom: &Cartridge) -> Result<[(i16, i16); 17], Error> {
    guard(
        rom,
        0xfee28,
        0xfee6c,
        "99b0f7068571ea1c19609d83062ef9d70fdb3e1d83f85151f541d3ccb07c9340",
    )?;
    let mut offsets = [(0, 0); 17];
    for (i, offset) in offsets.iter_mut().enumerate() {
        let a = 0xfee28 + 4 * i;
        *offset = (rom.word(a)? as i16, rom.word(a + 2)? as i16);
    }
    Ok(offsets)
}
