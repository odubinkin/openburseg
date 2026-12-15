//! Extra source-defined UI geometry and title choreography. Data only.
use super::*;
use std::fmt::Write;

/// Obtain the raw for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `start` The first position of the range.
/// - `len` The number of elements to read or process.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn raw(rom: &Cartridge, files: &mut Files, name: &str, start: usize, len: usize) -> Result<()> {
    files.add(
        format!("ui/{name}"),
        rom.slice(start, len).map_err(err)?.to_vec(),
        format!("source data {start:06X}..{:06X}", start + len),
    )
}
/// Obtain the word for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `p` An index or count supplied to the word operation.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
fn word(rom: &Cartridge, p: usize) -> Result<u16> {
    rom.word(p).map_err(err)
}
/// Obtain the pointer for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `p` An index or count supplied to the pointer operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn ptr(rom: &Cartridge, p: usize) -> Result<usize> {
    Ok(rom.long(p).map_err(err)? as usize)
}
/// Obtain the frame for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `p` An index or count supplied to the frame operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn frame(rom: &Cartridge, files: &mut Files, name: &str, p: usize) -> Result<()> {
    let n = usize::from(word(rom, p)?) + 1;
    if n > 32 {
        return Err(format!("invalid sprite descriptor {name}"));
    }
    raw(rom, files, &format!("{name}.frame"), p, 2 + n * 12)
}
/// Obtain the title for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn title(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for (scene, selector) in [1, 0, 2].into_iter().enumerate() {
        let descriptors = ptr(rom, 0x19576 + 4 * selector)?;
        let start = ptr(rom, 0x19636 + 4 * selector)?;
        let mut p = start;
        let mut next = 0;
        let mut positions = 0;
        let mut script = String::from("D2TITLE1\n");
        loop {
            if p >= 0x198b8 || p - start > 0x100 {
                return Err("unterminated title choreography".into());
            }
            let op = word(rom, p)?;
            p += 2;
            match op {
                0 => {
                    script.push_str("end\n");
                    break;
                }
                1 => {
                    writeln!(script, "position {} {}", word(rom, p)?, word(rom, p + 2)?)
                        .map_err(err)?;
                    p += 4;
                    positions += 1;
                }
                2 => {
                    next += 1;
                    script.push_str("next-frame\n");
                }
                _ => return Err("unknown title opcode".into()),
            }
        }
        if next != 14 || positions != 30 {
            return Err("title command count changed".into());
        }
        for id in 0..=next {
            frame(
                rom,
                files,
                &format!("screens/title/choreography/{scene}/{id:02}"),
                ptr(rom, descriptors + id * 4)?,
            )?;
        }
        files.add(format!("ui/screens/title/choreography/{scene}/script.txt"),script.into_bytes(),
            format!("title selector {selector}, script {start:06X}..{p:06X}; semantic position and frame commands"))?;
    }
    frame(rom, files, "screens/title/menu-cursor", 0x17b5a)
}
/// Obtain the HUD for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn hud(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for (name, p) in [
        ("credits", 0x6a7e6),
        ("minimap", 0x65ca6),
        ("primary-icon", 0x6a790),
        ("primary-bar", 0x6a7a4),
        ("status", 0x65b32),
        ("secondary-icon", 0x6a7b8),
        ("secondary-bar", 0x6a7cc),
        ("cursor-tile", 0x6a82c),
        ("cursor-box", 0x6a83a),
        ("power", 0x658e0),
    ] {
        frame(rom, files, &format!("hud/{name}"), p)?;
    }
    for (name, base) in [("ready", 0x9ab6), ("repair", 0x659f6)] {
        for shape in 0..7 {
            frame(
                rom,
                files,
                &format!("hud/{name}-{shape}"),
                ptr(rom, base + shape * 4)?,
            )?;
        }
    }
    for (name, p) in [
        ("settings-cursor", 0x2252c),
        ("confirmation-box", 0x2261e),
        ("password-cursor", 0x22772),
        ("password-box", 0x2278c),
        ("password-small-cursor", 0x22758),
        ("settings-small-cursor", 0x65676),
    ] {
        frame(rom, files, &format!("screens/menu/{name}"), p)?;
    }
    for (name, p, len) in [
        ("hud/cursor-tile.4bpp", 0x6a80c, 32),
        ("hud/credit-font.4bpp", 0x50acc, 352),
        // A5D6 maps the signed minus through an unsigned word displacement.
        ("hud/credit-minus.4bpp", 0x60a8c, 32),
        ("hud/bar-colors.bin", 0x973e, 16),
        ("hud/bar-fill-masks.bin", 0x974e, 32),
        ("hud/bar-edge-masks.bin", 0x979a, 32),
        ("hud/marker-offsets.bin", 0xb3d0, 14),
        // Five actual color longs before the B540 executable entry.
        ("hud/marker-colors.bin", 0xb52c, 20),
        ("screens/menu/keyboard.txt", 0x21fc6, 30),
        ("screens/menu/pause-scroll.bin", 0x21cf8, 14),
    ] {
        raw(rom, files, name, p, len)?;
    }
    Ok(())
}
/// Obtain the extract for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    title(rom, files)?;
    hud(rom, files)?;
    minimap(rom, files)?;
    panels(rom, files)
}

/// Obtain the minimap for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn minimap(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for (name, source, len) in [
        ("owner-colors.bin", 0x524e, 8),
        ("terrain-colors.i8", 0x5256, 360),
        ("border-patterns.bin", 0x543c, 12),
        ("border-palettes.bin", 0x4e66, 6),
        ("edge-colors.bin", 0x54c0, 6),
    ] {
        raw(rom, files, &format!("hud/minimap/{name}"), source, len)?;
    }
    let mut initial_border = Vec::with_capacity(12);
    for house in 0..3 {
        initial_border.extend_from_slice(
            &crate::mission_intro::display_setup::map_upload::original_initial_border_pattern(
                rom, house,
            )
            .map_err(err)?
            .to_be_bytes(),
        );
    }
    files.add(
        "ui/hud/minimap/initial-border-patterns.bin".to_owned(),
        initial_border,
        "three original house patterns from inline data 004FAE..004FBA",
    )?;
    let mut frames = BTreeMap::new();
    for (name, source, expected) in [("off", 0x68bca, 18), ("on", 0x68c16, 19)] {
        let mut index = String::from("ticks\tframe\n");
        for i in 0..expected {
            let tagged = rom.long(source + i * 4).map_err(err)?;
            let address = (tagged & 0xffffff) as usize;
            if address == 0 {
                return Err("early radar terminator".into());
            }
            let next = frames.len();
            let id = *frames.entry(address).or_insert(next);
            if id == next {
                raw(rom, files, &format!("hud/radar/{id:02}.4bpp"), address, 512)?;
            }
            writeln!(index, "{}\t{id}", (tagged >> 24) as i8).map_err(err)?;
        }
        if rom.long(source + expected * 4).map_err(err)? != 0 {
            return Err("radar terminator".into());
        }
        files.add(
            format!("ui/hud/radar/{name}.tsv"),
            index.into_bytes(),
            "source timed sprite sequence; resolved local graphic IDs",
        )?;
    }
    if frames.len() != 12 {
        return Err("unexpected radar graphic count".into());
    }
    Ok(())
}
/// Obtain the panels for the presentation.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn panels(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for (name, address, len) in [
        ("cursor-mask.4bpp", 0x49fbc, 384),
        ("product/indicator.4bpp", 0x8634, 512),
        ("product/blink-colors.bin", 0x85dc, 4),
        ("starport/blink-colors.bin", 0x92b4, 4),
        ("product/damage-colors.bin", 0x7e6e, 16),
        ("starport/damage-colors.bin", 0x7e7e, 16),
        ("starport/flight-positions.bin", 0x8b08, 180 * 4),
    ] {
        raw(rom, files, &format!("panels/{name}"), address, len)?;
    }
    use crate::mission_dispatch::finalize::runtime::control::modal::cards::original_card_text_offsets;
    use crate::mission_dispatch::finalize::runtime::control::modal::cards::original_power_indicator_frame;
    let offsets = original_card_text_offsets(rom, false).map_err(err)?;
    if offsets != original_card_text_offsets(rom, true).map_err(err)? {
        return Err("product and starport text offsets differ".into());
    }
    files.add(
        "ui/panels/card-text-offsets.bin",
        offsets.into_iter().flat_map(u16::to_be_bytes).collect(),
        "18 common word offsets from 00843E and 009148",
    )?;
    let mut frames = Vec::new();
    let mut shapes = Vec::new();
    for shape in 0..7 {
        let p = original_power_indicator_frame(rom, shape).map_err(err)? as usize;
        let id = match frames.iter().position(|&v| v == p) {
            Some(id) => id,
            None => {
                let id = frames.len();
                frame(
                    rom,
                    files,
                    &format!("panels/product/power-indicator-{id:02}"),
                    p,
                )?;
                frames.push(p);
                id
            }
        };
        shapes.push(id as u8);
    }
    if frames.len() != 4 {
        return Err("unexpected power indicator frame count".into());
    }
    files.add(
        "ui/panels/product/power-indicator-shapes.bin",
        shapes,
        "seven shape selectors mapped to four local frame IDs; source 007E52",
    )?;
    raw(
        rom,
        files,
        "panels/product/power-indicator-position.bin",
        0x8834,
        6,
    )?;
    for (panel, id, start, frames, size, offset) in [
        ("product", 0, 0x7fc8, 4, 16, 0x9e),
        ("product", 1, 0x8044, 2, 2, 0x1ac),
        ("product", 2, 0x8084, 2, 2, 0x3c4),
        ("starport", 0, 0x89d2, 4, 8, 0x842),
        ("starport", 1, 0x8a32, 16, 6, 0x9a),
    ] {
        let path = format!("panels/{panel}/map-animation-{id}");
        raw(rom, files, &format!("{path}.bin"), start, frames * size)?;
        files.add(
            format!("ui/{path}.txt"),
            format!("offset {offset}\nframes {frames}\nframe_bytes {size}\n").into_bytes(),
            "window-relative map patch layout",
        )?;
    }
    for (name, p) in [
        ("cursor", 0x4a13c),
        ("damage", 0x4a2dc),
        ("starport/flight", 0x4a704),
    ] {
        frame(rom, files, &format!("panels/{name}"), p)?;
    }
    for (panel, base, count, stride) in [
        ("product", 0x4a14a, 18, 8),
        ("starport", 0x4a56e, 12, 8),
        ("labels", 0x4a514, 3, 16),
    ] {
        let mut positions = Vec::new();
        for id in 0..count {
            let p = base + id * stride;
            positions.extend_from_slice(rom.slice(p, 4).map_err(err)?);
            frame(
                rom,
                files,
                &format!("panels/{panel}/slot-{id:02}"),
                ptr(rom, p + 4)?,
            )?;
        }
        files.add(
            format!("ui/panels/{panel}/positions.bin"),
            positions,
            "source XY pairs for local panel slot IDs",
        )?;
    }
    let mut positions = Vec::new();
    for id in 0..10 {
        let p = 0x8946 + id * 8;
        positions.extend_from_slice(rom.slice(p, 4).map_err(err)?);
        frame(
            rom,
            files,
            &format!("panels/starport/animation-{id:02}"),
            ptr(rom, p + 4)?,
        )?;
    }
    files.add(
        "ui/panels/starport/animation-positions.bin",
        positions,
        "ten source XY pairs in animation order",
    )?;
    Ok(())
}
