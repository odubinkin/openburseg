//! Convert tutorial scripts and graphics references from the user-supplied
//! ROM into local scene data.
use super::*;
use crate::emc_loader::boot::dispatch::scenario::briefing::raster::second::decompress::apply_original_c32_from_rom;
use crate::ram::GenesisRam;
use openburseg::tutorial::Stream;
use openburseg::tutorial::FRAME_WORDS;
use openburseg::tutorial::INDEX_HEADER;
use openburseg::tutorial::SCENE_HEADER;
use openburseg::tutorial::SCENE_IDS;
use openburseg::tutorial::SET_HEADER;
use openburseg::tutorial::SET_IDS;

/// Obtain the word for the tutorial.
///
/// - `rom` The cartridge image from which to read.
/// - `p` The p to update.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
fn word(rom: &Cartridge, p: &mut usize) -> Result<u16> {
    let v = rom.word(*p).map_err(err)?;
    *p += 2;
    Ok(v)
}
/// Obtain the long for the tutorial.
///
/// - `rom` The cartridge image from which to read.
/// - `p` The p to update.
///
/// Returns the resulting 32-bit value, or an error if the operation cannot complete.
fn long(rom: &Cartridge, p: &mut usize) -> Result<u32> {
    let v = rom.long(*p).map_err(err)?;
    *p += 4;
    Ok(v)
}
/// Decode the tutorial.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `p` An index or count supplied to the decode operation.
/// - `dest` The dest used by this operation.
/// - `max` The max used by this operation.
/// - `d0` The d0 used by this operation.
///
/// Returns the tutorial on success, or the error that prevented it from being created.
fn decode(
    rom: &Cartridge,
    r: &mut GenesisRam,
    p: usize,
    dest: u32,
    max: usize,
    d0: u16,
) -> Result<(Vec<u8>, usize)> {
    let report = apply_original_c32_from_rom(rom, r, p, dest, max, d0, 0).map_err(err)?;
    let bytes = r
        .slice(dest, report.destination_bytes_written)
        .map_err(err)?
        .to_vec();
    Ok((bytes, report.source_rom_end_exclusive))
}
/// At 0x0CD8 the high bit of the count selects compression. The low
/// 15 bits give the number of 32-byte tiles. Decode each chunk separately
/// and concatenate the results in upload order.
///
/// - `rom` The cartridge image from which to read.
/// - `p` An index or count supplied to the tiles operation.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
fn tiles(rom: &Cartridge, p: usize) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut cursor = p;
    let mut data = Vec::new();
    let mut written = 0usize;
    let mut r = GenesisRam::zeroed_test_fixture();
    for _ in 0..64 {
        let count = word(rom, &mut cursor)?;
        if count == 0 {
            if data.is_empty() {
                return Err("empty tutorial tile list".into());
            }
            // Compile the source loader's observable effect on the two
            // retained frame maps into independent logical plane patches.
            // The game needs neither the decoder nor the source scratch area.
            let mut seed = Vec::new();
            for plane in 0..2 {
                let start = plane * FRAME_WORDS * 2;
                let len = written.saturating_sub(start).min(FRAME_WORDS * 2);
                seed.extend_from_slice(&((len / 2) as u16).to_be_bytes());
                if len != 0 {
                    seed.extend_from_slice(r.slice(0xff0000 + start as u32, len).map_err(err)?);
                }
            }
            return Ok((data, seed));
        }
        let a = long(rom, &mut cursor)? as usize;
        let size = usize::from(count & 0x7fff) * 32;
        if size == 0 || size > 65535 {
            return Err("invalid tutorial tile chunk".into());
        }
        if count & 0x8000 != 0 {
            let (bytes, _) = decode(rom, &mut r, a, 0xff0000, size, size as u16)?;
            if bytes.len() != size {
                return Err(format!("tutorial tile count mismatch at {a:06X}"));
            }
            written = written.max(bytes.len());
            data.extend(bytes);
        } else {
            data.extend(rom.slice(a, size).map_err(err)?);
        }
    }
    Err(format!("unterminated tile list at {p:06X}"))
}
/// Obtain the sets for the tutorial.
///
/// - `rom` The cartridge image from which to read.
/// - `out` The out to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn sets(rom: &Cartridge, out: &mut Files) -> Result<()> {
    let mut r = GenesisRam::zeroed_test_fixture();
    for id in SET_IDS {
        let a = 0x416da + usize::from(id) * 12;
        let base = format!("tutorial/sets/{id:02}");
        let pointers = [
            rom.long(a).map_err(err)?,
            rom.long(a + 4).map_err(err)?,
            rom.long(a + 8).map_err(err)?,
        ];
        let flags = pointers.map(|p| u8::from(p != 0));
        out.add(
            format!("{base}/index.txt"),
            format!("{SET_HEADER}\n{} {} {}\n", flags[0], flags[1], flags[2]).into_bytes(),
            format!("asset record {a:06X}"),
        )?;
        if flags[0] != 0 {
            let p = pointers[0] as usize;
            let (graphics, seed) = tiles(rom, p)?;
            out.add(
                format!("{base}/tiles.4bpp"),
                graphics,
                format!("decoded 0CD8 tile list {p:06X}"),
            )?;
            out.add(
                format!("{base}/frame-seed.bin"),
                seed,
                format!("logical frame-map patch after loading tile list {p:06X}"),
            )?;
        }
        for i in 0..2 {
            if flags[i + 1] == 0 {
                continue;
            }
            let p = pointers[i + 1] as usize;
            let (bytes, end) = decode(
                rom,
                &mut r,
                p,
                [0xff1c00, 0xff7400][i],
                [0x5800, 0x6c00][i],
                0xffff,
            )?;
            Stream::decode(&bytes).map_err(err)?;
            out.add(
                format!("{base}/plane-{i}.frames"),
                bytes,
                format!("decoded C32 stream {p:06X}..{end:06X}"),
            )?;
        }
    }
    Ok(())
}
/// Obtain the palette for the tutorial.
///
/// - `rom` The cartridge image from which to read.
/// - `out` The out to update.
/// - `p` An index or count supplied to the palette operation.
/// - `ids` The IDs to update.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn palette(
    rom: &Cartridge,
    out: &mut Files,
    p: usize,
    ids: &mut BTreeMap<usize, usize>,
) -> Result<usize> {
    if let Some(&i) = ids.get(&p) {
        return Ok(i);
    }
    let i = ids.len();
    let bytes = rom.slice(p, 128).map_err(err)?.to_vec();
    for word in bytes.chunks_exact(2) {
        if u16::from_be_bytes([word[0], word[1]]) & !0xeee != 0 {
            return Err(format!("invalid palette at {p:06X}"));
        }
    }
    out.add(
        format!("tutorial/palettes/{i:02}.bin"),
        bytes,
        format!("palette {p:06X}..{:06X}", p + 128),
    )?;
    ids.insert(p, i);
    Ok(i)
}
/// The possible line values used by tutorial.
enum Line {
    /// The text alternative for line.
    Text(String),
    /// The jump alternative for line.
    Jump(usize),
}
/// Obtain the scenes for the tutorial.
///
/// - `rom` The cartridge image from which to read.
/// - `out` The out to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn scenes(rom: &Cartridge, out: &mut Files) -> Result<()> {
    let mut palettes = BTreeMap::new();
    let mut captions = 0;
    for (idx, id) in SCENE_IDS.into_iter().enumerate() {
        let start = rom.long(0x4190e + usize::from(id) * 4).map_err(err)? as usize;
        let limit = if idx + 1 < SCENE_IDS.len() {
            rom.long(0x4190e + usize::from(SCENE_IDS[idx + 1]) * 4)
                .map_err(err)? as usize
        } else {
            0x42948
        };
        if start >= limit || limit > 0x42948 {
            return Err("invalid tutorial scene bounds".into());
        }
        let mut p = start;
        let mut lines = Vec::new();
        let mut instructions = BTreeMap::new();
        loop {
            if p + 2 > limit || lines.len() > 4096 {
                return Err("unterminated tutorial scene".into());
            }
            instructions.insert(p, lines.len());
            let op = word(rom, &mut p)?;
            if op == 0 {
                lines.push(Line::Text("end".into()));
                break;
            }
            if op & 1 != 0 || op > 0x34 {
                return Err(format!("unsupported source tutorial opcode {op:04X}"));
            }
            let handler =
                0x4192ei32 + i32::from(rom.word(0x4192e + usize::from(op)).map_err(err)? as i16);
            // The emitted script uses semantic mnemonics and local
            // instruction/resource IDs instead of source addresses.
            let line = match handler {
                0x41964 => format!("wait {}", word(rom, &mut p)?),
                0x41970 => format!("load {}", word(rom, &mut p)?),
                0x41980 => format!("frame {}", word(rom, &mut p)?),
                0x41996 => "mark".into(),
                0x4199c => format!("until {}", word(rom, &mut p)?),
                0x419a8 => {
                    let target = long(rom, &mut p)? as usize;
                    lines.push(Line::Jump(target));
                    continue;
                }
                0x419ae => "black".into(),
                0x419b8 => {
                    let a = long(rom, &mut p)? as usize;
                    format!("fade {}", palette(rom, out, a, &mut palettes)?)
                }
                0x419c6 => format!("repeat {}", word(rom, &mut p)?),
                0x419ce => "end_repeat".into(),
                0x419da => format!("batch {} {}", word(rom, &mut p)?, word(rom, &mut p)?),
                0x419fc => format!("sound {}", word(rom, &mut p)?),
                0x41a0e => "rewind_both".into(),
                0x41a1a => "rewind 0".into(),
                0x41a24 => "rewind 1".into(),
                0x41a2e => "cursor_reset".into(),
                0x41a3e => {
                    let y = word(rom, &mut p)?;
                    let x = word(rom, &mut p)?;
                    let k = word(rom, &mut p)?;
                    format!("cursor {x} {y} {k}")
                }
                0x41a50 => "cursor_hide".into(),
                0x41a5a => {
                    let y = word(rom, &mut p)?;
                    let x = word(rom, &mut p)?;
                    format!("cursor_move {x} {y}")
                }
                0x41a6a => "cursor_slide -3".into(),
                0x41a9c => "cursor_slide 3".into(),
                0x41ace => {
                    let a = long(rom, &mut p)? as usize;
                    format!("palette {}", palette(rom, out, a, &mut palettes)?)
                }
                0x41ad8 => "tick".into(),
                0x41ae0 => {
                    let a = p;
                    let data = rom.slice(p, limit - p).map_err(err)?;
                    let n = data
                        .iter()
                        .position(|&b| b == 0)
                        .ok_or("unterminated source caption")?;
                    let bytes = data[..n].to_vec();
                    p = (p + n + 2) & !1;
                    let i = captions;
                    captions += 1;
                    out.add(
                        format!("tutorial/captions/{i:02}.txt"),
                        bytes,
                        format!("caption {a:06X}..{:06X}", a + n),
                    )?;
                    format!("caption {i}")
                }
                0x41b04 => "clear_caption".into(),
                0x41b0e => "clear_second".into(),
                _ => return Err(format!("unreviewed tutorial handler {handler:06X}")),
            };
            if p > limit {
                return Err("tutorial operand exceeds source scene".into());
            }
            lines.push(Line::Text(line));
        }
        let mut script = format!("{SCENE_HEADER}\n");
        for line in lines {
            match line {
                Line::Text(s) => script.push_str(&s),
                Line::Jump(target) => {
                    let index = instructions
                        .get(&target)
                        .ok_or("tutorial jump is not a local instruction boundary")?;
                    script.push_str(&format!("jump {index}"));
                }
            }
            script.push('\n');
        }
        out.add(
            format!("tutorial/scene-{id}.txt"),
            script.into_bytes(),
            format!("semantic translation of script {start:06X}..{p:06X}"),
        )?;
    }
    out.add(
        "tutorial/index.txt",
        format!(
            "{INDEX_HEADER}\npalettes {}\ncaptions {captions}\n",
            palettes.len()
        )
        .into_bytes(),
        "source scene and resource index",
    )?;
    Ok(())
}
/// Obtain the extract for the tutorial.
///
/// - `rom` The cartridge image from which to read.
/// - `out` The out to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, out: &mut Files) -> Result<()> {
    sets(rom, out)?;
    scenes(rom, out)?;
    let glyph_map = rom.slice(0x42ac8, 128).map_err(err)?.to_vec();
    let count = usize::from(*glyph_map.iter().max().unwrap()) + 1;
    out.add(
        "tutorial/glyph-map.bin",
        glyph_map,
        "ASCII glyph lookup 042AC8..042B48",
    )?;
    out.add(
        "tutorial/glyphs.4bpp",
        rom.slice(0x42cfa, count * 32).map_err(err)?.to_vec(),
        "glyph tile records beginning 042CFA",
    )?;
    // The caption frame lies between the glyph lookup and the tile bank.
    let start = rom.long(0x42998).map_err(err)? as usize;
    let count = usize::from(rom.word(start).map_err(err)?) + 1;
    if start != 0x42ac8 + 128 || start + 2 + count * 12 != 0x42cfa {
        return Err("invalid tutorial caption frame bounds".into());
    }
    let mut frame = rom.slice(start, 2 + count * 12).map_err(err)?.to_vec();
    // Keep the palette, priority and flip flags while making tile IDs bank-relative.
    let base = u16::from_be_bytes([frame[10], frame[11]]) & 0x7ff;
    for piece in frame[2..].chunks_exact_mut(12) {
        let attr = u16::from_be_bytes([piece[8], piece[9]]);
        let tile = (attr & 0x7ff)
            .checked_sub(base)
            .ok_or("invalid caption tile base")?;
        piece[8..10].copy_from_slice(&((attr & !0x7ff) | tile).to_be_bytes());
    }
    out.add(
        "tutorial/caption.frame",
        frame,
        format!("caption layout at {start:06X}"),
    )?;
    let (graphics, seed) = tiles(rom, 0x13872)?;
    out.add(
        "tutorial/cursor/tiles.4bpp",
        graphics,
        "decoded cursor tile list 013872",
    )?;
    out.add(
        "tutorial/cursor/frame-seed.bin",
        seed,
        "logical frame-map patch after cursor tile load 013872",
    )?;
    for i in 0..6 {
        let p = rom.long(0x1321a + i * 8).map_err(err)? as usize;
        if rom.word(p).map_err(err)? != 19 {
            return Err("unexpected cursor descriptor count".into());
        }
        out.add(
            format!("tutorial/cursor/shape-{i}.bin"),
            rom.slice(p, 2 + 20 * 12).map_err(err)?.to_vec(),
            format!("cursor descriptor {p:06X}"),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const POINTER_TABLE: usize = 0x4190e;
    const HANDLER_TABLE: usize = 0x4192e;
    const SCRIPT: usize = 0x41bb0;
    const PALETTE: usize = 0x44000;
    const CAPTION: &[u8] = b"VIOLET PRACTICE CRATE";

    fn put_word(image: &mut [u8], at: usize, value: u16) {
        image[at..at + 2].copy_from_slice(&value.to_be_bytes());
    }

    fn put_long(image: &mut [u8], at: usize, value: u32) {
        image[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }

    fn scene_cartridge() -> Vec<u8> {
        let mut image = vec![0; PALETTE + 128];
        for (index, id) in SCENE_IDS.into_iter().enumerate() {
            put_long(
                &mut image,
                POINTER_TABLE + usize::from(id) * 4,
                (SCRIPT + index * 64) as u32,
            );
        }
        for (opcode, entry) in [(2, 0x41ace), (4, 0x41ae0), (6, 0x419a8), (8, 0x41964)] {
            put_word(
                &mut image,
                HANDLER_TABLE + opcode,
                (entry - HANDLER_TABLE) as u16,
            );
        }
        for (i, pair) in image[PALETTE..].chunks_exact_mut(2).enumerate() {
            let color = ((i as u16 * 7 + 19) & 0xeee).to_be_bytes();
            pair.copy_from_slice(&color);
        }
        let mut script = Vec::new();
        for _ in 0..2 {
            script.extend_from_slice(&2u16.to_be_bytes());
            script.extend_from_slice(&(PALETTE as u32).to_be_bytes());
        }
        script.extend_from_slice(&4u16.to_be_bytes());
        script.extend_from_slice(CAPTION);
        script.resize((script.len() + 2) & !1, 0);
        let wait = SCRIPT + script.len() + 6;
        script.extend_from_slice(&6u16.to_be_bytes());
        script.extend_from_slice(&(wait as u32).to_be_bytes());
        script.extend([0, 8, 0, 19, 0, 0]);
        image[SCRIPT..SCRIPT + script.len()].copy_from_slice(&script);
        image
    }

    #[test]
    fn tutorial_translation_deduplicates_palettes_and_resolves_generated_local_jumps() {
        let rom = Cartridge::from_test_bytes(scene_cartridge());
        let mut out = Files::default();
        scenes(&rom, &mut out).unwrap();
        let expected =
            format!("{SCENE_HEADER}\npalette 0\npalette 0\ncaption 0\njump 4\nwait 19\nend\n");
        assert_eq!(out.entries["tutorial/scene-0.txt"], expected.as_bytes());
        assert_eq!(out.entries["tutorial/captions/00.txt"], CAPTION);
        let index = format!("{INDEX_HEADER}\npalettes 1\ncaptions 1\n");
        assert_eq!(out.entries["tutorial/index.txt"], index.as_bytes());
        assert_eq!(out.entries["tutorial/palettes/00.bin"].len(), 128);
    }

    #[test]
    fn tutorial_translation_rejects_invalid_bounds_handlers_palette_and_caption() {
        let authored = scene_cartridge();
        for (index, offset, word, message) in [
            (0, POINTER_TABLE, 0, "invalid tutorial scene bounds"),
            (1, SCRIPT, 5, "unsupported source tutorial opcode"),
            (2, HANDLER_TABLE + 2, 5, "unreviewed tutorial handler"),
            (3, PALETTE, 0x8001, "invalid palette"),
        ] {
            let mut image = authored.clone();
            put_word(&mut image, offset, word);
            if index == 0 {
                put_long(&mut image, offset, (SCRIPT + 64) as u32);
            }
            let rom = Cartridge::from_test_bytes(image);
            let error = scenes(&rom, &mut Files::default()).unwrap_err();
            assert!(error.starts_with(message));
        }
        let mut image = authored;
        image[SCRIPT + 14..SCRIPT + 64].fill(b'Q');
        let error = scenes(&Cartridge::from_test_bytes(image), &mut Files::default()).unwrap_err();
        assert_eq!(error, "unterminated source caption");
    }

    #[test]
    #[ignore = "requires the local manifest to exclude stock identities from the generated tutorial fixtures"]
    fn authored_tutorial_resources_have_distinct_file_contents() {
        let rom = Cartridge::from_test_bytes(scene_cartridge());
        let mut out = Files::default();
        scenes(&rom, &mut out).unwrap();
        crate::cartridge::assert_distinct_from_stock(out.entries.into_values());
    }
}
