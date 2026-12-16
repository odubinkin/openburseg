//! Select and decompress a faction's briefing resource at 0x02596C..0x0259D4.
//!
//! All three branches use the decoder at 0x000C32. The trace records three
//! VDP queue calls and a synchronization request at 0x0FE4. The caller
//! handles device transfers and synchronization.

use super::decompress::apply_original_c32_from_rom;
use super::decompress::OriginalC32Decode;
use super::vdp_trace::OriginalBriefingQueueFrame;
use super::vdp_trace::OriginalBriefingWaitFrame;
use crate::cartridge::Cartridge;
use crate::emc_loader::guard_code;
use crate::emc_loader::EmcLoaderError;
use crate::ram::GenesisRam;
use crate::ram::RAM_START;

/// Original upload entry program counter in the relevant memory or resource layout.
pub const ORIGINAL_UPLOAD_ENTRY_PC: usize = 0x02596c;
/// Original upload stop before sync program counter in the relevant memory or resource layout.
pub const ORIGINAL_UPLOAD_STOP_BEFORE_SYNC_PC: usize = 0x0259d0;
/// Original upload after sync program counter in the relevant memory or resource layout.
pub const ORIGINAL_UPLOAD_AFTER_SYNC_PC: usize = 0x0259d4;
/// Original upload house RAM used by resource upload.
pub const ORIGINAL_UPLOAD_HOUSE_RAM: u32 = 0x00ff_c274;
/// Original upload table ROM used by resource upload.
pub const ORIGINAL_UPLOAD_TABLE_ROM: usize = 0x025930;
/// Original upload max output used by resource upload.
pub const ORIGINAL_UPLOAD_MAX_OUTPUT: usize = 0x2ee0;
/// Original upload expected bytes used by resource upload.
pub const ORIGINAL_UPLOAD_EXPECTED_BYTES: usize = 10_368;

/// The original briefing resource upload used by the resource upload module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalBriefingResourceUpload {
    /// The original house word stored for this original briefing resource upload.
    pub original_house_word: u16,
    /// The source table pointer ROM program counter stored for this original briefing resource upload.
    pub source_table_pointer_rom_pc: usize,
    /// The resource source ROM stored for this original briefing resource upload.
    pub resource_source_rom: usize,
    /// The decoded stored for this original briefing resource upload.
    pub decoded: OriginalC32Decode,
    /// The pending queue calls stored for this original briefing resource upload.
    pub pending_queue_calls: Vec<OriginalBriefingQueueFrame>,
    /// The pending sync call stored for this original briefing resource upload.
    pub pending_sync_call: OriginalBriefingWaitFrame,
    /// The stopped before program counter stored for this original briefing resource upload.
    pub stopped_before_pc: usize,
    /// The conditional resume after sync program counter stored for this original briefing resource
    /// upload.
    pub conditional_resume_after_sync_pc: usize,
    /// Neither the original caller nor its queues imply hardware completion.
    pub preceding_device_completion_not_verified: bool,
}

/// Execute only the source CPU decompressor and return the three original
/// pending VDP queue frames; original 0x0259D0 FE4 still requires a
/// separately provided hardware/device synchronization result.
///
/// - `rom` The cartridge image from which to read.
/// - `ram` The emulated RAM image to read or update.
/// - `source_d3_word` The source d3 word for this update.
///
/// Returns the resulting `OriginalBriefingResourceUpload`, or an error if the operation cannot complete.
pub fn apply_original_briefing_resource_decode(
    rom: &Cartridge,
    ram: &mut GenesisRam,
    source_d3_word: u16,
) -> Result<OriginalBriefingResourceUpload, EmcLoaderError> {
    guard_code(
        rom,
        ORIGINAL_UPLOAD_ENTRY_PC,
        104,
        "96b7f59618fc20fb01bb5d2a980833fbdfc865c84a350dcfa60eddbbb015e2da",
    )?;
    let house = ram.read_word(ORIGINAL_UPLOAD_HOUSE_RAM)?;
    if house >= 3 {
        return Err(EmcLoaderError::Invalid(
            "source 2596C house is outside three resource rows",
        ));
    }
    let source_table_pointer_rom_pc = ORIGINAL_UPLOAD_TABLE_ROM + usize::from(house) * 4;
    let resource_source_rom = rom.long(source_table_pointer_rom_pc)? as usize;
    let mut trial = ram.clone();
    let decoded = apply_original_c32_from_rom(
        rom,
        &mut trial,
        resource_source_rom,
        RAM_START,
        ORIGINAL_UPLOAD_MAX_OUTPUT,
        0x2ee0,
        source_d3_word,
    )?;
    if decoded.destination_bytes_written != ORIGINAL_UPLOAD_EXPECTED_BYTES {
        return Err(EmcLoaderError::Invalid(
            "original 2596C resource expanded to an unexpected byte count",
        ));
    }
    *ram = trial;
    // provenance: The upload model identifies call sites, VDP commands and RAM addresses.
    let pending_queue_calls = [
        (0x0259a0, 0xd000_07e0, 0x00ff_0000),
        (0x0259b6, 0xf000_07e0, 0x00ff_0fc0),
        (0x0259cc, 0xa820_0480, 0x00ff_1f80),
    ]
    .into_iter()
    .map(
        |(caller_pc, original_d1, original_a0)| OriginalBriefingQueueFrame {
            caller_pc,
            target_pc: 0x00038e,
            original_d0: 2,
            original_d1,
            original_a0,
        },
    )
    .collect();
    Ok(OriginalBriefingResourceUpload {
        original_house_word: house,
        source_table_pointer_rom_pc,
        resource_source_rom,
        decoded,
        pending_queue_calls,
        pending_sync_call: OriginalBriefingWaitFrame {
            caller_pc: ORIGINAL_UPLOAD_STOP_BEFORE_SYNC_PC,
            target_pc: 0x000fe4,
        },
        stopped_before_pc: ORIGINAL_UPLOAD_STOP_BEFORE_SYNC_PC,
        conditional_resume_after_sync_pc: ORIGINAL_UPLOAD_AFTER_SYNC_PC,
        preceding_device_completion_not_verified: true,
    })
}
