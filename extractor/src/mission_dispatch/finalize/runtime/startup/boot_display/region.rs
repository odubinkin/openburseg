//! Source 00282A and the direct display leaves used by its region gate.
use super::*;

/// Stock region-warning payloads. No executable bytes or hardware state
/// belong in the standalone asset pack. The message includes its NUL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionNoticeAssets<'a> {
    /// The font stored for this region notice assets.
    pub font: &'a [u8],
    /// The color palette used for selection or rendering.
    pub palette: &'a [u8],
    /// The message stored for this region notice assets.
    pub message: &'a [u8],
}

/// Obtain the original region notice assets for the region.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns the computed value, or an error if the operation cannot complete.
pub fn original_region_notice_assets(rom: &Cartridge) -> Result<RegionNoticeAssets<'_>, Error> {
    guard(
        rom,
        0x00282a,
        0x0028d8,
        "4395dea57ee0877562f98917408bc34ed80e4536600e95dcdd0735b4d692f790",
    )?;
    let text = rom.slice(0x28d8, 0x2928 - 0x28d8)?;
    let end = text
        .iter()
        .position(|&b| b == 0)
        .ok_or(Error::Invalid("unterminated region notice"))?;
    Ok(RegionNoticeAssets {
        font: rom.slice(0x1ed6, 0x3b0 * 2)?,
        palette: rom.slice(0x2636, 8)?,
        message: &text[..=end],
    })
}
