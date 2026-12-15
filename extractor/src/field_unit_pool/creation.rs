//! Prepare a field-unit record at 0x043326.
//!
//! Select and clear a 140-byte slot, then fill its initial fields. The
//! operation ends before 0x02058A, leaving unit registration to the caller.

use super::FieldPoolError;

use crate::cartridge::Cartridge;

/// Original type table used by creation.
pub const ORIGINAL_TYPE_TABLE: usize = 0x06c5b4;

/// Field type count used to bound this operation.
pub const FIELD_TYPE_COUNT: usize = 27;
/// Field metadata bytes used by creation.
pub const FIELD_METADATA_BYTES: usize = 0x5c;

/// The field table is independent of the 19-entry map-object table.
/// Its 27 pointers refer to consecutive 92-byte records ending at the
/// pointer table itself (0x06C5B4). Check the actual source layout.
///
/// - `rom` The cartridge image from which to read.
/// - `kind` The entity, resource, or operation type.
///
/// Returns the computed index or count, or an error if the operation cannot complete.
pub fn original_field_metadata(rom: &Cartridge, kind: u16) -> Result<usize, FieldPoolError> {
    if usize::from(kind) >= FIELD_TYPE_COUNT {
        return Err(FieldPoolError::Invalid(
            "field-unit type exceeds metadata table",
        ));
    }
    let pointer = rom.long(ORIGINAL_TYPE_TABLE + 4 * usize::from(kind))? as usize;
    if pointer != 0x06bc00 + usize::from(kind) * FIELD_METADATA_BYTES {
        return Err(FieldPoolError::Invalid(
            "original field metadata pointer changed",
        ));
    }
    rom.slice(pointer, FIELD_METADATA_BYTES)?;
    Ok(pointer)
}
