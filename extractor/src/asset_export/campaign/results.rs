//! Statistics, rank/password data and victory/defeat screen resources.
use super::*;

/// Obtain the statistics for the results.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn statistics(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut r = GenesisRam::zeroed_test_fixture();
    let mut lengths = Vec::new();
    for id in 0..7 {
        let p = ptr(rom, 0xa2e78 + id * 4)?;
        let d =
            apply_original_c32_from_rom(rom, &mut r, p, 0xff0000, 4096, 4096, 0).map_err(err)?;
        let expected = if id == 6 { 512 } else { 4096 };
        if d.destination_bytes_written != expected {
            return Err("statistics tile chunk length".into());
        }
        add(files,&format!("statistics/tiles-{id}.4bpp"),r.slice(0xff0000,4096).map_err(err)?.to_vec(),
            format!("decoded {p:06X}, actual {expected}; source declared 4096 and retained scratch tail"))?;
        lengths.extend(4096u16.to_be_bytes());
        lengths.extend((expected as u16).to_be_bytes());
    }
    add(
        files,
        "statistics/tile-lengths.bin",
        lengths,
        "seven declared/decoded tile-chunk lengths",
    )?;
    for stage_mod in 0..3 {
        decode(
            rom,
            files,
            &format!("statistics/background-{stage_mod}.bin"),
            ptr(rom, 0x26c58 + stage_mod * 4)?,
            3584,
            4096,
        )?;
    }
    raw(rom, files, "statistics/palette.bin", 0xa5d06, 128)?;
    decode(rom, files, "statistics/window.bin", 0xa5d86, 3584, 4096)?;
    decode(
        rom,
        files,
        "statistics/password-window.bin",
        0xa5e5c,
        3584,
        4096,
    )?;
    raw(rom, files, "statistics/house-labels.bin", 0xa6974, 27)?;
    let mut ranks = String::from("exclusive_limit\tlabel\n");
    for i in 0..8 {
        let max = word(rom, 0xa68ca + i * 2)?;
        let s = std::str::from_utf8(rom.slice(0xa68da + i * 17, 17).map_err(err)?).map_err(err)?;
        if original_rank(rom, max - 1, false, 1).map_err(err)? != s.trim() {
            return Err("statistics rank mismatch".into());
        }
        writeln!(ranks, "{max}\t{s}").map_err(err)?;
    }
    let s = std::str::from_utf8(rom.slice(0xa6962, 17).map_err(err)?).map_err(err)?;
    if original_rank(rom, 0, true, 9).map_err(err)? != s.trim() {
        return Err("final rank mismatch".into());
    }
    writeln!(ranks, "campaign-victory\t{s}").map_err(err)?;
    add(
        files,
        "statistics/ranks.tsv",
        ranks.into_bytes(),
        "eight score thresholds and ninth campaign victory label",
    )?;
    let mut codes = String::from("code\teffect\thouse\tstage\n");
    for i in 0..29 {
        let p = 0x8811c + i * 8;
        let s = ptr(rom, p)?;
        let kind = word(rom, p + 4)?;
        let stage = word(rom, p + 6)?;
        let text = rom.slice(s, 10).map_err(err)?;
        if rom.byte(s + 10).map_err(err)? != 0 || !text.iter().all(u8::is_ascii_uppercase) {
            return Err("password text".into());
        }
        let text = std::str::from_utf8(text).map_err(err)?;
        if kind <= 2 {
            if original_next_password(rom, kind, stage - 1)
                .map_err(err)?
                .as_slice()
                != text.as_bytes()
            {
                return Err("campaign password mismatch".into());
            }
            writeln!(codes, "{text}\tcampaign\t{kind}\t{stage}").map_err(err)?;
        } else {
            let effect = match kind {
                3 => "finale",
                6 => "reveal",
                7 => "credits",
                9 => "debug",
                10 => "version",
                _ => return Err("unknown password effect".into()),
            };
            writeln!(codes, "{text}\t{effect}\t-\t-").map_err(err)?;
        }
    }
    if ptr(rom, 0x88204)? != 0 {
        return Err("password table terminator".into());
    }
    add(
        files,
        "statistics/passwords.tsv",
        codes.into_bytes(),
        "29 stock mission/cheat password records, code pointers resolved",
    )
}
/// Obtain the banners for the results.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn banners(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for (id, name, table, first_map) in [(0, "defeat", 0xc4ff2, 9), (1, "victory", 0xc5daa, 11)] {
        let p = 0x9d80 + id * 12;
        raw(
            rom,
            files,
            &format!("result/{name}/banner.4bpp"),
            ptr(rom, p)?,
            896,
        )?;
        let frame = ptr(rom, p + 4)?;
        let pieces = usize::from(word(rom, frame)?) + 1;
        if pieces > 3 {
            return Err("banner frame piece count".into());
        }
        raw(
            rom,
            files,
            &format!("result/{name}/banner.frame"),
            frame,
            2 + pieces * 12,
        )?;
        let colors = ptr(rom, p + 8)?;
        let mut palette = Vec::with_capacity(64);
        // Store the uploaded line and the independently retained fade line.
        // Only their RGB components participate in the visible result.
        for line in [colors, colors + 96] {
            for i in 0..16 {
                palette.extend_from_slice(&(word(rom, line + 2 * i)? & 0x0eee).to_be_bytes());
            }
        }
        add(
            files,
            &format!("result/{name}/palette.bin"),
            palette,
            "banner sprite and black-transition color lines",
        )?;
        // Selector zero is the already-exported common screen map.
        // Other selectors are independent complete 4096-byte decodes.
        let source = ptr(rom, table)?;
        let mut r = GenesisRam::zeroed_test_fixture();
        let d = apply_original_c32_from_rom(rom, &mut r, source, 0xff0000, 4096, 3584, 0)
            .map_err(err)?;
        let path = format!("ui/screens/maps/{first_map:02}.bin");
        if d.destination_bytes_written != 4096
            || files
                .entries
                .get(&path)
                .is_none_or(|v| v.as_slice() != r.slice(0xff0000, 4096).unwrap())
        {
            return Err("banner map zero alias mismatch".into());
        }
        for i in 1..4 {
            decode(
                rom,
                files,
                &format!("result/{name}/map-{i}.bin"),
                ptr(rom, table + i * 4)?,
                4096,
                4096,
            )?;
        }
        add(
            files,
            &format!("result/{name}/map-index.txt"),
            format!(
                "0 screen-map {first_map:02}\n1 local 1\n2 local 2\n3 local 3\nupload-words 1792\n"
            )
            .into_bytes(),
            "four banner background selectors and declared upload length",
        )?;
    }
    Ok(())
}
/// Obtain the extract for the results.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    statistics(rom, files)?;
    banners(rom, files)?;
    for id in 0..4 {
        let p = ptr(rom, 0xb5b8 + id * 4)?;
        if word(rom, p)? != 6 {
            return Err("ending flag shape count".into());
        }
        raw(rom, files, &format!("result/flag/{id}.frame"), p, 86)?;
    }
    raw(rom, files, "result/flag/velocity.bin", 0xb5c8, 16)?;
    raw(rom, files, "result/flag/position.bin", 0xb5d8, 16)?;
    raw(rom, files, "result/flag/palette-flags.bin", 0xb5e8, 12)
}
