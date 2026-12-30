//! File-relative structural parsers for original game data formats.
//! No absolute memory addresses are needed to interpret these files.
use crate::assets::{AssetError, Result};

/// The reader used by the resources module.
struct Reader<'a> {
    /// The data to process.
    data: &'a [u8],
    /// The position stored for this reader.
    pos: usize,
}
impl<'a> Reader<'a> {
    /// Construct the reader with the supplied initial state.
    ///
    /// - `data` The data to process.
    ///
    /// Returns the constructed reader.
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    /// Obtain the take for the reader.
    ///
    /// - `n` The number of items to process.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| AssetError::invalid("asset length overflow"))?;
        let out = self
            .data
            .get(self.pos..end)
            .ok_or_else(|| AssetError::invalid("truncated asset"))?;
        self.pos = end;
        Ok(out)
    }
    /// Obtain the word for the reader.
    ///
    /// Returns the resulting 16-bit word, or an error if the operation cannot complete.
    fn word(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    /// Obtain the long for the reader.
    ///
    /// Returns the resulting 32-bit value, or an error if the operation cannot complete.
    fn long(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }
    /// Obtain the expect for the reader.
    ///
    /// - `b` The second operand.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn expect(&mut self, b: &[u8]) -> Result<()> {
        if self.take(b.len())? != b {
            return Err(AssetError::invalid("unexpected asset signature"));
        }
        Ok(())
    }
    /// Check the done condition for the reader.
    ///
    /// Returns whether the done test or action succeeded.
    fn done(&self) -> bool {
        self.pos == self.data.len()
    }
}
/// The values stored in a scenario record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioRecord {
    /// The key or lookup key to resolve.
    pub key: u16,
    /// The values stored for this scenario record.
    pub values: Vec<u16>,
}
/// The scenario used by the resources module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    /// The strings stored for this scenario.
    pub strings: [Vec<u8>; 3],
    /// The scalars stored for this scenario.
    pub scalars: [u16; 6],
    /// The records stored for this scenario.
    pub records: Vec<ScenarioRecord>,
}
/// Record the width.
///
/// - `key` The key or lookup key to resolve.
///
/// Returns the width if available, or an error if the operation fails.
fn record_width(key: u16) -> Result<Option<usize>> {
    let high = key >> 8;
    let low = key & 255;
    Ok(match key {
        0x0142 | 0x0146 => None,
        0x0153 | 0x0601 | 0x0607 | 0x0609 | 0x060a | 0x060d | 0x060f | 0x0610 | 0x0611 => Some(1),
        0x0947 => Some(3),
        0x0949 => Some(5),
        _ if high == 7 && (1..=8).contains(&low) => Some(5),
        _ if high == 8 && ((1..=0x21).contains(&low) || (0x27..=0x29).contains(&low)) => Some(6),
        _ if high == 10 && (1..=15).contains(&low) => Some(4),
        _ => {
            return Err(AssetError::invalid(format!(
                "unknown scenario record {key:04x}"
            )))
        }
    })
}
impl Scenario {
    /// Decode the scenario.
    ///
    /// - `data` The data to process.
    ///
    /// Returns the scenario on success, or the error that prevented it from being created.
    pub fn decode(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let mut strings = [Vec::new(), Vec::new(), Vec::new()];
        for (i, v) in strings.iter_mut().enumerate() {
            if r.word()? != i as u16 {
                return Err(AssetError::invalid("scenario string field order"));
            }
            let n = usize::from(r.word()?);
            *v = r.take(n)?.to_vec();
        }
        let mut scalars = [0; 6];
        for (i, v) in scalars.iter_mut().enumerate() {
            if r.word()? != i as u16 + 3 {
                return Err(AssetError::invalid("scenario scalar field order"));
            }
            *v = r.word()?;
        }
        let mut records = Vec::new();
        loop {
            let key = r.word()?;
            if key == 0xffff {
                break;
            }
            // An owner declaration consumes four keys. Only the first
            // family selects the house; subsequent low bytes select the
            // fields. Unknown subtypes consume no value in this group.
            if (2..=5).contains(&(key >> 8)) {
                for i in 0..4 {
                    let key = if i == 0 { key } else { r.word()? };
                    if key == 0xffff {
                        return Err(AssetError::invalid("truncated owner group"));
                    }
                    let values = if matches!(key & 255, 0x42 | 0x43 | 0x4d | 0x51) {
                        vec![r.word()?]
                    } else {
                        vec![]
                    };
                    records.push(ScenarioRecord { key, values });
                }
                continue;
            }
            let mut values = Vec::new();
            let n = match record_width(key)? {
                Some(n) => n,
                None => {
                    let n = r.word()?;
                    values.push(n);
                    usize::from(n)
                }
            };
            let words = r.take(2 * n)?;
            values.extend(
                words
                    .chunks_exact(2)
                    .map(|b| u16::from_be_bytes([b[0], b[1]])),
            );
            records.push(ScenarioRecord { key, values });
        }
        if !r.done() {
            return Err(AssetError::invalid(
                "trailing scenario data after terminator",
            ));
        }
        Ok(Self {
            strings,
            scalars,
            records,
        })
    }
    /// Obtain the encode for the scenario.
    ///
    /// Returns the resulting byte buffer, or an error if the operation cannot complete.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        for (i, v) in self.strings.iter().enumerate() {
            let len = u16::try_from(v.len())
                .map_err(|_| AssetError::invalid("scenario string too long"))?;
            out.extend((i as u16).to_be_bytes());
            out.extend(len.to_be_bytes());
            out.extend(v);
        }
        for (i, v) in self.scalars.iter().enumerate() {
            out.extend((i as u16 + 3).to_be_bytes());
            out.extend(v.to_be_bytes());
        }
        for record in &self.records {
            out.extend(record.key.to_be_bytes());
            for v in &record.values {
                out.extend(v.to_be_bytes());
            }
        }
        out.extend(0xffffu16.to_be_bytes());
        if Self::decode(&out)? != *self {
            return Err(AssetError::invalid("invalid scenario record shape"));
        }
        Ok(out)
    }
}
/// The EMC script used by the resources module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmcScript {
    /// The order to assign or inspect.
    pub order: Vec<u16>,
    /// The bytecode stored for this EMC script.
    pub bytecode: Vec<u8>,
}
impl EmcScript {
    /// Decode the EMC script.
    ///
    /// - `data` The data to process.
    ///
    /// Returns the EMC script on success, or the error that prevented it from being created.
    pub fn decode(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        r.expect(b"FORM")?;
        let size = r.long()? as usize;
        if size.checked_add(4) != Some(data.len()) {
            return Err(AssetError::invalid("EMC FORM size mismatch"));
        }
        r.expect(b"EMC2ORDR")?;
        let n = r.long()? as usize;
        if n == 0 || !n.is_multiple_of(2) {
            return Err(AssetError::invalid("EMC order table size"));
        }
        let order = r
            .take(n)?
            .chunks_exact(2)
            .map(|b| u16::from_be_bytes([b[0], b[1]]))
            .collect();
        r.expect(b"DATA")?;
        let n = r.long()? as usize;
        let bytecode = r.take(n)?.to_vec();
        r.expect(&[255; 4])?;
        if !r.done() {
            return Err(AssetError::invalid("trailing EMC bytes"));
        }
        Ok(Self { order, bytecode })
    }
}
/// The ini section used by the resources module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniSection {
    /// The resource or item name to look up.
    pub name: String,
    /// The entries stored for this ini section.
    pub entries: Vec<(String, String)>,
}
/// The ini used by the resources module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ini {
    /// The sections stored for this ini.
    pub sections: Vec<IniSection>,
}
impl Ini {
    /// Decode the ini.
    ///
    /// - `data` The data to process.
    ///
    /// Returns the ini on success, or the error that prevented it from being created.
    pub fn decode(data: &[u8]) -> Result<Self> {
        // The standalone text files omit the original NUL and alignment
        // padding; Latin-1-style decoding preserves each original byte.
        if data.contains(&0) {
            return Err(AssetError::invalid("embedded NUL in INI asset"));
        }
        let text: String = data.iter().map(|&b| char::from(b)).collect();
        let mut sections: Vec<IniSection> = Vec::new();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                sections.push(IniSection {
                    name: name.trim().to_owned(),
                    entries: vec![],
                });
            } else if let Some((key, value)) = line.split_once('=') {
                if let Some(section) = sections.last_mut() {
                    section
                        .entries
                        .push((key.trim().to_owned(), value.trim().to_owned()));
                }
            }
        }
        if sections.is_empty() {
            return Err(AssetError::invalid("INI has no sections"));
        }
        Ok(Self { sections })
    }
    /// Obtain the section for the ini.
    ///
    /// - `name` The resource or item name to look up.
    ///
    /// Returns the section if it is available.
    pub fn section(&self, name: &str) -> Option<&IniSection> {
        self.sections
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scenario_is_lossless_and_requires_a_valid_terminator() {
        let s = Scenario {
            strings: [b"test\0".to_vec(), vec![0, 1], vec![0]],
            scalars: [1, 2, 3, 4, 5, 6],
            records: vec![
                ScenarioRecord {
                    key: 0x0142,
                    values: vec![2, 0xffff, 4],
                },
                ScenarioRecord {
                    key: 0x0701,
                    values: vec![1, 2, 3, 4, 5],
                },
            ],
        };
        let data = s.encode().unwrap();
        assert_eq!(Scenario::decode(&data).unwrap(), s);
        assert!(Scenario::decode(&data[..data.len() - 1]).is_err());
        let mut trailing = data;
        trailing.push(0);
        assert!(Scenario::decode(&trailing).is_err());

        let mut grouped = s;
        grouped.records.extend([
            ScenarioRecord {
                key: 0x0242,
                values: vec![37],
            },
            ScenarioRecord {
                key: 0x0243,
                values: vec![811],
            },
            ScenarioRecord {
                key: 0x0241,
                values: vec![],
            },
            ScenarioRecord {
                key: 0x0251,
                values: vec![1947],
            },
        ]);
        assert_eq!(
            Scenario::decode(&grouped.encode().unwrap()).unwrap(),
            grouped
        );
        let misplaced = grouped.records[2].values.pop().unwrap();
        let key = std::mem::replace(&mut grouped.records[3].key, misplaced);
        grouped.records[3].values.insert(0, key);
        assert_eq!(
            grouped.encode().unwrap_err().to_string(),
            "invalid scenario record shape"
        );
    }
    #[test]
    fn emc_container_validates_its_exact_file_length() {
        let mut data =
            // provenance: Authored EMC container with an extra trailer tests exact length rejection.
            b"FORM\0\0\0\0EMC2ORDR\0\0\0\x02\0\x01DATA\0\0\0\x02\x20\x00\xff\xff\xff\xff".to_vec();
        let size = (data.len() - 4) as u32;
        data[4..8].copy_from_slice(&size.to_be_bytes());
        let module = EmcScript::decode(&data).unwrap();
        assert_eq!(module.order, [1]);
        assert_eq!(module.bytecode, [0x20, 0]);
        data.push(0);
        assert!(EmcScript::decode(&data).is_err());
    }
    #[test]
    fn ini_preserves_entry_order_and_repeated_keys() {
        let parsed = Ini::decode(b"comment\r\n[House]\r\nName=Alpha\r\nName=Beta\r\n").unwrap();
        assert_eq!(
            parsed.section("house").unwrap().entries,
            [
                ("Name".into(), "Alpha".into()),
                ("Name".into(), "Beta".into())
            ]
        );
        assert!(Ini::decode(b"[a]\0").is_err());
    }

    #[test]
    fn scenario_decoder_distinguishes_field_order_unknown_records_and_incomplete_owner_groups() {
        let assets = crate::test_fixtures::assets();
        let scenario = assets.scenarios.values().next().unwrap();
        let original = scenario.encode().unwrap();
        let scalar_start = scenario
            .strings
            .iter()
            .map(|text| 4 + text.len())
            .sum::<usize>();
        let record_start = scalar_start + 4 * scenario.scalars.len();
        for (index, word, message) in [
            (0, 0x0403u16, "scenario string field order"),
            (scalar_start, 0x0307, "scenario scalar field order"),
            (record_start, 0x5482, "unknown scenario record 5482"),
            (record_start + 8, 0xffff, "truncated owner group"),
        ] {
            let mut invalid = original.clone();
            invalid[index..index + 2].copy_from_slice(&word.to_be_bytes());
            let error = Scenario::decode(&invalid).unwrap_err();
            assert_eq!(error.to_string(), message);
        }
        let mut invalid = scenario.clone();
        invalid.records[0].values.clear();
        assert!(invalid.encode().is_err());
    }

    #[test]
    fn emc_decoder_checks_signature_alignment_and_exact_eof_independently() {
        let mut data = b"FORM".to_vec();
        data.extend(0u32.to_be_bytes());
        data.extend_from_slice(b"EMC2ORDR");
        data.extend(2u32.to_be_bytes());
        data.extend(0u16.to_be_bytes());
        data.extend_from_slice(b"DATA");
        data.extend(2u32.to_be_bytes());
        data.extend(0x4801u16.to_be_bytes());
        data.extend([255; 4]);
        data.push(0xa7);
        let size = (data.len() - 4) as u32;
        data[4..8].copy_from_slice(&size.to_be_bytes());
        assert_eq!(
            EmcScript::decode(&data).unwrap_err().to_string(),
            "trailing EMC bytes"
        );
        data[19] = 3;
        assert_eq!(
            EmcScript::decode(&data).unwrap_err().to_string(),
            "EMC order table size"
        );
        data[0] = b'X';
        assert_eq!(
            EmcScript::decode(&data).unwrap_err().to_string(),
            "unexpected asset signature"
        );
        assert_eq!(
            Ini::decode(b"ignored=57\n").unwrap_err().to_string(),
            "INI has no sections"
        );
    }
}
