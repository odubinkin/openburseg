//! Shared seek index for native files and browser buffers.
use super::*;
use std::io::{BufReader, Read, Seek, SeekFrom};
/// Backing storage for a validated OBSR stream.
trait Source: Read + Seek + Send {}
impl<T: Read + Seek + Send> Source for T {}
/// Map storage failures to the session error type.
/// - `value` File operation outcome.
/// Returns its value or a storage error.
fn io<T>(value: std::io::Result<T>) -> Result<T> {
    value.map_err(|_| Error::Unavailable)
}

/// Separate file cursor per player, so seeking cannot disturb an active transfer.
pub(super) struct Index {
    /// Buffered stream shared by playback cursors.
    file: std::cell::RefCell<BufReader<Box<dyn Source>>>,
    /// Offset of the trailing digest.
    end: usize,
    /// Replacement snapshot ticks.
    gaps: Vec<u64>,
}

impl Index {
    /// List discontinuities.
    /// Returns ticks in recording order.
    pub(super) fn gaps(&self) -> &[u64] {
        &self.gaps
    }
    /// Decode one bounded record.
    /// - `offset` Start of the record.
    /// Returns an entry and next offset, end of stream or a read error.
    pub(super) fn entry(&self, offset: usize) -> Result<Option<(Entry, usize)>> {
        if offset == self.end {
            return Ok(None);
        }
        let mut f = self.file.borrow_mut();
        if self.end.saturating_sub(offset) < 5 {
            return Err(Error::Invalid);
        }
        if io(f.stream_position())? != offset as u64 {
            io(f.seek(SeekFrom::Start(offset as u64)))?;
        }
        let mut header = [0; 5];
        io(f.read_exact(&mut header))?;
        let n = u32::from_le_bytes(header[1..].try_into().unwrap()) as usize;
        if n > MAX_STATE || n > self.end - offset - 5 {
            return Err(Error::Limit);
        }
        let mut data = vec![0; n];
        io(f.read_exact(&mut data))?;
        let entry = match header[0] {
            0 | 1 => Entry::Cut(Box::new(Snapshot::parse(&data)?), header[0] == 1),
            2 => Entry::Events(Batch::parse(&data)?),
            _ => return Err(Error::Invalid),
        };
        Ok(Some((entry, offset + 5 + n)))
    }
    /// Read a complete file for explicit serialization.
    /// Returns OBSR bytes or a storage error.
    pub(super) fn bytes(&self) -> Result<Vec<u8>> {
        let mut f = self.file.borrow_mut();
        io(f.rewind())?;
        let mut bytes = vec![0; self.end + 32];
        io(f.read_exact(&mut bytes))?;
        Ok(bytes)
    }
}

impl Replay {
    #[cfg(not(target_arch = "wasm32"))]
    /// Verify an OBSR file and retain only cut offsets and the final observation.
    /// - `path` Recording to open.
    /// Returns a validated replay or a read or format error.
    pub fn from_file(path: &std::path::Path) -> Result<Self> {
        Self::index(Box::new(io(std::fs::File::open(path))?))
    }
    /// Open a downloaded or browser-selected file without copying its contents.
    /// - `bytes` Owned OBSR data.
    /// Returns the validated replay or a format error.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        Self::index(Box::new(std::io::Cursor::new(bytes)))
    }
    /// Verify the digest and record seek offsets while validating the event stream.
    /// - `file` Seekable native file or browser buffer.
    /// Returns playback state or a validation error.
    fn index(mut file: Box<dyn Source>) -> Result<Self> {
        let size = io(file.seek(SeekFrom::End(0)))?;
        io(file.rewind())?;
        if !(48..=LIMIT as u64).contains(&size) {
            return Err(Error::Limit);
        }
        let mut hash = blake3::Hasher::new();
        io(hash.update_reader((&mut file).take(size - 32)))?;
        let mut digest = [0; 32];
        io(file.read_exact(&mut digest))?;
        if hash.finalize().as_bytes() != &digest {
            return Err(Error::Digest);
        }
        io(file.rewind())?;
        let mut header = [0; 16];
        io(file.read_exact(&mut header))?;
        if &header[..4] != b"OBSR"
            || header[4..6] != SCHEMA.to_le_bytes()
            || !matches!(
                u16::from_le_bytes([header[6], header[7]]),
                RULES | LEGACY_RULES
            )
        {
            return Err(Error::Version);
        }
        let last = u64::from_le_bytes(header[8..].try_into().unwrap());
        let mut index = Index {
            file: std::cell::RefCell::new(BufReader::new(file)),
            end: size as usize - 32,
            gaps: vec![],
        };
        let mut replica = WorldReplica::default();
        let mut checkpoints = vec![];
        let mut offset = 16;
        while let Some((entry, next)) = index.entry(offset)? {
            match entry {
                Entry::Cut(s, gap) => {
                    if gap {
                        if checkpoints.is_empty() {
                            return Err(Error::Invalid);
                        }
                        index.gaps.push(s.view.tick);
                    } else if let Some(view) = replica.view() {
                        let mut expected = view.clone();
                        if s.view.tick < expected.tick || s.seq != replica.sequence() {
                            return Err(Error::Gap);
                        }
                        expected.tick = s.view.tick;
                        if s.view != expected {
                            return Err(Error::Conflict);
                        }
                    }
                    checkpoints.push((s.view.tick, offset));
                    replica.install(*s)?;
                }
                Entry::Events(b) => {
                    replica.apply(&b)?;
                }
            }
            offset = next;
        }
        if replica.view().is_none_or(|v| v.tick > last) {
            return Err(Error::Gap);
        }
        Ok(Self {
            index: Some(index),
            entries: vec![],
            checkpoints,
            replica,
            last,
        })
    }
}
