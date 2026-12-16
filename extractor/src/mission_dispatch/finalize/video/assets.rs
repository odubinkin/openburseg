//! Bounded CD8/D20 CPU asset loading shared by logical and explicit
//! trace consumers. A logical upload retains source bytes; only the
//! trace path submits descriptors and acknowledges FE4 through its sink.
use super::*;
use std::sync::Arc;

/// Scratch used by assets.
const SCRATCH: u32 = 0xff0000;
/// Max bytes used by assets.
const MAX_BYTES: usize = 4096;
/// Max records used by assets.
const MAX_RECORDS: usize = 128;

/// The asset upload used by the assets module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetUpload {
    /// Original source pointer, including any high address alias bits.
    pub source: u32,
    /// The destination stored for this asset upload.
    pub destination: u16,
    /// The decoded bytes associated with this asset upload, when present.
    pub decoded_bytes: Option<usize>,
    /// The decoder end associated with this asset upload, when present.
    pub decoder_end: Option<usize>,
    /// Snapshot of exactly the declared transfer words (not the size
    /// of the decoded prefix). Unwritten scratch tail is retained.
    pub bytes: Arc<[u8]>,
}
impl AssetUpload {
    /// Obtain the DMA source for the asset upload.
    ///
    /// Returns the DMA source.
    fn dma_source(&self) -> u32 {
        if self.decoded_bytes.is_some() {
            SCRATCH
        } else {
            self.source
        }
    }
    /// Obtain the submit for the asset upload.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `r` The r to update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(crate) fn submit(&self, rom: &Cartridge, r: &mut GenesisRam) -> Result<(), Error> {
        submit(
            rom,
            r,
            2,
            u32::from(self.destination) << 16 | (self.bytes.len() / 2) as u32,
            self.dma_source(),
        )
    }
}

/// Obtain the compressed for the assets.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `source` The source record or origin of the operation.
/// - `destination` The destination used by this operation.
/// - `declared` The declared used by this operation.
/// - `decoder_d0` The decoder d0 used by this operation.
///
/// Returns the resulting `AssetUpload`, or an error if the operation cannot complete.
fn compressed(
    rom: &Cartridge,
    r: &mut GenesisRam,
    source: u32,
    destination: u16,
    declared: usize,
    decoder_d0: u16,
) -> Result<AssetUpload, Error> {
    if !(2..=MAX_BYTES).contains(&declared) || bus(source) >= RAM_START {
        return Err(Error::Invalid(
            "compressed upload outside bounded ROM/scratch domain",
        ));
    }
    let result = apply_original_c32_from_rom(
        rom,
        r,
        bus(source) as usize,
        SCRATCH,
        declared,
        decoder_d0,
        0,
    )?;
    Ok(AssetUpload {
        source,
        destination,
        decoded_bytes: Some(result.destination_bytes_written),
        decoder_end: Some(result.source_rom_end_exclusive),
        bytes: Arc::from(r.slice(SCRATCH, declared & !1)?),
    })
}

/// Guard the d20.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard_d20(rom: &Cartridge) -> Result<(), Error> {
    guard(
        rom,
        0x000d20,
        0x000d54,
        "a713a1618bdc30d047357fb4bd45bc6f24326eb293977056be9c80437a293a6f",
    )
}

/// D20 saves the original byte count before C32, and submits
/// count >> 1 words, even if C32 wrote fewer bytes.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `source` The source record or origin of the operation.
/// - `destination` The destination used by this operation.
/// - `declared` The declared used by this operation.
///
/// Returns the resulting `AssetUpload`, or an error if the operation cannot complete.
pub fn original_compressed_upload_plan(
    rom: &Cartridge,
    r: &mut GenesisRam,
    source: u32,
    destination: u16,
    declared: u16,
) -> Result<AssetUpload, Error> {
    guard_d20(rom)?;
    compressed(rom, r, source, destination, usize::from(declared), declared)
}

/// Guard the cd8.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard_cd8(rom: &Cartridge) -> Result<(), Error> {
    guard(
        rom,
        0x000cd8,
        0x000d20,
        "140f7a9754a0ee5ec7f8ebc17e57464fbda6ee6db85fbdbfdb65f63286870d40",
    )?;
    guard(
        rom,
        0x0007d2,
        0x0007e0,
        "fc72baee93ba84506860c711a78065867e183290a1f627d5e3a778c9b507c71f",
    )
}

/// Run the list.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `consumer` The consumer, if supplied.
/// - `list` The list used by this operation.
/// - `destination` The destination used by this operation.
/// - `expected` The expected, if supplied.
///
/// Returns the resulting collection of `AssetUpload` records, or an error if the operation cannot complete.
fn run_list(
    rom: &Cartridge,
    r: &mut GenesisRam,
    mut consumer: Option<&mut TraceConsumer>,
    list: u32,
    mut destination: u16,
    expected: Option<usize>,
) -> Result<Vec<AssetUpload>, Error> {
    guard_cd8(rom)?;
    let mut cursor = list;
    let mut uploads = Vec::new();
    for _ in 0..=MAX_RECORDS {
        let raw = mapped_word(rom, r, cursor)?;
        cursor = cursor.wrapping_add(2);
        if raw == 0 {
            if expected.is_some_and(|n| n != uploads.len()) {
                return Err(Error::Invalid(
                    "source tile list count differs from stock caller",
                ));
            }
            return Ok(uploads);
        }
        if uploads.len() == MAX_RECORDS || expected.is_some_and(|n| uploads.len() >= n) {
            return Err(Error::Invalid("unterminated bounded source tile list"));
        }
        let source = (u32::from(mapped_word(rom, r, cursor)?) << 16)
            | u32::from(mapped_word(rom, r, cursor.wrapping_add(2))?);
        cursor = cursor.wrapping_add(4);
        // The high bit of the count selects compression independently of the tile pointer.
        let tiles = raw & 0x7fff;
        if !(1..=128).contains(&tiles) {
            return Err(Error::Invalid("tile count outside bounded 128-tile domain"));
        }
        let declared = usize::from(tiles) * 32;
        let upload = if raw & 0x8000 != 0 {
            if let Some(c) = consumer.as_deref_mut() {
                c.wait(rom, r)?;
            }
            compressed(rom, r, source, destination, declared, tiles)?
        } else {
            AssetUpload {
                source,
                destination,
                decoded_bytes: None,
                decoder_end: None,
                bytes: Arc::from(mapped(rom, r, bus(source) & !1, declared)?),
            }
        };
        if let Some(c) = consumer.as_deref_mut() {
            upload.submit(rom, r)?;
            if raw & 0x8000 != 0 {
                c.wait(rom, r)?;
            }
        }
        destination = destination.wrapping_add(tiles.wrapping_shl(5));
        uploads.push(upload);
    }
    unreachable!()
}

/// CD8 with a bounded retained publication. Both raw and compressed
/// records are supported. The source terminator is read live; scratch
/// tail and word-sized destination wrap are retained.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `list` The list used by this operation.
/// - `destination` The destination used by this operation.
/// - `expected` The expected, if supplied.
///
/// Returns the resulting collection of `AssetUpload` records, or an error if the operation cannot complete.
pub fn original_tile_list_plan(
    rom: &Cartridge,
    r: &mut GenesisRam,
    list: u32,
    destination: u16,
    expected: Option<usize>,
) -> Result<Vec<AssetUpload>, Error> {
    let mut t = r.clone();
    let uploads = run_list(rom, &mut t, None, list, destination, expected)?;
    *r = t;
    Ok(uploads)
}

/// C7D0E stock selector result. Snapshots preserve the exact transfer
/// payload before scratch reuse. Window commands and palette publication
/// are separate from VRAM uploads, as in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenAssets {
    /// Sprite count recorded for this screen assets.
    pub sprite_count: usize,
    /// The tiles stored for this screen assets.
    pub tiles: Vec<AssetUpload>,
    /// The map stored for this screen assets.
    pub map: Vec<AssetUpload>,
    /// The window associated with this screen assets, when present.
    pub window: Option<[VdpBusWrite; 2]>,
    /// The color palette used for selection or rendering.
    pub palette: Option<[u8; 128]>,
    /// The font associated with this screen assets, when present.
    pub font: Option<AssetUpload>,
    /// The return a0 stored for this screen assets.
    pub return_a0: u32,
}

/// Obtain the screen map upload for the assets.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `source` The source record or origin of the operation.
/// - `destination` The destination used by this operation.
/// - `declared` The declared used by this operation.
///
/// Returns the resulting `AssetUpload`, or an error if the operation cannot complete.
fn screen_map_upload(
    rom: &Cartridge,
    r: &mut GenesisRam,
    source: u32,
    destination: u16,
    declared: u16,
) -> Result<AssetUpload, Error> {
    if !(2..=MAX_BYTES).contains(&usize::from(declared)) || bus(source) >= RAM_START {
        return Err(Error::Invalid("screen map outside bounded scratch domain"));
    }
    // Selectors 9 and 11 decode 4096 bytes but publish only 3584.
    // C32 is terminator-driven; the saved D3 controls the transfer.
    let result = apply_original_c32_from_rom(
        rom,
        r,
        bus(source) as usize,
        SCRATCH,
        MAX_BYTES,
        declared,
        0,
    )?;
    Ok(AssetUpload {
        source,
        destination,
        decoded_bytes: Some(result.destination_bytes_written),
        decoder_end: Some(result.source_rom_end_exclusive),
        bytes: Arc::from(r.slice(SCRATCH, usize::from(declared & !1))?),
    })
}

/// Run the screen.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `consumer` The consumer, if supplied.
/// - `selector` The selector used by this operation.
///
/// Returns the resulting `ScreenAssets`, or an error if the operation cannot complete.
fn run_screen(
    rom: &Cartridge,
    r: &mut GenesisRam,
    mut consumer: Option<&mut TraceConsumer>,
    selector: u16,
) -> Result<ScreenAssets, Error> {
    guard(
        rom,
        0xc7d0e,
        0xc7dda,
        "6a371fb6174dbe21d5119e05e3f1625e391f5a458ed10d4b3b0ae8f7d3c6649e",
    )?;
    guard(
        rom,
        0xc7c18,
        0xc7d0e,
        "0ee315dac64a29a7a55dd0585543bdc18892aa59589965f78769c8dfb5d1aa1e",
    )?;
    guard(
        rom,
        0xc7dda,
        0xc7dec,
        "bea8717ba503def06d296f717208a57f98628bf5893d41f7321d53c5ea5c9538",
    )?;
    if selector >= 15 {
        return Err(Error::Invalid("screen selector outside stock table"));
    }
    let sprite_count = original_project_sprites(rom, r, 0)?;
    let table = 0xc7c18 + usize::from(selector) * 16;
    let list = rom.long(table)?;
    let tiles = if list != 0 {
        let uploads = run_list(rom, r, consumer.as_deref_mut(), list, 0, None)?;
        if let Some(c) = consumer.as_deref_mut() {
            c.wait(rom, r)?;
        }
        uploads
    } else {
        Vec::new()
    };
    let tagged_map = rom.long(table + 4)?;
    let mut map = Vec::new();
    let window = if tagged_map != 0 {
        let tag = (tagged_map >> 24) as usize;
        if !matches!(tag, 0 | 2 | 4) {
            return Err(Error::Invalid("screen map base selector"));
        }
        let base = rom.word(0xc7dda + tag)?;
        let mut destination = word(r, 0xff0000 | u32::from(base))?;
        let mut cursor = bus(tagged_map) as usize;
        loop {
            let count = rom.word(cursor)?;
            cursor += 2;
            if count == 0 {
                break;
            }
            if map.len() == MAX_RECORDS || count & 0x8000 == 0 {
                return Err(Error::Invalid("screen map outside stock compressed list"));
            }
            let declared = count & 0x7fff;
            let source = rom.long(cursor)?;
            cursor += 4;
            let item = screen_map_upload(rom, r, source, destination, declared)?;
            if let Some(c) = consumer.as_deref_mut() {
                item.submit(rom, r)?;
                c.wait(rom, r)?;
            }
            destination = destination.wrapping_add(declared);
            map.push(item);
        }
        let p = 0xc7de0 + tag * 2;
        Some(screen::original_window_position(
            rom,
            rom.word(p)?,
            rom.word(p + 2)?,
        )?)
    } else {
        None
    };
    let source = rom.long(table + 8)?;
    let (palette, return_a0) = if (source as i32) < 0 {
        (None, 0xffffe334)
    } else if source != 0 {
        if let Some(c) = consumer.as_deref_mut() {
            screen::original_palette_publish_core(rom, r, source)?;
            c.wait(rom, r)?;
        } else {
            screen::original_palette_shadow(rom, r, source)?;
        }
        let mut bytes = [0; 128];
        bytes.copy_from_slice(r.slice(0xffe2b4, 128)?);
        (Some(bytes), source)
    } else {
        (None, 0)
    };
    let source = rom.long(table + 12)?;
    let font = if source != 0 {
        let size = usize::from(mapped_word(rom, r, source)? & !1);
        if !(2..=MAX_BYTES).contains(&size) {
            return Err(Error::Invalid("screen font outside bounded domain"));
        }
        let item = AssetUpload {
            source: source.wrapping_add(2),
            destination: 0x8000,
            decoded_bytes: None,
            decoder_end: None,
            bytes: Arc::from(mapped(rom, r, bus(source.wrapping_add(2)), size)?),
        };
        if let Some(c) = consumer {
            item.submit(rom, r)?;
            c.wait(rom, r)?;
        }
        Some(item)
    } else {
        None
    };
    Ok(ScreenAssets {
        sprite_count,
        tiles,
        map,
        window,
        palette,
        font,
        return_a0,
    })
}

/// Retained logical C7D0E publication, with CPU writes and no fabricated
/// hardware completion. All 15 source-table selectors are supported.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `selector` The selector used by this operation.
///
/// Returns the resulting `ScreenAssets`, or an error if the operation cannot complete.
pub fn original_screen_assets_plan(
    rom: &Cartridge,
    r: &mut GenesisRam,
    selector: u16,
) -> Result<ScreenAssets, Error> {
    let mut t = r.clone();
    let result = run_screen(rom, &mut t, None, selector)?;
    *r = t;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cartridge::{assert_distinct_from_stock, local_stock_rom};

    #[test]
    #[ignore = "requires the local ROM for loader guards and the manifest for generated transfer verification"]
    fn generated_tile_list_wraps_the_destination_and_snapshots_only_declared_bytes() {
        let rom = local_stock_rom();
        let list = 0xff3400;
        let source = 0xff3500;
        let payload = (0..68)
            .map(|i| ((i * 193 + 81) % 251) as u8)
            .collect::<Vec<_>>();
        let words = [1u16, 0x00ff, 0x3501, 1, 0x00ff, 0x3521, 0];
        let records = words
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect::<Vec<_>>();
        let mut ram = GenesisRam::zeroed_test_fixture();
        ram.write(list, &records).unwrap();
        ram.write(source, &payload).unwrap();
        let mut trace = TraceConsumer::default();
        let plan = run_list(&rom, &mut ram, Some(&mut trace), list, 0xffe9, Some(2)).unwrap();
        trace.wait(&rom, &mut ram).unwrap();
        assert_eq!(plan[0].destination, 0xffe9);
        assert_eq!(plan[1].destination, 0x0009);
        for (index, upload) in plan.iter().enumerate() {
            let expected = &payload[index * 32..(index + 1) * 32];
            assert_eq!(upload.bytes.as_ref(), expected);
            assert_eq!(trace.transfers[index].payload, expected);
            assert_eq!(upload.decoded_bytes, None);
        }
        assert_distinct_from_stock(
            plan.iter()
                .map(|upload| upload.bytes.to_vec())
                .chain([payload, records]),
        );

        assert!(matches!(
            original_tile_list_plan(&rom, &mut ram, list, 0, Some(3)),
            Err(Error::Invalid(
                "source tile list count differs from stock caller"
            ))
        ));
        assert!(matches!(
            original_tile_list_plan(&rom, &mut ram, list, 0, Some(1)),
            Err(Error::Invalid("unterminated bounded source tile list"))
        ));
        ram.write_word(list, 129).unwrap();
        assert!(matches!(
            original_tile_list_plan(&rom, &mut ram, list, 0, None),
            Err(Error::Invalid("tile count outside bounded 128-tile domain"))
        ));
        assert!(matches!(
            original_compressed_upload_plan(&rom, &mut ram, source, 0, 32),
            Err(Error::Invalid(
                "compressed upload outside bounded ROM/scratch domain"
            ))
        ));
    }

    #[test]
    #[ignore = "requires local stock C7D0E screen tables and compressed resources"]
    fn stock_screen_plans_preserve_cropped_maps_and_trace_transfer_payloads() {
        let rom = local_stock_rom();
        let mut ram = GenesisRam::zeroed_test_fixture();
        assert!(matches!(
            original_screen_assets_plan(&rom, &mut ram, 15),
            Err(Error::Invalid("screen selector outside stock table"))
        ));
        let mut saw_palette = false;
        let mut saw_font = false;
        for selector in 0..15 {
            let mut logical_ram = ram.clone();
            let plan = original_screen_assets_plan(&rom, &mut logical_ram, selector).unwrap();
            saw_palette |= plan.palette.is_some();
            saw_font |= plan.font.is_some();
            if matches!(selector, 9 | 11) {
                assert!(plan.map.iter().any(|piece| {
                    piece.decoded_bytes == Some(4096) && piece.bytes.len() == 3584
                }));
            }
            let mut trace_ram = ram.clone();
            let mut trace = TraceConsumer::default();
            let traced = run_screen(&rom, &mut trace_ram, Some(&mut trace), selector).unwrap();
            assert!(
                plan == traced,
                "screen plans differ for selector {selector}"
            );
            let mut remaining = trace.transfers.iter();
            for piece in plan.tiles.iter().chain(&plan.map).chain(plan.font.iter()) {
                let source = bus(piece.dma_source()) & !1;
                let expected = if piece.decoded_bytes.is_none() {
                    mapped(&rom, &trace_ram, source, piece.bytes.len()).unwrap()
                } else {
                    piece.bytes.to_vec()
                };
                let mut sent = 0;
                while sent < expected.len() {
                    let transfer = remaining
                        .find(|transfer| {
                            let from =
                                u32::from_be_bytes(transfer.descriptor[2..6].try_into().unwrap());
                            let to =
                                u16::from_be_bytes(transfer.descriptor[6..8].try_into().unwrap());
                            (bus(from) & !1) == source + sent as u32
                                && to == piece.destination.wrapping_add(sent as u16)
                                && expected[sent..].starts_with(&transfer.payload)
                        })
                        .unwrap_or_else(|| {
                            panic!("selector {selector}, missing upload at {source:#x}+{sent}")
                        });
                    sent += transfer.payload.len();
                }
            }
        }
        assert!(saw_palette);
        assert!(saw_font);
    }
}
