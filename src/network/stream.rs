//! Compare only filtered observations. Each stream and its history belong to one seat.
use super::{wire::*, *};
use std::collections::VecDeque;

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
changes!(model:u16=0,owner:u8=1,health:u16=2,pose:Option<Pose> =3,transported:bool=4,animation:u8=5,cargo:Option<u8> =6,facility:Option<Facility> =7,expires:Option<u64> =8);

const TERRAIN: u8 = 1;
const APPEAR: u8 = 2;
const CHANGE: u8 = 3;
const LOST: u8 = 4;
const REMOVED: u8 = 5;
const ECONOMY: u8 = 6;
const STATUS: u8 = 7;
const CUE: u8 = 8;
const MARKET: u8 = 9;
const CONTINUE_MOTION: u8 = 10;

// A continuation is legal only when the previous segment predicts the new
// anchor exactly. A correction or turn still carries the complete new pose.
fn advance(p: &mut Pose, tick: u64) -> Result<()> {
    if !(1..=5).contains(&tick.saturating_sub(p.tick)) || (p.dx == 0 && p.dy == 0) {
        return Err(Error::Invalid);
    }
    (p.x, p.y) = p.sample(tick);
    p.tick = tick;
    Ok(())
}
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub identity: Identity,
    pub seq: u64,
    pub previous: u64,
    pub tick: u64,
    events: Vec<u8>,
}
impl Wire for Batch {
    fn put(&self, out: &mut Vec<u8>) {
        self.identity.put(out);
        self.seq.put(out);
        self.previous.put(out);
        self.tick.put(out);
        out.extend(&self.events)
    }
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
    pub fn encode(&self) -> Vec<u8> {
        self.bytes()
    }
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes, MAX_HOST - 19)
    }
}
pub struct Stream {
    last: PlayerWorldView,
    seq: u64,
    pending: Vec<u8>,
    history: VecDeque<(u64, Batch)>,
    used: usize,
}
impl Stream {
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
    pub fn sealed_tick(&self) -> u64 {
        self.last.tick - u64::from(!self.pending.is_empty())
    }
    pub fn diagnostic(&self) -> Result<Option<[u8; 32]>> {
        if self.pending.is_empty() {
            Ok(Some(self.last.digest(self.seq, self.last.tick)?))
        } else {
            Ok(None)
        }
    }
    pub fn sequence(&self) -> u64 {
        self.seq
    }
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
        let already_pending = !self.pending.is_empty();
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
                    if id.kind == UNIT && before.pose != e.pose {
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
        for cue in cues {
            emit(bytes, CUE);
            cue.put(bytes)
        }
        self.last.clone_from(view);
        if urgent || already_pending {
            self.seal(now_ms)
        } else {
            Ok(None)
        }
    }
    fn prune(&mut self, now_ms: u64) {
        while self
            .history
            .front()
            .is_some_and(|(ms, _)| now_ms.saturating_sub(*ms) >= 30000 || self.used > MAX_STATE)
        {
            let (_, batch) = self.history.pop_front().unwrap();
            self.used -= batch.events.len() + 81;
        }
    }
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
        if batch.events.len() + 81 + 19 > MAX_HOST {
            self.history.clear();
            self.used = 0;
            return Err(Error::Limit);
        }
        self.used += batch.events.len() + 81;
        self.history.push_back((now_ms, batch.clone()));
        self.prune(now_ms);
        Ok(Some(batch))
    }
    pub fn cut(&mut self, id: u64, now_ms: u64) -> Result<Snapshot> {
        match self.seal(now_ms) {
            Ok(_) | Err(Error::Limit) => (),
            Err(e) => return Err(e),
        }
        Snapshot::new(id, self.seq, self.last.clone())
    }
    pub fn tail(&mut self, base: u64, now_ms: u64) -> Result<Vec<Batch>> {
        self.prune(now_ms);
        if base > self.seq || self.seq - base > self.history.len() as u64 {
            return Err(Error::Gap);
        }
        Ok(self
            .history
            .iter()
            .filter(|(_, b)| b.seq > base)
            .map(|(_, b)| b.clone())
            .collect())
    }
}

#[derive(Default)]
pub struct WorldReplica {
    view: Option<PlayerWorldView>,
    seq: u64,
    base: u64,
    recovering: bool,
    recent: VecDeque<(u64, blake3::Hash)>,
}
impl WorldReplica {
    pub fn view(&self) -> Option<&PlayerWorldView> {
        self.view.as_ref()
    }
    pub fn sequence(&self) -> u64 {
        self.seq
    }
    pub fn can_order(&self) -> bool {
        !self.recovering
            && self
                .view
                .as_ref()
                .is_some_and(|v| !v.defeated() && v.status.winner.is_none())
    }
    pub fn refresh(&mut self) {
        self.recovering = true
    }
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
    pub fn caught_up(&mut self, stream: u64, seq: u64, tick: u64) -> Result<()> {
        let view = self.view.as_mut().ok_or(Error::Gap)?;
        if view.identity.stream != stream || seq != self.seq || tick < view.tick {
            return Err(Error::Gap);
        }
        view.tick = tick;
        self.recovering = false;
        Ok(())
    }
    pub fn apply(&mut self, batch: &Batch) -> Result<Vec<Cue>> {
        let result = self.transaction(batch);
        if result.is_err() {
            self.recovering = true
        }
        result
    }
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
        let mut view = old.clone();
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
                    if !view.visible(cue.cell) {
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
