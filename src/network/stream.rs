//! Compare only filtered observations. Each stream and its history belong to one seat.
use super::{wire::*, *};
use openburseg_relay::GAME_HEADER;
use std::collections::VecDeque;

/// Define encoding and decoding of entity fields selected by a change mask.
macro_rules! changes {
 ($($field:ident:$ty:ty=$bit:literal),+)=> {
 fn delta(old:&Entity,new:&Entity)->Vec<u8>{
 let mut mask=0u16;
 let mut bytes=Vec::new();
 $(if old.$field!=new.$field{mask|=1<<$bit;new.$field.put(&mut bytes);})+
 if mask==0{return bytes}
 let mut out=mask.bytes();out.extend(bytes);out
 }
 fn change(entity:&mut Entity,input:&mut &[u8])->Result<()>{
 let mask=u16::read(input)?;
 if mask==0 || mask & !(0 $(|1<<$bit)+)!=0{return Err(Error::Invalid)}
 $(if mask & (1<<$bit)!=0{entity.$field=<$ty>::read(input)?;})+
 Ok(())
 }
 }
}
changes!(model:u16=0,owner:u8=1,health:u16=2,pose:Option<Pose> =3,transported:bool=4,animation:u8=5,cargo:Option<u8> =6,facility:Option<Facility> =7,expires:Option<u64> =8,visual:Option<UnitVisual> =9);

/// Event tag for a changed terrain cell.
const TERRAIN: u8 = 1;
/// Event tag for a newly visible entity.
const APPEAR: u8 = 2;
/// Event tag for changes to an existing entity.
const CHANGE: u8 = 3;
/// Event tag for an entity that is no longer observed.
const LOST: u8 = 4;
/// Event tag for removal of an observed entity.
const REMOVED: u8 = 5;
/// Event tag for a replacement seat economy view.
const ECONOMY: u8 = 6;
/// Event tag for updated match status.
const STATUS: u8 = 7;
/// Event tag for a replicated sound cue.
const CUE: u8 = 8;
/// Event tag for updated market quotes.
const MARKET: u8 = 9;
/// Event tag for extending a predictable motion segment.
const CONTINUE_MOTION: u8 = 10;

// A continuation is legal only when the previous segment predicts the new
// anchor exactly. A correction or turn still carries the complete new pose.
/// Advance the anchor of a moving pose within the prediction interval.
///
/// - `p` pose to advance in place.
/// - `tick` requested simulation tick.
///
/// Returns success or an error for a stationary or out-of-range segment.
fn advance(p: &mut Pose, tick: u64) -> Result<()> {
    if !(1..=5).contains(&tick.saturating_sub(p.tick)) || (p.dx == 0 && p.dy == 0) {
        return Err(Error::Invalid);
    }
    (p.x, p.y) = p.sample(tick);
    p.tick = tick;
    Ok(())
}
/// Check whether a motion continuation fully describes an entity update.
///
/// - `new` entity from the latest view.
/// - `old` entity previously visible.
/// - `tick` simulation tick of the new observation.
///
/// Returns whether the predicted pose matches and every other field is unchanged.
fn continuation(old: &Entity, new: &Entity, tick: u64) -> bool {
    let Some(mut predicted) = old.pose.clone() else {
        return false;
    };
    if advance(&mut predicted, tick).is_err() || new.pose.as_ref() != Some(&predicted) {
        return false;
    }
    let mut expected = old.clone();
    expected.pose = Some(predicted);
    expected == *new
}

/// Sealed set of world events for one seat and stream sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    /// Identity of the room, match, seat, and stream.
    pub identity: Identity,
    /// Sequence assigned to this batch.
    pub seq: u64,
    /// Sequence that must precede this batch.
    pub previous: u64,
    /// Simulation tick observed when the batch was sealed.
    pub tick: u64,
    /// Encoded events applied in wire order.
    events: Vec<u8>,
}
impl Wire for Batch {
    /// Append a batch header and its encoded events.
    ///
    /// - `out` output wire buffer.
    fn put(&self, out: &mut Vec<u8>) {
        self.identity.put(out);
        self.seq.put(out);
        self.previous.put(out);
        self.tick.put(out);
        out.extend(&self.events)
    }
    /// Decode a batch header and collect the event bytes.
    ///
    /// - `input` unread bytes of a batch.
    ///
    /// Returns a batch with contiguous sequence fields and nonempty events, or a wire error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        let identity = Identity::read(input)?;
        let seq = u64::read(input)?;
        let previous = u64::read(input)?;
        let tick = u64::read(input)?;
        if input.is_empty() || previous.checked_add(1) != Some(seq) {
            return Err(Error::Invalid);
        }
        Ok(Self {
            identity,
            seq,
            previous,
            tick,
            events: std::mem::take(input).to_vec(),
        })
    }
}
impl Batch {
    /// Measure the fixed identity, sequence pair, tick and raw events.
    /// Returns the exact batch size before packet framing.
    pub(super) fn encoded_len(&self) -> usize {
        /// Wire widths of room, match, seat, stream and setup digest in bytes.
        const IDENTITY: usize = 8 + 8 + 1 + 8 + 32;
        IDENTITY + 3 * 8 + self.events.len()
    }
    /// Measure an Events message including its game header.
    /// Returns the packet size before relay framing.
    pub(super) fn packet_len(&self) -> usize {
        GAME_HEADER + self.encoded_len()
    }
    /// Serialize a sealed batch.
    /// Returns the complete header and event bytes.
    pub fn encode(&self) -> Vec<u8> {
        self.bytes()
    }
    /// Decode a bounded batch from wire bytes.
    ///
    /// - `bytes` complete batch payload without the packet envelope.
    ///
    /// Returns the decoded batch or an error for invalid bounds or header fields.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes, MAX_HOST - GAME_HEADER)
    }
}
/// Producer and bounded history for one seat's world deltas.
pub struct Stream {
    /// Most recent view compared by the producer.
    last: PlayerWorldView,
    /// Sequence of the latest sealed batch.
    seq: u64,
    /// Encoded events waiting to be sealed.
    pending: Vec<u8>,
    /// Recent sealed batches and their retention timestamps.
    history: VecDeque<(u64, Batch)>,
    /// Encoded byte size of retained batches.
    used: usize,
}
impl Stream {
    /// Create a delta stream from the first complete view.
    ///
    /// - `initial` initial projected view for the seat.
    ///
    /// Returns an empty stream based on a validated observation.
    pub fn new(initial: &PlayerWorldView) -> Result<Self> {
        initial.validate()?;
        Ok(Self {
            last: initial.clone(),
            seq: 0,
            pending: Vec::new(),
            history: VecDeque::new(),
            used: 0,
        })
    }
    // No heartbeat may advance the observation clock past an unsealed change.
    /// Locate the observation boundary safe to publish.
    /// Returns the latest tick before any unsealed change.
    pub fn sealed_tick(&self) -> u64 {
        self.last.tick - u64::from(!self.pending.is_empty())
    }
    /// Compute a digest when the observation is fully sealed.
    /// Returns the digest, `None` while events are pending, or a snapshot error.
    pub fn diagnostic(&self) -> Result<Option<[u8; 32]>> {
        if self.pending.is_empty() {
            Ok(Some(self.last.digest(self.seq, self.last.tick)?))
        } else {
            Ok(None)
        }
    }
    /// Read the latest sealed sequence.
    /// Returns the sequence number before the next batch.
    pub fn sequence(&self) -> u64 {
        self.seq
    }
    /// Compare a new observation and enqueue or seal its events.
    ///
    /// - `cues` sound cues from the observation.
    /// - `now_ms` monotonic time used for history retention.
    /// - `view` new projected world at a later tick.
    ///
    /// Returns a sealed batch when ready, or a view, sequence, or size error.
    pub fn observe(
        &mut self,
        view: &PlayerWorldView,
        cues: &[Cue],
        now_ms: u64,
    ) -> Result<Option<Batch>> {
        let old = &self.last;
        if old.identity != view.identity || old.settings != view.settings {
            return Err(Error::Identity);
        }
        if view.tick <= old.tick {
            return Err(Error::Gap);
        }
        let mut urgent = false;
        let previous_bytes = self.pending.len();
        let bytes = &mut self.pending;
        let emit = |bytes: &mut Vec<u8>, tag: u8| {
            view.tick.put(bytes);
            bytes.push(tag);
        };
        let mut cells = view
            .cells
            .iter()
            .filter(|(id, t)| old.cells.get(id) != Some(*t))
            .peekable();
        while let Some((&start, t)) = cells.next() {
            urgent |= !t.visible;
            emit(bytes, TERRAIN);
            start.put(bytes);
            let offset = bytes.len();
            0u16.put(bytes);
            t.put(bytes);
            let mut len = 1u16;
            while let Some((_, next)) = cells.next_if(|(&id, _)| id == start + len) {
                urgent |= !next.visible;
                next.put(bytes);
                len += 1;
            }
            bytes[offset..offset + 2].copy_from_slice(&len.to_le_bytes());
        }
        for (&id, e) in &old.entities {
            if !view.entities.contains_key(&id) {
                urgent = true;
                let witnessed = e.owner == view.house()
                    || (e.health == 0
                        && e.pose.as_ref().is_some_and(|p| {
                            let (x, y) = p.sample(view.tick);
                            crate::world::geometry::Position { x, y }
                                .cell()
                                .is_some_and(|c| view.visible(c.index() as u16))
                        }));
                emit(bytes, if witnessed { REMOVED } else { LOST });
                id.put(bytes);
            }
        }
        let mut renewals = Vec::new();
        for (&id, e) in &view.entities {
            match old.entities.get(&id) {
                None => {
                    urgent |= id.kind == EFFECT;
                    emit(bytes, APPEAR);
                    id.put(bytes);
                    e.put(bytes)
                }
                Some(before) => {
                    if before == e {
                        continue;
                    }
                    if id.kind == UNIT && continuation(before, e, view.tick) {
                        renewals.push(id.serial);
                        continue;
                    }
                    // A one-tick blink would otherwise be batched with its recovery.
                    if id.kind == EFFECT
                        || (id.kind == UNIT
                            && (before.pose != e.pose
                                || before.visual.as_ref().map(|v| v.hidden)
                                    != e.visual.as_ref().map(|v| v.hidden)))
                    {
                        urgent = true;
                    }
                    let d = delta(before, e);
                    if !d.is_empty() {
                        emit(bytes, CHANGE);
                        id.put(bytes);
                        bytes.extend(d)
                    }
                }
            }
        }
        if !renewals.is_empty() {
            emit(bytes, CONTINUE_MOTION);
            (renewals.len() as u16).put(bytes);
            for serial in renewals {
                serial.put(bytes)
            }
        }
        if view.market != old.market {
            emit(bytes, MARKET);
            view.market.put(bytes)
        }
        if view.economy != old.economy {
            emit(bytes, ECONOMY);
            view.economy.put(bytes)
        }
        if view.status != old.status {
            urgent = true;
            emit(bytes, STATUS);
            view.status.put(bytes)
        }
        urgent |= !cues.is_empty();
        for cue in cues {
            emit(bytes, CUE);
            cue.put(bytes)
        }
        #[cfg(all(test, not(target_arch = "wasm32")))]
        let timer = qualification::profile::timer();
        // Every entity change emits an event. Terrain removals alone do not,
        // so also check the map length before reusing this seat's observation.
        if bytes.len() == previous_bytes && old.cells.len() == view.cells.len() {
            self.last.tick = view.tick;
        } else {
            self.last.clone_from(view);
        }
        #[cfg(all(test, not(target_arch = "wasm32")))]
        qualification::profile::elapsed(timer, |p, ns| p.copies[0] += ns);
        if urgent || previous_bytes != 0 {
            self.seal(now_ms)
        } else {
            Ok(None)
        }
    }
    /// Discard old history until retention time and size limits are met.
    ///
    /// - `now_ms` current monotonic time in milliseconds.
    fn prune(&mut self, now_ms: u64) {
        while self
            .history
            .front()
            .is_some_and(|(ms, _)| now_ms.saturating_sub(*ms) >= 30000 || self.used > MAX_STATE)
        {
            let (_, batch) = self.history.pop_front().unwrap();
            self.used -= batch.encoded_len();
        }
    }
    /// Seal pending changes into the next sequence.
    ///
    /// - `now_ms` monotonic timestamp stored with the batch.
    ///
    /// Returns the sealed batch if changes exist, or a limit error.
    pub fn seal(&mut self, now_ms: u64) -> Result<Option<Batch>> {
        self.prune(now_ms);
        if self.pending.is_empty() {
            return Ok(None);
        }
        let previous = self.seq;
        self.seq = self.seq.checked_add(1).ok_or(Error::Limit)?;
        let batch = Batch {
            identity: self.last.identity.clone(),
            seq: self.seq,
            previous,
            tick: self.last.tick,
            events: std::mem::take(&mut self.pending),
        };
        // A sequence without retained bytes forces snapshot recovery even on Resume.
        if batch.packet_len() > MAX_HOST {
            self.history.clear();
            self.used = 0;
            return Err(Error::Limit);
        }
        self.used += batch.encoded_len();
        self.history.push_back((now_ms, batch.clone()));
        self.prune(now_ms);
        Ok(Some(batch))
    }
    /// Capture a complete view at the current stream boundary.
    ///
    /// - `id` snapshot identifier.
    /// - `now_ms` current monotonic time in milliseconds.
    ///
    /// Returns the snapshot or a sealing or validation error.
    pub fn cut(&mut self, id: u64, now_ms: u64) -> Result<Snapshot> {
        match self.seal(now_ms) {
            Ok(_) | Err(Error::Limit) => (),
            Err(e) => return Err(e),
        }
        Snapshot::new(id, self.seq, self.last.clone())
    }
    /// Retrieve the contiguous delta tail after a sequence.
    ///
    /// - `base` sequence already known to the receiver.
    /// - `now_ms` current time used to prune the history.
    ///
    /// Returns retained batches after that sequence, or a gap error.
    pub fn tail(&mut self, base: u64, now_ms: u64) -> Result<Vec<Batch>> {
        Ok(self.retained(base, now_ms)?.cloned().collect())
    }
    /// Borrow the contiguous suffix without copying its event payloads.
    ///
    /// - `base` sequence already installed.
    /// - `now_ms` monotonic time for history expiry.
    ///
    /// Returns a repeatable iterator or a gap error.
    pub(super) fn retained(
        &mut self,
        base: u64,
        now_ms: u64,
    ) -> Result<impl ExactSizeIterator<Item = &Batch> + Clone> {
        self.prune(now_ms);
        if base > self.seq || self.seq - base > self.history.len() as u64 {
            return Err(Error::Gap);
        }
        let start = self.history.len() - (self.seq - base) as usize;
        Ok(self.history.range(start..).map(|(_, b)| b))
    }
}

/// Consumer-side copy of a seat's observed world.
#[derive(Default)]
pub struct WorldReplica {
    /// Latest validated view, if a snapshot has been installed.
    view: Option<PlayerWorldView>,
    /// Highest applied event sequence.
    seq: u64,
    /// Sequence of the installed snapshot.
    base: u64,
    /// Whether more synchronization is needed before issuing orders.
    recovering: bool,
    /// Recent sequences and digests used to validate duplicate batches.
    recent: VecDeque<(u64, blake3::Hash)>,
}
impl WorldReplica {
    /// Inspect the current observation.
    /// Returns the installed view if one is available.
    pub fn view(&self) -> Option<&PlayerWorldView> {
        self.view.as_ref()
    }
    /// Read how far the replica has applied the stream.
    /// Returns the current event sequence.
    pub fn sequence(&self) -> u64 {
        self.seq
    }
    /// Check whether this replica can support local orders.
    /// Returns whether the view is synchronized, active, and undefeated.
    pub fn can_order(&self) -> bool {
        !self.recovering
            && self.view.as_ref().is_some_and(|v| {
                !v.defeated() && v.status.ending.is_none() && v.status.winner.is_none()
            })
    }
    /// Mark the replica as recovering and disable order input.
    pub fn refresh(&mut self) {
        self.recovering = true
    }
    /// Install a complete snapshot as a new replication base.
    ///
    /// - `s` snapshot received for the local seat.
    ///
    /// Returns success or an error for invalid, older, or mismatched state.
    pub fn install(&mut self, s: Snapshot) -> Result<()> {
        s.view.validate()?;
        if let Some(old) = &self.view {
            if old.identity != s.view.identity
                || old.settings != s.view.settings
                || s.seq < self.seq
                || s.view.tick < old.tick
            {
                return Err(Error::Identity);
            }
        }
        self.seq = s.seq;
        self.base = s.seq;
        self.view = Some(s.view);
        self.recovering = true;
        self.recent.clear();
        Ok(())
    }
    /// Finish recovery at a verified stream position.
    ///
    /// - `seq` last sequence the host confirms.
    /// - `stream` stream being synchronized.
    /// - `tick` latest tick at the confirmed boundary.
    ///
    /// Returns success if the position matches, or a gap error.
    pub fn caught_up(&mut self, stream: u64, seq: u64, tick: u64) -> Result<()> {
        let view = self.view.as_mut().ok_or(Error::Gap)?;
        if view.identity.stream != stream || seq != self.seq || tick < view.tick {
            return Err(Error::Gap);
        }
        view.tick = tick;
        self.recovering = false;
        Ok(())
    }
    /// Apply an event batch and mark the replica for recovery on failure.
    ///
    /// - `batch` host delta to apply.
    ///
    /// Returns the new sound cues or an error from applying the batch.
    pub fn apply(&mut self, batch: &Batch) -> Result<Vec<Cue>> {
        #[cfg(all(test, not(target_arch = "wasm32")))]
        let timer = qualification::profile::timer();
        let result = self.transaction(batch);
        #[cfg(all(test, not(target_arch = "wasm32")))]
        qualification::profile::elapsed(timer, |p, ns| p.apply_ns += ns);
        if result.is_err() {
            self.recovering = true
        }
        result
    }
    /// Validate the entire delta before committing a replacement view.
    ///
    /// - `batch` delta batch for the installed view.
    ///
    /// Returns sound cues from a newly applied batch, or an error if it cannot be applied.
    fn transaction(&mut self, batch: &Batch) -> Result<Vec<Cue>> {
        let old = self.view.as_ref().ok_or(Error::Gap)?;
        if old.identity != batch.identity {
            return Err(Error::Identity);
        }
        if batch.seq <= self.base {
            return Ok(Vec::new());
        }
        let digest = blake3::hash(&batch.bytes());
        if batch.seq <= self.seq {
            return if self.recent.contains(&(batch.seq, digest)) {
                Ok(Vec::new())
            } else {
                Err(Error::Conflict)
            };
        }
        if batch.previous != self.seq
            || self.seq.checked_add(1) != Some(batch.seq)
            || batch.tick < old.tick
        {
            return Err(Error::Gap);
        }
        #[cfg(all(test, not(target_arch = "wasm32")))]
        let timer = qualification::profile::timer();
        let mut view = old.clone();
        #[cfg(all(test, not(target_arch = "wasm32")))]
        qualification::profile::elapsed(timer, |p, ns| p.copies[1] += ns);
        let mut cues = Vec::new();
        let mut input = batch.events.as_slice();
        while !input.is_empty() {
            let tick = u64::read(&mut input)?;
            if tick < view.tick || tick > batch.tick {
                return Err(Error::Gap);
            }
            view.tick = tick;
            match u8::read(&mut input)? {
                TERRAIN => {
                    let start = usize::from(u16::read(&mut input)?);
                    let n = count(&mut input, 4096)?;
                    if n == 0 || start + n > 4096 {
                        return Err(Error::Limit);
                    }
                    for i in start..start + n {
                        view.cells.insert(i as u16, Terrain::read(&mut input)?);
                    }
                }
                APPEAR => {
                    let id = Handle::read(&mut input)?;
                    if view
                        .entities
                        .insert(id, Entity::read(&mut input)?)
                        .is_some()
                    {
                        return Err(Error::Conflict);
                    }
                }
                CONTINUE_MOTION => {
                    let n = count(&mut input, 8192)?;
                    if n == 0 {
                        return Err(Error::Invalid);
                    }
                    for _ in 0..n {
                        let id = Handle {
                            kind: UNIT,
                            serial: u32::read(&mut input)?,
                        };
                        let p = view
                            .entities
                            .get_mut(&id)
                            .and_then(|e| e.pose.as_mut())
                            .ok_or(Error::Invalid)?;
                        advance(p, tick)?;
                    }
                }
                CHANGE => {
                    let id = Handle::read(&mut input)?;
                    change(
                        view.entities.get_mut(&id).ok_or(Error::Invalid)?,
                        &mut input,
                    )?;
                }
                LOST | REMOVED => {
                    view.entities
                        .remove(&Handle::read(&mut input)?)
                        .ok_or(Error::Invalid)?;
                }
                MARKET => view.market = Market::read(&mut input)?,
                ECONOMY => view.economy = Economy::read(&mut input)?,
                STATUS => view.status = Status::read(&mut input)?,
                CUE => {
                    let cue = Cue::read(&mut input)?;
                    if matches!(cue,Cue::Impact{cell,..} if !view.visible(cell)) {
                        return Err(Error::Invalid);
                    }
                    if !self.recovering {
                        cues.push(cue)
                    }
                }
                _ => return Err(Error::Invalid),
            }
        }
        view.tick = batch.tick;
        view.validate()?;
        self.seq = batch.seq;
        self.view = Some(view);
        self.recent.push_back((batch.seq, digest));
        if self.recent.len() > 256 {
            self.recent.pop_front();
        }
        Ok(cues)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod checks;
