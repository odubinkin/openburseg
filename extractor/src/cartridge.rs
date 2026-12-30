//! Bounded reads from the unmodified European Mega Drive cartridge dump.
pub(crate) use openburseg::assets::sha256_hex;
use std::{fmt, fs::File, io::Read, path::Path};

/// Required size of a raw cartridge dump in bytes.
const ROM_BYTES: usize = 1 << 20;

#[cfg(test)]
pub(crate) fn local_stock_rom() -> Cartridge {
    use std::path::PathBuf;

    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let rom = std::env::var_os("OPENBURSEG_TEST_ROM")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("rom/Dune II - The Battle for Arrakis (Europe).md"));
    Cartridge::load(checkout.join(rom)).unwrap()
}

#[cfg(test)]
pub(crate) fn assert_distinct_from_stock(fixtures: impl IntoIterator<Item = Vec<u8>>) {
    use std::{collections::BTreeMap, fs};

    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/asset-manifest.tsv");
    let data = fs::read_to_string(manifest).unwrap();
    let mut rows = data.lines();
    assert_eq!(rows.next(), Some("asset\tbytes\tsha256"));
    let stock: BTreeMap<_, _> = rows
        .map(|row| {
            let (name, dimensions) = row.split_once('\t').unwrap();
            let (size, hash) = dimensions.split_once('\t').unwrap();
            ((size.parse::<usize>().unwrap(), hash), name)
        })
        .collect();
    assert!(!stock.is_empty());
    for bytes in fixtures {
        let hash = sha256_hex(&bytes);
        if let Some(name) = stock.get(&(bytes.len(), hash.as_str())) {
            panic!("generated fixture matches stock resource {name}");
        }
    }
}

/// Errors encountered while opening or reading a supported cartridge dump.
#[derive(Debug)]
pub enum RomError {
    /// An I/O operation failed.
    Io(std::io::Error),
    /// The input failed validation.
    Invalid(&'static str),
    /// A requested ROM range exceeds the loaded byte image.
    OutOfBounds {
        /// Absolute byte offset in the ROM.
        offset: usize,
        /// Length of the available ROM image in bytes.
        len: usize,
    },
}
impl fmt::Display for RomError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Invalid(reason) => write!(f, "invalid Mega Drive ROM: {reason}"),
            Self::OutOfBounds { offset, len } => {
                write!(f, "ROM address 0x{offset:06X} is outside {len} bytes")
            }
        }
    }
}
impl From<std::io::Error> for RomError {
    /// Convert the supplied value into this type.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed ROM error.
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

/// A validated, in-memory copy of a raw Mega Drive cartridge image.
pub struct Cartridge {
    /// Exact bytes read from the cartridge file.
    bytes: Vec<u8>,
}

impl Cartridge {
    #[cfg(test)]
    pub(crate) fn from_test_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    /// Read a raw cartridge dump and validate its size and Sega header.
    ///
    /// - `path` Path to the raw 1 MiB cartridge file.
    ///
    /// Returns the loaded cartridge or an I/O or validation error.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, RomError> {
        let mut bytes = Vec::with_capacity(ROM_BYTES);
        File::open(path)?
            .take((ROM_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        Self::from_bytes(bytes)
    }

    /// Validate a raw cartridge image from disk or a browser file selection.
    /// - `bytes` The complete raw ROM.
    /// Returns the cartridge or a size or header error.
    pub(crate) fn from_bytes(bytes: Vec<u8>) -> Result<Self, RomError> {
        if bytes.len() != ROM_BYTES {
            return Err(RomError::Invalid("expected a 1 MiB raw cartridge image"));
        }
        if &bytes[0x100..0x104] != b"SEGA" {
            return Err(RomError::Invalid("missing SEGA header signature at 0x100"));
        }
        Ok(Self { bytes })
    }

    /// Measure the loaded cartridge data.
    ///
    /// Returns the ROM size in bytes.
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Borrow a contiguous range from the cartridge image.
    ///
    /// - `offset` Absolute byte offset in the ROM.
    /// - `length` Requested byte count.
    ///
    /// Returns the borrowed bytes or an error if the range exceeds the image.
    pub fn slice(&self, offset: usize, length: usize) -> Result<&[u8], RomError> {
        let end = offset.checked_add(length).ok_or(RomError::OutOfBounds {
            offset,
            len: self.len(),
        })?;
        self.bytes.get(offset..end).ok_or(RomError::OutOfBounds {
            offset,
            len: self.len(),
        })
    }

    /// Read one byte at an absolute ROM offset.
    ///
    /// - `offset` Byte address within the raw ROM.
    ///
    /// Returns the stored byte or an out-of-bounds error.
    pub fn byte(&self, offset: usize) -> Result<u8, RomError> {
        Ok(self.slice(offset, 1)?[0])
    }

    /// Decode one big-endian word from consecutive ROM bytes.
    ///
    /// - `offset` Byte address of the high byte.
    ///
    /// Returns the 16-bit word or an out-of-bounds error.
    pub fn word(&self, offset: usize) -> Result<u16, RomError> {
        let v = self.slice(offset, 2)?;
        Ok(u16::from_be_bytes([v[0], v[1]]))
    }

    /// Decode one big-endian long word from consecutive ROM bytes.
    ///
    /// - `offset` Byte address of the most significant byte.
    ///
    /// Returns the 32-bit word or an out-of-bounds error.
    pub fn long(&self, offset: usize) -> Result<u32, RomError> {
        let v = self.slice(offset, 4)?;
        Ok(u32::from_be_bytes([v[0], v[1], v[2], v[3]]))
    }

    /// Check a region of the local dump without embedding its contents.
    ///
    /// - `offset` Start of the region in bytes.
    /// - `length` Number of bytes in the region.
    /// - `expected` Lowercase SHA-256 digest for the supported revision.
    ///
    /// Returns whether the digest matches, or a bounds error.
    pub fn matches_region(
        &self,
        offset: usize,
        length: usize,
        expected: &str,
    ) -> Result<bool, RomError> {
        Ok(sha256_hex(self.slice(offset, length)?) == expected)
    }

    /// Identify the full cartridge dump by its SHA-256 digest.
    ///
    /// Returns the lowercase hexadecimal digest.
    pub fn sha256(&self) -> String {
        sha256_hex(&self.bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_big_endian_values_and_rejects_out_of_bounds_ranges() {
        let cart = Cartridge {
            bytes: vec![0x01, 0x23, 0x45, 0x67],
        };
        assert_eq!(cart.byte(3).unwrap(), 0x67);
        assert_eq!(cart.word(2).unwrap(), 0x4567);
        assert_eq!(cart.long(0).unwrap(), 0x0123_4567);
        assert_eq!(cart.slice(4, 0).unwrap(), &[]);
        assert!(matches!(
            cart.byte(4),
            Err(RomError::OutOfBounds { offset: 4, len: 4 })
        ));
        assert!(matches!(
            cart.word(3),
            Err(RomError::OutOfBounds { offset: 3, len: 4 })
        ));
        assert!(matches!(
            cart.long(usize::MAX),
            Err(RomError::OutOfBounds {
                offset: usize::MAX,
                len: 4
            })
        ));
    }

    #[test]
    fn checks_only_the_requested_region_and_rejects_truncation() {
        let cart = Cartridge {
            bytes: b"-abc+".to_vec(),
        };
        let expected = sha256_hex(b"abc");
        assert!(cart.matches_region(1, 3, &expected).unwrap());
        assert!(!cart.matches_region(2, 3, &expected).unwrap());
        assert!(matches!(
            cart.matches_region(3, 3, &expected),
            Err(RomError::OutOfBounds { .. })
        ));
    }

    #[test]
    fn revision_digest_matches_standard_single_and_multiple_block_vectors() {
        for (data, expected) in [
            (
                &b""[..],
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                &b"abc"[..],
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                &b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"[..],
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
        ] {
            assert_eq!(sha256_hex(data), expected);
        }
    }
}
