//! ROM-backed 0x000FE4 synchronization and direct RAM continuation of 0x005A7A.
//!
//! The cartridge waits for an interrupt-updated RAM word, not for an
//! arbitrary number of host milliseconds. This module exposes that
//! synchronization as a pending token and a separate caller-driven poll.
//! No timer, interrupt, VDP action or emulated hardware state is invented.

use crate::cartridge::Cartridge;
use crate::mission_intro::MissionIntroError;
use crate::ram::GenesisRam;

/// Original wait program counter in the relevant memory or resource layout.
pub const ORIGINAL_WAIT_PC: usize = 0x000fe4;
/// Wait request RAM used by sync.
pub const WAIT_REQUEST_RAM: u32 = 0x00ff_e2b2;
/// Wait expected RAM used by sync.
pub const WAIT_EXPECTED_RAM: u32 = 0x00ff_e2ac;
/// Wait actual RAM used by sync.
pub const WAIT_ACTUAL_RAM: u32 = 0x00ff_e2aa;

/// Verify the original fe4.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn verify_original_fe4(rom: &Cartridge) -> Result<(), MissionIntroError> {
    if !rom.matches_region(
        ORIGINAL_WAIT_PC,
        28,
        "8c41df9579571fa7a8f7259757d24441e2a41576ea39788d804f7b5a64aecd60",
    )?
    {
        return Err(MissionIntroError::Invalid(
            "source 68000 FE4 wait instructions changed",
        ));
    }
    Ok(())
}

/// Original D0 is loaded from `RAM[FFE2AC]` *once* at 0xFEA.
/// Subsequent loop iterations only re-read `RAM[FFE2AA]`.
/// The token is returned if the source CPU would still be spinning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingOriginalFe4 {
    /// The latched word stored for this waiting original fe4.
    latched_word: u16,
}

impl WaitingOriginalFe4 {
    /// Read the latched word recorded in the waiting original fe4.
    ///
    /// Returns the latched word.
    pub fn latched_word(&self) -> u16 {
        self.latched_word
    }
}

/// Only the exact FE4 handshake; caller-specific post-return RAM writes
/// belong to the caller and must not be performed by this shared core.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum OriginalFe4WaitProgress {
    /// The operation is waiting to complete.
    Pending(WaitingOriginalFe4),
    /// The returned alternative for original fe4 wait progress.
    Returned,
}

/// Advance the handshake at 0xFE4..0xFFE until it completes or must wait.
/// While pending, the step at 0xFE6 only sets the request flag. Matching counter
/// values clear both words. The caller commits the resulting RAM state.
///
/// - `rom` The cartridge image from which to read.
/// - `ram` The emulated RAM image to read or update.
///
/// Returns the resulting `OriginalFe4WaitProgress`, or an error if the operation cannot complete.
pub(crate) fn begin_original_fe4_wait(
    rom: &Cartridge,
    ram: &mut GenesisRam,
) -> Result<OriginalFe4WaitProgress, MissionIntroError> {
    verify_original_fe4(rom)?;
    ram.write(WAIT_REQUEST_RAM, &[0xff])?;
    let latched_word = ram.read_word(WAIT_EXPECTED_RAM)?;
    if latched_word != ram.read_word(WAIT_ACTUAL_RAM)? {
        return Ok(OriginalFe4WaitProgress::Pending(WaitingOriginalFe4 {
            latched_word,
        }));
    }
    ram.write_word(WAIT_ACTUAL_RAM, 0)?;
    ram.write_word(WAIT_EXPECTED_RAM, 0)?;
    Ok(OriginalFe4WaitProgress::Returned)
}

/// Resume at 0xFEE after a caller-supplied RAM update. The original loop
/// does not reload D0, so even a modified E2AC cannot replace the latch.
///
/// - `rom` The cartridge image from which to read.
/// - `ram` The emulated RAM image to read or update.
/// - `pending` The pending used by this operation.
///
/// Returns the resulting `OriginalFe4WaitProgress`, or an error if the operation cannot complete.
pub(crate) fn poll_original_fe4_wait(
    rom: &Cartridge,
    ram: &mut GenesisRam,
    pending: WaitingOriginalFe4,
) -> Result<OriginalFe4WaitProgress, MissionIntroError> {
    verify_original_fe4(rom)?;
    if pending.latched_word != ram.read_word(WAIT_ACTUAL_RAM)? {
        return Ok(OriginalFe4WaitProgress::Pending(pending));
    }
    ram.write_word(WAIT_ACTUAL_RAM, 0)?;
    ram.write_word(WAIT_EXPECTED_RAM, 0)?;
    Ok(OriginalFe4WaitProgress::Returned)
}
