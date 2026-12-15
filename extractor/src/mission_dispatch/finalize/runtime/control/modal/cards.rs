//! Source 008302/0276E8 and 009054/00905A/02793C card construction.
//! CPU scratch is real. Physical VDP uploads remain presentation
//! boundaries. The product_view adapter supplies genuine modal handles.
use super::*;

mod icons;
pub use icons::original_panel_icons;
pub use icons::original_panel_label_icons;
pub use icons::PanelIcon;

/// The possible card family values used by cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardFamily {
    /// The field alternative for card family.
    Field,
    /// The building alternative for card family.
    Building,
}

/// Guard the indicators.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard_indicators(rom: &Cartridge) -> Result<(), Error> {
    for (a, z, h) in [
        (
            0x7e1e,
            0x7e6e,
            "2e7d709344d011881f8d533dd2f375e79c896301f040c42ec6af96579ccf64fa",
        ),
        (
            0x808a,
            0x809c,
            "b418fe179b0d9b0f582b67d3de95b8b7fedb92c9b2360ae244fb81c4a6077b60",
        ),
        (
            0x1316,
            0x131e,
            "e2b2615c2cfc734fc109512b744973539c6a83cc647e9ef336daef620b06c85e",
        ),
        (
            0x13e4,
            0x13ee,
            "5312b2e60cc0c56f150e6e4f5a89805a1ba33ec05933113464702912fff0596c",
        ),
    ] {
        guard(rom, a, z, h)?;
    }
    Ok(())
}
// The modal list at F3B0..F5B0 is NOT the mission's F3A8 pool.
// Verify that the caller's supplied handle is in the active list at F5B4.

/// Resolve the seven stock shape selectors for the extracted indicator frames.
///
/// - `rom` The cartridge image from which to read.
/// - `shape` The shape used by this operation.
///
/// Returns the resulting 32-bit value, or an error if the operation cannot complete.
pub fn original_power_indicator_frame(rom: &Cartridge, shape: u16) -> Result<u32, Error> {
    guard_indicators(rom)?;
    if shape >= 7 {
        return Err(Error::Invalid("power indicator shape outside stock table"));
    }
    Ok(rom.long(0x7e52 + usize::from(shape) * 4)?)
}

/// Both source cards use the same 18 text locations, but retain
/// separate ROM tables and source guards for each procedure.
///
/// - `rom` The cartridge image from which to read.
/// - `starport` Whether starport applies to this operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub fn original_card_text_offsets(rom: &Cartridge, starport: bool) -> Result<[u16; 18], Error> {
    if starport {
        guard(
            rom,
            0x9054,
            0x916c,
            "fe8bb472c070af6a509fa161fbec22b67887438048c83c8e4bfac31deb068669",
        )?;
    } else {
        guard(
            rom,
            0x8302,
            0x8462,
            "75fdb6f4b4429461ce18b1d803b8ebb796c6616e8042cd56e0ffef7ff1e78a46",
        )?;
    }
    let base = if starport { 0x9148 } else { 0x843e };
    let mut out = [0; 18];
    for (i, v) in out.iter_mut().enumerate() {
        *v = rom.word(base + i * 2)?;
    }
    Ok(out)
}
