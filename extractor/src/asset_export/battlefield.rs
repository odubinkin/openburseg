//! Offline resolution of battlefield data and decompression of tile chunks.
use super::*;
use crate::mission_dispatch::finalize::video::assets::original_compressed_upload_plan;
use crate::mission_dispatch::finalize::video::assets::original_tile_list_plan;
use crate::ram::GenesisRam;
use crate::terrain_map::original_map_template;
mod animation;
mod sprites;

/// Obtain the raw for the battlefield.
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
        format!("battlefield/{name}"),
        rom.slice(start, len).map_err(err)?.to_vec(),
        format!("source data {start:06X}..{:06X}", start + len),
    )
}
/// Obtain the add for the battlefield.
///
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `bytes` The byte sequence to read, copy, or interpret.
/// - `source` The source record or origin of the operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn add(files: &mut Files, name: &str, bytes: Vec<u8>, source: impl Into<String>) -> Result<()> {
    files.add(format!("battlefield/{name}"), bytes, source)
}
/// Push the word.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
/// - `value` The value supplied for conversion or assignment.
fn push_word(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend(value.to_be_bytes());
}
/// Obtain the chunk index for the battlefield.
///
/// - `index` The zero-based index into the relevant sequence.
/// - `destination` The destination used by this operation.
/// - `len` The number of elements to read or process.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn chunk_index(index: &mut Vec<u8>, destination: u16, len: usize) -> Result<()> {
    if !destination.is_multiple_of(32) || !len.is_multiple_of(32) || len == 0 {
        return Err("unaligned battlefield tile chunk".into());
    }
    push_word(index, destination / 32);
    push_word(index, (len / 32) as u16);
    Ok(())
}
/// Obtain the terrain for the battlefield.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn terrain(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for level in 1..=27 {
        let t = original_map_template(rom, level).map_err(err)?;
        raw(
            rom,
            files,
            &format!("maps/{level:02}.bin"),
            t.source_rom_offset,
            t.source_bytes,
        )?;
    }
    raw(rom, files, "metatiles.bin", 0x4ade8, 360 * 32)?;
    raw(rom, files, "classes.bin", 0x5818, 360)?;
    let stage = 0xc7c58;
    let mut r = GenesisRam::zeroed_test_fixture();
    let list = rom.long(stage).map_err(err)?;
    let uploads = original_tile_list_plan(rom, &mut r, list, 0, Some(8)).map_err(err)?;
    let mut data = Vec::new();
    for u in uploads {
        if usize::from(u.destination) != data.len()
            || u.decoded_bytes.is_some_and(|n| n != u.bytes.len())
        {
            return Err("invalid terrain tile list length or placement".into());
        }
        data.extend_from_slice(&u.bytes);
    }
    if data.len() != 922 * 32 {
        return Err("terrain tile count changed".into());
    }
    add(
        files,
        "terrain.4bpp",
        data,
        format!("decoded eight stage-four tile list records at {list:06X}"),
    )?;
    raw(
        rom,
        files,
        "palette.bin",
        rom.long(stage + 8).map_err(err)? as usize,
        128,
    )
}
/// Obtain the common for the battlefield.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn common(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut index = Vec::new();
    let mut r = GenesisRam::zeroed_test_fixture();
    for i in 0..36 {
        let at = 0xa488 + i * 8;
        let control = rom.long(at).map_err(err)?;
        let source = rom.long(at + 4).map_err(err)?;
        let len = usize::from(control as u16) * 2;
        let destination = (control >> 16) as u16;
        chunk_index(&mut index, destination, len)?;
        let name = format!("common/{i:02}.4bpp");
        if source >> 31 != 0 {
            raw(rom, files, &name, (source & 0xffffff) as usize, len)?;
        } else {
            let u = original_compressed_upload_plan(rom, &mut r, source, destination, len as u16)
                .map_err(err)?;
            if u.decoded_bytes != Some(len) {
                return Err(format!("common chunk {i}: incomplete decode"));
            }
            add(
                files,
                &name,
                u.bytes.to_vec(),
                format!("decoded common tile source {source:06X}"),
            )?;
        }
    }
    if rom.long(0xa488 + 36 * 8).map_err(err)? != 0 {
        return Err("common tile list terminator changed".into());
    }
    add(
        files,
        "common/index.bin",
        index,
        "36 common tile chunks, logical start and count",
    )
}
/// Obtain the periodic for the battlefield.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn periodic(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut index = Vec::new();
    for phase in 0..3 {
        let source = rom.long(0xb01c + phase * 4).map_err(err)?;
        let mut entries = vec![(source, 0xdf200060)];
        let table = rom.long(0xafbe + phase * 4).map_err(err)? as usize;
        for i in 0..3 {
            entries.push((
                rom.long(table + i * 8).map_err(err)?,
                rom.long(table + i * 8 + 4).map_err(err)?,
            ));
        }
        for (i, (source, ctl)) in entries.into_iter().enumerate() {
            let len = usize::from(ctl as u16) * 2;
            chunk_index(&mut index, (ctl >> 16) as u16, len)?;
            raw(
                rom,
                files,
                &format!("periodic/{:02}.4bpp", phase * 4 + i),
                (source & 0xffffff) as usize,
                len,
            )?;
        }
    }
    add(
        files,
        "periodic/index.bin",
        index,
        "three phases of four alternate tile chunks",
    )
}
/// Obtain the extract for the battlefield.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    terrain(rom, files)?;
    common(rom, files)?;
    periodic(rom, files)?;
    // Both gameplay display callbacks publish one complete four-tile
    // building marker image from this eight-frame source bank.
    raw(
        rom,
        files,
        "building-marker-frames.4bpp",
        0x690c,
        8 * 4 * 32,
    )?;
    sprites::extract(rom, files)?;
    animation::extract(rom, files)
}
