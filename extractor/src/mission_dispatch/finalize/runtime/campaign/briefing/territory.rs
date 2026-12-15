//! CPU territory records, raster preparation and logical deployment.
//! Retained payloads and palette capture are logical source state,
//! not observed hardware reads, DMA completion or rendered frames.
use super::*;

pub mod presentation;

/// The territory used by the territory module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Territory {
    /// The house selected for this operation.
    pub house: u16,
    /// The campaign mission number.
    pub stage: u16,
    /// The region stored for this territory.
    pub region: u16,
    /// ROM order, not a host-generated map: ten faction palette indices.
    pub ownership: [u16; 10],
    /// The initial scroll stored for this territory.
    pub initial_scroll: [u16; 2],
    /// Map offset recorded for this territory.
    pub map_offset: u16,
    /// The focus stored for this territory.
    pub focus: [u16; 2],
}

/// Presentation-only source record. Victory passes stage index + 1
/// to 25ECA, so the last victory uses the tenth ownership row and the
/// actual adjacent words after the nine-row indicator table. They are
/// not a deployable region and must never be interpreted as one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerritoryBackdrop {
    /// The house selected for this operation.
    pub house: u16,
    /// The campaign mission number.
    pub stage: u16,
    /// The region stored for this territory backdrop.
    pub region: u16,
    /// The ownership stored for this territory backdrop.
    pub ownership: [u16; 10],
    /// The initial scroll stored for this territory backdrop.
    pub initial_scroll: [u16; 2],
    /// Map offset recorded for this territory backdrop.
    pub map_offset: u16,
}

impl TerritoryBackdrop {
    /// Read the territory backdrop.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the result of the read operation or its error.
    pub fn read(rom: &Cartridge, house: u16, stage: u16) -> Result<Self, Error> {
        guard(
            rom,
            0x25eca,
            0x26004,
            "407b61affd36196fcb94847788874b0a07483534855b70b1822e846be874ee3a",
        )?;
        guard(
            rom,
            0x95f64,
            0x96048,
            "32ed166939da927864cd9c34eb50afcba04968308ecbb26ecda2ada2aaf9089a",
        )?;
        guard(
            rom,
            0x96048,
            0x96150,
            "6d1243f386b8489aa67c0b61d8671917ba76bfdefbfa63c84ab063f3fe48dea9",
        )?;
        guard(
            rom,
            0x962d4,
            0x962fc,
            "f79fa9031f20f2da57f1a8f5c2277d563a154591ce33b70f346a4200c214acc1",
        )?;
        if house >= 3 || !(1..=10).contains(&stage) {
            return Err(Error::Invalid("invalid territory campaign identity"));
        }
        let stage_index = usize::from(stage - 1);
        let row = rom.long(0x96048 + usize::from(house) * 4)? as usize + stage_index * 8;
        let region = rom.word(row + 6)?;
        let p = rom.long(0x95f64 + usize::from(house) * 4)? as usize + stage_index * 20;
        let mut ownership = [0; 10];
        for (i, owner) in ownership.iter_mut().enumerate() {
            *owner = rom.word(p + i * 2)?;
            if *owner > 3 {
                return Err(Error::Invalid("invalid source territory palette index"));
            }
        }
        Ok(Self {
            house,
            stage,
            region,
            ownership,
            initial_scroll: [rom.word(row)?, rom.word(row + 2)?],
            map_offset: rom.word(row + 4)?,
        })
    }

    /// 08F2 rounds the VRAM DMA source down to an even address. The
    /// raw offset remains in the source record and DMA descriptor.
    ///
    /// Returns the indicator offset.
    pub fn indicator_offset(&self) -> usize {
        usize::from(self.map_offset & !1)
    }
}

impl Territory {
    /// Read the territory.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the result of the read operation or its error.
    pub fn read(rom: &Cartridge, house: u16, stage: u16) -> Result<Self, Error> {
        if !(1..=9).contains(&stage) {
            return Err(Error::Invalid("invalid deployable territory stage"));
        }
        let raw = TerritoryBackdrop::read(rom, house, stage)?;
        if raw.region >= 10 {
            return Err(Error::Invalid("invalid source territory index"));
        }
        let ptr = rom.long(0x962d4 + usize::from(raw.region) * 4)? as usize;
        Ok(Self {
            house,
            stage,
            region: raw.region,
            ownership: raw.ownership,
            initial_scroll: raw.initial_scroll,
            map_offset: raw.map_offset,
            focus: [rom.word(ptr)?, rom.word(ptr + 2)?],
        })
    }

    // 026172 selects the full map palette, rather than retaining
    // the dimmed briefing colors. This is a logical target only.
}
