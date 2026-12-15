//! Translate pointer tables into local clip IDs; retain exact timing words.
use super::*;
use crate::field_unit_pool::creation::original_field_metadata;
use std::collections::BTreeSet;

/// Obtain the extract for the animation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let ptrs = (0..64)
        .map(|i| rom.long(0x6a9b4 + i * 4).map(|v| v as usize).map_err(err))
        .collect::<Result<Vec<_>>>()?;
    let mut distinct: Vec<_> = ptrs
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if distinct.len() != 37
        || distinct.first() != Some(&0x6aab4)
        || distinct.last().is_none_or(|v| *v >= 0x6ae28)
    {
        return Err("unexpected tile animation pointer domain".into());
    }
    let index = ptrs
        .iter()
        .map(|p| distinct.binary_search(p).unwrap() as u8)
        .collect();
    add(
        files,
        "animation/tile-index.bin",
        index,
        "64 source animation selectors resolved into 37 local clip IDs",
    )?;
    distinct.push(0x6ae28);
    for (id, pair) in distinct.windows(2).enumerate() {
        raw(
            rom,
            files,
            &format!("animation/tile-{id:02}.bin"),
            pair[0],
            pair[1] - pair[0],
        )?;
    }
    for id in 0..24 {
        let start = rom.long(0xc80a2 + id * 4).map_err(err)? as usize;
        let mut end = start;
        loop {
            if end >= 0xc80a2 || end - start >= 4096 {
                return Err("unterminated sprite animation".into());
            }
            let duration = rom.word(end + 2).map_err(err)? as i16;
            end += 4;
            if duration <= 0 {
                break;
            }
        }
        raw(
            rom,
            files,
            &format!("animation/sprite-{id:02}.bin"),
            start,
            end - start,
        )?;
    }
    raw(rom, files, "animation/overlay-flags.bin", 0xb142, 128)?;
    raw(rom, files, "directions.bin", 0x6c640, 164)?;
    raw(rom, files, "placement-bounds.bin", 0xc7ea0, 28)?;
    raw(rom, files, "placement-selectors.bin", 0xc7ee2, 42)?;
    let mut fields = Vec::new();
    for id in 0..27 {
        let p = original_field_metadata(rom, id).map_err(err)?;
        for offset in [70, 72, 76] {
            push_word(&mut fields, rom.word(p + offset).map_err(err)?);
        }
    }
    add(
        files,
        "field-visuals.bin",
        fields,
        "27 field metadata visual selectors (primary, secondary, mode)",
    )?;
    for id in 0..7 {
        let count = rom.word(0x6b826 + id * 2).map_err(err)?;
        let mut data = Vec::new();
        push_word(&mut data, count);
        data.extend_from_slice(rom.slice(0x6b930 + id * 4, 4).map_err(err)?);
        push_word(
            &mut data,
            u16::from(rom.byte(0xb09c + id).map_err(err)?) + 1,
        );
        data.extend_from_slice(
            rom.slice(0x6b738 + id * 18, usize::from(count) * 2)
                .map_err(err)?,
        );
        add(
            files,
            &format!("footprints/{id}.bin"),
            data,
            format!("footprint {id}, placement and animation counts, center and cell offsets"),
        )?;
    }
    Ok(())
}
