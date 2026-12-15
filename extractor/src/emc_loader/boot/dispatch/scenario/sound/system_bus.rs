//! 68000 bus requests. Device grants and busy flags come from the caller.
use super::*;
use crate::cartridge::sha256_hex;

pub mod initialization;
pub use initialization::*;

/// Z80 reset port used by system bus.
pub const Z80_RESET_PORT: u32 = 0x00a1_1200;

/// Obtain the guard for the system bus.
///
/// - `rom` The cartridge image from which to read.
/// - `a` The first operand.
/// - `z` The z used by this operation.
/// - `sha` The sha used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard(rom: &Cartridge, a: usize, z: usize, sha: &str) -> Result<(), EmcLoaderError> {
    if sha256_hex(rom.slice(a, z - a)?) != sha {
        return Err(EmcLoaderError::Invalid(
            "original system bus routine changed",
        ));
    }
    Ok(())
}

/// Obtain the request for the system bus.
///
/// - `pc` The program counter at the operation.
///
/// Returns the request.
fn request(pc: usize) -> OriginalZ80BusWrite {
    write(
        pc,
        Z80_BUS_REQUEST_PORT,
        OriginalZ80WriteWidth::Word,
        0x0100,
    )
}
/// Release the system bus.
///
/// - `pc` The program counter at the operation.
///
/// Returns the release.
fn release(pc: usize) -> OriginalZ80BusWrite {
    write(pc, Z80_BUS_REQUEST_PORT, OriginalZ80WriteWidth::Word, 0)
}

/// Bus acquisition at 0x00150C completes at 0x151E once bit 0 clears.
/// While the bus is busy, the plan records only the request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusAcquire {
    /// The request stored for this bus acquire.
    pub request: OriginalZ80BusWrite,
    /// The wait program counter stored for this bus acquire.
    pub wait_pc: usize,
    /// Whether granted applies to this bus acquire.
    pub granted: bool,
}
/// Obtain the original bus acquire for the system bus.
///
/// - `rom` The cartridge image from which to read.
/// - `granted` Whether granted applies to this operation.
///
/// Returns the resulting `BusAcquire`, or an error if the operation cannot complete.
pub fn original_bus_acquire(rom: &Cartridge, granted: bool) -> Result<BusAcquire, EmcLoaderError> {
    guard(
        rom,
        0x00150c,
        0x001520,
        "3903f02f4bc93b169896ca96c60a361780bc9b195b2e1951cfe42f38707684ea",
    )?;
    Ok(BusAcquire {
        request: request(0x150c),
        wait_pc: 0x1514,
        granted,
    })
}
