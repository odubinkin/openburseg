//! Sound command transaction between the 68000 and Z80 at 0x02DDCA.
//!
//! The request sends argument 41 through 0x001664. After the external bus
//! grant, the driver appends three bytes to its 64-byte queue. This module
//! records bus events without running the sound processor.

use crate::cartridge::Cartridge;
use crate::emc_loader::guard_code;
use crate::emc_loader::EmcLoaderError;

pub mod system_bus;

/// Original sound wrapper program counter in the relevant memory or resource layout.
pub const ORIGINAL_SOUND_WRAPPER_PC: usize = 0x02ddca;
/// Original sound call program counter in the relevant memory or resource layout.
pub const ORIGINAL_SOUND_CALL_PC: usize = 0x001664;
/// Original Z80 bus setup program counter in the relevant memory or resource layout.
pub const ORIGINAL_Z80_BUS_SETUP_PC: usize = 0x001596;

/// Z80 bus request port used by sound.
pub const Z80_BUS_REQUEST_PORT: u32 = 0x00a1_1100;

/// The possible original Z80 write width values used by sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginalZ80WriteWidth {
    /// The word alternative for original Z80 write width.
    Word,
}

/// The original Z80 bus write used by the sound module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OriginalZ80BusWrite {
    /// The source program counter stored for this original Z80 bus write.
    pub source_pc: usize,
    /// The memory address to read, write, or resolve.
    pub address: u32,
    /// The width of the requested area.
    pub width: OriginalZ80WriteWidth,
    /// The value supplied for conversion or assignment.
    pub value: u16,
}

/// Write the sound.
///
/// - `source_pc` The source program counter for this update.
/// - `address` The memory address to read, write, or resolve.
/// - `width` The width of the requested area.
/// - `value` The value supplied for conversion or assignment.
///
/// Returns the write.
fn write(
    source_pc: usize,
    address: u32,
    width: OriginalZ80WriteWidth,
    value: u16,
) -> OriginalZ80BusWrite {
    OriginalZ80BusWrite {
        source_pc,
        address,
        width,
        value,
    }
}

/// Guard the sound ROM.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard_sound_rom(rom: &Cartridge) -> Result<(), EmcLoaderError> {
    guard_code(
        rom,
        ORIGINAL_SOUND_WRAPPER_PC,
        12,
        "17b63739cb2e8e6cd50933b958789e6a0047a5561eab8e6836c538cb4a5d0a07",
    )?;
    guard_code(
        rom,
        ORIGINAL_SOUND_CALL_PC,
        22,
        "06c94b13f1abecc973e6e8f628648c4f03aca1a01533fe5a6aea11f98c8b5258",
    )?;
    guard_code(
        rom,
        ORIGINAL_Z80_BUS_SETUP_PC,
        98,
        "3ff4ecb14ddca5b50dc16fa06b660d1a2dacb3840bb7505825497207222a6530",
    )?;
    Ok(())
}

pub mod commands;
