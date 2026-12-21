//! A recording only accepts validated seat observations. It has no message
//! path for credentials, room invitations, other seats or private orders.
use super::{wire::*, *};

enum Entry {
    Cut(Box<Snapshot>, bool),
    Events(Batch),
}
pub struct Replay {
    entries: Vec<Entry>,
    checkpoints: Vec<(u64, usize)>,
    replica: WorldReplica,
    last: u64,
}
impl Replay {
    pub fn new(first: Snapshot) -> Result<Self> {
        let mut replica = WorldReplica::default();
        replica.install(first.clone())?;
        let last = first.view.tick;
        Ok(Self {
            entries: vec![Entry::Cut(Box::new(first), false)],
            checkpoints: vec![(last, 0)],
            last,
            replica,
        })
    }
    pub fn replacement(&mut self, s: Snapshot) -> Result<()> {
        if s.view.tick < self.last {
            return Err(Error::Gap);
        }
        self.replica.install(s.clone())?;
        self.last = s.view.tick;
        self.checkpoints.push((self.last, self.entries.len()));
        self.entries.push(Entry::Cut(Box::new(s), true));
        Ok(())
    }
    pub fn append(&mut self, b: Batch) -> Result<()> {
        let prev = self.replica.sequence();
        self.replica.apply(&b)?;
        if self.replica.sequence() != prev {
            self.last = b.tick;
            self.entries.push(Entry::Events(b));
            self.checkpoint(self.last)?;
        }
        Ok(())
    }
    pub fn checkpoint(&mut self, tick: u64) -> Result<()> {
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
    pub fn gaps(&self) -> impl Iterator<Item = u64> + '_ {
        self.entries.iter().filter_map(|e| match e {
            Entry::Cut(s, true) => Some(s.view.tick),
            _ => None,
        })
    }
    pub fn result(&self) -> Option<u8> {
        self.replica.view()?.status.winner
    }
    pub fn end(&self) -> u64 {
        self.last
    }
    pub fn seek(&self, tick: u64) -> Result<WorldReplica> {
        let index = self
            .checkpoints
            .partition_point(|&(t, _)| t <= tick)
            .checked_sub(1)
            .ok_or(Error::Gap)?;
        let mut replica = WorldReplica::default();
        for e in &self.entries[self.checkpoints[index].1..] {
            match e {
                Entry::Cut(s, _) if s.view.tick <= tick => replica.install(*s.clone())?,
                Entry::Events(b) if b.tick <= tick => {
                    replica.apply(b)?;
                }
                _ => break,
            }
        }
        Ok(replica)
    }
    pub fn encode(&self) -> Vec<u8> {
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
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 256 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        let (mut input, digest) = bytes.split_last_chunk::<32>().ok_or(Error::Invalid)?;
        if blake3::hash(input).as_bytes() != digest {
            return Err(Error::Digest);
        }
        if <[u8; 4]>::read(&mut input)? != *b"OBSR"
            || u16::read(&mut input)? != SCHEMA
            || u16::read(&mut input)? != RULES
        {
            return Err(Error::Version);
        }
        let end = u64::read(&mut input)?;
        let mut result = None;
        while !input.is_empty() {
            let tag = u8::read(&mut input)?;
            let len = u32::read(&mut input)? as usize;
            let (payload, tail) = input.split_at_checked(len).ok_or(Error::Invalid)?;
            input = tail;
            match (tag, &mut result) {
                (0, None) => result = Some(Self::new(Snapshot::parse(payload)?)?),
                (0, Some(replay)) => {
                    let s = Snapshot::parse(payload)?;
                    let mut expected = replay.replica.view().unwrap().clone();
                    if s.view.tick < expected.tick || s.seq != replay.replica.sequence() {
                        return Err(Error::Gap);
                    }
                    expected.tick = s.view.tick;
                    if s.view != expected {
                        return Err(Error::Conflict);
                    }
                    replay.checkpoint(s.view.tick)?;
                }
                (1, Some(replay)) => replay.replacement(Snapshot::parse(payload)?)?,
                (2, Some(replay)) => replay.append(Batch::parse(payload)?)?,
                _ => return Err(Error::Invalid),
            }
        }
        let mut replay = result.ok_or(Error::Invalid)?;
        replay.checkpoint(end)?;
        Ok(replay)
    }
}

/// Sequential playback applies each batch once. A seek resets the cursor
/// from the closest cut and suppresses every cue up to the requested tick.
pub struct Player<'a> {
    recording: &'a Replay,
    replica: WorldReplica,
    next: usize,
    tick: u64,
    pub gap: Option<u64>,
}
impl Replay {
    pub fn start(&self) -> u64 {
        self.checkpoints[0].0
    }
    pub fn player(&self) -> Result<Player<'_>> {
        let mut p = Player {
            recording: self,
            replica: Default::default(),
            next: 0,
            tick: 0,
            gap: None,
        };
        p.seek(self.start())?;
        Ok(p)
    }
}
impl Player<'_> {
    pub fn view(&self) -> &PlayerWorldView {
        self.replica.view().expect("player always starts on a cut")
    }
    pub fn seek(&mut self, tick: u64) -> Result<()> {
        let index = self
            .recording
            .checkpoints
            .partition_point(|&(t, _)| t <= tick)
            .checked_sub(1)
            .ok_or(Error::Gap)?;
        (self.tick, self.next) = self.recording.checkpoints[index];
        self.replica = Default::default();
        self.gap = self.recording.gaps().take_while(|&t| t <= tick).last();
        self.advance(tick)?;
        Ok(())
    }
    pub fn advance(&mut self, tick: u64) -> Result<Vec<Cue>> {
        if tick < self.tick || tick > self.recording.end() {
            return Err(Error::Gap);
        }
        self.tick = tick;
        let mut cues = vec![];
        for entry in &self.recording.entries[self.next..] {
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
            self.next += 1;
        }
        Ok(cues)
    }
}
