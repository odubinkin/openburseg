//! Native host control plane. Connection IDs are fresh transport epochs, never seats.
use super::{
    lobby::*,
    orders::*,
    protocol::*,
    transport::{Buffer, Rate},
    *,
};
use crate::{assets::GameAssets, world::skirmish::Preset};
use std::collections::BTreeMap;

pub fn secret<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| Error::Unavailable)?;
    Ok(bytes)
}
fn random_id() -> Result<u64> {
    Ok((u64::from_le_bytes(secret()?) >> 1).max(1))
}
struct Sending {
    manifest: Manifest,
    bytes: Vec<u8>,
    index: usize,
    deadline: u64,
    ended: bool,
}
#[derive(Default)]
struct Peer {
    name: Option<String>,
    approved: bool,
    seat: Option<u8>,
    out: Buffer,
    rate: Rate,
    seen: u64,
    ping: u64,
    manual: Option<u64>,
    transfer: Option<Sending>,
    retries: u8,
    failed: bool,
}
struct Grant {
    token: Token,
    connection: Option<u64>,
    expires: u64,
}
pub struct Server {
    pub room: u64,
    pub replay: Option<replay::Replay>,
    pub cues: Vec<Cue>,
    pub recording: bool,
    pub last_receipt: Option<Receipt>,
    lobby: Lobby,
    compat: Compatibility,
    peers: BTreeMap<u64, Peer>,
    grants: [Option<Grant>; 3],
    snapshot: u64,
    outage: Option<u64>,
    pub latency: [u16; 3],
    pub overdue: u64,
    debt: u64,
    last: Option<u64>,
}
fn rejection(reason: Rejection) -> Message {
    let (code, detail) = match reason {
        Rejection::Full => (1, 0),
        Rejection::Duplicate => (2, 0),
        Rejection::Stale(rev) => (3, rev),
        Rejection::Incompatible => (4, 0),
        Rejection::NotReady => (5, 0),
        _ => (6, 0),
    };
    Message::Reject { code, detail }
}
impl Server {
    pub(super) fn attached(&self, id: u64) -> bool {
        self.peers.contains_key(&id)
    }
    pub fn new(compat: Compatibility) -> Result<Self> {
        Ok(Self {
            room: random_id()?,
            replay: None,
            cues: Vec::new(),
            recording: true,
            last_receipt: None,
            lobby: Lobby::new(random_id()?, compat.clone())?,
            compat,
            peers: Default::default(),
            grants: Default::default(),
            snapshot: 0,
            outage: None,
            latency: [0; 3],
            overdue: 0,
            debt: 0,
            last: None,
        })
    }
    pub fn state(&self) -> &RoomState {
        self.lobby.state()
    }
    pub fn connect(&mut self, id: u64, now: u64) -> Result<()> {
        if id == 0 || self.peers.contains_key(&id) || self.peers.len() >= 8 {
            return Err(Error::Limit);
        }
        self.peers.insert(
            id,
            Peer {
                seen: now,
                ping: now,
                ..Default::default()
            },
        );
        Ok(())
    }
    pub fn pending(&self) -> impl Iterator<Item = (u64, &str)> {
        self.peers
            .iter()
            .filter(|(_, p)| p.seat.is_none())
            .filter_map(|(&id, p)| Some((id, p.name.as_deref()?)))
    }
    fn route(&self, seat: u8) -> Option<u64> {
        self.grants.get(seat as usize)?.as_ref()?.connection
    }
    fn send(&mut self, id: u64, message: Message) {
        let packet = Packet {
            room: self.room,
            match_id: self.state().match_id,
            message,
        };
        if let Some(peer) = self.peers.get_mut(&id) {
            if packet.encode().and_then(|b| peer.out.push(b)).is_err() {
                peer.failed = true
            }
        }
    }
    fn broadcast(&mut self, message: Message) {
        for seat in 1..3 {
            if let Some(id) = self.route(seat) {
                self.send(id, message.clone())
            }
        }
    }
    fn cancel_loading(&mut self) {
        for p in self.peers.values_mut().filter(|p| p.seat.is_some()) {
            p.transfer = None;
            p.out = Buffer::default();
            p.retries = 0;
        }
        self.replay = None;
    }
    fn roster(&mut self) {
        self.broadcast(Message::Room {
            state: self.state().clone(),
        })
    }
    pub fn pop(&mut self, id: u64) -> Option<Vec<u8>> {
        self.peers.get_mut(&id)?.out.pop()
    }
    pub fn confirm(&mut self, id: u64, allow: bool) -> Result<()> {
        let peer = self.peers.get(&id).ok_or(Error::Identity)?;
        if peer.seat.is_some() || peer.name.is_none() {
            return Err(Error::Identity);
        }
        if allow && self.state().free() > 0 {
            let peer = self.peers.get_mut(&id).unwrap();
            peer.name = None;
            peer.approved = true;
            self.send(
                id,
                Message::Offer {
                    state: self.state().clone(),
                },
            )
        } else {
            self.send(id, rejection(Rejection::Full));
            self.peers.get_mut(&id).unwrap().failed = true
        }
        Ok(())
    }
    pub fn configure(&mut self, action: Action, now: u64) -> std::result::Result<(), Rejection> {
        if action == Action::Rematch && self.peers.values().any(|p| p.transfer.is_some()) {
            return Err(Rejection::NotReady);
        }
        let revision = self.state().revision;
        self.lobby.action(HOST, revision, action, now)?;
        if action == Action::Rematch {
            for seat in 1..3 {
                if self.route(seat).is_none() && self.state().humans() & (1 << seat) != 0 {
                    self.grants[seat as usize] = None;
                    self.lobby
                        .action(seat, self.state().revision, Action::Leave, now)?;
                }
            }
            for seat in 1..3 {
                if let Some(id) = self.route(seat) {
                    let token = secret().map_err(|_| Rejection::Invalid)?;
                    self.grants[seat as usize].as_mut().unwrap().token = token;
                    let p = self.peers.get_mut(&id).unwrap();
                    p.transfer = None;
                    p.manual = None;
                    // Keep the queued terminal batch and roster ahead of Rematch.
                    p.retries = 0;
                    self.send(
                        id,
                        Message::Rematch {
                            state: self.state().clone(),
                            token,
                        },
                    )
                }
            }
        }
        self.roster();
        Ok(())
    }
    pub fn prepare<'a>(&mut self, assets: &'a mut GameAssets, now: u64) -> Result<Authority<'a>> {
        if self.state().phase != LOADING {
            return Err(Error::Invalid);
        }
        let state = self.state().clone();
        let setup = state.setup_digest(&self.compat);
        let preset = Preset::authored(assets, state.preset())
            .map_err(|_| Error::Invalid)?
            .digest();
        let mut game = Authority::prepare(assets, self.room, state.clone(), setup, secret()?)?;
        self.replay = if self.recording {
            Some(replay::Replay::new(game.stream(0)?.cut(1, now)?)?)
        } else {
            None
        };
        self.last_receipt = None;
        self.last = None;
        self.debt = 0;
        for seat in 1..3 {
            if let Some(id) = self.route(seat) {
                let stream = game.view(seat)?.identity.stream;
                self.send(
                    id,
                    Message::Prepare {
                        state: state.clone(),
                        setup,
                        preset,
                        stream,
                    },
                );
                self.begin(id, seat, 0, &mut game, now)?;
            }
        }
        Ok(game)
    }
    fn begin(
        &mut self,
        id: u64,
        seat: u8,
        request: u64,
        game: &mut Authority,
        now: u64,
    ) -> Result<()> {
        self.snapshot = self.snapshot.checked_add(1).ok_or(Error::Limit)?;
        let mut snapshot = game.stream(seat)?.cut(self.snapshot, now)?;
        if snapshot.view.status.winner.is_none() {
            snapshot.phase = self.state().phase;
        }
        let (manifest, bytes) = snapshot.encode()?;
        let p = self.peers.get_mut(&id).ok_or(Error::Identity)?;
        let old = p.transfer.replace(Sending {
            manifest: manifest.clone(),
            bytes,
            index: 0,
            deadline: now + 15000,
            ended: false,
        });
        if let Some(old) = old {
            self.send(
                id,
                Message::Cancelled {
                    id: old.manifest.id,
                },
            )
        }
        self.send(id, Message::Begin { request, manifest });
        Ok(())
    }
    fn retry(&mut self, id: u64, seat: u8, game: &mut Authority, now: u64) -> Result<()> {
        let p = self.peers.get_mut(&id).ok_or(Error::Identity)?;
        if p.retries >= 2 {
            p.failed = true;
            return Ok(());
        }
        p.retries += 1;
        self.begin(id, seat, 0, game, now)
    }
    fn catch_up(
        &mut self,
        id: u64,
        seat: u8,
        base: u64,
        game: &mut Authority,
        now: u64,
    ) -> Result<()> {
        let stream = game.view(seat)?.identity.stream;
        let history = game.stream(seat)?;
        history.seal(now)?;
        let tick = history.sealed_tick();
        let tail = history.tail(base, now)?;
        if tail.iter().map(|b| b.encode().len() + 19).sum::<usize>() + self.peers[&id].out.size()
            > 900000
        {
            return Err(Error::Limit);
        }
        for batch in tail {
            self.send(id, Message::Events { batch })
        }
        self.send(
            id,
            Message::CaughtUp {
                stream,
                seq: history.sequence(),
                tick,
            },
        );
        let p = self.peers.get_mut(&id).unwrap();
        p.transfer = None;
        p.retries = 0;
        Ok(())
    }
    fn grant(&mut self, id: u64, seat: u8, token: Token) {
        self.peers.get_mut(&id).unwrap().seat = Some(seat);
        self.grants[seat as usize] = Some(Grant {
            token,
            connection: Some(id),
            expires: u64::MAX,
        });
    }
    pub fn disconnect(&mut self, id: u64, now: u64) {
        let Some(seat) = self.peers.remove(&id).and_then(|p| p.seat) else {
            return;
        };
        if self.route(seat) != Some(id) {
            return;
        }
        if matches!(self.state().phase, PLAY | RESULTS) {
            let grant = self.grants[seat as usize].as_mut().unwrap();
            grant.connection = None;
            grant.expires = now + 60000;
        } else {
            self.grants[seat as usize] = None;
            if matches!(self.state().phase, LOADING | COUNTDOWN) {
                self.cancel_loading()
            }
            let _ = self
                .lobby
                .action(seat, self.state().revision, Action::Leave, now);
            self.roster()
        }
    }
    pub fn receive(
        &mut self,
        id: u64,
        bytes: &[u8],
        now: u64,
        game: Option<&mut Authority>,
    ) -> Result<()> {
        let peer = self.peers.get_mut(&id).ok_or(Error::Identity)?;
        if !peer.rate.allow(now) || peer.failed {
            return Err(Error::Limit);
        }
        let p = Packet::parse(bytes, Sender::Guest)?;
        peer.seen = now;
        let seat = peer.seat;
        if let Message::Hello { compat, name } = p.message {
            if seat.is_some() || peer.name.is_some() || peer.approved {
                return Err(Error::Identity);
            }
            if compat != self.compat {
                let code = if compat.catalog != self.compat.catalog {
                    10
                } else if compat.layouts != self.compat.layouts {
                    11
                } else {
                    4
                };
                self.send(id, Message::Reject { code, detail: 0 });
                self.peers.get_mut(&id).unwrap().failed = true;
                return Ok(());
            }
            peer.name = Some(name);
            return Ok(());
        }
        // In-flight acknowledgements can cross an aborted start or a rematch.
        if seat.is_some()
            && p.room == self.room
            && p.match_id.checked_add(1) == Some(self.state().match_id)
        {
            return Ok(());
        }
        if p.room != self.room || p.match_id != self.state().match_id {
            return Err(Error::Identity);
        }
        if let Message::Resume {
            token,
            stream,
            seq,
            retained,
            first_pending,
        } = p.message
        {
            if seat.is_some()
                || self.outage.is_some()
                || !matches!(self.state().phase, PLAY | RESULTS)
            {
                return Err(Error::Identity);
            }
            let game = game.ok_or(Error::Unavailable)?;
            let seat = self
                .grants
                .iter()
                .position(|g| {
                    g.as_ref()
                        .is_some_and(|g| g.token == token && now < g.expires)
                })
                .ok_or(Error::Identity)? as u8;
            let next = game.next_id(seat)?;
            if first_pending.is_some_and(|first| first == 0 || first > next || next - first > 128) {
                return Err(Error::Invalid);
            }
            if let Some(old) = self.route(seat) {
                self.peers.remove(&old);
            }
            let token = secret()?;
            self.grant(id, seat, token);
            self.send(
                id,
                Message::Resumed {
                    seat,
                    token,
                    next: game.next_id(seat)?,
                },
            );
            self.send(
                id,
                Message::Room {
                    state: self.state().clone(),
                },
            );
            // A single resume may cover a full input window. Deliver cached results
            // before the cut, without generating a burst of up to 128 queries.
            if let Some(first) = first_pending {
                for cmd in first..next {
                    if let Some(receipt) = game.receipt(seat, cmd)? {
                        self.send(id, Message::Result { receipt });
                    }
                }
            }
            if !retained
                || stream != game.view(seat)?.identity.stream
                || self.catch_up(id, seat, seq, game, now).is_err()
            {
                self.begin(id, seat, 0, game, now)?
            }
            return Ok(());
        }
        if let Message::Join { revision } = p.message {
            if seat.is_some() || !self.peers[&id].approved {
                return Err(Error::Identity);
            }
            let token = secret()?;
            match self.lobby.join(revision, &self.compat) {
                Ok(seat) => {
                    self.grant(id, seat, token);
                    self.send(id, Message::Granted { seat, token });
                    self.roster()
                }
                Err(e) => {
                    self.send(id, rejection(e));
                    self.send(
                        id,
                        Message::Offer {
                            state: self.state().clone(),
                        },
                    )
                }
            }
            return Ok(());
        }
        let seat = seat.ok_or(Error::Identity)?;
        if self.route(seat) != Some(id) {
            return Err(Error::Identity);
        }
        match p.message {
            Message::Choose { revision, .. }
            | Message::Ready {
                revision, on: _, ..
            } => {
                let action = match p.message {
                    Message::Choose { house, .. } => Action::Choose(house),
                    Message::Ready { on, .. } => Action::Ready(on),
                    _ => unreachable!(),
                };
                if let Err(e) = self.lobby.action(seat, revision, action, now) {
                    self.send(id, rejection(e))
                }
                self.roster()
            }
            Message::Leave {} => self.disconnect(id, now),
            Message::Pong { time, .. } => {
                self.latency[seat as usize] = now.saturating_sub(time).min(65535) as u16;
                self.broadcast(Message::Latency {
                    seat,
                    ms: self.latency[seat as usize],
                })
            }
            Message::Progress { stream, seq, .. } => {
                let game = game.ok_or(Error::Unavailable)?;
                if game.view(seat)?.identity.stream != stream || seq > game.stream(seat)?.sequence()
                {
                    return Err(Error::Identity);
                }
            }
            Message::Installed { id: snapshot, seq } => {
                let Some(t) = &self.peers[&id].transfer else {
                    return Ok(());
                };
                if snapshot != t.manifest.id {
                    return Ok(());
                }
                if !t.ended || seq != t.manifest.seq {
                    return Err(Error::Invalid);
                }
                let game = game.ok_or(Error::Unavailable)?;
                if self.catch_up(id, seat, seq, game, now).is_err() {
                    return self.retry(id, seat, game, now);
                }
                if self.state().phase == LOADING {
                    self.lobby
                        .installed(seat, p.match_id, now)
                        .map_err(|_| Error::Timeout)?;
                    if self.state().phase == COUNTDOWN {
                        self.broadcast(Message::Countdown { ms: 3000 })
                    }
                }
            }
            Message::Request {
                request,
                reason,
                stream,
                seq,
            } => {
                let game = game.ok_or(Error::Unavailable)?;
                if reason > 3
                    || stream != game.view(seat)?.identity.stream
                    || seq > game.stream(seat)?.sequence()
                {
                    return Err(Error::Identity);
                }
                let peer = self.peers.get_mut(&id).unwrap();
                if peer.transfer.is_some() {
                    if reason == 2 {
                        return self.retry(id, seat, game, now);
                    }
                    return Ok(());
                }
                if reason == 0 {
                    let remaining = peer
                        .manual
                        .map_or(0, |last| (last + 5000).saturating_sub(now));
                    if remaining > 0 {
                        self.send(
                            id,
                            Message::Reject {
                                code: 7,
                                detail: remaining,
                            },
                        );
                        return Ok(());
                    }
                    peer.manual = Some(now);
                }
                self.begin(id, seat, request, game, now)?
            }
            Message::Submit { order }
                if self.state().phase == PLAY && self.peers[&id].transfer.is_none() =>
            {
                let game = game.ok_or(Error::Unavailable)?;
                let cmd = order.id;
                let code = match game.submit(seat, order)? {
                    Admission::Cached(receipt) => {
                        self.send(id, Message::Result { receipt });
                        return Ok(());
                    }
                    Admission::Queued | Admission::Pending => return Ok(()),
                    Admission::AlreadyFinalized => 1,
                    Admission::Expected(_) => 2,
                    Admission::Overloaded => 3,
                };
                self.send(
                    id,
                    Message::Acknowledged {
                        id: cmd,
                        code,
                        next: game.next_id(seat)?,
                    },
                );
            }
            Message::Query { id: cmd } => {
                let game = game.ok_or(Error::Unavailable)?;
                if let Some(receipt) = game.receipt(seat, cmd)? {
                    self.send(id, Message::Result { receipt })
                } else {
                    self.send(
                        id,
                        Message::Acknowledged {
                            id: cmd,
                            code: 1,
                            next: game.next_id(seat)?,
                        },
                    )
                }
            }
            _ => return Err(Error::Invalid),
        }
        Ok(())
    }
    pub fn outage(&mut self, now: u64) {
        self.outage.get_or_insert(now);
    }
    pub fn rebind(&mut self, now: u64) -> Result<()> {
        let start = self.outage.take().ok_or(Error::Invalid)?;
        if now.saturating_sub(start) >= 60000 {
            self.abort();
            return Err(Error::Timeout);
        }
        for grant in self.grants.iter_mut().flatten() {
            grant.expires = grant.expires.saturating_add(now - start)
        }
        self.last = Some(now);
        Ok(())
    }
    pub fn abort(&mut self) {
        let _ = self.lobby.end(true);
        self.broadcast(Message::Abort { reason: 1 })
    }
    pub fn poll(&mut self, now: u64, mut game: Option<&mut Authority>) -> Result<Vec<u64>> {
        self.cues.clear();
        if let Some(at) = self.outage {
            if now.saturating_sub(at) >= 60000 {
                self.abort()
            }
            return Ok(Vec::new());
        }
        let mut closed = Vec::new();
        for id in self.peers.keys().copied().collect::<Vec<_>>() {
            let p = self.peers.get_mut(&id).unwrap();
            // Allow time for a human to review a compatible admission request.
            let timeout = if p.name.is_some() { 60000 } else { 6000 };
            if (p.failed && p.out.size() == 0) || now.saturating_sub(p.seen) >= timeout {
                self.disconnect(id, now);
                closed.push(id);
                continue;
            }
            let Some(seat) = p.seat else { continue };
            let mut next = None;
            if let Some(t) = &mut p.transfer {
                if now >= t.deadline {
                    if let Some(game) = game.as_deref_mut() {
                        self.retry(id, seat, game, now)?
                    }
                    continue;
                }
                if !t.ended && p.out.size() < CHUNK * 2 {
                    let id = t.manifest.id;
                    if t.index < usize::from(t.manifest.chunks) {
                        let start = t.index * CHUNK;
                        next = Some(Message::Chunk {
                            id,
                            index: t.index as u16,
                            bytes: t.bytes[start..(start + CHUNK).min(t.bytes.len())].to_vec(),
                        });
                        t.index += 1
                    } else {
                        next = Some(Message::End { id });
                        t.ended = true
                    }
                }
            }
            if now.saturating_sub(p.ping) >= 2000 {
                p.ping = now;
                let (tick, seq, digest) = if let Some(game) = game.as_deref_mut() {
                    let stream = game.stream(seat)?;
                    (
                        stream.sealed_tick(),
                        stream.sequence(),
                        stream.diagnostic()?,
                    )
                } else {
                    (0, 0, None)
                };
                self.send(
                    id,
                    Message::Ping {
                        time: now,
                        digest,
                        tick,
                        seq,
                    },
                )
            }
            if let Some(message) = next {
                self.send(id, message)
            }
        }
        let before = self.state().phase;
        self.lobby.poll(now).map_err(|_| Error::Invalid)?;
        if before != self.state().phase {
            if self.state().phase == PLAY {
                game.as_deref_mut().ok_or(Error::Invalid)?.go();
                self.last = Some(now);
                self.broadcast(Message::Go {})
            } else {
                if self.state().phase == OPEN {
                    self.cancel_loading()
                }
                self.roster()
            }
        }
        if self.state().phase == PLAY {
            let game = game.ok_or(Error::Invalid)?;
            for seat in 1..3 {
                if self.grants[seat].as_ref().is_some_and(|g| now >= g.expires) {
                    self.grants[seat] = None;
                    game.forfeit(seat as u8)
                }
            }
            let step = if self.state().fast { 16 } else { 20 };
            let elapsed = now.saturating_sub(self.last.replace(now).unwrap_or(now));
            self.debt = self.debt.saturating_add(elapsed);
            if self.debt > step * 8 {
                self.overdue += self.debt - step * 8;
                self.debt = step * 8
            }
            while self.debt >= step {
                self.debt -= step;
                let outputs = game.step(now)?;
                self.cues.extend_from_slice(&outputs[0].cues);
                if let Some(r) = outputs[0].receipts.last() {
                    self.last_receipt = Some(r.clone())
                }
                if let Some(replay) = &mut self.replay {
                    if let Some(batch) = &outputs[0].batch {
                        replay.append(batch.clone())?
                    }
                    if outputs[0].refresh {
                        let id = game.tick() + 1;
                        replay.replacement(game.stream(0)?.cut(id, now)?)?
                    }
                    replay.checkpoint(game.stream(0)?.sealed_tick())?;
                }
                for (seat, o) in outputs.into_iter().enumerate().skip(1) {
                    let seat = seat as u8;
                    let Some(id) = self.route(seat) else { continue };
                    for receipt in o.receipts {
                        self.send(id, Message::Result { receipt })
                    }
                    if self.peers[&id].transfer.is_none() {
                        if o.refresh {
                            self.begin(id, seat, 0, game, now)?
                        } else if let Some(batch) = o.batch {
                            self.send(id, Message::Events { batch })
                        }
                    }
                }
                if game.status().winner.is_some() {
                    self.lobby.end(false).map_err(|_| Error::Invalid)?;
                    self.roster();
                    break;
                }
            }
        }
        Ok(closed)
    }
}
