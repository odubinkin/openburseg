//! Offline, pointer-free export of type, terrain, construction and order data.
//! Unclassified scalar fields keep their exact record-relative word numbers.
use super::*;
use std::collections::BTreeSet;
use std::fmt::Write;

/// Obtain the raw for the gameplay.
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
        format!("gameplay/{name}"),
        rom.slice(start, len).map_err(err)?.to_vec(),
        format!("source data {start:06X}..{:06X}", start + len),
    )
}
/// Obtain the word for the gameplay.
///
/// - `rom` The cartridge image from which to read.
/// - `p` An index or count supplied to the word operation.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
fn word(rom: &Cartridge, p: usize) -> Result<u16> {
    rom.word(p).map_err(err)
}
/// Obtain the pointer for the gameplay.
///
/// - `rom` The cartridge image from which to read.
/// - `p` An index or count supplied to the pointer operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn ptr(rom: &Cartridge, p: usize) -> Result<usize> {
    Ok(rom.long(p).map_err(err)? as usize)
}
/// Obtain the table for the gameplay.
///
/// - `files` The files to update.
/// - `name` The resource or item name to look up.
/// - `text` The text used by this operation.
/// - `provenance` The provenance used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn table(files: &mut Files, name: &str, text: String, provenance: &str) -> Result<()> {
    files.add(
        format!("gameplay/{name}.tsv"),
        text.into_bytes(),
        provenance,
    )
}
/// Obtain the label for the gameplay.
///
/// - `rom` The cartridge image from which to read.
/// - `source` The source record or origin of the operation.
///
/// Returns the resulting text, or an error if the operation cannot complete.
fn label(rom: &Cartridge, source: usize) -> Result<String> {
    if source == 0 {
        return Ok(String::new());
    }
    let data = rom.slice(source, 256).map_err(err)?;
    let end = data
        .iter()
        .position(|b| *b == 0)
        .ok_or("unterminated metadata label")?;
    if !data[..end].iter().all(|b| (32..127).contains(b)) {
        return Err("invalid metadata label".into());
    }
    String::from_utf8(data[..end].to_vec()).map_err(err)
}
/// Obtain the metadata for the gameplay.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn metadata(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut states = BTreeSet::new();
    for id in 0..19 {
        let p = crate::family9::dynamic::metadata(rom, id).map_err(err)?;
        for offset in [64, 68, 72] {
            let v = ptr(rom, p + offset)?;
            if v != 0 {
                states.insert(v);
            }
        }
    }
    let mut states: Vec<_> = states.into_iter().collect();
    if states.len() != 27
        || states.first() != Some(&0x6ae32)
        || states.last().is_none_or(|p| *p >= 0x6afa6)
    {
        return Err("building state stream domain changed".into());
    }
    // The region immediately follows the tile-animation table. Retain its
    // short leading data separately, without fabricating a type reference.
    raw(rom, files, "building-states/prefix.bin", 0x6ae28, 10)?;
    states.push(0x6afa6);
    for (id, pair) in states.windows(2).enumerate() {
        if !pair[0].is_multiple_of(2) || (pair[1] - pair[0]) > 256 {
            return Err("invalid building state stream".into());
        }
        raw(
            rom,
            files,
            &format!("building-states/{id:02}.bin"),
            pair[0],
            pair[1] - pair[0],
        )?;
    }
    for (kind, count, size) in [("building", 19, 102), ("field", 27, 92)] {
        let building = kind == "building";
        // Preserve every scalar in the two record families, including
        // packed fields. The original string and animation pointers are
        // replaced with the referenced strings and local stream IDs.
        let offsets: Vec<_> = (0..size)
            .step_by(2)
            .filter(|o| !matches!(o, 2 | 4 | 8 | 10) && (!building || !(64..76).contains(o)))
            .collect();
        let mut data = String::from("id\tname\tlegacy_art_name");
        for offset in &offsets {
            write!(data, "\tword_{offset:02}").map_err(err)?;
        }
        if building {
            data.push_str("\tstate_0\tstate_1\tstate_2");
        }
        data.push('\n');
        for id in 0..count {
            let p = if building {
                crate::family9::dynamic::metadata(rom, id).map_err(err)?
            } else {
                crate::field_unit_pool::creation::original_field_metadata(rom, id).map_err(err)?
            };
            write!(
                data,
                "{id}\t{}\t{}",
                label(rom, ptr(rom, p + 2)?)?,
                label(rom, ptr(rom, p + 8)?)?
            )
            .map_err(err)?;
            for offset in &offsets {
                write!(data, "\t{}", word(rom, p + offset)?).map_err(err)?;
            }
            if building {
                for offset in [64, 68, 72] {
                    let address = ptr(rom, p + offset)?;
                    if address == 0 {
                        data.push_str("\t-");
                    } else {
                        write!(data, "\t{}", states.binary_search(&address).map_err(err)?)
                            .map_err(err)?;
                    }
                }
            }
            data.push('\n');
        }
        table(
            files,
            &format!("{kind}-attributes"),
            data,
            "complete source scalar fields by local record offset; resolved labels and state IDs",
        )?;
    }
    let mut houses = String::from("id\tname\tword_00");
    for offset in (6..30).step_by(2) {
        write!(houses, "\tword_{offset:02}").map_err(err)?;
    }
    houses.push('\n');
    for id in 0..6 {
        let p = 0x6c750 + id * 30;
        write!(
            houses,
            "{id}\t{}\t{}",
            label(rom, ptr(rom, p + 2)?)?,
            word(rom, p)?
        )
        .map_err(err)?;
        for offset in (6..30).step_by(2) {
            write!(houses, "\t{}", word(rom, p + offset)?).map_err(err)?;
        }
        houses.push('\n');
    }
    table(
        files,
        "houses",
        houses,
        "six house records, name pointers resolved",
    )?;
    // Command 13 has no text. Slot 14 starts beyond the actual array,
    // at the next startup constant; do not export it as a made-up order.
    let mut orders = String::from("id\tmode\tword_02\tword_04\tword_06\tlabel\n");
    for id in 0..14 {
        let p = 0x6cef8 + id * 12;
        writeln!(
            orders,
            "{id}\t{}\t{}\t{}\t{}\t{}",
            word(rom, p)?,
            word(rom, p + 2)?,
            word(rom, p + 4)?,
            word(rom, p + 6)?,
            label(rom, ptr(rom, p + 8)?)?
        )
        .map_err(err)?;
    }
    table(
        files,
        "orders",
        orders,
        "fourteen bounded order records, final null name retained",
    )?;
    let mut names = String::from("id\tlabel\n");
    for id in 0..11 {
        writeln!(names, "{id}\t{}", label(rom, ptr(rom, 0x6ce4e + id * 4)?)?).map_err(err)?;
    }
    table(
        files,
        "class-labels",
        names,
        "eleven single-character source labels, pointers resolved",
    )
}
/// Obtain the terrain for the gameplay.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn terrain(rom: &Cartridge, files: &mut Files) -> Result<()> {
    let mut groups = String::from("group\tmetatiles\n");
    let base = ptr(rom, 0x4aa24)?;
    if base != 0x4aa28 {
        return Err("tile group pointer changed".into());
    }
    for id in 0..27 {
        let first = usize::from(word(rom, base + 2 * id)?);
        let end = if id == 26 {
            480
        } else {
            usize::from(word(rom, base + 2 * (id + 1))?)
        };
        if first < 27 || first >= end || end > 480 {
            return Err("tile group bounds".into());
        }
        write!(groups, "{id}\t").map_err(err)?;
        for i in first..end {
            let tile = word(rom, base + i * 2)?;
            if tile >= 360 {
                return Err("tile group references missing metatile".into());
            }
            write!(groups, "{}{tile}", if i == first { "" } else { "," }).map_err(err)?;
        }
        groups.push('\n');
    }
    table(
        files,
        "terrain-groups",
        groups,
        "27 tile groups, original header offsets resolved to ordered metatile IDs",
    )?;
    let mut rules = String::from("class\tword_00\tword_02");
    for id in 0..6 {
        write!(rules, "\tspeed_{id}").map_err(err)?;
    }
    for offset in (10..28).step_by(2) {
        write!(rules, "\tword_{offset:02}").map_err(err)?;
    }
    rules.push('\n');
    for id in 0..15 {
        let p = 0x6ccaa + id * 28;
        write!(rules, "{id}\t{}\t{}", word(rom, p)?, word(rom, p + 2)?).map_err(err)?;
        for b in rom.slice(p + 4, 6).map_err(err)? {
            write!(rules, "\t{b}").map_err(err)?;
        }
        for offset in (10..28).step_by(2) {
            write!(rules, "\t{}", word(rom, p + offset)?).map_err(err)?;
        }
        rules.push('\n');
    }
    table(
        files,
        "terrain-rules",
        rules,
        "15 terrain class records; six movement-class speed bytes and exact remaining scalar words",
    )?;
    let mut relation = String::from("selected\towner\tother\trelated\n");
    for selected in 0..6 {
        for owner in 0..6 {
            for other in 0..6 {
                let related = crate::linked_nodes::original_relation(rom, owner, other, selected)
                    .map_err(err)?;
                writeln!(
                    relation,
                    "{selected}\t{owner}\t{other}\t{}",
                    u8::from(related)
                )
                .map_err(err)?;
            }
        }
    }
    table(
        files,
        "house-relations",
        relation,
        "complete stock six-house relation function, evaluated offline",
    )
}
/// Obtain the geometry for the gameplay.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn geometry(rom: &Cartridge, files: &mut Files) -> Result<()> {
    for (name, start, len) in [
        ("construction/exit-offsets.bin", 0x6b834, 7 * 32),
        ("construction/marker-offsets.bin", 0x6b9fc, 14),
        ("construction/building-tiles.bin", 0x6bbf2, 14),
        ("construction/animation-tiles.bin", 0x6ba0c, 96),
        ("construction/wall-neighbors.bin", 0x6ba6c, 8),
        ("construction/wall-mask-table.bin", 0x6ba74, 256),
        ("construction/wall-mask-remap.bin", 0x6bb74, 74),
        ("construction/placement-weights.bin", 0x6bbbe, 4),
        ("construction/placement-neighbors.bin", 0x6bbc2, 48),
        ("movement/footprint-offsets.bin", 0x6c806, 33 * 32),
        ("movement/footprint-centers.bin", 0x6cc26, 33 * 4),
        ("movement/map-rectangles.bin", 0x6ce7a, 16),
        ("movement/sine.i8", 0x6cfa4, 256),
        ("movement/cosine.i8", 0x6d0a4, 256),
        ("movement/route-turns.i8", 0x6c748, 8),
        ("movement/direction-cells.bin", 0x12a9c, 16),
        ("movement/adjacent-x.bin", 0x714c6, 16),
        ("movement/adjacent-y.bin", 0x714d6, 16),
        ("movement/spice-search.bin", 0x714f2, 96),
        ("movement/spice-neighbors.bin", 0x71562, 8),
        ("movement/reveal-neighbors.bin", 0x7156a, 10),
        ("movement/packed-angle.bin", 0x115a2, 32),
        ("movement/angle-thresholds.bin", 0x198b8, 128),
        ("movement/angle-quadrants.bin", 0x19938, 8),
        ("movement/angle-mirror.bin", 0x199d4, 4),
        ("movement/spice-selection-offsets.bin", 0xc7ebc, 32),
        ("movement/selection-overlay.bin", 0x45cc, 16),
        ("movement/selection-neighbors.bin", 0xfee6c, 18),
        ("construction/yard-callback-offsets.bin", 0xfee20, 8),
        ("field-marker-types.bin", 0xb3b0, 27),
        ("field-list-types.bin", 0x2056e, 27),
        ("effects/scatter-offsets.bin", 0x47ba, 16),
        ("effects/fremen-types.bin", 0x95cd0, 8),
        ("effects/fremen-counts.bin", 0x95cd8, 16),
    ] {
        raw(rom, files, name, start, len)?;
    }
    let mut markers = String::from("house\ttile0\ttile1\ttile2\ttile3\n");
    for house in 0..6u16 {
        let [first, second] =
            crate::family9::dynamic::animation::original_building_marker_words(rom, house)
                .map_err(err)?;
        writeln!(
            markers,
            "{house}\t{}\t{}\t{}\t{}",
            first >> 16,
            first as u16,
            second >> 16,
            second as u16
        )
        .map_err(err)?;
    }
    table(files, "construction/marker-tile-words", markers,
        "six source house selectors; resolved B4F8 tile OR values including selector 5 overlapping next code entry; no executable data")?;
    let mut waves = String::from("shape\twave\tordinal\toffset\n");
    for shape in 0..7u16 {
        let pair = crate::family9::dynamic::animation::original_demolition_wave_offsets(rom, shape)
            .map_err(err)?;
        for (wave, offsets) in pair.into_iter().enumerate() {
            for (ordinal, offset) in offsets.into_iter().enumerate() {
                writeln!(waves, "{shape}\t{wave}\t{ordinal}\t{}", offset as i16).map_err(err)?;
            }
        }
    }
    table(files, "construction/demolition-wave-offsets", waves,
        "seven shapes; two consecutive source 06B738 footprint cursor waves including padding and overlapping row words")?;
    let mut gates = String::from("class\tselector\tsource_word\tallowed\n");
    for class in 0..15 {
        let (selector, value) =
            crate::family9::dynamic::terrain::original_terrain_impact_gate(rom, class)
                .map_err(err)?;
        writeln!(
            gates,
            "{class}\t{selector}\t{value}\t{}",
            u8::from(value != 0xffff)
        )
        .map_err(err)?;
    }
    table(files, "effects/terrain-impact-gates", gates,
        "15 stock terrain classes, word at 06CCBE+28*class selects signed word at 0C7EDC; FFFF rejects")?;
    let mut spread = String::from("index\tdx\tdy\n");
    for (i, (dx, dy)) in
        crate::mission_dispatch::finalize::runtime::field::motion::original_missile_offsets(rom)
            .map_err(err)?
            .into_iter()
            .enumerate()
    {
        writeln!(spread, "{i}\t{dx}\t{dy}").map_err(err)?;
    }
    table(
        files,
        "effects/missile-impact-offsets",
        spread,
        "17 signed coordinate pairs, source data 0FEE28..0FEE6C",
    )
}
/// Obtain the extract for the gameplay.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    // Each team tag occupies the first byte of a two-byte slot.
    for (name, start, count) in [("team-actions", 0x13044, 5), ("team-movements", 0x13038, 6)] {
        let slots = rom.slice(start, count * 2).map_err(err)?;
        files.add(
            format!("gameplay/{name}.bin"),
            slots.iter().step_by(2).copied().collect(),
            format!("team tags at {start:06X}"),
        )?;
    }
    metadata(rom, files)?;
    terrain(rom, files)?;
    geometry(rom, files)
}
