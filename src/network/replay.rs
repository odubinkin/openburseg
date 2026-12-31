//! A recording only accepts validated seat observations. It has no message
//! path for credentials, room invitations, other seats or private orders.
use super::{wire::*, *};
mod index;
/// Maximum accepted recording size on every platform.
pub(crate) const LIMIT: usize = 256 << 20;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod archive;
#[cfg(not(target_arch = "wasm32"))]
pub use archive::Archive;

/// One validated observation added to a recording.
enum Entry {
    /// Snapshot cut with a flag that marks a recording gap.
    Cut(Box<Snapshot>, bool),
    /// Contiguous batch of world events.
    Events(Batch),
}
/// Full-map recording or a legacy seat recording.
pub struct Replay {
    /// Immutable indexed source for opened recordings.
    index: Option<index::Index>,
    /// Snapshots and batches in playback order.
    entries: Vec<Entry>,
    /// Snapshot ticks and their entry positions for seeking.
    checkpoints: Vec<(u64, usize)>,
    /// Validator and current state of the recorded view.
    replica: WorldReplica,
    /// Last recorded tick, including checkpoint-only advances.
    last: u64,
}
/// Metadata read without decoding all batches. Playback still validates the entire file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// Participating houses in seat order.
    pub houses: Vec<u8>,
    /// Elapsed seconds at normal playback speed.
    pub seconds: u64,
}

/// Convert recorded intervals using the same step as the match authority.
/// - `fast` Whether fast mode was active.
/// Returns milliseconds per simulation tick.
pub fn step_ms(fast: bool) -> u64 {
    if fast {
        16
    } else {
        20
    }
}

impl Replay {
    /// Read the fixed OBSR and initial cut headers only.
    /// - `input` First 128 bytes of the recording or a longer slice.
    /// Returns unverified display metadata or an unsupported header error.
    pub fn summary(mut input: &[u8]) -> Result<Summary> {
        if <[u8; 4]>::read(&mut input)? != *b"OBSR"
            || u16::read(&mut input)? != SCHEMA
            || !matches!(u16::read(&mut input)?, LEGACY_RULES..=RULES)
        {
            return Err(Error::Version);
        }
        let end = u64::read(&mut input)?;
        if u8::read(&mut input)? != 0 {
            return Err(Error::Invalid);
        }
        let len = u32::read(&mut input)? as usize;
        input = &input[..len.min(input.len())];
        if u16::read(&mut input)? != SCHEMA {
            return Err(Error::Version);
        }
        let _id = u64::read(&mut input)?;
        let _phase = u8::read(&mut input)?;
        let _sequence = u64::read(&mut input)?;
        let _identity = Identity::read(&mut input)?;
        let settings = Settings::read(&mut input)?;
        let start = u64::read(&mut input)?;
        let houses: Vec<_> = settings
            .houses
            .into_iter()
            .filter(|&h| h != EMPTY)
            .collect();
        if houses.len() != usize::from(settings.players)
            || houses.len() < 2
            || houses.iter().any(|&h| h >= 3)
        {
            return Err(Error::Invalid);
        }
        Ok(Summary {
            houses,
            seconds: end
                .checked_sub(start)
                .ok_or(Error::Gap)?
                .saturating_mul(step_ms(settings.fast))
                / 1000,
        })
    }

    /// Start recording from a complete view.
    ///
    /// - `first` first snapshot for the recorded seat.
    ///
    /// Returns a recorder with its first cut, or an installation error.
    pub fn new(first: Snapshot) -> Result<Self> {
        let mut replica = WorldReplica::default();
        replica.install(first.clone())?;
        let last = first.view.tick;
        Ok(Self {
            index: None,
            entries: vec![Entry::Cut(Box::new(first), false)],
            checkpoints: vec![(last, 0)],
            last,
            replica,
        })
    }
    /// Record a replacement view after a discontinuity.
    ///
    /// - `s` validated replacement snapshot to install.
    ///
    /// Returns success or a gap or snapshot identity error.
    pub fn replacement(&mut self, s: Snapshot) -> Result<()> {
        if self.index.is_some() {
            return Err(Error::Invalid);
        }
        if s.view.tick < self.last {
            return Err(Error::Gap);
        }
        self.replica.install(s.clone())?;
        self.last = s.view.tick;
        self.checkpoints.push((self.last, self.entries.len()));
        self.entries.push(Entry::Cut(Box::new(s), true));
        Ok(())
    }
    /// Apply a batch and append it when it advances the stream.
    ///
    /// - `b` received delta batch.
    ///
    /// Returns success or an error if playback could not apply the batch.
    pub fn append(&mut self, b: Batch) -> Result<()> {
        if self.index.is_some() {
            return Err(Error::Invalid);
        }
        let prev = self.replica.sequence();
        self.replica.apply(&b)?;
        if self.replica.sequence() != prev {
            self.last = b.tick;
            self.entries.push(Entry::Events(b));
            self.checkpoint(self.last)?;
        }
        Ok(())
    }
    /// Advance the recording clock and store a periodic cut when due.
    ///
    /// - `tick` recording tick to retain.
    ///
    /// Returns success or an error for a backwards tick or invalid snapshot.
    pub fn checkpoint(&mut self, tick: u64) -> Result<()> {
        if self.index.is_some() {
            return Err(Error::Invalid);
        }
        if tick < self.last {
            return Err(Error::Gap);
        }
        if tick / 1000 > self.checkpoints.last().unwrap().0 / 1000 {
            let mut view = self.replica.view().unwrap().clone();
            view.tick = tick;
            let cut = Snapshot::new(self.entries.len() as u64 + 1, self.replica.sequence(), view)?;
            self.checkpoints.push((tick, self.entries.len()));
            self.entries.push(Entry::Cut(Box::new(cut), false));
        }
        self.last = tick;
        Ok(())
    }
    /// Enumerate the discontinuities in the recording.
    /// Returns ticks at which replacement snapshots began after a gap.
    pub fn gaps(&self) -> impl Iterator<Item = u64> + '_ {
        let index = self.index.iter().flat_map(|d| d.gaps().iter().copied());
        index.chain(self.entries.iter().filter_map(|e| match e {
            Entry::Cut(s, true) => Some(s.view.tick),
            _ => None,
        }))
    }
    /// Inspect the recorded match result.
    /// Returns the winning seat if one has been recorded.
    pub fn result(&self) -> Option<u8> {
        self.replica.view()?.status.winner
    }
    /// Read the end position of the recording.
    /// Returns the last recorded tick.
    pub fn end(&self) -> u64 {
        self.last
    }
    /// Reconstruct the view at a requested tick.
    ///
    /// - `tick` target playback tick.
    ///
    /// Returns the reconstructed replica or an error if the tick cannot be reached.
    pub fn seek(&self, tick: u64) -> Result<WorldReplica> {
        let mut player = self.player()?;
        player.seek(tick)?;
        Ok(player.replica)
    }
    /// Serialize the complete seat recording.
    /// Returns file bytes using the OBSR format.
    pub fn encode(&self) -> Vec<u8> {
        if let Some(d) = &self.index {
            return d.bytes().unwrap_or_default();
        }
        let mut out = b"OBSR".to_vec();
        SCHEMA.put(&mut out);
        RULES.put(&mut out);
        self.last.put(&mut out);
        for entry in &self.entries {
            let (tag, bytes) = match entry {
                Entry::Cut(s, gap) => (u8::from(*gap), s.bytes()),
                Entry::Events(b) => (2, b.encode()),
            };
            out.push(tag);
            (bytes.len() as u32).put(&mut out);
            out.extend(bytes)
        }
        let digest = blake3::hash(&out);
        out.extend(digest.as_bytes());
        out
    }
    /// Parse and validate an OBSR recording.
    ///
    /// - `bytes` complete file contents.
    ///
    /// Returns a playable recording, or a format, bounds, or replay validation error.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > LIMIT {
            return Err(Error::Limit);
        }
        Self::from_bytes(bytes.to_vec())
    }
}

/// Sequential playback applies each batch once. A seek resets the cursor
/// from the closest cut and suppresses every cue up to the requested tick.
pub struct Player<'a> {
    /// Recording that supplies the playback entries.
    recording: &'a Replay,
    /// Replica reflecting all entries applied by the player.
    replica: WorldReplica,
    /// Index of the next entry to process.
    next: usize,
    /// First decoded event beyond the playback tick and its end offset.
    pending: Option<(Entry, usize)>,
    /// Current playback tick.
    tick: u64,
    /// Latest discontinuity reached during playback.
    pub gap: Option<u64>,
}
impl Replay {
    /// Read the first available playback position.
    /// Returns the initial snapshot tick.
    pub fn start(&self) -> u64 {
        self.checkpoints[0].0
    }
    /// Create a player at the beginning of the recording.
    /// Returns the initialized player or an error applying the initial cut.
    pub fn player(&self) -> Result<Player<'_>> {
        let mut p = Player {
            recording: self,
            replica: Default::default(),
            next: 0,
            pending: None,
            tick: 0,
            gap: None,
        };
        p.seek(self.start())?;
        Ok(p)
    }
}
impl Player<'_> {
    /// Inspect the current playback view.
    /// Returns the replica's installed observation for the recording's seat.
    pub fn view(&self) -> &PlayerWorldView {
        self.replica.view().expect("player always starts on a cut")
    }
    /// Rebuild playback state at a tick without returning audio cues.
    ///
    /// - `tick` destination tick.
    ///
    /// Returns success or a replay error.
    pub fn seek(&mut self, tick: u64) -> Result<()> {
        let index = self
            .recording
            .checkpoints
            .partition_point(|&(t, _)| t <= tick)
            .checked_sub(1)
            .ok_or(Error::Gap)?;
        (self.tick, self.next) = self.recording.checkpoints[index];
        self.pending = None;
        self.replica = Default::default();
        self.gap = self.recording.gaps().take_while(|&t| t <= tick).last();
        self.advance(tick)?;
        Ok(())
    }
    /// Apply entries through a later playback position.
    ///
    /// - `tick` playback tick to reach.
    ///
    /// Returns cues newly crossed after the latest gap, or an error if the target tick is out of
    /// range.
    pub fn advance(&mut self, tick: u64) -> Result<Vec<Cue>> {
        if tick < self.tick || tick > self.recording.end() {
            return Err(Error::Gap);
        }
        self.tick = tick;
        let mut cues = vec![];
        loop {
            if let Some(d) = &self.recording.index {
                if self.pending.is_none() {
                    self.pending = d.entry(self.next)?;
                }
            }
            let Some(entry) = self
                .pending
                .as_ref()
                .map(|p| &p.0)
                .or_else(|| self.recording.entries.get(self.next))
            else {
                break;
            };
            match entry {
                Entry::Cut(s, gap) if s.view.tick <= tick => {
                    self.replica.install(*s.clone())?;
                    self.replica
                        .caught_up(s.view.identity.stream, s.seq, s.view.tick)?;
                    if *gap {
                        self.gap = Some(s.view.tick);
                        cues.clear()
                    }
                }
                Entry::Events(batch) if batch.tick <= tick => {
                    cues.extend(self.replica.apply(batch)?)
                }
                _ => break,
            }
            self.next = self.pending.take().map_or(self.next + 1, |p| p.1);
        }
        Ok(cues)
    }
}

/// Keep a request under the per-link output budget, including framing.
pub(crate) const WINDOW: usize = 8;

/// One ordered results transfer. The final digest may straddle two blocks.
pub(crate) struct Download {
    /// Next expected byte position.
    pub offset: usize,
    /// Announced length, initially unknown.
    pub total: usize,
    /// Incremental hash excluding the trailer.
    hash: blake3::Hasher,
    /// Received portion of the digest.
    digest: Vec<u8>,
    /// Guest temporary file.
    #[cfg(not(target_arch = "wasm32"))]
    pub spool: archive::Spool,
    /// Pending IndexedDB write.
    #[cfg(target_arch = "wasm32")]
    pub window: Vec<u8>,
}
impl Download {
    /// Initialize a download.
    /// Returns an empty receiver or a storage error.
    pub fn new() -> Result<Self> {
        Ok(Self {
            offset: 0,
            total: 0,
            hash: blake3::Hasher::new(),
            digest: vec![],
            #[cfg(not(target_arch = "wasm32"))]
            spool: archive::Spool::new()?,
            #[cfg(target_arch = "wasm32")]
            window: vec![],
        })
    }
    /// Validate, hash and buffer one ordered block.
    /// - `offset` Position in file.
    /// - `total` Announced size including digest.
    /// - `bytes` Block payload.
    /// Returns success or a sequence, length, storage or digest error.
    pub fn accept(&mut self, offset: usize, total: usize, bytes: &[u8]) -> Result<()> {
        if !(48..=LIMIT).contains(&total)
            || self.offset != offset
            || offset >= total
            || (self.total != 0 && self.total != total)
            || bytes.len() != CHUNK.min(total - offset)
        {
            return Err(Error::Invalid);
        }
        let body = (total - 32).saturating_sub(offset).min(bytes.len());
        self.hash.update(&bytes[..body]);
        self.digest.extend_from_slice(&bytes[body..]);
        self.offset += bytes.len();
        self.total = total;
        if self.offset == total && self.hash.finalize().as_bytes() != self.digest.as_slice() {
            return Err(Error::Digest);
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.spool.push(bytes)?;
        #[cfg(target_arch = "wasm32")]
        {
            if self.window.len() + bytes.len() > WINDOW * CHUNK {
                return Err(Error::Limit);
            }
            self.window.extend_from_slice(bytes);
        }
        Ok(())
    }
}
