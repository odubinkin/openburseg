//! Byte-stream decoder for compressed resources (0x000C32..0x000CD6).
//!
//! The decoder reads compressed bytes from the cartridge and writes to a
//! bounded region of RAM. Copies read the current contents of that region
//! so overlapping runs can reuse bytes written earlier in the same run.

use crate::cartridge::Cartridge;
use crate::emc_loader::guard_code;
use crate::emc_loader::EmcLoaderError;
use crate::ram::GenesisRam;
use crate::ram::RAM_START;

/// Entry address of the resource decoder.
pub const ORIGINAL_DECOMP_HELPER_PC: usize = 0x000c32;
/// Address where the decoder returns control to its caller.
pub const ORIGINAL_DECOMP_RTS_PC: usize = 0x000cd6;
/// Original briefing decomp caller program counter in the relevant memory or resource layout.
pub const ORIGINAL_BRIEFING_DECOMP_CALLER_PC: usize = 0x025f84;
/// Original briefing decomp return program counter in the relevant memory or resource layout.
pub const ORIGINAL_BRIEFING_DECOMP_RETURN_PC: usize = 0x025f98;
/// Original briefing compressed ROM used by decompress.
pub const ORIGINAL_BRIEFING_COMPRESSED_ROM: usize = 0x0009_cf20;
/// Original briefing decomp RAM used by decompress.
pub const ORIGINAL_BRIEFING_DECOMP_RAM: u32 = RAM_START;
/// Original briefing dest limit used to bound this operation.
pub const ORIGINAL_BRIEFING_DEST_LIMIT: usize = 0x1000;

/// The original decomp token counts used by the decompress module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OriginalDecompTokenCounts {
    /// The short relative copies stored for this original decomp token counts.
    pub short_relative_copies: usize,
    /// The raw literals stored for this original decomp token counts.
    pub raw_literals: usize,
    /// The short absolute copies stored for this original decomp token counts.
    pub short_absolute_copies: usize,
    /// The extended absolute copies stored for this original decomp token counts.
    pub extended_absolute_copies: usize,
    /// The repeated byte fills stored for this original decomp token counts.
    pub repeated_byte_fills: usize,
    /// The terminators stored for this original decomp token counts.
    pub terminators: usize,
}

/// The original c32 decode used by the decompress module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalC32Decode {
    /// The source ROM start stored for this original c32 decode.
    pub source_rom_start: usize,
    /// The source ROM end exclusive stored for this original c32 decode.
    pub source_rom_end_exclusive: usize,
    /// The source bytes consumed stored for this original c32 decode.
    pub source_bytes_consumed: usize,
    /// The destination RAM start stored for this original c32 decode.
    pub destination_ram_start: u32,
    /// The destination bytes written stored for this original c32 decode.
    pub destination_bytes_written: usize,
    /// The token counts stored for this original c32 decode.
    pub token_counts: OriginalDecompTokenCounts,
    /// The source original d0 word stored for this original c32 decode.
    pub source_original_d0_word: u16,
    /// The source original d3 word stored for this original c32 decode.
    pub source_original_d3_word: u16,
    /// Zero-extended 16-bit difference between D0 and D3 at 0x0CCA..0x0CD0.
    pub original_d0_returned: u32,
    /// Address of the decoder exit for this operation.
    pub helper_rts_pc: usize,
}

/// The original briefing decoded block used by the decompress module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalBriefingDecodedBlock {
    /// The decoder stored for this original briefing decoded block.
    pub decoder: OriginalC32Decode,
    /// The isolated caller resume program counter stored for this original briefing decoded block.
    pub isolated_caller_resume_pc: usize,
    /// The decode at 0x25F84 depends on device activity at 0x23FA0.
    /// Decoding in isolation leaves that completion unverified.
    pub preceding_device_completion_not_verified: bool,
}

/// Obtain the next byte for the decompress.
///
/// - `rom` The cartridge image from which to read.
/// - `cursor` The current pointer position or cursor state.
///
/// Returns the resulting byte, or an error if the operation cannot complete.
fn next_byte(rom: &Cartridge, cursor: &mut usize) -> Result<u8, EmcLoaderError> {
    let b = rom.byte(*cursor)?;
    *cursor = cursor.checked_add(1).ok_or(EmcLoaderError::Invalid(
        "original 0x0C32 input pointer overflow",
    ))?;
    Ok(b)
}

/// Obtain the next little endian word for the decompress.
///
/// - `rom` The cartridge image from which to read.
/// - `cursor` The current pointer position or cursor state.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
fn next_little_endian_word(rom: &Cartridge, cursor: &mut usize) -> Result<u16, EmcLoaderError> {
    let low = next_byte(rom, cursor)?;
    let high = next_byte(rom, cursor)?;
    Ok(u16::from_le_bytes([low, high]))
}

/// A zero count encodes 65,536 transfers. The destination limit guards
/// against expanding a run beyond the output buffer.
///
/// - `encoded` The 16-bit count from the compressed stream.
///
/// Returns the number of transfers represented by the count.
fn dbf_count(encoded: u16) -> usize {
    if encoded == 0 {
        65_536
    } else {
        usize::from(encoded)
    }
}

/// Copy the bytes.
///
/// - `ram` The emulated RAM image to read or update.
/// - `dest` The dest used by this operation.
/// - `produced` The produced to update.
/// - `max` The max used by this operation.
/// - `count` The number of records or iterations to process.
/// - `read` The read used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn copy_bytes(
    ram: &mut GenesisRam,
    dest: u32,
    produced: &mut usize,
    max: usize,
    count: usize,
    mut read: impl FnMut(&GenesisRam, usize) -> Result<u8, EmcLoaderError>,
) -> Result<(), EmcLoaderError> {
    if count > max - *produced {
        return Err(EmcLoaderError::Invalid(
            "source 0x0C32 expansion exceeds caller-supplied output limit",
        ));
    }
    for i in 0..count {
        let byte = read(ram, i)?;
        let offset = produced
            .checked_add(i)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or(EmcLoaderError::Invalid(
                "original compressed output offset overflow",
            ))?;
        let address = dest.checked_add(offset).ok_or(EmcLoaderError::Invalid(
            "original compressed destination overflow",
        ))?;
        ram.write(address, &[byte])?;
    }
    *produced += count;
    Ok(())
}

/// Decode 0x0C32 tokens from the cartridge into Genesis RAM.
/// The extractor caps output at `max_output` bytes.
///
/// - `rom` The cartridge image from which to read.
/// - `ram` The emulated RAM image to read or update.
/// - `source_rom` The source ROM for this update.
/// - `destination_ram` The destination RAM for this update.
/// - `max_output` The max output used by this operation.
/// - `original_d0` The original d0 used by this operation.
/// - `original_d3` The original d3 used by this operation.
///
/// Returns the resulting `OriginalC32Decode`, or an error if the operation cannot complete.
pub fn apply_original_c32_from_rom(
    rom: &Cartridge,
    ram: &mut GenesisRam,
    source_rom: usize,
    destination_ram: u32,
    max_output: usize,
    original_d0: u16,
    original_d3: u16,
) -> Result<OriginalC32Decode, EmcLoaderError> {
    guard_code(
        rom,
        ORIGINAL_DECOMP_HELPER_PC,
        166,
        "ea40e3cbd512b04b18e883e2bec42647e11e50a53fc936a639eef44b1f79d865",
    )?;
    decode_c32_stream(
        rom,
        ram,
        source_rom,
        destination_ram,
        max_output,
        original_d0,
        original_d3,
    )
}

/// Expand a C32 token stream after its caller has validated the decoder revision.
///
/// - `rom` The cartridge holding the compressed data.
/// - `ram` The emulated RAM image updated on success.
/// - `source_rom` The compressed stream offset.
/// - `destination_ram` The start of the output region in RAM.
/// - `max_output` The capacity of the output region in bytes.
/// - `original_d0` The input D0 word reported to the caller.
/// - `original_d3` The input D3 word subtracted from D0 in the return report.
///
/// Returns the consumed source extent, transfer counts and output length.
fn decode_c32_stream(
    rom: &Cartridge,
    ram: &mut GenesisRam,
    source_rom: usize,
    destination_ram: u32,
    max_output: usize,
    original_d0: u16,
    original_d3: u16,
) -> Result<OriginalC32Decode, EmcLoaderError> {
    if max_output == 0 || max_output > crate::ram::RAM_BYTES {
        return Err(EmcLoaderError::Invalid(
            "invalid original 0x0C32 output capacity",
        ));
    }
    ram.slice(destination_ram, max_output)?;
    let mut trial = ram.clone();
    let mut cursor = source_rom;
    let mut produced = 0usize;
    let mut tokens = OriginalDecompTokenCounts::default();

    loop {
        let command = next_byte(rom, &mut cursor)?;
        match command {
            0x80 => {
                tokens.terminators += 1;
                break;
            }
            0x00..=0x7f => {
                // At 0x0C84 a short copy uses a 12-bit backward distance
                // and a length of at least three bytes.
                tokens.short_relative_copies += 1;
                let low = next_byte(rom, &mut cursor)?;
                let distance = u32::from((u16::from(command & 0x0f) << 8) | u16::from(low));
                let count = usize::from(command >> 4) + 3;
                let current =
                    destination_ram
                        .checked_add(produced as u32)
                        .ok_or(EmcLoaderError::Invalid(
                            "relative copy destination overflow",
                        ))?;
                let source = current
                    .checked_sub(distance)
                    .ok_or(EmcLoaderError::Invalid(
                        "relative copy points below Genesis RAM",
                    ))?;
                copy_bytes(
                    &mut trial,
                    destination_ram,
                    &mut produced,
                    max_output,
                    count,
                    |ram, i| {
                        let address = source.checked_add(i as u32).ok_or(
                            EmcLoaderError::Invalid("relative copy input pointer overflow"),
                        )?;
                        Ok(ram.slice(address, 1)?[0])
                    },
                )?;
            }
            0x81..=0xbf => {
                // At 0x0CA0 the low six bits give the number of literal bytes.
                tokens.raw_literals += 1;
                let count = usize::from(command & 0x3f);
                let source_bytes = rom.slice(cursor, count)?;
                cursor += count;
                copy_bytes(
                    &mut trial,
                    destination_ram,
                    &mut produced,
                    max_output,
                    count,
                    |_, i| Ok(source_bytes[i]),
                )?;
            }
            0xc0..=0xfd | 0xff => {
                // Absolute copies use a little-endian offset from the output base.
                // The extended form stores a separate 16-bit count before the offset.
                let count = if command == 0xff {
                    tokens.extended_absolute_copies += 1;
                    dbf_count(next_little_endian_word(rom, &mut cursor)?)
                } else {
                    tokens.short_absolute_copies += 1;
                    usize::from(command & 0x3f) + 3
                };
                let offset = u32::from(next_little_endian_word(rom, &mut cursor)?);
                let source = destination_ram
                    .checked_add(offset)
                    .ok_or(EmcLoaderError::Invalid(
                        "original absolute copy pointer overflow",
                    ))?;
                copy_bytes(
                    &mut trial,
                    destination_ram,
                    &mut produced,
                    max_output,
                    count,
                    |ram, i| {
                        let address = source.checked_add(i as u32).ok_or(
                            EmcLoaderError::Invalid("absolute copy input pointer overflow"),
                        )?;
                        Ok(ram.slice(address, 1)?[0])
                    },
                )?;
            }
            0xfe => {
                // At 0x0CB0 a little-endian count precedes the byte to repeat.
                tokens.repeated_byte_fills += 1;
                let count = dbf_count(next_little_endian_word(rom, &mut cursor)?);
                let repeated = next_byte(rom, &mut cursor)?;
                copy_bytes(
                    &mut trial,
                    destination_ram,
                    &mut produced,
                    max_output,
                    count,
                    |_, _| Ok(repeated),
                )?;
            }
        }
    }
    *ram = trial;
    Ok(OriginalC32Decode {
        source_rom_start: source_rom,
        source_rom_end_exclusive: cursor,
        source_bytes_consumed: cursor - source_rom,
        destination_ram_start: destination_ram,
        destination_bytes_written: produced,
        token_counts: tokens,
        source_original_d0_word: original_d0,
        source_original_d3_word: original_d3,
        original_d0_returned: u32::from(original_d0.wrapping_sub(original_d3)),
        helper_rts_pc: ORIGINAL_DECOMP_RTS_PC,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream() -> Vec<u8> {
        let mut stream = vec![0x83];
        stream.extend_from_slice(b"qV9");
        stream.extend([0x10, 3]); // Four bytes, three bytes back.
        stream.extend([0xc1, 1, 0]); // Four bytes beginning at output byte one.
        stream.extend([0xff, 2, 0, 4, 0]); // Two bytes beginning at output byte four.
        stream.extend([0xfe, 3, 0, b'Z', 0x80]);
        stream
    }

    #[test]
    fn authored_c32_stream_copies_overlapping_bytes_and_reports_each_token() {
        let data = stream();
        let len = data.len();
        let mut ram = GenesisRam::zeroed_test_fixture();
        let decoded = decode_c32_stream(
            &Cartridge::from_test_bytes(data),
            &mut ram,
            0,
            RAM_START,
            32,
            3,
            5,
        )
        .unwrap();
        assert_eq!(ram.slice(RAM_START, 16).unwrap(), b"qV9qV9qV9qVV9ZZZ");
        assert_eq!(decoded.destination_bytes_written, 16);
        assert_eq!(decoded.source_rom_end_exclusive, len);
        assert_eq!(decoded.original_d0_returned, 65534);
        assert_eq!(
            decoded.token_counts,
            OriginalDecompTokenCounts {
                short_relative_copies: 1,
                raw_literals: 1,
                short_absolute_copies: 1,
                extended_absolute_copies: 1,
                repeated_byte_fills: 1,
                terminators: 1,
            }
        );
    }

    #[test]
    fn c32_rejects_invalid_capacity_truncation_and_expansion_without_committing() {
        for (data, size, expected) in [
            (vec![0x80], 0, "output capacity"),
            (vec![0x84, b'A', b'3'], 32, "outside"),
            (vec![0x81, b'g', 0xfe, 0, 0, b'Q', 0x80], 32, "output limit"),
        ] {
            let mut ram = GenesisRam::zeroed_test_fixture();
            ram.write(RAM_START, b"unchanged").unwrap();
            let rom = Cartridge::from_test_bytes(data);
            let error = decode_c32_stream(&rom, &mut ram, 0, RAM_START, size, 0, 0).unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
            assert_eq!(ram.slice(RAM_START, 9).unwrap(), b"unchanged");
        }
    }

    #[test]
    #[ignore = "requires the local asset manifest to audit authored compressed data"]
    fn authored_c32_stream_and_decoded_bytes_have_distinct_file_contents() {
        let data = stream();
        let mut ram = GenesisRam::zeroed_test_fixture();
        let decoded = decode_c32_stream(
            &Cartridge::from_test_bytes(data.clone()),
            &mut ram,
            0,
            RAM_START,
            32,
            3,
            5,
        )
        .unwrap();
        let output = ram
            .slice(RAM_START, decoded.destination_bytes_written)
            .unwrap();
        crate::cartridge::assert_distinct_from_stock([data, output.to_vec()]);
    }
}

/// Decode the briefing block at 0x09CF20 into RAM at 0xFF0000 with a
/// 0x1000-byte limit. This isolates the decoder at 0x0C32 from the
/// device operation at 0x23FA0 that precedes the call at 0x25F84.
///
/// - `rom` The cartridge image from which to read.
/// - `ram` The emulated RAM image to read or update.
/// - `incoming_d3` The incoming d3 used by this operation.
///
/// Returns the resulting `OriginalBriefingDecodedBlock`, or an error if the operation cannot complete.
pub fn apply_original_briefing_rom_decompression(
    rom: &Cartridge,
    ram: &mut GenesisRam,
    incoming_d3: u16,
) -> Result<OriginalBriefingDecodedBlock, EmcLoaderError> {
    guard_code(
        rom,
        ORIGINAL_BRIEFING_DECOMP_CALLER_PC,
        20,
        "f8c920d571ac8c219b93e2658666b6fe3a7edea81cc583183718e94e5d100a23",
    )?;
    let decoder = apply_original_c32_from_rom(
        rom,
        ram,
        ORIGINAL_BRIEFING_COMPRESSED_ROM,
        ORIGINAL_BRIEFING_DECOMP_RAM,
        ORIGINAL_BRIEFING_DEST_LIMIT,
        0x1000,
        incoming_d3,
    )?;
    Ok(OriginalBriefingDecodedBlock {
        decoder,
        isolated_caller_resume_pc: ORIGINAL_BRIEFING_DECOMP_RETURN_PC,
        preceding_device_completion_not_verified: true,
    })
}
