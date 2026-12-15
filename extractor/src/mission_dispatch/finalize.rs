//! CPU-side continuation of the scenario loader after its INI terminator.
//! Device-facing calls are represented as explicit commands/wait boundaries.

use crate::cartridge::sha256_hex;
use crate::cartridge::Cartridge;
use crate::mission_intro::display_setup::vdp::VdpBusWrite;
use crate::mission_intro::display_setup::vdp::VdpWidth;
use crate::ram::GenesisRam;
use crate::ram::RAM_START;
pub mod pools;
pub mod runtime;

pub mod video;

/// Failures that can occur during finalize processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The input failed validation.
    Invalid(&'static str),
    /// Failure caused by source.
    Source(String),
}
impl std::fmt::Display for Error {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) => write!(f, "{s}"),
            Self::Source(s) => write!(f, "{s}"),
        }
    }
}
/// Implement the shared error conversion for each listed source type.
macro_rules! convert {($($ty:path),*)=>{$(impl From<$ty> for Error {fn from(e:$ty)->Self{Self::Source(e.to_string())}})*}}
convert!(
    crate::cartridge::RomError,
    crate::ram::RamError,
    crate::rom_cpu::OriginalCpuError,
    crate::map_lookup::MapLookupError,
    crate::linked_nodes::LinkedNodesError,
    crate::field_unit_pool::FieldPoolError,
    crate::mission_intro::MissionIntroError,
    crate::emc_loader::EmcLoaderError,
    crate::family7_pool::Family7PoolError,
    crate::unit_predicate::PredicateError
);
impl From<crate::family9::dynamic::Error> for Error {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed error.
    fn from(e: crate::family9::dynamic::Error) -> Self {
        Self::Source(e.to_string())
    }
}
/// Obtain the guard for the finalize.
///
/// - `rom` The cartridge image from which to read.
/// - `start` The first position of the range.
/// - `end` The end of the range.
/// - `sha` The sha used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard(rom: &Cartridge, start: usize, end: usize, sha: &str) -> Result<(), Error> {
    if sha256_hex(rom.slice(start, end - start)?) != sha {
        return Err(Error::Source(format!(
            "original source changed at 0x{start:06X}"
        )));
    }
    Ok(())
}
/// Obtain the bus for the finalize.
///
/// - `a` The first operand.
///
/// Returns the bus.
fn bus(a: u32) -> u32 {
    a & 0xffffff
}
/// Obtain the short for the finalize.
///
/// - `w` The w used by this operation.
///
/// Returns the short.
fn short(w: u16) -> u32 {
    w as i16 as i32 as u32
}
/// Obtain the byte for the finalize.
///
/// - `r` A `GenesisRam` value supplied to the byte operation.
/// - `a` The first operand.
///
/// Returns the resulting byte, or an error if the operation cannot complete.
fn byte(r: &GenesisRam, a: u32) -> Result<u8, Error> {
    Ok(r.slice(bus(a), 1)?[0])
}
/// Obtain the word for the finalize.
///
/// - `r` A `GenesisRam` value supplied to the word operation.
/// - `a` The first operand.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
fn word(r: &GenesisRam, a: u32) -> Result<u16, Error> {
    Ok(r.read_word(bus(a))?)
}
/// Obtain the long for the finalize.
///
/// - `r` A `GenesisRam` value supplied to the long operation.
/// - `a` The first operand.
///
/// Returns the resulting 32-bit value, or an error if the operation cannot complete.
fn long(r: &GenesisRam, a: u32) -> Result<u32, Error> {
    Ok(r.read_long(bus(a))?)
}
/// Obtain the mapped for the finalize.
///
/// - `rom` The cartridge image from which to read.
/// - `r` A `GenesisRam` value supplied to the mapped operation.
/// - `a` The first operand.
/// - `n` The number of items to process.
///
/// Returns the resulting byte buffer, or an error if the operation cannot complete.
fn mapped(rom: &Cartridge, r: &GenesisRam, a: u32, n: usize) -> Result<Vec<u8>, Error> {
    let a = bus(a);
    if a >= RAM_START {
        Ok(r.slice(a, n)?.to_vec())
    } else {
        Ok(rom.slice(a as usize, n)?.to_vec())
    }
}
/// Obtain the mapped word for the finalize.
///
/// - `rom` The cartridge image from which to read.
/// - `r` A `GenesisRam` value supplied to the mapped word operation.
/// - `a` The first operand.
///
/// Returns the resulting 16-bit word, or an error if the operation cannot complete.
fn mapped_word(rom: &Cartridge, r: &GenesisRam, a: u32) -> Result<u16, Error> {
    if a & 1 != 0 {
        return Err(Error::Invalid("odd original word address"));
    }
    let b = mapped(rom, r, a, 2)?;
    Ok(u16::from_be_bytes([b[0], b[1]]))
}
