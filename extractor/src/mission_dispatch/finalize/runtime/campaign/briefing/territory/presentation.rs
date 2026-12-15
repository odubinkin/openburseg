//! CPU-side map and zoom payloads from the original territory callers.
//! A retained payload/grid is a logical transfer, not an observed VDP return.
use super::*;

// The source clears only 0x1900 bytes. Its shapes and scaler can access
// more than that, so keep the retained bytes up to the region records.

/// The zoom parameters used by the presentation module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoomParameters {
    /// The scale stored for this zoom parameters.
    pub scale: u32,
    /// The columns stored for this zoom parameters.
    pub columns: u16,
    /// The rows stored for this zoom parameters.
    pub rows: u16,
}

impl ZoomParameters {
    /// Read the zoom parameters.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `region` The region used by this operation.
    /// - `step` The step used by this operation.
    ///
    /// Returns the result of the read operation or its error.
    pub fn read(rom: &Cartridge, region: u16, step: u8) -> Result<([u16; 2], Self), Error> {
        guard(
            rom,
            0x256aa,
            0x257e8,
            "5a498b7ddc7adc03113eb692e405f433f0e9ead24d9be876afb6be6e6d511c14",
        )?;
        guard(
            rom,
            0x24b8a,
            0x25562,
            "a015e182c4f60c7e891b9d8cbef8e254bc89cd09cc80fc037eae755f094309f0",
        )?;
        if region >= 10 || step > 16 {
            return Err(Error::Invalid("invalid source zoom step"));
        }
        let p = 0x24b8a + usize::from(region) * 252 + usize::from(step) * 12;
        Ok((
            [rom.word(p)?, rom.word(p + 2)?],
            Self {
                scale: rom.long(p + 4)?,
                columns: rom.word(p + 8)?,
                rows: rom.word(p + 10)?,
            },
        ))
    }
}

// During scaling the two halves of D2 trade places. A carry from the
// 32-bit sum feeds the low word. The update at 0x024B3A affects only
// that word, so a single fixed-point addition would change wraparound.
