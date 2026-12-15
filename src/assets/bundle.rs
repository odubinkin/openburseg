//! Portable named-resource archive for asynchronous browser delivery.
//! The format contains individual extracted resources, not an address space.
use super::{AssetError, MemoryAssets, Result};

/// Magic used by bundle.
pub const MAGIC: &[u8; 8] = b"D2PACK1\0";
/// Max bundle bytes used by bundle.
pub const MAX_BUNDLE_BYTES: usize = 32 * 1024 * 1024;
/// Max files used by bundle.
const MAX_FILES: u32 = 8192;
/// Max name used by bundle.
const MAX_NAME: usize = 512;

/// Obtain the bad for the bundle.
///
/// - `reason` Cause recorded in the error or status report.
///
/// Returns the bad.
fn bad(reason: &str) -> AssetError {
    AssetError::invalid(format!("invalid asset bundle: {reason}"))
}
/// Obtain the take for the bundle.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
/// - `len` The number of elements to read or process.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn take<'a>(bytes: &mut &'a [u8], len: usize) -> Result<&'a [u8]> {
    let (head, tail) = bytes
        .split_at_checked(len)
        .ok_or_else(|| bad("truncated entry"))?;
    *bytes = tail;
    Ok(head)
}
/// Obtain the long for the bundle.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the resulting 32-bit value, or an error if the operation cannot complete.
fn long(bytes: &mut &[u8]) -> Result<u32> {
    Ok(u32::from_le_bytes(take(bytes, 4)?.try_into().unwrap()))
}
/// Decode the bundle.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the bundle on success, or the error that prevented it from being created.
pub fn decode(mut bytes: &[u8]) -> Result<MemoryAssets> {
    if bytes.len() > MAX_BUNDLE_BYTES || take(&mut bytes, MAGIC.len())? != MAGIC {
        return Err(bad("size or signature"));
    }
    let count = long(&mut bytes)?;
    if count == 0 || count > MAX_FILES {
        return Err(bad("file count"));
    }
    let mut assets = MemoryAssets::default();
    for _ in 0..count {
        let name_len = usize::from(u16::from_le_bytes(take(&mut bytes, 2)?.try_into().unwrap()));
        let len = long(&mut bytes)? as usize;
        if name_len == 0 || name_len > MAX_NAME || len > super::MAX_ASSET_BYTES {
            return Err(bad("entry size"));
        }
        let name =
            std::str::from_utf8(take(&mut bytes, name_len)?).map_err(|_| bad("entry name"))?;
        assets.insert(name.to_owned(), take(&mut bytes, len)?.to_vec())?;
    }
    if !bytes.is_empty() {
        return Err(bad("trailing data"));
    }
    Ok(assets)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::AssetSource;
    fn bundle(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut result = MAGIC.to_vec();
        result.extend((entries.len() as u32).to_le_bytes());
        for (name, payload) in entries {
            result.extend((name.len() as u16).to_le_bytes());
            result.extend((payload.len() as u32).to_le_bytes());
            result.extend(name.as_bytes());
            result.extend(*payload);
        }
        result
    }
    #[test]
    fn archive_retains_distinct_resources() {
        let b = bundle(&[("a/b", b"one"), ("c/d", b""), ("a/c", b"two")]);
        let a = decode(&b).unwrap();
        assert_eq!(a.resource("a/b").unwrap(), b"one");
        assert_eq!(a.resource("c/d").unwrap(), b"");
        assert_eq!(a.resource("a/c").unwrap(), b"two");
        for n in 0..b.len() {
            assert!(decode(&b[..n]).is_err(), "truncation {n}");
        }
        let mut extra = b;
        extra.push(0);
        assert!(decode(&extra).is_err());
    }
    #[test]
    fn rejects_unsafe_names_and_duplicates() {
        for n in ["../x", "/x", "a//b", "a\\b", "", "a\0b"] {
            assert!(decode(&bundle(&[(n, b"x")])).is_err());
        }
        assert!(decode(&bundle(&[("a", b"x"), ("a", b"y")])).is_err());
    }

    #[test]
    fn enforces_archive_and_entry_limits_before_reading_data() {
        let mut wrong_signature = bundle(&[("a", b"x")]);
        wrong_signature[0] ^= 1;
        let oversized_bundle = vec![0; MAX_BUNDLE_BYTES + 1];
        for bytes in [&wrong_signature, &oversized_bundle] {
            assert!(decode(bytes).err().unwrap().to_string().contains("size or signature"));
        }

        for count in [0, MAX_FILES + 1] {
            let mut bytes = MAGIC.to_vec();
            bytes.extend(count.to_le_bytes());
            assert!(decode(&bytes).err().unwrap().to_string().contains("file count"));
        }

        for (name_len, payload_len) in [
            (0, 0),
            (MAX_NAME as u16 + 1, 0),
            (1, super::super::MAX_ASSET_BYTES as u32 + 1),
        ] {
            let mut bytes = MAGIC.to_vec();
            bytes.extend(1u32.to_le_bytes());
            bytes.extend(name_len.to_le_bytes());
            bytes.extend(payload_len.to_le_bytes());
            assert!(decode(&bytes).err().unwrap().to_string().contains("entry size"));
        }
    }

    #[test]
    fn accepts_entry_size_boundaries_and_rejects_non_utf8_names() {
        let name = "a".repeat(MAX_NAME);
        let data = vec![7; super::super::MAX_ASSET_BYTES];
        let bytes = bundle(&[(&name, &data)]);
        assert_eq!(decode(&bytes).unwrap().resource(&name).unwrap(), data);

        let mut invalid = bundle(&[("a", b"")]);
        *invalid.last_mut().unwrap() = 0xff;
        assert!(decode(&invalid).err().unwrap().to_string().contains("entry name"));
    }
}
