//! Resolve the complete C7D0E screen-selector table and extra presentation
//! assets. All source addresses stay in the extraction tool/provenance.
use super::*;
use crate::emc_loader::boot::dispatch::scenario::briefing::raster::second::decompress::apply_original_c32_from_rom;
use crate::mission_dispatch::finalize::video::assets::original_compressed_upload_plan;
use crate::mission_dispatch::finalize::video::assets::original_tile_list_plan;
use crate::ram::GenesisRam;
use std::collections::BTreeMap;

/// Obtain the raw for the screens.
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
        format!("ui/screens/{name}"),
        rom.slice(start, len).map_err(err)?.to_vec(),
        format!("source data {start:06X}..{:06X}", start + len),
    )
}
/// Obtain the data for the screens.
///
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `bytes` The byte sequence to read, copy, or interpret.
/// - `provenance` The provenance used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn data(
    files: &mut Files,
    name: &str,
    bytes: Vec<u8>,
    provenance: impl Into<String>,
) -> Result<()> {
    files.add(format!("ui/screens/{name}"), bytes, provenance)
}
/// Obtain the same for the screens.
///
/// - `files` The files used by this operation.
/// - `name` The resource or item name to look up.
/// - `data` The data to process.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn same(files: &Files, name: &str, data: &[u8]) -> Result<()> {
    if files.entries.get(name).is_none_or(|v| v != &data) {
        return Err(format!("screen resource alias mismatch: {name}"));
    }
    Ok(())
}
/// Obtain the tile bank for the screens.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `list` The list used by this operation.
/// - `reuse` The reuse, if supplied.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn tile_bank(
    rom: &Cartridge,
    files: &mut Files,
    name: &str,
    list: u32,
    reuse: Option<&str>,
) -> Result<()> {
    let mut r = GenesisRam::zeroed_test_fixture();
    let uploads = original_tile_list_plan(rom, &mut r, list, 0, None).map_err(err)?;
    let mut bytes = Vec::new();
    let mut lengths = Vec::new();
    for upload in uploads {
        let decoded = upload
            .decoded_bytes
            .ok_or("unexpected uncompressed screen chunk")?;
        if usize::from(upload.destination) != bytes.len() || decoded > upload.bytes.len() {
            return Err("invalid screen tile list".into());
        }
        lengths.extend((upload.bytes.len() as u16).to_be_bytes());
        lengths.extend((decoded as u16).to_be_bytes());
        bytes.extend_from_slice(&upload.bytes);
    }
    if let Some(path) = reuse {
        same(files, path, &bytes)?;
    } else {
        data(
            files,
            &format!("{name}.4bpp"),
            bytes,
            format!("decoded tile list {list:06X}"),
        )?;
    }
    data(
        files,
        &format!("{name}.chunks"),
        lengths,
        format!("tile list {list:06X}: declared and decoded byte lengths"),
    )
}
/// Decode the screens.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `source` The source record or origin of the operation.
/// - `len` The number of elements to read or process.
///
/// Returns the screens on success, or the error that prevented it from being created.
fn decode(rom: &Cartridge, r: &mut GenesisRam, source: u32, len: u16) -> Result<Vec<u8>> {
    let u = original_compressed_upload_plan(rom, r, source, 0, len).map_err(err)?;
    if u.decoded_bytes != Some(usize::from(len)) {
        return Err(format!("screen decode {source:06X}: wrong output length"));
    }
    Ok(u.bytes.to_vec())
}
/// Map the bank.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `id` The identifier of the object to find or update.
/// - `list` The list used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn map_bank(rom: &Cartridge, files: &mut Files, id: u8, list: u32) -> Result<()> {
    let mut r = GenesisRam::zeroed_test_fixture();
    let mut p = list as usize;
    let mut bytes = Vec::new();
    let count = if id >= 12 { 2 } else { 1 };
    for _ in 0..count {
        let w = rom.word(p).map_err(err)?;
        if w != if count == 2 { 0x9000 } else { 0x8e00 } {
            return Err("unexpected screen map chunk length".into());
        }
        let source = rom.long(p + 2).map_err(err)?;
        let declared = w & 0x7fff;
        if matches!(id, 9 | 11) {
            let decoded = apply_original_c32_from_rom(
                rom,
                &mut r,
                source as usize,
                0xff0000,
                4096,
                declared,
                0,
            )
            .map_err(err)?;
            if decoded.destination_bytes_written != 4096 {
                return Err("unexpected oversized screen map".into());
            }
            bytes.extend_from_slice(r.slice(0xff0000, 4096).map_err(err)?);
        } else {
            bytes.extend(decode(rom, &mut r, source, declared)?);
        }
        p += 6;
    }
    if rom.word(p).map_err(err)? != 0 {
        return Err("missing screen map list terminator".into());
    }
    match id {
        5 => same(files, "ui/panels/product/window.bin", &bytes),
        6 => same(files, "ui/panels/starport/window.bin", &bytes),
        _ => data(
            files,
            &format!("maps/{id:02}.bin"),
            bytes,
            format!("decoded screen map list {list:06X}"),
        ),
    }
}
/// Obtain the selectors for the screens.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn selectors(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut tiles = BTreeMap::new();
    let mut maps = BTreeMap::new();
    let mut palettes = BTreeMap::new();
    let mut index = Vec::new();
    for id in 0..15u8 {
        let a = 0xc7c18 + usize::from(id) * 16;
        let tile = rom.long(a).map_err(err)?;
        let map = rom.long(a + 4).map_err(err)?;
        let palette = rom.long(a + 8).map_err(err)?;
        let font = rom.long(a + 12).map_err(err)?;
        let tile_id = *tiles.entry(tile).or_insert(id);
        if tile_id == id {
            let reuse = match id {
                4 => Some("battlefield/terrain.4bpp"),
                5 => Some("ui/panels/product/tiles.4bpp"),
                6 => Some("ui/panels/starport/tiles.4bpp"),
                _ => None,
            };
            tile_bank(rom, files, &format!("tiles/{id:02}"), tile, reuse)?;
        }
        index.push(tile_id);
        if map == 0 {
            index.extend([255, 255]);
        } else {
            let list = map & 0xffffff;
            let plane = (map >> 24) as u8;
            if !matches!(plane, 0 | 2 | 4) {
                return Err("unknown screen plane".into());
            }
            let map_id = *maps.entry(list).or_insert(id);
            if map_id == id {
                map_bank(rom, files, id, list)?;
            }
            index.extend([map_id, plane / 2]);
        }
        if palette == 0 {
            index.push(255);
        } else if palette == u32::MAX {
            index.push(254);
        } else {
            let pal_id = *palettes.entry(palette).or_insert(id);
            if pal_id == id {
                if id == 4 {
                    same(
                        files,
                        "battlefield/palette.bin",
                        rom.slice(palette as usize, 128).map_err(err)?,
                    )?;
                } else {
                    raw(
                        rom,
                        files,
                        &format!("palettes/{id:02}.bin"),
                        palette as usize,
                        128,
                    )?;
                }
            }
            index.push(pal_id);
        }
        match font {
            0 => index.push(0),
            0x4f6be => {
                if rom.word(font as usize).map_err(err)? != 4096 {
                    return Err("shared font length".into());
                }
                let bytes = rom.slice(font as usize + 2, 4096).map_err(err)?;
                same(files, "ui/panels/product/font.4bpp", bytes)?;
                same(files, "ui/panels/starport/font.4bpp", bytes)?;
                index.push(1);
            }
            _ => return Err("unexpected screen font pointer".into()),
        }
    }
    if [tiles.len(), maps.len(), palettes.len()] != [10, 11, 7]
        || rom.long(0xc7d08).map_err(err)? != u32::MAX
    {
        return Err("screen selector domain changed".into());
    }
    data(
        files,
        "index.bin",
        index,
        "15 local screen selectors resolved from C7C18..C7D0C",
    )
}
/// Obtain the supplemental for the screens.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn supplemental(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut r = GenesisRam::zeroed_test_fixture();
    tile_bank(rom, files, "logo/tiles", 0x18ce, None)?;
    data(
        files,
        "logo/map.bin",
        decode(rom, &mut r, 0x1d2a, 4096)?,
        "boot logo map decoded from 001D2A",
    )?;
    raw(rom, files, "logo/palette.bin", 0x1da4, 128)?;
    raw(rom, files, "logo/sweep.bin", 0x18d6, 62)?;
    let notice = crate::mission_dispatch::finalize::runtime::startup::boot_display::original_region_notice_assets(rom)
        .map_err(err)?;
    for (name, bytes, source) in [
        ("region-warning/font.4bpp", notice.font, 0x1ed6),
        ("region-warning/palette.bin", notice.palette, 0x2636),
        ("region-warning/message.txt", notice.message, 0x28d8),
    ] {
        data(
            files,
            name,
            bytes.to_vec(),
            format!("source data {source:06X}..{:06X}", source + bytes.len()),
        )?;
    }
    tile_bank(rom, files, "title/choreography", 0x17f2a, None)?;
    if rom.word(0x506c0).map_err(err)? != 4096 {
        return Err("title font length".into());
    }
    data(
        files,
        "title/font.4bpp",
        decode(rom, &mut r, 0x506c2, 4096)?,
        "title and credit font decoded from 0506C2",
    )?;
    raw(rom, files, "title/labels.bin", 0x173f0, 36)?;
    raw(rom, files, "title/reveal.bin", 0xa6e30, 96)?;
    raw(rom, files, "title/steady.bin", 0xa6e90, 96)?;
    raw(rom, files, "menu/settings.4bpp", 0x50c2c, 4096)?;
    raw(rom, files, "menu/confirmation.4bpp", 0x51c2c, 4096)?;
    raw(rom, files, "menu/palette.bin", 0x8820c, 128)?;
    raw(rom, files, "menu/accent.bin", 0x8828c, 16)?;
    raw(rom, files, "menu/confirmation-tiles.4bpp", 0x42e1a, 96)?;
    raw(rom, files, "menu/settings-labels.bin", 0x20d4f, 83)?;
    raw(rom, files, "menu/confirmation-labels.bin", 0x21a2e, 42)?;
    raw(rom, files, "menu/keyboard-labels.bin", 0x215b6, 6)?;
    let label = rom.slice(0x218f2, 12).map_err(err)?;
    let n = label
        .iter()
        .position(|&b| b == 0)
        .ok_or("missing version label terminator")?
        + 1;
    raw(rom, files, "menu/version-label.bin", 0x218f2, n)?;
    raw(rom, files, "finale/credits.bin", 0x1192c, 1354)?;
    raw(rom, files, "finale/ramps.bin", 0x6c6f8, 80)
}
/// Obtain the extract for the screens.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    selectors(rom, files)?;
    supplemental(rom, files)
}
