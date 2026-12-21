//! Separate canonical wire format for a completed, filtered observation.
use super::{wire::*, *};
use std::collections::BTreeMap;

record!(Manifest {
    identity: Identity,
    id: u64,
    tick: u64,
    seq: u64,
    schema: u16,
    length: u32,
    chunks: u16,
    digest: [u8; 32]
});
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub id: u64,
    pub phase: u8,
    pub seq: u64,
    pub view: PlayerWorldView,
}

fn table<K: Wire + Ord, V: Wire>(input: &mut &[u8], max: usize) -> Result<BTreeMap<K, V>> {
    let mut map = BTreeMap::new();
    for _ in 0..count(input, max)? {
        let key = K::read(input)?;
        if map.last_key_value().is_some_and(|(k, _)| k >= &key) {
            return Err(Error::Invalid);
        }
        map.insert(key, V::read(input)?);
    }
    Ok(map)
}
impl Wire for Snapshot {
    fn put(&self, out: &mut Vec<u8>) {
        SCHEMA.put(out);
        self.id.put(out);
        self.phase.put(out);
        self.seq.put(out);
        let v = &self.view;
        v.identity.put(out);
        v.settings.put(out);
        v.tick.put(out);
        v.status.put(out);
        v.economy.put(out);
        v.market.put(out);
        (v.cells.len() as u16).put(out);
        for (id, t) in &v.cells {
            id.put(out);
            t.put(out)
        }
        (v.entities.len() as u16).put(out);
        for (id, e) in &v.entities {
            id.put(out);
            e.put(out)
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self> {
        if u16::read(input)? != SCHEMA {
            return Err(Error::Version);
        }
        let id = u64::read(input)?;
        let phase = u8::read(input)?;
        let seq = u64::read(input)?;
        let mut snapshot = Self::new(
            id,
            seq,
            PlayerWorldView {
                identity: Identity::read(input)?,
                settings: Settings::read(input)?,
                tick: u64::read(input)?,
                status: Status::read(input)?,
                economy: Economy::read(input)?,
                market: Market::read(input)?,
                cells: table(input, 4096)?,
                entities: table(input, 8192)?,
            },
        )?;
        snapshot.phase = phase;
        snapshot.check_phase()?;
        Ok(snapshot)
    }
}
impl Snapshot {
    fn check_phase(&self) -> Result<()> {
        match (self.phase, self.view.status.winner) {
            (lobby::LOADING | lobby::COUNTDOWN, None) if self.view.tick == 0 => Ok(()),
            (lobby::PLAY, None) | (lobby::RESULTS, Some(_)) => Ok(()),
            _ => Err(Error::Invalid),
        }
    }

    pub fn new(id: u64, seq: u64, view: PlayerWorldView) -> Result<Self> {
        if id == 0 || view.entities.len() > 8192 {
            return Err(Error::Limit);
        }
        view.validate()?;
        let phase = if view.status.winner.is_some() {
            lobby::RESULTS
        } else if view.tick == 0 {
            lobby::LOADING
        } else {
            lobby::PLAY
        };
        Ok(Self {
            id,
            phase,
            seq,
            view,
        })
    }
    pub fn encode(&self) -> Result<(Manifest, Vec<u8>)> {
        self.check_phase()?;
        let bytes = self.bytes();
        if bytes.len() > MAX_STATE {
            return Err(Error::Limit);
        }
        Ok((
            Manifest {
                identity: self.view.identity.clone(),
                id: self.id,
                tick: self.view.tick,
                seq: self.seq,
                schema: SCHEMA,
                length: bytes.len() as u32,
                chunks: bytes.len().div_ceil(CHUNK) as u16,
                digest: *blake3::hash(&bytes).as_bytes(),
            },
            bytes,
        ))
    }
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes, MAX_STATE)
    }
}
pub struct Transfer {
    manifest: Manifest,
    started: u64,
    parts: Vec<Option<Vec<u8>>>,
}
impl Transfer {
    pub fn begin(manifest: Manifest, expected: &Identity, now: u64) -> Result<Self> {
        if &manifest.identity != expected || manifest.id == 0 {
            return Err(Error::Identity);
        }
        if manifest.schema != SCHEMA {
            return Err(Error::Version);
        }
        let size = manifest.length as usize;
        if size == 0 || size > MAX_STATE || size.div_ceil(CHUNK) != manifest.chunks as usize {
            return Err(Error::Limit);
        }
        Ok(Self {
            started: now,
            parts: vec![None; manifest.chunks as usize],
            manifest,
        })
    }
    fn check(&self, id: u64, now: u64) -> Result<()> {
        if id != self.manifest.id {
            return Err(Error::Identity);
        }
        if now.saturating_sub(self.started) >= 15000 {
            return Err(Error::Timeout);
        }
        Ok(())
    }
    pub fn chunk(&mut self, id: u64, index: u16, bytes: &[u8], now: u64) -> Result<()> {
        self.check(id, now)?;
        let index = usize::from(index);
        let slot = self.parts.get_mut(index).ok_or(Error::Limit)?;
        if bytes.len() != CHUNK.min(self.manifest.length as usize - index * CHUNK) {
            return Err(Error::Limit);
        }
        if let Some(old) = slot {
            if old != bytes {
                return Err(Error::Conflict);
            }
        } else {
            *slot = Some(bytes.to_vec())
        }
        Ok(())
    }
    pub fn finish(self, id: u64, now: u64) -> Result<Snapshot> {
        self.check(id, now)?;
        let m = self.manifest;
        let mut bytes = Vec::with_capacity(m.length as usize);
        for part in self.parts {
            bytes.extend(part.ok_or(Error::Gap)?)
        }
        if blake3::hash(&bytes).as_bytes() != &m.digest {
            return Err(Error::Digest);
        }
        let s = Snapshot::parse(&bytes)?;
        if s.id != id || s.seq != m.seq || s.view.identity != m.identity || s.view.tick != m.tick {
            return Err(Error::Identity);
        }
        Ok(s)
    }
}
