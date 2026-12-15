//! Offline extraction of campaign texts, portraits, territories and results.
//! Original addresses remain in the extractor and provenance, not asset IDs.
use super::*;
use crate::emc_loader::boot::dispatch::scenario::briefing::raster::second::decompress::apply_original_briefing_rom_decompression;
use crate::emc_loader::boot::dispatch::scenario::briefing::raster::second::decompress::apply_original_c32_from_rom;
use crate::emc_loader::boot::dispatch::scenario::briefing::raster::second::resource_upload::apply_original_briefing_resource_decode;
use crate::mission_dispatch::finalize::runtime::campaign::briefing::text::original_wrap_text;
use crate::mission_dispatch::finalize::runtime::campaign::briefing::Territory;
use crate::mission_dispatch::finalize::runtime::campaign::briefing::TerritoryBackdrop;
use crate::mission_dispatch::finalize::runtime::campaign::statistics::original_next_password;
use crate::mission_dispatch::finalize::runtime::campaign::statistics::original_rank;
use crate::ram::GenesisRam;
use std::fmt::Write;
mod results;
mod territory;

/// Obtain the raw for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `start` The first position of the range.
/// - `len` The number of elements to read or process.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn raw(
    rom: &Cartridge,
    files: &mut Files,
    name: &str,
    start: usize,
    len: usize,
) -> Result<()> {
    files.add(
        format!("campaign/{name}"),
        rom.slice(start, len).map_err(err)?.to_vec(),
        format!("source data {start:06X}..{:06X}", start + len),
    )
}
/// Obtain the add for the campaign.
///
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `data` The data to process.
/// - `source` The source record or origin of the operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn add(
    files: &mut Files,
    name: &str,
    data: Vec<u8>,
    source: impl Into<String>,
) -> Result<()> {
    files.add(format!("campaign/{name}"), data, source)
}
/// Obtain the word for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `at` The at used by this operation.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
pub(super) fn word(rom: &Cartridge, at: usize) -> Result<u16> {
    rom.word(at).map_err(err)
}
/// Obtain the pointer for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `at` The at used by this operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
pub(super) fn ptr(rom: &Cartridge, at: usize) -> Result<usize> {
    Ok(rom.long(at).map_err(err)? as usize)
}
/// Decode the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `source` The source record or origin of the operation.
/// - `expected` The expected used by this operation.
/// - `limit` The maximum value or count to allow.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn decode(
    rom: &Cartridge,
    files: &mut Files,
    name: &str,
    source: usize,
    expected: usize,
    limit: usize,
) -> Result<()> {
    let mut ram = GenesisRam::zeroed_test_fixture();
    let d = apply_original_c32_from_rom(rom, &mut ram, source, 0xff0000, limit, limit as u16, 0)
        .map_err(err)?;
    if d.destination_bytes_written != expected {
        return Err(format!(
            "{name}: decoded {} bytes, expected {expected}",
            d.destination_bytes_written
        ));
    }
    add(
        files,
        name,
        ram.slice(0xff0000, expected).map_err(err)?.to_vec(),
        format!(
            "C32 decoded {source:06X}..{:06X}",
            d.source_rom_end_exclusive
        ),
    )
}
/// Obtain the source text for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `source` The source record or origin of the operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn source_text(rom: &Cartridge, files: &mut Files, name: &str, source: usize) -> Result<()> {
    original_wrap_text(rom, source as u32, 36).map_err(err)?;
    let data = rom.slice(source, 4096).map_err(err)?;
    let end = data
        .iter()
        .position(|b| *b == 0)
        .ok_or("unterminated campaign text")?;
    raw(rom, files, name, source, end)
}
/// Obtain the texts for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn texts(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for house in 0..3 {
        source_text(
            rom,
            files,
            &format!("text/{house}/introduction.txt"),
            ptr(rom, 0x87d74 + house * 4)?,
        )?;
        let table = ptr(rom, 0x87f30 + house * 4)?;
        for stage in 1..=9 {
            for (i, name) in ["briefing", "victory", "defeat", "details"]
                .iter()
                .enumerate()
            {
                source_text(
                    rom,
                    files,
                    &format!("text/{house}/{stage:02}-{name}.txt"),
                    ptr(rom, table + (stage - 1) * 16 + i * 4)?,
                )?;
            }
        }
    }
    Ok(())
}
/// Obtain the portraits for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn portraits(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for house in 0..3 {
        let mut ram = GenesisRam::zeroed_test_fixture();
        ram.write_word(0xffc274, house as u16).map_err(err)?;
        let resource = apply_original_briefing_resource_decode(rom, &mut ram, 0).map_err(err)?;
        let source = resource.resource_source_rom;
        for (i, (offset, len)) in [(0, 4032), (4032, 4032), (8064, 2304)]
            .into_iter()
            .enumerate()
        {
            add(
                files,
                &format!("mentat/{house}/base-{i}.4bpp"),
                ram.slice(0xff0000 + offset, len).map_err(err)?.to_vec(),
                format!(
                    "house {house} decoded base graphics {source:06X}, local bytes {offset}..{}",
                    offset as usize + len
                ),
            )?;
        }
        for (family, table, frame_bytes, limit) in [
            ("primary", 0x2593c, 576, 4000),
            ("speech", 0x25948, 1120, 10000),
        ] {
            let source = ptr(rom, table + house * 4)?;
            let mut r = GenesisRam::zeroed_test_fixture();
            let d =
                apply_original_c32_from_rom(rom, &mut r, source, 0xff0000, limit, limit as u16, 0)
                    .map_err(err)?;
            if d.destination_bytes_written != 5 * frame_bytes {
                return Err("unexpected portrait frame count".into());
            }
            for frame in 0..5 {
                add(
                    files,
                    &format!("mentat/{house}/{family}-{frame}.4bpp"),
                    r.slice(0xff0000 + (frame * frame_bytes) as u32, frame_bytes)
                        .map_err(err)?
                        .to_vec(),
                    format!("decoded {source:06X}, frame {frame}, {frame_bytes} bytes"),
                )?;
            }
        }
        // The source table holds a count plus pointer to 8-byte geometry
        // records. A zero count is explicit, never a null-pointer read.
        let mut index = Vec::new();
        for family in 0..3 {
            let p = 0x20236 + house * 18 + family * 6;
            let count = usize::from(word(rom, p)?);
            let source = ptr(rom, p + 2)?;
            if (count == 0) != (source == 0) || count > 5 {
                return Err("invalid portrait layout".into());
            }
            index.push(count as u8);
            if count != 0 {
                raw(
                    rom,
                    files,
                    &format!("mentat/{house}/layout-{family}.bin"),
                    source,
                    count * 8,
                )?;
            }
        }
        add(
            files,
            &format!("mentat/{house}/layout-index.bin"),
            index,
            "three source portrait geometry family counts",
        )?;
        raw(
            rom,
            files,
            &format!("mentat/{house}/palette.bin"),
            0xa2c36 + house * 128,
            128,
        )?;
    }
    // Forty-one source sprite geometry records, no CPU/RAM pointers.
    raw(rom, files, "mentat/layout.bin", 0x257e8, 328)?;
    raw(rom, files, "mentat/house-offsets.bin", 0x25954, 24)?;
    for (name, source, expected) in [
        ("choice-marker", 0xa27f4, 640),
        ("mission-buttons", 0xa2810, 1280),
        ("house-buttons", 0xa2a3c, 1280),
    ] {
        decode(
            rom,
            files,
            &format!("mentat/{name}.4bpp"),
            source,
            expected,
            expected,
        )?;
    }
    Ok(())
}
/// Obtain the selectors for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn selectors(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut data = String::from(
        "house\tstage\tregion\tscroll_x\tscroll_y\tindicator\tfocus_x\tfocus_y\towners\n",
    );
    for house in 0..3u16 {
        for stage in 1..=9u16 {
            let t = Territory::read(rom, house, stage).map_err(err)?;
            if t.map_offset % 288 != 0 || t.map_offset >= 1152 {
                return Err("invalid territory indicator index".into());
            }
            write!(
                data,
                "{house}\t{stage}\t{}\t{}\t{}\t{}\t{}\t{}\t",
                t.region,
                t.initial_scroll[0] as i16,
                t.initial_scroll[1] as i16,
                t.map_offset / 288,
                t.focus[0],
                t.focus[1]
            )
            .map_err(err)?;
            for (i, v) in t.ownership.iter().enumerate() {
                if i != 0 {
                    data.push(',');
                }
                write!(data, "{v}").map_err(err)?;
            }
            data.push('\n');
        }
    }
    add(
        files,
        "territory/campaign.tsv",
        data.into_bytes(),
        "27 source territory ownership and focus records, resolved house and stage IDs",
    )?;
    let mut r = GenesisRam::zeroed_test_fixture();
    let d = apply_original_briefing_rom_decompression(rom, &mut r, 0).map_err(err)?;
    if d.decoder.destination_bytes_written != 1152 {
        return Err("territory indicator count".into());
    }
    for i in 0..4 {
        add(
            files,
            &format!("territory/indicator-{i}.4bpp"),
            r.slice(0xff0000 + i * 288, 288).map_err(err)?.to_vec(),
            "source indicator decode, 9 tiles per selector",
        )?;
    }
    // The final victory uses presentation index 9. The scroll/indicator
    // fields are read exactly as in 25F98; no deployment focus is valid here.
    let mut ending = String::from(
        "house\tstage\traw_region\tscroll_x\tscroll_y\traw_indicator_offset\taligned_indicator_offset\towners\n",
    );
    for house in 0..3u16 {
        let t = TerritoryBackdrop::read(rom, house, 10).map_err(err)?;
        write!(
            ending,
            "{house}\t10\t{}\t{}\t{}\t{}\t{}\t",
            t.region,
            t.initial_scroll[0] as i16,
            t.initial_scroll[1] as i16,
            t.map_offset,
            t.indicator_offset()
        )
        .map_err(err)?;
        for (i, owner) in t.ownership.iter().enumerate() {
            if i != 0 {
                ending.push(',');
            }
            write!(ending, "{owner}").map_err(err)?;
        }
        ending.push('\n');
        add(
            files,
            &format!("territory/victory-final-{house}.4bpp"),
            r.slice(0xff0000 + t.indicator_offset() as u32, 288)
                .map_err(err)?
                .to_vec(),
            "final victory indicator, 25FD6 VRAM DMA aligned source",
        )?;
    }
    add(
        files,
        "territory/victory-final.tsv",
        ending.into_bytes(),
        "three source presentation-only victory rows; raw adjacent table words preserved",
    )?;
    raw(rom, files, "territory/palette-normal.bin", 0xa2d76, 128)?;
    raw(rom, files, "territory/palette-final.bin", 0xa2df6, 128)
}
/// Obtain the extract for the campaign.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    texts(rom, files)?;
    portraits(rom, files)?;
    selectors(rom, files)?;
    territory::extract(rom, files)?;
    results::extract(rom, files)
}
