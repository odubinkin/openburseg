//! Convert both ten-region drawing tables into independent shape and tile
//! resources. No pointer table or emulated address space is exported.
use super::*;
use crate::mission_dispatch::finalize::runtime::campaign::briefing::territory::presentation::ZoomParameters;

/// Obtain the extract for the territory.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut shapes = String::from("shape\tcolumns\trows\n");
    let mut counts = [0usize; 16];
    for (id, count) in counts.iter_mut().enumerate() {
        let columns = usize::from(word(rom, 0x2403e + id * 2)?) + 1;
        let rows = usize::from(word(rom, 0x2405e + id * 2)?) + 1;
        *count = usize::from(word(rom, 0x962fc + id * 2)?);
        if columns > 4 || rows > 4 || columns * rows != *count {
            return Err("territory shape size mismatch".into());
        }
        writeln!(shapes, "{id}\t{columns}\t{rows}").map_err(err)?;
    }
    add(
        files,
        "territory/shapes.tsv",
        shapes.into_bytes(),
        "16 source shape dimensions and tile counts",
    )?;
    for (name, table, data, expected) in [
        ("interior", 0x96150, 0x9631c, 286),
        ("outline", 0x962d4, 0x986de, 578),
    ] {
        let mut first = 0;
        for region in 0..10 {
            let start = ptr(rom, table + region * 4)?;
            let end = if region == 9 {
                table
            } else {
                ptr(rom, table + (region + 1) * 4)?
            };
            let mut x = word(rom, start)?;
            let mut y = word(rom, start + 2)?;
            let mut p = start + 4;
            let mut offset = 0;
            let mut records = String::from("x\ty\tshape\tfirst_tile\n");
            loop {
                let shape = usize::from(word(rom, p)?);
                let count = *counts.get(shape).ok_or("territory shape ID")?;
                writeln!(records, "{x}\t{y}\t{shape}\t{offset}").map_err(err)?;
                offset += count;
                p += 2;
                if p + 4 > end {
                    return Err("unterminated territory region".into());
                }
                if ptr(rom, p)? == 0 {
                    break;
                }
                x = x.wrapping_add(word(rom, p)?);
                y = y.wrapping_add(word(rom, p + 2)?);
                p += 4;
            }
            if offset == 0 || first + offset > expected || p + 4 > end {
                return Err("territory tile range".into());
            }
            add(
                files,
                &format!("territory/{region:02}/{name}.tsv"),
                records.into_bytes(),
                format!("resolved shape records {start:06X}..{:06X}", p + 4),
            )?;
            raw(
                rom,
                files,
                &format!("territory/{region:02}/{name}.4bpp"),
                data + first * 32,
                offset * 32,
            )?;
            first += offset;
        }
        if first != expected {
            return Err("territory tile count mismatch".into());
        }
    }
    raw(rom, files, "territory/interior-modes.bin", 0x95cf8, 20)?;
    raw(rom, files, "territory/owner-tile-offsets.bin", 0x95ce8, 8)?;
    raw(rom, files, "territory/slot-tiles.bin", 0x244c0, 8)?;
    let mut colors = Vec::new();
    for owner in 0..4 {
        let offset = usize::from(word(rom, 0x95cf0 + owner * 2)?);
        colors.extend_from_slice(rom.slice(0xa2d76 + offset, 12).map_err(err)?);
    }
    add(
        files,
        "territory/owner-colors.bin",
        colors,
        "six source palette words per owner, resolved without source offsets",
    )?;
    raw(rom, files, "territory/remap.bin", 0x2407e, 256)?;
    raw(rom, files, "territory/pixel-mask.bin", 0x2417e, 256)?;
    let mut zoom = String::from("region\tstep\tx\ty\tscale\tcolumns\trows\n");
    for region in 0..10u16 {
        for step in 0..21u8 {
            let p = 0x24b8a + usize::from(region) * 252 + usize::from(step) * 12;
            let (x, y, scale, columns, rows) = (
                word(rom, p)?,
                word(rom, p + 2)?,
                rom.long(p + 4).map_err(err)?,
                word(rom, p + 8)?,
                word(rom, p + 10)?,
            );
            if step <= 16 {
                let (xy, z) = ZoomParameters::read(rom, region, step).map_err(err)?;
                if xy != [x, y] || z.scale != scale || z.columns != columns || z.rows != rows {
                    return Err("zoom source comparison".into());
                }
            }
            if !(1..=33).contains(&columns) || !(1..=14).contains(&rows) {
                return Err("invalid zoom dimensions".into());
            }
            writeln!(
                zoom,
                "{region}\t{step}\t{x}\t{y}\t{scale}\t{columns}\t{rows}"
            )
            .map_err(err)?;
        }
    }
    add(
        files,
        "territory/zoom.tsv",
        zoom.into_bytes(),
        "ten 21-record zoom tables; steps 0..16 used by the verified stock caller",
    )
}
