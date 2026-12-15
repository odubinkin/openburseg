//! 0287D8/028A14 logical screen resources and the actual F5B0 CPU sprite pool.
//! Retain upload bytes before scratch reuse. No hardware DMA completion is implied.
use super::*;

use std::sync::Arc;

/// The menu upload used by the product view module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuUpload {
    /// The source record or origin of the operation.
    pub source: u32,
    /// The destination stored for this menu upload.
    pub destination: u16,
    /// The byte sequence to read, copy, or interpret.
    pub bytes: Arc<[u8]>,
}

/// C7D0E selects a four-entry 0CD8 list, a compressed window map and font.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `starport` Whether starport applies to this operation.
///
/// Returns the resulting collection of `MenuUpload` records, or an error if the operation cannot complete.
pub fn original_product_assets(
    rom: &Cartridge,
    r: &mut GenesisRam,
    starport: bool,
) -> Result<Vec<MenuUpload>, Error> {
    guard(
        rom,
        0xc7c58,
        0xc7c88,
        "a4f667699ec4eab7fd6a96c0193b019df9738e52fe61789acdbdad289c88d227",
    )?;
    guard(
        rom,
        0xc7d0e,
        0xc7dda,
        "6a371fb6174dbe21d5119e05e3f1625e391f5a458ed10d4b3b0ae8f7d3c6649e",
    )?;
    guard(
        rom,
        0xcd8,
        0xd20,
        "140f7a9754a0ee5ec7f8ebc17e57464fbda6ee6db85fbdbfdb65f63286870d40",
    )?;
    guard(
        rom,
        0x4f6be,
        0x506c0,
        "a05f69feefb3f79be5be5d8c96a06ea119795f8d9eff6b378c1f18ae4c5dcebc",
    )?;
    let entry = if starport { 0xc7c78 } else { 0xc7c68 };
    let mut t = r.clone();
    let list = rom.long(entry)?;
    // Retain the stock four-entry size checks, then run the shared CD8 scan.
    for i in 0..4 {
        let expected = if i == 3 && !starport { 0x8060 } else { 0x8080 };
        if rom.word(list as usize + i * 6)? != expected {
            return Err(Error::Invalid("source product tile list size"));
        }
    }
    let plan =
        video::assets::original_screen_assets_plan(rom, &mut t, if starport { 6 } else { 5 })?;
    if plan.tiles.len() != 4 || plan.map.len() != 1 || plan.return_a0 != 0xffffe334 {
        return Err(Error::Invalid("source product map/palette entry"));
    }
    let mut out = Vec::new();
    for item in plan.tiles.into_iter().chain(plan.map) {
        if item.decoded_bytes != Some(item.bytes.len()) {
            return Err(Error::Invalid("product background decode length mismatch"));
        }
        out.push(MenuUpload {
            source: item.source,
            destination: item.destination,
            bytes: item.bytes,
        });
    }
    let font = plan.font.ok_or(Error::Invalid("product font missing"))?;
    out.push(MenuUpload {
        source: font.source,
        destination: font.destination,
        bytes: font.bytes,
    });
    *r = t;
    Ok(out)
}
