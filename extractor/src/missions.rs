//! Read the 27 binary scenarios from the locally supplied cartridge image.
//!
//! Each scenario starts with three key+length+byte-array entries (keys 0..2),
//! then six key+word entries (keys 3..8), followed by typed records and the
//! word 0xFFFF. The extractor checks record boundaries and preserves the
//! payloads. The engine interprets them in
//! [`openburseg::mission::MissionDefinition::decode`].
//!
//! For the first 26 scenarios the exact end is independently constrained by
//! the next sorted resource pointer. For the final scenario, the first FF FF
//! after its verified header is the observed terminator; that inference is
//! explicitly separated from a proven external file-length value.

use crate::cartridge::Cartridge;
use crate::cartridge::RomError;
use crate::resources::Resource;

/// String field count used to bound this operation.
pub const STRING_FIELD_COUNT: usize = 3;
/// Scalar field count used to bound this operation.
pub const SCALAR_FIELD_COUNT: usize = 6;

/// Max last mission bytes used by missions.
const MAX_LAST_MISSION_BYTES: usize = 65_536;

/// The raw string field used by the missions module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawStringField {
    /// The key or lookup key to resolve.
    pub key: u16,
    /// Raw length-delimited byte sequence, including any padding or zeroes.
    pub bytes: Vec<u8>,
}

/// The scalar field used by the missions module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScalarField {
    /// The key or lookup key to resolve.
    pub key: u16,
    /// The value supplied for conversion or assignment.
    pub value: u16,
}

/// The mission used by the missions module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    /// The resource or item name to look up.
    pub name: String,
    /// The first position of the range.
    pub start: usize,
    /// The end of the range.
    pub end: usize,
    /// The strings stored for this mission.
    pub strings: [RawStringField; STRING_FIELD_COUNT],
    /// The scalars stored for this mission.
    pub scalars: [ScalarField; SCALAR_FIELD_COUNT],
    /// Original bytes after the verified prefix and before the 0xFFFF word.
    /// Typed record boundaries are available through `body_records()`,
    /// but this raw representation remains authoritative and lossless.
    pub opaque_body: Vec<u8>,
    /// True if end == independently identified next payload pointer.
    pub externally_bounded: bool,
}

impl Mission {
    /// Construct the mission from the supplied resource.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `resource` The resource used by this operation.
    ///
    /// Returns the resulting value, or an error if the cartridge data cannot be read.
    pub fn from_resource(rom: &Cartridge, resource: &Resource) -> Result<Self, RomError> {
        if !resource.name.starts_with("SCEN") || !resource.name.ends_with(".INI") {
            return Err(RomError::Invalid("not a named binary mission resource"));
        }
        let start = resource.data_offset;
        let mut cursor = start;
        let mut string_fields = Vec::with_capacity(STRING_FIELD_COUNT);
        for key in 0..STRING_FIELD_COUNT {
            if rom.word(cursor)? != key as u16 {
                return Err(RomError::Invalid("invalid mission string field key"));
            }
            let length = rom.word(cursor + 2)? as usize;
            cursor = cursor
                .checked_add(4)
                .ok_or(RomError::Invalid("mission offset overflow"))?;
            let raw = rom.slice(cursor, length)?.to_vec();
            cursor = cursor
                .checked_add(length)
                .ok_or(RomError::Invalid("mission offset overflow"))?;
            string_fields.push(RawStringField {
                key: key as u16,
                bytes: raw,
            });
        }
        let strings: [RawStringField; STRING_FIELD_COUNT] = string_fields
            .try_into()
            .map_err(|_| RomError::Invalid("mission string field count"))?;

        let mut scalar_fields = Vec::with_capacity(SCALAR_FIELD_COUNT);
        for key in STRING_FIELD_COUNT..(STRING_FIELD_COUNT + SCALAR_FIELD_COUNT) {
            if rom.word(cursor)? != key as u16 {
                return Err(RomError::Invalid("invalid mission scalar field key"));
            }
            scalar_fields.push(ScalarField {
                key: key as u16,
                value: rom.word(cursor + 2)?,
            });
            cursor = cursor
                .checked_add(4)
                .ok_or(RomError::Invalid("mission offset overflow"))?;
        }
        let scalars: [ScalarField; SCALAR_FIELD_COUNT] = scalar_fields
            .try_into()
            .map_err(|_| RomError::Invalid("mission scalar field count"))?;

        let upper = resource
            .next_payload_offset
            .unwrap_or(rom.len().min(start.saturating_add(MAX_LAST_MISSION_BYTES)));
        if upper <= cursor + 1 {
            return Err(RomError::Invalid("mission has no room for terminator"));
        }
        let remaining = rom.slice(cursor, upper - cursor)?;
        let sentinel_index = remaining
            .windows(2)
            .position(|w| w == [0xff, 0xff])
            .ok_or(RomError::Invalid("mission terminator 0xFFFF not found"))?;
        let sentinel_start = cursor + sentinel_index;
        let end = sentinel_start + 2;
        if resource.next_payload_offset.is_some_and(|next| end != next) {
            return Err(RomError::Invalid(
                "mission sentinel does not match the next resource start",
            ));
        }
        Ok(Self {
            name: resource.name.clone(),
            start,
            end,
            strings,
            scalars,
            opaque_body: rom.slice(cursor, sentinel_start - cursor)?.to_vec(),
            externally_bounded: resource.next_payload_offset == Some(end),
        })
    }

    /// Serialize the mission fields in input order, preserving the text encoding.
    ///
    /// Returns the resulting byte buffer, or an error if the cartridge data cannot be read.
    pub fn raw_bytes(&self) -> Result<Vec<u8>, RomError> {
        let mut bytes = Vec::new();
        for field in &self.strings {
            let length = u16::try_from(field.bytes.len())
                .map_err(|_| RomError::Invalid("mission string length exceeds u16"))?;
            bytes.extend_from_slice(&field.key.to_be_bytes());
            bytes.extend_from_slice(&length.to_be_bytes());
            bytes.extend_from_slice(&field.bytes);
        }
        for field in &self.scalars {
            bytes.extend_from_slice(&field.key.to_be_bytes());
            bytes.extend_from_slice(&field.value.to_be_bytes());
        }
        bytes.extend_from_slice(&self.opaque_body);
        bytes.extend_from_slice(&0xffff_u16.to_be_bytes());
        if bytes.len() != self.end - self.start {
            return Err(RomError::Invalid("mission roundtrip length mismatch"));
        }
        Ok(bytes)
    }

    /// Obtain the opaque start for the mission.
    ///
    /// Returns the opaque start.
    pub fn opaque_start(&self) -> usize {
        self.end - self.opaque_body.len() - 2
    }

    /// Parse the mission body into records of big-endian 16-bit words.
    /// The record widths must align with the terminator in all 27 missions.
    /// The engine interprets the payloads when it loads a scenario.
    ///
    /// Returns the resulting collection of `MissionRecord` records, or an error if the cartridge data cannot be read.
    pub fn body_records(&self) -> Result<Vec<MissionRecord>, RomError> {
        parse_body_records(&self.opaque_body, self.opaque_start())
    }
}

/// A contiguous record from the source ROM, including its absolute offset.
///
/// There is no implied gameplay meaning to `key` or `values`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionRecord {
    /// The offset from the start of the relevant region or record.
    pub offset: usize,
    /// The key or lookup key to resolve.
    pub key: u16,
    /// Source BE16 payload words, with no conversion or normalization.
    ///
    /// For key 0x0142, the first word is the number of *following* words.
    pub values: Vec<u16>,
}

/// Determine the payload length in 16-bit words for a mission record.
///
/// Keys 0x0142 and 0x0146 start with a count of the words that follow.
/// The format supports 0x0146 at 0x016530, though none of the 27 missions
/// use it. Other supported keys have fixed lengths. Reject unknown keys
/// to keep subsequent records aligned.
///
/// - `key` The key or lookup key to resolve.
/// - `next_word` The next word for this update.
///
/// Returns the computed index or count, or an error if the cartridge data cannot be read.
fn record_words(key: u16, next_word: Option<u16>) -> Result<usize, RomError> {
    let high = key >> 8;
    let low = key & 0xff;
    let width = match key {
        0x0142 | 0x0146 => 1usize
            .checked_add(usize::from(
                next_word.ok_or(RomError::Invalid("truncated counted mission record"))?,
            ))
            .ok_or(RomError::Invalid("mission record size overflow"))?,
        0x0153 => 1,
        0x0601 | 0x0607 | 0x0609 | 0x060a | 0x060d | 0x060f | 0x0610 | 0x0611 => 1,
        0x0947 => 3,
        0x0949 => 5,
        _ if (2..=5).contains(&high) && matches!(low, 0x42 | 0x43 | 0x4d | 0x51) => 1,
        _ if high == 7 && (1..=8).contains(&low) => 5,
        _ if high == 8 && ((1..=0x21).contains(&low) || (0x27..=0x29).contains(&low)) => 6,
        _ if high == 10 && (1..=15).contains(&low) => 4,
        _ => return Err(RomError::Invalid("unknown mission record type")),
    };
    Ok(width)
}

/// Decode a complete, word-aligned mission body; retains source offsets.
///
/// This has an intentionally strict grammar limited to observed ROM keys,
/// and rejects any trailing bytes or partial records.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
/// - `start_offset` The start offset used to locate, size, or bound the operation.
///
/// Returns the resulting collection of `MissionRecord` records, or an error if the cartridge data cannot be read.
pub fn parse_body_records(
    bytes: &[u8],
    start_offset: usize,
) -> Result<Vec<MissionRecord>, RomError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(RomError::Invalid("odd-length mission body"));
    }
    let mut records = Vec::new();
    let mut cursor = 0;
    while cursor < bytes.len() {
        if cursor + 2 > bytes.len() {
            return Err(RomError::Invalid("truncated mission record key"));
        }
        let key = u16::from_be_bytes([bytes[cursor], bytes[cursor + 1]]);
        let following = bytes
            .get(cursor + 2..cursor + 4)
            .map(|b| u16::from_be_bytes([b[0], b[1]]));
        let word_count = record_words(key, following)?;
        let length = word_count
            .checked_mul(2)
            .and_then(|n| n.checked_add(2))
            .ok_or(RomError::Invalid("mission record size overflow"))?;
        let end = cursor
            .checked_add(length)
            .ok_or(RomError::Invalid("mission record offset overflow"))?;
        let payload = bytes
            .get(cursor + 2..end)
            .ok_or(RomError::Invalid("truncated mission record payload"))?;
        let values = payload
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        let offset = start_offset
            .checked_add(cursor)
            .ok_or(RomError::Invalid("mission record absolute offset overflow"))?;
        records.push(MissionRecord {
            offset,
            key,
            values,
        });
        cursor = end;
    }
    Ok(records)
}
