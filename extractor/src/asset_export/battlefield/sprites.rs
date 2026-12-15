//! Resolve tagged selector records into local geometry and graphics files.
use super::*;

/// Obtain the extract for the sprites.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut index = Vec::new();
    for id in 0..357 {
        let at = 0x60e84 + id * 8;
        let source = rom.long(at).map_err(err)?;
        let desc = rom.long(at + 4).map_err(err)?;
        let p = (desc & 0xffffff) as usize;
        let class = (desc >> 24) as u8;
        let embedded = matches!(id, 109 | 110 | 116 | 117 | 118 | 126 | 127 | 128);
        let cursor = matches!(
            id,
            0 | 1 | 4 | 5 | 6 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 18 | 19 | 20 | 21 | 29 | 30
        );
        let (kind, first, count) = if source == 0 {
            (0, 0, 0)
        } else if (64..=106).contains(&id) {
            (3, 0, 12)
        } else {
            let n = if embedded {
                1
            } else {
                usize::from(rom.word(p).map_err(err)?) + 1
            };
            if n > 16 {
                return Err(format!("unsupported sprite {id}: {n} pieces"));
            }
            raw(rom, files, &format!("sprites/{id:03}.frame"), p, 2 + 12 * n)?;
            if source >> 31 != 0 {
                let size = usize::from(rom.byte(p + 8).map_err(err)?);
                if size >= 16 {
                    return Err(format!("invalid dynamic sprite size {id}"));
                }
                let words = rom.word(0x94ec + 2 * size).map_err(err)?;
                let first = rom.word(p + 10).map_err(err)? & 0x7ff;
                (5, first, words / 16)
            } else if cursor {
                // Cursor streams 8/9/10/11/30 contain four tiles;
                // the following bytes are another descriptor, not art.
                (
                    4,
                    0,
                    if matches!(id, 8 | 9 | 10 | 11 | 30) {
                        4
                    } else {
                        8
                    },
                )
            } else if embedded {
                (2, 0, 0)
            } else {
                (1, 0, 0)
            }
        };
        index.extend([class, kind]);
        push_word(&mut index, first);
        push_word(&mut index, count);
        if count != 0 {
            raw(
                rom,
                files,
                &format!("sprites/{id:03}.4bpp"),
                (source & 0xffffff) as usize,
                usize::from(count) * 32,
            )?;
        }
    }
    add(
        files,
        "sprites/index.bin",
        index,
        "357 source sprite selectors with pointer-free class, kind and tile range",
    )?;
    let mut cursor_tails = Vec::new();
    for id in [8, 9, 10, 11, 30] {
        let source = (rom.long(0x60e84 + id * 8).map_err(err)? & 0xffffff) as usize;
        cursor_tails.extend_from_slice(rom.slice(source + 128, 128).map_err(err)?);
    }
    add(
        files,
        "sprites/cursor-short-tails.4bpp",
        cursor_tails,
        "five trailing four-tile images sampled during cursor shape/image transitions",
    )?;
    let mut tanks = Vec::new();
    for p in [0x2ec72, 0x2f2f2, 0x2f972, 0x2fff2] {
        tanks.extend_from_slice(rom.slice(p, 64 * 26).map_err(err)?);
    }
    add(
        files,
        "sprites/tanks.frames",
        tanks,
        "four groups of 64 dual-axis tank frames, normal then firing",
    )?;
    for (name, table, count) in [("secondary", 0x641e6, 24), ("alternate", 0xa73e, 4)] {
        let mut data = Vec::new();
        for id in 0..count {
            let p = (rom.long(table + id * 4).map_err(err)? & 0xffffff) as usize;
            if rom.word(p).map_err(err)? != 0 {
                return Err("unexpected alternate frame piece count".into());
            }
            data.extend_from_slice(rom.slice(p, 14).map_err(err)?);
        }
        add(
            files,
            &format!("sprites/{name}.frames"),
            data,
            format!("resolved descriptor pointer table {table:06X}"),
        )?;
    }
    for id in 0..4 {
        let p = rom.long(0xa6f4 + id * 4).map_err(err)? as usize;
        raw(rom, files, &format!("sprites/frigate-{id}.4bpp"), p, 512)?;
    }
    raw(
        rom,
        files,
        "sprites/cursor-default-secondary.4bpp",
        0x6483e,
        256,
    )?;
    // Negative placement modes -1..-16 select four-piece masks,
    // using the two default cursor images rather than a new tile upload.
    let mut placement = Vec::new();
    for id in 1..=16 {
        let p = rom.long(0x64fde + id * 4).map_err(err)? as usize;
        if rom.word(p).map_err(err)? != 3 {
            return Err("invalid placement cursor geometry".into());
        }
        placement.extend_from_slice(rom.slice(p, 50).map_err(err)?);
    }
    add(
        files,
        "sprites/placement-cursors.frames",
        placement,
        "16 negative placement cursor modes resolved from source pointers",
    )?;
    raw(
        rom,
        files,
        "sprites/cursor-default-secondary.frame",
        0x64de6,
        26,
    )?;
    raw(rom, files, "sprites/cursor-extents.bin", 0x64f2, 9 * 4)?;
    raw(rom, files, "sprites/rough-offsets.bin", 0x1164, 8 * 4)?;
    raw(rom, files, "sprites/cursor-palettes.bin", 0x4b2e, 6)?;
    let mut palettes = Vec::new();
    for id in 0..8 {
        let v = rom.word(0x9584 + id * 2).map_err(err)?;
        if v & !0x6000 != 0 {
            return Err("invalid owner palette mask".into());
        }
        palettes.push((v >> 13) as u8);
    }
    add(
        files,
        "sprites/owner-palettes.bin",
        palettes,
        "owner palette bank selectors from 009584",
    )
}
