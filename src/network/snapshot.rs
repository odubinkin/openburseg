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
/// Complete filtered observation and its replication position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// Snapshot ID used to match transfer messages.
    pub id: u64,
    /// Lobby phase represented by the observation.
    pub phase: u8,
    /// Stream sequence at which the snapshot was cut.
    pub seq: u64,
    /// World state visible to the receiving seat.
    pub view: PlayerWorldView,
}

/// Decode a bounded map whose keys are strictly ordered.
///
/// - `input` unread snapshot bytes.
/// - `max` maximum number of entries.
///
/// Returns the map or an error for a malformed count, entry, or order.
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
    /// Append the canonical snapshot representation.
    ///
    /// - `out` destination wire buffer.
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
    /// Decode and validate a complete observation.
    ///
    /// - `input` remaining bytes to consume.
    ///
    /// Returns the snapshot or an error if its fields violate the wire contract.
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
    /// Check that the phase agrees with the tick and match result.
    /// Returns success or an invalid-phase error.
    fn check_phase(&self) -> Result<()> {
        match (self.phase, self.view.status.winner) {
            (lobby::LOADING | lobby::COUNTDOWN, None) if self.view.tick == 0 => Ok(()),
            (lobby::PLAY, None) | (lobby::RESULTS, Some(_)) => Ok(()),
            _ => Err(Error::Invalid),
        }
    }

    /// Validate and build a snapshot from a seat view.
    ///
    /// - `id` snapshot ID to advertise.
    /// - `seq` sequence of the sealed stream cut.
    /// - `view` observation to capture.
    ///
    /// Returns a snapshot tagged with the inferred phase, or a validation error.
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
    /// Serialize a snapshot and describe its transfer.
    /// Returns the manifest and canonical bytes, or an invalid-state or size error.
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
    /// Decode snapshot bytes within the state size limit.
    ///
    /// - `bytes` complete serialized snapshot.
    ///
    /// Returns the validated snapshot or a wire error.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes, MAX_STATE)
    }
}
/// Receiver state for one bounded snapshot transfer.
pub struct Transfer {
    /// Announced identity, layout, size, and digest of the snapshot.
    manifest: Manifest,
    /// Monotonic time at which the transfer began.
    started: u64,
    /// Received chunks indexed by their positions in the payload.
    parts: Vec<Option<Vec<u8>>>,
}
impl Transfer {
    /// Validate an announcement and reserve slots for the expected chunks.
    ///
    /// - `expected` seat identity expected from the host.
    /// - `manifest` announced snapshot layout and digest.
    /// - `now` current monotonic time in milliseconds.
    ///
    /// Returns a transfer ready to receive chunks, or an identity, version, or size error.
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
    /// Check that a transfer message is current.
    ///
    /// - `id` transfer ID carried by the message.
    /// - `now` monotonic timestamp used to enforce the deadline.
    ///
    /// Returns success or an identity or timeout error.
    fn check(&self, id: u64, now: u64) -> Result<()> {
        if id != self.manifest.id {
            return Err(Error::Identity);
        }
        if now.saturating_sub(self.started) >= 15000 {
            return Err(Error::Timeout);
        }
        Ok(())
    }
    /// Store a chunk, allowing identical repeats.
    ///
    /// - `bytes` fragment payload.
    /// - `id` ID of the active snapshot.
    /// - `index` zero-based chunk position.
    /// - `now` monotonic receive time in milliseconds.
    ///
    /// Returns success or an error for wrong size, position, or conflicting data.
    pub fn chunk(&mut self, id: u64, index: u16, bytes: &[u8], now: u64) -> Result<()> {
        self.store(id, index, bytes.into(), now)
    }
    /// Retain an owned packet buffer or copy borrowed bytes after validation.
    ///
    /// - `id` current snapshot identifier.
    /// - `index` chunk position.
    /// - `bytes` decoded chunk payload.
    /// - `now` monotonic receive time in milliseconds.
    ///
    /// Returns success or the transfer validation error.
    pub(super) fn store(
        &mut self,
        id: u64,
        index: u16,
        bytes: std::borrow::Cow<'_, [u8]>,
        now: u64,
    ) -> Result<()> {
        self.check(id, now)?;
        let index = usize::from(index);
        let slot = self.parts.get_mut(index).ok_or(Error::Limit)?;
        if bytes.len() != CHUNK.min(self.manifest.length as usize - index * CHUNK) {
            return Err(Error::Limit);
        }
        if let Some(old) = slot {
            if old.as_slice() != bytes.as_ref() {
                return Err(Error::Conflict);
            }
        } else {
            *slot = Some(bytes.into_owned())
        }
        Ok(())
    }
    /// Assemble and verify a completed snapshot.
    ///
    /// - `id` completed transfer ID.
    /// - `now` monotonic completion time in milliseconds.
    ///
    /// Returns the decoded snapshot or a missing-data, digest, or identity error.
    pub fn finish(self, id: u64, now: u64) -> Result<Snapshot> {
        self.check(id, now)?;
        let m = self.manifest;
        let mut parts = self.parts.into_iter();
        let mut bytes = parts.next().flatten().ok_or(Error::Gap)?;
        bytes.reserve_exact(m.length as usize - bytes.len());
        for part in parts {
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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::network::integration::ready_room;
    #[test]
    fn owned_chunk_keeps_packet_storage() {
        let (mut assets, mut host, _, _) = ready_room();
        let mut game = host.prepare(&mut assets, 0).unwrap();
        let (manifest, bytes) = game
            .stream(1)
            .unwrap()
            .cut(17, 0)
            .unwrap()
            .encode()
            .unwrap();
        assert_eq!(manifest.chunks, 1);
        for _ in 0..8 {
            let mut rx = Transfer::begin(manifest.clone(), &manifest.identity, 0).unwrap();
            let packet = bytes.clone();
            let ptr = packet.as_ptr();
            rx.store(17, 0, packet.into(), 0).unwrap();
            assert_eq!(ptr, rx.parts[0].as_ref().unwrap().as_ptr());
            rx.chunk(17, 0, bytes.as_slice(), 0).unwrap();
            let mut invalid = bytes.clone();
            invalid[0] ^= 1;
            assert_eq!(rx.store(17, 0, invalid.into(), 0), Err(Error::Conflict));
            assert_eq!(rx.finish(17, 1).unwrap().view, *game.view(1).unwrap());
        }
    }
}
