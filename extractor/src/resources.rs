//! Resource directory layout for the European cartridge.
//!
//! 37 records at 0x052C2C..0x052D54 contain alternating BE32 name and
//! payload pointers. The pointer addresses and table bounds were obtained by
//! inspecting the user's ROM, not external game data. Some payloads are text
//! and others are binary 'FORM' or compiled mission data.

use crate::cartridge::Cartridge;
use crate::cartridge::RomError;

/// Directory start used by resources.
pub const DIRECTORY_START: usize = 0x052c2c;
/// Directory end used by resources.
pub const DIRECTORY_END: usize = 0x052d54;
/// Directory entries used by resources.
pub const DIRECTORY_ENTRIES: usize = (DIRECTORY_END - DIRECTORY_START) / 8;

/// The resource used by the resources module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    /// The resource or item name to look up.
    pub name: String,
    /// Directory offset recorded for this resource.
    pub directory_offset: usize,
    /// Name offset recorded for this resource.
    pub name_offset: usize,
    /// Data offset recorded for this resource.
    pub data_offset: usize,
    /// Next *known* payload start, not proof of the exact resource file size.
    pub next_payload_offset: Option<usize>,
}

/// Obtain the cstring for the resources.
///
/// - `rom` The cartridge image from which to read.
/// - `position` The position at which to perform the operation.
/// - `max_len` The max length used to locate, size, or bound the operation.
///
/// Returns the resulting text, or an error if the cartridge data cannot be read.
fn cstring(rom: &Cartridge, position: usize, max_len: usize) -> Result<String, RomError> {
    let mut bytes = Vec::new();
    for index in 0..max_len {
        let byte = rom.byte(position + index)?;
        if byte == 0 {
            let printable = bytes.iter().all(|c| (0x20..=0x7e).contains(c));
            if printable && !bytes.is_empty() {
                return Ok(String::from_utf8(bytes).expect("checked ASCII"));
            }
            return Err(RomError::Invalid("non-ASCII resource name"));
        }
        bytes.push(byte);
    }
    Err(RomError::Invalid("unterminated resource name"))
}

/// Obtain the directory for the resources.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns the resulting collection of `Resource` records, or an error if the cartridge data cannot be read.
pub fn directory(rom: &Cartridge) -> Result<Vec<Resource>, RomError> {
    let mut result = Vec::with_capacity(DIRECTORY_ENTRIES);
    for offset in (DIRECTORY_START..DIRECTORY_END).step_by(8) {
        let name_offset = rom.long(offset)? as usize;
        let data_offset = rom.long(offset + 4)? as usize;
        if data_offset >= rom.len() {
            return Err(RomError::Invalid("resource data pointer is outside ROM"));
        }
        let name = cstring(rom, name_offset, 48)?;
        result.push(Resource {
            name,
            directory_offset: offset,
            name_offset,
            data_offset,
            next_payload_offset: None,
        });
    }

    let mut addresses: Vec<usize> = result.iter().map(|r| r.data_offset).collect();
    addresses.sort_unstable();
    addresses.dedup();
    if addresses.len() != result.len() {
        return Err(RomError::Invalid("duplicate resource payload pointers"));
    }
    for entry in &mut result {
        entry.next_payload_offset = addresses
            .iter()
            .copied()
            .find(|&address| address > entry.data_offset);
    }
    Ok(result)
}

/// Raw byte span from a file pointer up to the next known payload pointer.
/// It can include trailing padding and is not a verified original file size.
///
/// - `rom` The cartridge image from which to read.
/// - `resource` The resource used by this operation.
///
/// Returns the populated output array, or an error if the cartridge data cannot be read.
pub fn bounded_payload<'a>(rom: &'a Cartridge, resource: &Resource) -> Result<&'a [u8], RomError> {
    let next = resource
        .next_payload_offset
        .ok_or(RomError::Invalid("last resource has no proven end pointer"))?;
    rom.slice(resource.data_offset, next - resource.data_offset)
}
