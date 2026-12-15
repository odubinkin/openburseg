//! Process family-nine records in sequence. A complete record
//! commits its RAM and VDP trace together; an unsupported nested call
//! rolls back the entire record and identifies the original boundary.

use crate::cartridge::sha256_hex;
use crate::cartridge::Cartridge;

pub mod animation;
pub mod terrain;

/// Failures that can occur during dynamic processing.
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
macro_rules! from_error{($($ty:path),*)=>{$(impl From<$ty> for Error{fn from(e:$ty)->Self{Self::Source(e.to_string())}})*}}
from_error!(
    crate::cartridge::RomError,
    crate::ram::RamError,
    crate::rom_cpu::OriginalCpuError,
    crate::map_lookup::MapLookupError,
    crate::unit_creation::UnitCreationError,
    crate::unit_metadata::UnitMetadataError,
    crate::linked_nodes::LinkedNodesError,
    crate::unit_predicate::PredicateError,
    crate::family7_pool::Family7PoolError,
    crate::field_unit_pool::FieldPoolError,
    crate::map_object_pool::MapObjectPoolError
);

/// Obtain the guard for the dynamic.
///
/// - `rom` The cartridge image from which to read.
/// - `start` The first position of the range.
/// - `end` The end of the range.
/// - `sha` The sha used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(super) fn guard(rom: &Cartridge, start: usize, end: usize, sha: &str) -> Result<(), Error> {
    if sha256_hex(rom.slice(start, end - start)?) != sha {
        return Err(Error::Invalid("original family-9 CPU source changed"));
    }
    Ok(())
}
/// Obtain the metadata for the dynamic.
///
/// - `rom` The cartridge image from which to read.
/// - `kind` The entity, resource, or operation type.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
pub(crate) fn metadata(rom: &Cartridge, kind: u16) -> Result<usize, Error> {
    if kind >= 19 {
        return Err(Error::Invalid("map type outside 19-entry metadata table"));
    }
    let p = rom.long(0x6b94c + usize::from(kind) * 4)? as usize;
    if p != 0x6afa6 + usize::from(kind) * 102 {
        return Err(Error::Invalid("map metadata pointer changed"));
    }
    rom.slice(p, 102)?;
    Ok(p)
}
