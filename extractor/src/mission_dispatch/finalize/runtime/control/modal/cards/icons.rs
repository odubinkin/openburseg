//! Source 00821A, 008276, 008FE8 logical icon-resource selection.
//! Descriptor records are ROM data. No F5B0 allocation, DMA enqueue,
//! or synthetic sprite handle is implied by a logical report.
use super::*;
/// The panel icon used by the icons module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelIcon {
    /// The slot index to inspect or use.
    pub slot: u8,
    /// The horizontal coordinate.
    pub x: u16,
    /// The vertical coordinate.
    pub y: u16,
    /// The descriptor stored for this panel icon.
    pub descriptor: u32,
    /// The tile source stored for this panel icon.
    pub tile_source: u32,
    /// The destination stored for this panel icon.
    pub destination: u16,
    /// The words stored for this panel icon.
    pub words: u16,
    /// The allocation d1 stored for this panel icon.
    pub allocation_d1: u32,
    /// The flags set stored for this panel icon.
    pub flags_set: u16,
    /// Product source overwrites the low byte with 0x40;
    /// starport instead ORs flags into the existing word.
    pub replace_low_flags: bool,
}
/// Obtain the table guard for the icons.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn table_guard(rom: &Cartridge) -> Result<(), Error> {
    for (a, z, h) in [
        (
            0x821a,
            0x826a,
            "6a178de82b7e288faeb80757c6c10b0058c1cfc803d9065b1a1ec88b8115006f",
        ),
        (
            0x826a,
            0x8302,
            "2c2120d7754e03f9da85121ba160fd9c6b36ac05866058dde8c1ff5af65ae81f",
        ),
        (
            0x8fe8,
            0x9054,
            "8ccb0f256a7b0339b8f23cccd55c0009cb56b6ec055a09c21065779d6bc56fe2",
        ),
        (
            0x4a14a,
            0x4a1da,
            "65f87c93b3357f6e42582168d557aa044d51565594867e178d72fe907a8693c3",
        ),
        (
            0x4a514,
            0x4a544,
            "b275ee70d4f40dc98669ca420b6c453afd0f5120b27135b94a379d987be2851d",
        ),
        (
            0x4a56e,
            0x4a5ce,
            "f91f923712087e6ad7ec287857dd6b0e05a012d55a72448d2702ce8eb162fb0a",
        ),
    ] {
        guard(rom, a, z, h)?;
    }
    Ok(())
}
/// Obtain the icon for the icons.
///
/// - `rom` The cartridge image from which to read.
/// - `record` The record used by this operation.
/// - `slot` The slot index to inspect or use.
/// - `source` The source record or origin of the operation.
/// - `words` The words used by this operation.
/// - `d1` The d1 used by this operation.
/// - `flags` The flags that control the operation.
///
/// Returns the resulting `PanelIcon`, or an error if the operation cannot complete.
fn icon(
    rom: &Cartridge,
    record: usize,
    slot: u8,
    source: u32,
    words: u16,
    d1: u32,
    flags: u16,
) -> Result<PanelIcon, Error> {
    if source == 0 {
        return Err(Error::Invalid("source panel icon is null"));
    }
    rom.slice(source as usize, usize::from(words) * 2)?;
    let d = rom.long(record + 4)?;
    if d == 0 {
        return Err(Error::Invalid("source panel descriptor is null"));
    }
    Ok(PanelIcon {
        slot,
        x: rom.word(record)?,
        y: rom.word(record + 2)?,
        descriptor: d,
        tile_source: source,
        destination: rom.word(d as usize + 10)?.wrapping_shl(5),
        words,
        allocation_d1: d1,
        flags_set: flags,
        replace_low_flags: flags == 0x0040,
    })
}
/// Source 0x008276/0x008FE8. Product slots use signed indexes
/// (-5..-1 command tiles before table base); starport uses unsigned.
/// The first blank ends iteration, not just the current slot.
///
/// - `rom` The cartridge image from which to read.
/// - `r` A `GenesisRam` value supplied to the original panel icons operation.
/// - `starport` Whether starport applies to this operation.
///
/// Returns the resulting collection of `PanelIcon` records, or an error if the operation cannot complete.
pub fn original_panel_icons(
    rom: &Cartridge,
    r: &GenesisRam,
    starport: bool,
) -> Result<Vec<PanelIcon>, Error> {
    table_guard(rom)?;
    let (grid, table, count, blank) = if starport {
        (0xffbfcc, 0x4a56e, 12, 255)
    } else {
        (0xffbf8e, 0x4a14a, 18, 128)
    };
    let mode = usize::from(byte(r, 0xffc614)?);
    if !starport && mode > 1 {
        return Err(Error::Invalid("source panel icon mode"));
    }
    let base = if starport {
        0x70c9c
    } else {
        rom.long(0x826a + 4 * mode)? as usize
    };
    let default_d1 = if starport {
        64
    } else {
        u32::from(rom.word(0x8272 + 2 * mode)?)
    };
    let mut icons = vec![];
    for i in 0..count {
        let v = byte(r, grid + i as u32)?;
        if v == blank {
            break;
        }
        let idx = if starport {
            i32::from(v)
        } else {
            i32::from(v as i8)
        };
        if (starport && idx > 32)
            || (!starport && !(-5..=if mode == 0 { 27 } else { 19 }).contains(&idx))
        {
            return Err(Error::Invalid("source panel icon index"));
        }
        let p = (base as i32 + 4 * idx) as usize;
        let source = rom.long(p)?;
        let d1 = if !starport && idx == 12 {
            0x2000
        } else {
            default_d1
        };
        icons.push(icon(
            rom,
            table + i * 8,
            i as u8,
            source,
            0xc0,
            d1,
            if starport { 0x6000 } else { 0x0040 },
        )?);
    }
    Ok(icons)
}
/// Source 0x00821A: three fixed label descriptors, choose the
/// graphic pointer at +8 for field mode or +12 for building mode.
///
/// - `rom` The cartridge image from which to read.
/// - `r` A `GenesisRam` value supplied to the original panel label icons operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub fn original_panel_label_icons(
    rom: &Cartridge,
    r: &GenesisRam,
) -> Result<[PanelIcon; 3], Error> {
    table_guard(rom)?;
    let mode = byte(r, 0xffc614)?;
    if mode > 1 {
        return Err(Error::Invalid("source panel label mode"));
    }
    let mut out = vec![];
    for i in 0..3 {
        let p = 0x4a514 + i * 16;
        let source = rom.long(p + if mode == 0 { 8 } else { 12 })?;
        out.push(icon(rom, p, i as u8, source, 0x40, 64, 0)?);
    }
    out.try_into()
        .map_err(|_| Error::Invalid("source label count"))
}
