//! Split audio banks into validated resources.
//! Only the extractor knows source addresses or driver instruction bytes.
use super::*;
use crate::emc_loader::boot::dispatch::scenario::sound::commands::ORIGINAL_SOUND_CLASSIFIER_TABLE_BASE;
use crate::emc_loader::boot::dispatch::scenario::sound::system_bus::original_sound_bank_plan;
use crate::emc_loader::boot::dispatch::scenario::sound::system_bus::SoundBank;
use crate::emc_loader::boot::dispatch::scenario::sound::system_bus::DRIVER_END;
use crate::emc_loader::boot::dispatch::scenario::sound::system_bus::DRIVER_SOURCE;
use openburseg::audio::Instrument;
use openburseg::audio::PcmSample;
use openburseg::audio::PitchEnvelope;
use openburseg::audio::Track;
use std::fmt::Write;

/// Obtain the little-endian word for the audio.
///
/// - `rom` The cartridge image from which to read.
/// - `p` An index or count supplied to the little-endian word operation.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
fn le_word(rom: &Cartridge, p: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        rom.slice(p, 2).map_err(err)?.try_into().unwrap(),
    ))
}
/// Obtain the little-endian 24 for the audio.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the little-endian 24.
fn le_24(bytes: &[u8]) -> usize {
    usize::from(bytes[0]) | (usize::from(bytes[1]) << 8) | (usize::from(bytes[2]) << 16)
}
/// Obtain the span for the audio.
///
/// - `start` The first position of the range.
/// - `end` The end of the range.
/// - `what` The what used by this operation.
///
/// Returns the span.
fn span(start: usize, end: usize, what: &str) -> String {
    format!("{what} {start:06X}..{end:06X}")
}
/// Obtain the data for the audio.
///
/// - `files` The files to update.
/// - `rom` The cartridge image from which to read.
/// - `path` The path to the file or directory.
/// - `start` The first position of the range.
/// - `end` The end of the range.
/// - `what` The what used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn data(
    files: &mut Files,
    rom: &Cartridge,
    path: String,
    start: usize,
    end: usize,
    what: &str,
) -> Result<()> {
    files.add(
        path,
        rom.slice(start, end - start).map_err(err)?.to_vec(),
        span(start, end, what),
    )
}
/// The source reads an unsigned word offset from base + 2*id and then
/// adds the same 24-bit base. First offset is the exact table length.
///
/// - `rom` The cartridge image from which to read.
/// - `base` The base used by this operation.
/// - `end` The end of the range.
/// - `count` The number of records or iterations to process.
///
/// Returns the resulting collection of `usize` records, or an error if the operation cannot complete.
fn offsets(rom: &Cartridge, base: usize, end: usize, count: usize) -> Result<Vec<usize>> {
    if usize::from(le_word(rom, base)?) != count * 2 {
        return Err("audio index size mismatch".into());
    }
    let mut result = Vec::with_capacity(count + 1);
    for i in 0..count {
        let p = base + usize::from(le_word(rom, base + 2 * i)?);
        if p < base + count * 2 || p >= end || result.last().is_some_and(|&last| last >= p) {
            return Err("audio index not strictly ordered or outside section".into());
        }
        result.push(p);
    }
    result.push(end);
    Ok(result)
}

/// Obtain the samples for the audio.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `base` The base used by this operation.
/// - `index` The zero-based index into the relevant sequence.
/// - `a` The first operand.
/// - `z` The z used by this operation.
/// - `count` The number of records or iterations to process.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn samples(
    rom: &Cartridge,
    files: &mut Files,
    base: &str,
    index: &mut String,
    a: usize,
    z: usize,
    count: usize,
) -> Result<()> {
    // Source Z80 132D..13D9: 12-byte descriptor, 24-bit relative
    // data offset, extra offset word, length word, optional repeat word.
    // Every stock sample is a one-shot with all extra words zero.
    let mut cursor = a + count * 12;
    writeln!(index, "samples {count}").map_err(err)?;
    for id in 0..count {
        let p = a + id * 12;
        let row = rom.slice(p, 12).map_err(err)?;
        if row == [0; 12] {
            if base != "audio/title" || id != 4 {
                return Err("unexpected absent PCM descriptor".into());
            }
            writeln!(index, "{id} 0 0").map_err(err)?;
            continue;
        }
        let start = a + le_24(&row[1..4]);
        let len = usize::from(le_word(rom, p + 6)?);
        let end = start + len;
        if start != cursor || end > z || row[4..6] != [0, 0] || row[8..12] != [0; 4] {
            return Err("PCM descriptor has non-stock offsets or repeat fields".into());
        }
        let bytes = rom.slice(start, len).map_err(err)?.to_vec();
        PcmSample::decode(row[0], bytes.clone()).map_err(err)?;
        files.add(
            format!("{base}/samples/{id:02}.u8"),
            bytes,
            format!(
                "{}; descriptor {p:06X}, flags {:02X}",
                span(start, end, "unsigned PCM"),
                row[0]
            ),
        )?;
        writeln!(index, "{id} {} {len}", row[0]).map_err(err)?;
        cursor = end;
    }
    if cursor != z {
        return Err("PCM payload does not consume entire bank section".into());
    }
    Ok(())
}
/// Obtain the sequences for the audio.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `base` The base used by this operation.
/// - `index` The zero-based index into the relevant sequence.
/// - `a` The first operand.
/// - `z` The z used by this operation.
/// - `count` The number of records or iterations to process.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn sequences(
    rom: &Cartridge,
    files: &mut Files,
    base: &str,
    index: &mut String,
    a: usize,
    z: usize,
    count: usize,
) -> Result<()> {
    // Z80 0BDF..0C42 reads the channel count followed by relative
    // track pointers. Stock headers are consecutive; all tracks follow
    // them in source order, with no cross-track jump commands.
    let offsets = offsets(rom, a, z, count)?;
    let mut starts = Vec::new();
    let mut header_end = a + count * 2;
    writeln!(index, "sequences {count}").map_err(err)?;
    for (id, &p) in offsets[..count].iter().enumerate() {
        if p != header_end {
            return Err("score header gap".into());
        }
        let n = usize::from(rom.byte(p).map_err(err)?);
        if n > 16 {
            return Err("score channel count".into());
        }
        header_end = p + 1 + 2 * n;
        writeln!(index, "{id} {n}").map_err(err)?;
        for track in 0..n {
            let start = a + usize::from(le_word(rom, p + 1 + 2 * track)?);
            starts.push((id, track, start));
        }
    }
    if starts.first().map(|s| s.2) != Some(header_end) {
        return Err("score header/track boundary".into());
    }
    for (i, &(id, track, start)) in starts.iter().enumerate() {
        let end = starts.get(i + 1).map_or(z, |s| s.2);
        if start >= end || end > z {
            return Err("score track order or range".into());
        }
        let bytes = rom.slice(start, end - start).map_err(err)?.to_vec();
        Track::decode(bytes.clone()).map_err(err)?;
        files.add(
            format!("{base}/tracks/{id:02}-{track:02}.seq"),
            bytes,
            span(start, end, "score track"),
        )?;
    }
    Ok(())
}

/// Obtain the records for the audio.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `base` The base used by this operation.
/// - `index` The zero-based index into the relevant sequence.
/// - `range` The range used by this operation.
/// - `count` The number of records or iterations to process.
/// - `instruments` Whether instruments applies to this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn records(
    rom: &Cartridge,
    files: &mut Files,
    base: &str,
    index: &mut String,
    range: std::ops::Range<usize>,
    count: usize,
    instruments: bool,
) -> Result<()> {
    let offsets = offsets(rom, range.start, range.end, count)?;
    let name = if instruments {
        "instruments"
    } else {
        "envelopes"
    };
    writeln!(index, "{name} {count}").map_err(err)?;
    for (id, pair) in offsets.windows(2).enumerate() {
        let bytes = rom.slice(pair[0], pair[1] - pair[0]).map_err(err)?;
        let path = if instruments {
            let entry = Instrument::decode(bytes).map_err(err)?;
            if entry.encode() != bytes {
                return Err("instrument round trip mismatch".into());
            }
            format!("{base}/{name}/{id:03}.bin")
        } else {
            let entry = PitchEnvelope::decode(bytes).map_err(err)?;
            if entry.encode() != bytes {
                return Err("envelope round trip mismatch".into());
            }
            format!("{base}/{name}/{id:02}.bin")
        };
        files.add(path, bytes.to_vec(), span(pair[0], pair[1], name))?;
    }
    Ok(())
}

/// Obtain the bank for the audio.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `bank` The resource or memory bank to use.
/// - `name` The resource or item name to look up.
/// - `counts` The counts used by this operation.
/// - `end` The end of the range.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn bank(
    rom: &Cartridge,
    files: &mut Files,
    bank: SoundBank,
    name: &str,
    counts: [usize; 4],
    end: usize,
) -> Result<()> {
    let plan = original_sound_bank_plan(rom, bank).map_err(err)?;
    let init = plan
        .initializations
        .last()
        .ok_or("missing real sound bank")?;
    let [instruments, envelopes, sequences, samples] = init.arguments.map(|v| v as usize);
    if !(samples < sequences
        && sequences < envelopes
        && envelopes < instruments
        && instruments < end)
    {
        return Err("audio bank pointer order".into());
    }
    let base = format!("audio/{name}");
    let mut index = String::from("DUNE2-AUDIO-BANK 1\n");
    self::samples(rom, files, &base, &mut index, samples, sequences, counts[0])?;
    self::sequences(
        rom, files, &base, &mut index, sequences, envelopes, counts[1],
    )?;
    records(
        rom,
        files,
        &base,
        &mut index,
        instruments..end,
        counts[2],
        true,
    )?;
    records(
        rom,
        files,
        &base,
        &mut index,
        envelopes..instruments,
        counts[3],
        false,
    )?;
    files.add(
        format!("{base}/index.txt"),
        index.into_bytes(),
        span(samples, end, "typed audio bank index"),
    )
}

/// Obtain the preview for the audio.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `path` The path to the file or directory.
/// - `base` The base used by this operation.
/// - `count` The number of records or iterations to process.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn preview(
    rom: &Cartridge,
    files: &mut Files,
    path: &str,
    base: usize,
    count: usize,
) -> Result<()> {
    let mut out = String::from("DUNE2-AUDIO-PREVIEWS 1\n");
    for i in 0..count {
        let p = base + 8 * i;
        let label = rom.long(p).map_err(err)? as usize;
        let id = rom.long(p + 4).map_err(err)?;
        if label == 0 || id > 83 || rom.byte(label + 15).map_err(err)? != 0 {
            return Err("invalid sound preview record".into());
        }
        let label = std::str::from_utf8(rom.slice(label, 15).map_err(err)?).map_err(err)?;
        writeln!(out, "{id}\t{label}").map_err(err)?;
    }
    if rom.long(base + 8 * count).map_err(err)? != 0 {
        return Err("sound preview sentinel".into());
    }
    files.add(
        path,
        out.into_bytes(),
        span(base, base + 8 * count, "preview ID and label table"),
    )
}

/// Obtain the extract for the audio.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    // Authenticate the exact driver used to derive the data contracts.
    // Do not include its code in any exported file.
    if sha256_hex(
        rom.slice(DRIVER_SOURCE, DRIVER_END - DRIVER_SOURCE)
            .map_err(err)?,
    ) != "21985e60c3e005183bbf42d598f7e000c8d1cce42ac7a5e6ba643ad326e66ced"
    {
        return Err("sound driver differs from the supported revision".into());
    }
    // Game sample descriptors begin immediately after title instruments.
    // Game instruments end at FECE4, the independently identified TEAM
    // callback table; the bytes from that table onward are NOT audio.
    if rom.long(0xfece4).map_err(err)? != 0x01108a {
        return Err("game instrument section boundary".into());
    }
    bank(
        rom,
        files,
        SoundBank::Title,
        "title",
        [6, 13, 46, 6],
        0xd0663,
    )?;
    bank(
        rom,
        files,
        SoundBank::Game,
        "game",
        [25, 84, 105, 10],
        0xfece4,
    )?;
    data(
        files,
        rom,
        "audio/music.bin".into(),
        0x6a8b8,
        0x6a954,
        "music selector pairs",
    )?;
    data(
        files,
        rom,
        "audio/voices.bin".into(),
        0x6a954,
        0x6a954 + 94,
        "voice selector bytes",
    )?;
    data(
        files,
        rom,
        "audio/delivery.bin".into(),
        ORIGINAL_SOUND_CLASSIFIER_TABLE_BASE,
        0x2ddae,
        "sound classifier bytes",
    )?;
    data(
        files,
        rom,
        "audio/events.i8".into(),
        0x6a876,
        0x6a876 + 65,
        "stock gameplay event to signed sound ID; negative entries are silent",
    )?;
    preview(rom, files, "audio/music-preview.tsv", 0x87f3c, 18)?;
    preview(rom, files, "audio/effect-preview.tsv", 0x87fd4, 40)?;
    // Z80 10AA..1152 selects 13 FM interpolation words or 64 PSG
    // period words; 14D9 selects one of eight FM carrier masks.
    let mut tuning = rom
        .slice(DRIVER_SOURCE + 0x116a, 154)
        .map_err(err)?
        .to_vec();
    tuning.extend_from_slice(rom.slice(DRIVER_SOURCE + 0x15c8, 8).map_err(err)?);
    files.add(
        "audio/tuning.bin",
        tuning,
        "driver data only: local FM 116A..1184, PSG 1184..1204, carrier masks 15C8..15D0",
    )
}
