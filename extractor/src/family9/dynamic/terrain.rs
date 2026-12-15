//! Map mutation/reveal and wall-neighbor CPU effects. All device writes
//! are appended to a trace; no video or hardware timing is simulated.

use super::guard;

use super::Error;

use crate::cartridge::Cartridge;

/// Source 027436..02745A: the terrain class record selects a second
/// signed-word indexed table. Preserve the actual word, not merely
/// its comparison to FFFF. Stock classes 0..14 select entries 0..2.
///
/// - `rom` The cartridge image from which to read.
/// - `class` The class used by this operation.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
pub fn original_terrain_impact_gate(rom: &Cartridge, class: u16) -> Result<(u16, u16), Error> {
    guard(
        rom,
        0x27436,
        0x2745c,
        "38514ee52411633865c0331810fa568746c7c146c2708522676b4763e93274d0",
    )?;
    let selector =
        rom.word(0x6ccbeusize.wrapping_add_signed(isize::from(class.wrapping_mul(28) as i16)))?;
    let value =
        rom.word(0xc7edcusize.wrapping_add_signed(isize::from(selector.wrapping_mul(2) as i16)))?;
    Ok((selector, value))
}
