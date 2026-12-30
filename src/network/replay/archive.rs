//! Native OBSR spool. Only the current projection and bounded stream history stay resident.
use super::*;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Map file failures to the network error type.
/// - `value` Outcome of a storage operation.
/// Returns the value or a storage error.
fn io<T>(value: std::io::Result<T>) -> Result<T> {
    value.map_err(|_| Error::Unavailable)
}

/// Remove the temporary file when the last user releases it.
struct Temporary(PathBuf);
impl Drop for Temporary {
    /// Best-effort cleanup on completion, failure or cancellation.
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A completed, immutable recording shared by local playback and guest downloads.
#[derive(Clone)]
pub struct Archive {
    /// Shared session lifetime of the spool.
    path: Arc<Temporary>,
    /// Final byte count including the digest.
    pub(crate) length: usize,
}
impl Archive {
    /// Validate and index the temporary file.
    /// Returns a playable recording or an error.
    pub fn open(&self) -> Result<Replay> {
        Replay::from_file(&self.path.0)
    }
    /// Export the archive without overwriting an existing recording.
    /// - `to` Destination in the replay library.
    /// Returns success after syncing the file or an I/O error.
    pub fn save(&self, to: &Path) -> Result<()> {
        let mut input = io(File::open(&self.path.0))?;
        let mut output = io(File::create_new(to))?;
        if std::io::copy(&mut input, &mut output).ok() != Some(self.length as u64)
            || output.sync_all().is_err()
        {
            drop(output);
            let _ = std::fs::remove_file(to);
            return Err(Error::Unavailable);
        }
        Ok(())
    }
    /// Read one aligned download block.
    /// - `offset` Start position in bytes.
    /// Returns the payload or an invalid position or I/O error.
    pub(crate) fn block(&self, offset: usize) -> Result<Vec<u8>> {
        if offset >= self.length || !offset.is_multiple_of(CHUNK) {
            return Err(Error::Invalid);
        }
        let mut f = io(File::open(&self.path.0))?;
        io(f.seek(SeekFrom::Start(offset as u64)))?;
        let mut bytes = vec![0; CHUNK.min(self.length - offset)];
        io(f.read_exact(&mut bytes))?;
        Ok(bytes)
    }
}

/// Bounded writer used for both live capture and guest downloads.
pub(crate) struct Spool {
    /// Buffered output with seek access for finalization.
    writer: BufWriter<File>,
    /// Temporary file cleanup guard.
    path: Arc<Temporary>,
    /// Bytes appended, including buffered data.
    len: usize,
}
impl Spool {
    /// Create a private session file.
    /// Returns an empty spool or a storage error.
    pub(crate) fn new() -> Result<Self> {
        #[cfg(test)]
        let dir = PathBuf::from("target/replay-tests");
        #[cfg(not(test))]
        let dir = crate::native_storage::data_directory()
            .ok_or(Error::Unavailable)?
            .join("replays");
        io(std::fs::create_dir_all(&dir))?;
        let id = getrandom::u64().map_err(|_| Error::Unavailable)?;
        let path = dir.join(format!(".{id:016x}.obsr.tmp"));
        let file = io(File::options()
            .create_new(true)
            .write(true)
            .read(true)
            .open(&path))?;
        Ok(Self {
            writer: BufWriter::with_capacity(256 << 10, file),
            path: Arc::new(Temporary(path)),
            len: 0,
        })
    }
    /// Append within the playback size limit.
    /// - `data` Bytes to store.
    /// Returns success or a storage or size error.
    pub(crate) fn push(&mut self, data: &[u8]) -> Result<()> {
        if data.len() > LIMIT - self.len {
            return Err(Error::Limit);
        }
        io(self.writer.write_all(data))?;
        self.len += data.len();
        Ok(())
    }
    /// Write one length-delimited OBSR record.
    /// - `tag` Snapshot, replacement or delta discriminator.
    /// - `bytes` Encoded payload.
    /// Returns success or an append error.
    fn entry(&mut self, tag: u8, bytes: Vec<u8>) -> Result<()> {
        self.push(&[tag])?;
        self.push(&(bytes.len() as u32).to_le_bytes())?;
        self.push(&bytes)
    }
    /// Flush and relinquish write access.
    /// Returns a shared archive or a storage error.
    pub(crate) fn complete(mut self) -> Result<Archive> {
        io(self.writer.flush())?;
        Ok(Archive {
            path: self.path,
            length: self.len,
        })
    }
    /// Patch the duration and hash the canonical bytes in a bounded pass.
    /// - `tick` Last simulated tick.
    /// Returns the completed archive or an I/O error.
    fn finish(mut self, tick: u64) -> Result<Archive> {
        io(self.writer.seek(SeekFrom::Start(8)))?;
        io(self.writer.write_all(&tick.to_le_bytes()))?;
        io(self.writer.rewind())?;
        let mut hash = blake3::Hasher::new();
        io(hash.update_reader(self.writer.get_mut()))?;
        self.push(hash.finalize().as_bytes())?;
        self.complete()
    }
}

/// Host-private full-map event producer.
pub(crate) struct Recorder {
    /// Observation independent of playable seats.
    projection: Projection,
    /// Delta encoder for the spectator.
    stream: Stream,
    /// Temporary OBSR output.
    spool: Spool,
}
impl Recorder {
    /// Write an initial full-map snapshot.
    /// - `game` Prepared match.
    /// - `now` Monotonic milliseconds.
    /// Returns a recorder or a projection or storage error.
    pub(crate) fn new(game: &Authority, now: u64) -> Result<Self> {
        let projection = game.spectator()?;
        let mut stream = Stream::new(projection.view())?;
        let mut spool = Spool::new()?;
        spool.push(b"OBSR")?;
        spool.push(&SCHEMA.to_le_bytes())?;
        spool.push(&RULES.to_le_bytes())?;
        spool.push(&0u64.to_le_bytes())?;
        spool.entry(0, stream.cut(1, now)?.bytes())?;
        Ok(Self {
            projection,
            stream,
            spool,
        })
    }
    /// Record changes and periodic seek points.
    /// - `game` Authority after a completed step.
    /// - `now` Monotonic milliseconds.
    /// Returns success or an observation or storage error.
    pub(crate) fn step(&mut self, game: &Authority, now: u64) -> Result<()> {
        let cues = game.observe_replay(&mut self.projection)?;
        let cut = game.tick().is_multiple_of(1000) || game.status().winner.is_some();
        let mut batch = self.stream.observe(self.projection.view(), &cues, now);
        if cut && matches!(batch, Ok(None)) {
            batch = self.stream.seal(now);
        }
        match batch {
            Ok(Some(b)) => self.spool.entry(2, b.encode())?,
            Err(Error::Limit) => {
                return self
                    .spool
                    .entry(1, self.stream.cut(game.tick() + 1, now)?.bytes())
            }
            Err(e) => return Err(e),
            Ok(None) => (),
        }
        if cut && game.status().winner.is_none() {
            self.spool
                .entry(0, self.stream.cut(game.tick() + 1, now)?.bytes())?;
        }
        Ok(())
    }
    /// Finalize the host recording.
    /// - `tick` Terminal tick.
    /// Returns the result archive or an I/O error.
    pub(crate) fn finish(self, tick: u64) -> Result<Archive> {
        self.spool.finish(tick)
    }
}

/// Supply one bounded response or an explicit unavailable marker.
/// - `archive` Completed match, absent after recording failure.
/// - `offset` Requested start in bytes.
/// Returns ordered blocks starting at the requested position.
pub(crate) fn window(
    archive: Option<&Archive>,
    offset: u32,
) -> impl Iterator<Item = protocol::Message> + '_ {
    let mut at = offset as usize;
    let mut done = false;
    (0..WINDOW).map_while(move |_| {
        if done {
            return None;
        }
        let offset = at as u32;
        let (bytes, total) = archive
            .and_then(|a| a.block(at).ok().map(|b| (b, a.length)))
            .unwrap_or_default();
        at += bytes.len();
        done = at >= total;
        Some(protocol::Message::ReplayBlock {
            offset,
            total: total as u32,
            bytes,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hour_of_cuts_stays_on_disk_and_seeks_across_windows() {
        let (mut assets, mut server, _, _) = integration::ready_room();
        let game = server.prepare(&mut assets, 0).unwrap();
        let mut recorder = Recorder::new(&game, 0).unwrap();
        let mut view = recorder.projection.view().clone();
        // An idle hour with every actual 50 Hz checkpoint, skipping unchanged ticks.
        for n in 1..=180 {
            view.tick = n * 1000;
            recorder
                .spool
                .entry(0, Snapshot::new(n + 1, 0, view.clone()).unwrap().bytes())
                .unwrap();
            assert!(recorder.spool.writer.buffer().len() <= 256 << 10);
        }
        let file = recorder.finish(180000).unwrap();
        assert!(file.length > WINDOW * CHUNK * 10);
        let mut receiver = Download::new().unwrap();
        while receiver.offset < file.length {
            for message in window(Some(&file), receiver.offset as u32) {
                let protocol::Message::ReplayBlock {
                    offset,
                    total,
                    bytes,
                } = message
                else {
                    unreachable!()
                };
                receiver
                    .accept(offset as usize, total as usize, &bytes)
                    .unwrap();
            }
        }
        let cached = receiver.spool.complete().unwrap();
        let replay = cached.open().unwrap();
        assert_eq!(replay.end(), 180000);
        assert_eq!(replay.checkpoints.len(), 181);
        assert!(replay.entries.is_empty());
        let mut player = replay.player().unwrap();
        for tick in [180000, 1000, 115000, 0] {
            player.seek(tick).unwrap();
            assert_eq!(player.view().tick, tick);
        }
        println!(
            "idle hour: {} bytes, 181 cut offsets, 256 KiB writer",
            file.length
        );
        let path = file.path.0.clone();
        drop(file);
        assert!(!path.exists());
    }

    #[test]
    fn fragmented_digest_and_malformed_transfers() {
        let mut data = vec![17; CHUNK - 8];
        data.extend_from_slice(blake3::hash(&data).as_bytes());
        for corrupt in [false, true] {
            let mut d = Download::new().unwrap();
            assert_eq!(d.accept(1, data.len(), &data[..CHUNK]), Err(Error::Invalid));
            assert_eq!(d.accept(0, LIMIT + 1, &data[..CHUNK]), Err(Error::Invalid));
            d.accept(0, data.len(), &data[..CHUNK]).unwrap();
            assert_eq!(
                d.accept(CHUNK, data.len() + 1, &data[CHUNK..]),
                Err(Error::Invalid)
            );
            if corrupt {
                data[CHUNK] ^= 1;
            }
            assert_eq!(
                d.accept(CHUNK, data.len(), &data[CHUNK..]),
                if corrupt { Err(Error::Digest) } else { Ok(()) }
            );
        }
    }
}
