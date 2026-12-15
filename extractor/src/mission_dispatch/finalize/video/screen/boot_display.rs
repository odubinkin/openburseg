//! Remaining source screen wrappers, with explicit request boundaries.
use super::*;

/// C7E82: two ordered window-position register commands. The source
/// ORs the full argument words without applying a host position mask.
///
/// - `rom` The cartridge image from which to read.
/// - `horizontal` The horizontal used by this operation.
/// - `vertical` The vertical used by this operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub fn original_window_position(
    rom: &Cartridge,
    horizontal: u16,
    vertical: u16,
) -> Result<[VdpBusWrite; 2], Error> {
    guard(
        rom,
        0xc7e82,
        0xc7e9e,
        "f1156bcc071229d2ae44a64abbaf58796b7642e482eed425bb13b86091848a35",
    )?;
    Ok([
        control(0xc7e90, 0x9100 | horizontal),
        control(0xc7e9a, 0x9200 | vertical),
    ])
}
