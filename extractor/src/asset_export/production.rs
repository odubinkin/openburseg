//! Offline translation of production metadata and visual resources.
use super::*;
use crate::emc_loader::boot::dispatch::scenario::briefing::raster::second::decompress::apply_original_c32_from_rom;
use crate::field_unit_pool::creation::original_field_metadata;
use crate::mission_dispatch::finalize::runtime::control::modal::cards::original_panel_icons;
use crate::mission_dispatch::finalize::runtime::control::modal::cards::original_panel_label_icons;
use crate::mission_dispatch::finalize::runtime::control::modal::cards::CardFamily;
use crate::mission_dispatch::finalize::runtime::control::modal::cards::PanelIcon;
use crate::mission_dispatch::finalize::runtime::control::modal::product_view::original_product_assets;
use crate::ram::GenesisRam;
use openburseg::catalog::BUILDING_COUNT;
use openburseg::catalog::FIELD_COUNT;
use std::fmt::Write;

/// Obtain the type metadata for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `building` The structure to inspect or update.
/// - `id` The identifier of the object to find or update.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn type_metadata(rom: &Cartridge, building: bool, id: u16) -> Result<usize> {
    if building {
        crate::family9::dynamic::metadata(rom, id).map_err(err)
    } else {
        original_field_metadata(rom, id).map_err(err)
    }
}

/// Obtain the name for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `p` An index or count supplied to the name operation.
///
/// Returns the resulting text, or an error if the operation cannot complete.
fn name(rom: &Cartridge, p: usize) -> Result<String> {
    let p = rom.long(p + 2).map_err(err)? as usize;
    let bytes = rom.slice(p, 256).map_err(err)?;
    let len = bytes
        .iter()
        .position(|&b| b == 0)
        .ok_or("unterminated type name")?;
    String::from_utf8(bytes[..len].to_vec()).map_err(err)
}

/// Obtain the catalog for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `building` The structure to inspect or update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn catalog(rom: &Cartridge, files: &mut Files, building: bool) -> Result<()> {
    let count = if building {
        BUILDING_COUNT
    } else {
        FIELD_COUNT
    };
    let (kind, header) = if building {
        ("building", "DUNE2-BUILDING-TYPES 1")
    } else {
        ("field", "DUNE2-FIELD-TYPES 1")
    };
    let mut data = format!("{header}\n");
    for id in 0..count as u16 {
        let p = type_metadata(rom, building, id)?;
        let w = |offset| rom.word(p + offset).map_err(err);
        let b = |offset| rom.byte(p + offset).map_err(err);
        write!(
            data,
            "{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            w(12)?,
            w(16)?,
            w(22)?,
            w(24)?,
            w(26)? as i16,
            rom.long(p + 28).map_err(err)?,
            b(33)? as i8,
            b(50)?
        )
        .map_err(err)?;
        if building {
            write!(data, "\t{}\t{}", w(58)? as i16, w(60)?).map_err(err)?;
            for i in 0..10 {
                write!(data, "\t{}", w(76 + i * 2)?).map_err(err)?;
            }
        } else {
            for offset in [56, 62, 68, 80, 82, 84, 86, 88, 90] {
                write!(data, "\t{}", w(offset)?).map_err(err)?;
            }
        }
        writeln!(data, "\t{}", name(rom, p)?).map_err(err)?;
    }
    files.add(
        format!("gameplay/{kind}.tsv"),
        data.into_bytes(),
        format!(
            "source type records {:06X}..{:06X}, {count} entries, typed field extraction",
            type_metadata(rom, building, 0)?,
            type_metadata(rom, building, count as u16 - 1)? + if building { 102 } else { 92 }
        ),
    )
}

/// Index the row.
///
/// - `index` The zero-based index into the relevant sequence.
/// - `key` The key or lookup key to resolve.
/// - `ids` The IDs used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn index_row(index: &mut String, key: &str, ids: &[Option<usize>]) -> Result<()> {
    write!(index, "{key}").map_err(err)?;
    for id in ids {
        match id {
            Some(id) => write!(index, " {id}").map_err(err)?,
            None => index.push_str(" -"),
        }
    }
    index.push('\n');
    Ok(())
}

/// Obtain the card pointer for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `family` The family used by this operation.
/// - `selector` The selector used by this operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn card_pointer(rom: &Cartridge, family: CardFamily, selector: u16) -> Result<usize> {
    let table = rom
        .long(0x82fa + 4 * usize::from(family == CardFamily::Building))
        .map_err(err)? as usize;
    Ok(rom.long(table + usize::from(selector) * 4).map_err(err)? as usize)
}
/// Obtain the cards for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `index` The zero-based index into the relevant sequence.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn cards(rom: &Cartridge, files: &mut Files, index: &mut String) -> Result<()> {
    let mut resources = BTreeMap::new();
    for (family, count, key) in [
        (CardFamily::Field, 33, "field-cards"),
        (CardFamily::Building, 19, "building-cards"),
    ] {
        let mut ids = Vec::new();
        for selector in 0..count {
            let p = card_pointer(rom, family, selector)?;
            if p == 0 || p == 0x95cd0 {
                ids.push(None);
                continue;
            }
            if let Some(&id) = resources.get(&p) {
                ids.push(Some(id));
                continue;
            }
            let mut ram = GenesisRam::zeroed_test_fixture();
            let declared = rom.word(p + 200).map_err(err)?;
            let decoded =
                apply_original_c32_from_rom(rom, &mut ram, p + 202, 0xff0000, 4096, declared, 0)
                    .map_err(err)?;
            let actual = u16::try_from(decoded.destination_bytes_written).map_err(err)?;
            let mut data = b"D2CARD1\n".to_vec();
            data.extend_from_slice(&declared.to_be_bytes());
            data.extend_from_slice(&actual.to_be_bytes());
            data.extend_from_slice(rom.slice(p, 32).map_err(err)?);
            for i in 0..84 {
                let word = rom.word(p + 32 + i * 2).map_err(err)?;
                if word & 0xe000 != 0x2000 {
                    return Err("unexpected source card tile attributes".into());
                }
                data.extend_from_slice(&(word & 0x1fff).to_be_bytes());
            }
            data.extend_from_slice(ram.slice(0xff0000, usize::from(actual)).map_err(err)?);
            openburseg::catalog::panel::CardArt::decode(&data).map_err(err)?;
            let id = resources.len();
            resources.insert(p, id);
            files.add(
                format!("ui/panels/cards/{id:02}.bin"),
                data,
                format!(
                    "card {p:06X}..{:06X}, declared {declared}, decoded {actual}",
                    decoded.source_rom_end_exclusive
                ),
            )?;
            ids.push(Some(id));
        }
        index_row(index, key, &ids)?;
    }
    Ok(())
}

/// Obtain the icon ID for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `resources` The resources to update.
/// - `icon` The icon used by this operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
fn icon_id(
    rom: &Cartridge,
    files: &mut Files,
    resources: &mut BTreeMap<(u32, usize), usize>,
    icon: PanelIcon,
) -> Result<usize> {
    let len = usize::from(icon.words) * 2;
    let key = (icon.tile_source, len);
    if let Some(&id) = resources.get(&key) {
        return Ok(id);
    }
    let id = resources.len();
    resources.insert(key, id);
    files.add(
        format!("ui/panels/icons/{id:02}.4bpp"),
        rom.slice(key.0 as usize, len).map_err(err)?.to_vec(),
        format!("icon {:06X}..{:06X}", key.0, key.0 as usize + len),
    )?;
    Ok(id)
}

/// Obtain the icons for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `index` The zero-based index into the relevant sequence.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn icons(rom: &Cartridge, files: &mut Files, index: &mut String) -> Result<()> {
    let mut resources = BTreeMap::new();
    for (mode, starport, first, last, key) in [
        (0, false, -5, 27, "field-icons"),
        (1, false, -5, 19, "building-icons"),
        (0, true, 0, 32, "starport-icons"),
    ] {
        let mut ram = GenesisRam::zeroed_test_fixture();
        ram.write(0xffc614, &[mode]).map_err(err)?;
        let mut ids = Vec::new();
        for selector in first..=last {
            let (grid, blank) = if starport {
                (0xffbfcc, 255)
            } else {
                (0xffbf8e, 128)
            };
            ram.write(grid, &[selector as u8, blank]).map_err(err)?;
            let base = if starport {
                0x70c9c
            } else {
                rom.long(0x826a + 4 * usize::from(mode)).map_err(err)? as usize
            };
            let pointer = rom
                .long((base as i32 + 4 * selector) as usize)
                .map_err(err)?;
            let result = original_panel_icons(rom, &ram, starport);
            if pointer == 0 {
                if result.is_ok() {
                    return Err("null icon accepted by reference".into());
                }
                ids.push(None);
            } else {
                let list = result.map_err(err)?;
                if list.len() != 1 || list[0].tile_source != pointer {
                    return Err("icon selector mismatch".into());
                }
                ids.push(Some(icon_id(rom, files, &mut resources, list[0])?));
            }
        }
        index_row(index, key, &ids)?;
    }
    for (mode, key) in [(0, "field-labels"), (1, "building-labels")] {
        let mut ram = GenesisRam::zeroed_test_fixture();
        ram.write(0xffc614, &[mode]).map_err(err)?;
        let ids = original_panel_label_icons(rom, &ram)
            .map_err(err)?
            .into_iter()
            .map(|icon| icon_id(rom, files, &mut resources, icon).map(Some))
            .collect::<Result<Vec<_>>>()?;
        index_row(index, key, &ids)?;
    }
    Ok(())
}

/// Obtain the background for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
/// - `starport` Whether starport applies to this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn background(rom: &Cartridge, files: &mut Files, starport: bool) -> Result<()> {
    let mut ram = GenesisRam::zeroed_test_fixture();
    let uploads = original_product_assets(rom, &mut ram, starport).map_err(err)?;
    if uploads.len() != 6 {
        return Err("unexpected production background upload count".into());
    }
    let folder = if starport { "starport" } else { "product" };
    let base = format!("ui/panels/{folder}");
    let mut tiles = Vec::new();
    let mut sources = Vec::new();
    for upload in &uploads[..4] {
        if usize::from(upload.destination) != tiles.len() {
            return Err("noncontiguous background tiles".into());
        }
        tiles.extend_from_slice(&upload.bytes);
        sources.push(format!("{:06X}", upload.source));
    }
    files.add(
        format!("{base}/tiles.4bpp"),
        tiles,
        format!("four decoded tile chunks {}", sources.join(",")),
    )?;
    for (name, upload) in [("window.bin", &uploads[4]), ("font.4bpp", &uploads[5])] {
        files.add(
            format!("{base}/{name}"),
            upload.bytes.to_vec(),
            format!("source {:06X}", upload.source),
        )?;
    }
    let overlay = if starport { 0xa6c50 } else { 0xa69d0 };
    let mut palette = rom.slice(0xa6c90, 128).map_err(err)?.to_vec();
    palette[64..96].copy_from_slice(rom.slice(overlay, 32).map_err(err)?);
    files.add(
        format!("{base}/palette.bin"),
        palette,
        format!("base A6C90, overlay {overlay:06X}"),
    )
}

/// Obtain the extract for the production.
///
/// - `rom` The cartridge image from which to read.
/// - `files` The files to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn extract(rom: &Cartridge, files: &mut Files) -> Result<()> {
    catalog(rom, files, false)?;
    catalog(rom, files, true)?;
    let mut index = String::from("DUNE2-PANELS 1\n");
    cards(rom, files, &mut index)?;
    icons(rom, files, &mut index)?;
    background(rom, files, false)?;
    background(rom, files, true)?;
    files.add(
        "ui/panels/index.txt",
        index.into_bytes(),
        "source card and icon tables, local resource IDs",
    )
}
