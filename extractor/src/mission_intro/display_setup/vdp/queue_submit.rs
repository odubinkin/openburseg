//! Submit display descriptors to the ring buffer at 0x038E.
//!
//! The intro path through 0x047A and 0x0F56 uses the same descriptor format
//! as the resumable entry point. A full ring requires an external tick change
//! at 0xFFE006 before processing can resume. The caller handles consumption.

use crate::cartridge::Cartridge;
use crate::mission_intro::MissionIntroError;
use crate::ram::GenesisRam;

/// Original queue submit program counter in the relevant memory or resource layout.
pub const ORIGINAL_QUEUE_SUBMIT_PC: usize = 0x00038e;

/// Original queue tick wait program counter in the relevant memory or resource layout.
pub const ORIGINAL_QUEUE_TICK_WAIT_PC: usize = 0x000fd4;

/// Original queue descriptor RAM used by queue submit.
pub const ORIGINAL_QUEUE_DESCRIPTOR_RAM: u32 = 0x00ff_e02a;
/// Original queue write index RAM used by queue submit.
pub const ORIGINAL_QUEUE_WRITE_INDEX_RAM: u32 = 0x00ff_e2ac;
/// Original queue read index RAM used by queue submit.
pub const ORIGINAL_QUEUE_READ_INDEX_RAM: u32 = 0x00ff_e2aa;
/// Original queue flag RAM used by queue submit.
pub const ORIGINAL_QUEUE_FLAG_RAM: u32 = 0x00ff_e2b2;
/// Original queue tick RAM used by queue submit.
pub const ORIGINAL_QUEUE_TICK_RAM: u32 = 0x00ff_e006;
/// Original queue ring bytes used by queue submit.
pub const ORIGINAL_QUEUE_RING_BYTES: u16 = 0x0280;
/// Original queue entry bytes used by queue submit.
pub const ORIGINAL_QUEUE_ENTRY_BYTES: u16 = 10;

/// The queue stores aligned byte offsets at 0xFFE2AC and 0xFFE2AA.
/// The write offset wraps to zero at the 640-byte boundary.
///
/// - `ram` The emulated RAM image to read or update.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
fn queue_slot(ram: &GenesisRam) -> Result<(u16, u16, bool), MissionIntroError> {
    let old = ram.read_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM)?;
    let read = ram.read_word(ORIGINAL_QUEUE_READ_INDEX_RAM)?;
    if old >= ORIGINAL_QUEUE_RING_BYTES
        || read >= ORIGINAL_QUEUE_RING_BYTES
        || old % ORIGINAL_QUEUE_ENTRY_BYTES != 0
        || read % ORIGINAL_QUEUE_ENTRY_BYTES != 0
    {
        return Err(MissionIntroError::Invalid(
            "038E source queue indices outside the supported 640-byte descriptor ring",
        ));
    }
    let next = if old + ORIGINAL_QUEUE_ENTRY_BYTES >= ORIGINAL_QUEUE_RING_BYTES {
        0
    } else {
        old + ORIGINAL_QUEUE_ENTRY_BYTES
    };
    Ok((old, next, next == read))
}

mod resumable;

pub use resumable::DescriptorSubmitProgress;

/// Original 0x038E on the CPU-side descriptor ring. The incoming D2 low
/// word matters on the zero-length path, where the ROM still writes E2AC.
/// No consumer or external tick is simulated. A full ring rejects the
/// entire operation, including any tentative split descriptor writes.
///
/// - `rom` The cartridge image from which to read.
/// - `ram` The emulated RAM image to read or update.
/// - `mode` The active mode that selects the processing rules.
/// - `control` The player's selection and input state.
/// - `source` The source record or origin of the operation.
/// - `incoming_d2` The incoming d2 used by this operation.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
pub fn submit_original_descriptor_ram(
    rom: &Cartridge,
    ram: &mut GenesisRam,
    mode: u16,
    control: u32,
    source: u32,
    incoming_d2: u16,
) -> Result<usize, MissionIntroError> {
    let mut trial = ram.clone();
    match resumable::begin(rom, &mut trial, mode, control, source, incoming_d2, true)? {
        DescriptorSubmitProgress::Returned(done) => {
            *ram = trial;
            Ok(done.entries)
        }
        DescriptorSubmitProgress::Waiting(_) => Err(MissionIntroError::Invalid(
            "original 0x038E queue full: external 0x0FD4 tick required",
        )),
    }
}
