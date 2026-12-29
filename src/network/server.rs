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

/// Request random bytes for a host-generated identifier or credential.
/// Returns the byte array, or an unavailable error if the random source fails.
pub fn secret<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| Error::Unavailable)?;
    Ok(bytes)
}
/// Allocate a nonzero random room or match ID.
/// Returns the generated ID or a random-source error.
fn random_id() -> Result<u64> {
    Ok((u64::from_le_bytes(secret()?) >> 1).max(1))
}
/// State of an outgoing snapshot transfer.
struct Sending {
    /// Manifest announcing the snapshot identity and chunk layout.
    manifest: Manifest,
    /// Complete encoded snapshot held while transfer is active.
    bytes: Vec<u8>,
    /// Index of the next chunk to send.
    index: usize,
    /// Transfer deadline in monotonic milliseconds.
    deadline: u64,
    /// Whether the snapshot end marker has been sent.
    ended: bool,
}
/// Control-plane state for one client connection.
#[derive(Default)]
struct Peer {
    /// Proposed guest name awaiting the host's review.
    name: Option<String>,
    /// Whether the host has approved this peer's join request.
    approved: bool,
    /// Seat bound to this peer after admission.
    seat: Option<u8>,
    /// Per-peer queue of encoded host messages.
    out: Buffer,
    /// Rate limiter for packets received from the peer.
    rate: Rate,
    /// Timestamp of the last received packet.
    seen: u64,
    /// Timestamp used for the peer's latency probes.
    ping: u64,
    /// Timestamp of the last manual snapshot request.
    manual: Option<u64>,
    /// Snapshot currently being sent to this peer.
    transfer: Option<Sending>,
    /// Retries attempted for the active snapshot recovery.
    retries: u8,
    /// Whether the peer should close after pending output drains.
    failed: bool,
}
/// Seat credential and its current connection binding.
struct Grant {
    /// Credential issued when the seat was granted.
    token: Token,
    /// Transport ID currently bound to the seat.
    connection: Option<u64>,
    /// Deadline to resume a disconnected seat.
    expires: u64,
}
/// Host-side room, admission, and replication control state.
pub struct Server {
    /// Room ID written in host packets.
    pub room: u64,
    #[cfg(test)]
    seed: Option<[u8; 3]>,
    /// Recording of the host seat if recording is enabled.
    pub replay: Option<replay::Replay>,
    /// Host audio cues produced by the latest poll.
    pub cues: Vec<Cue>,
    /// Whether to record local seat observations.
    pub recording: bool,
    /// Locally applied order receipts.
    pub results: Results,
    /// Authoritative room roster and phase.
    lobby: Lobby,
    /// Host compatibility fingerprint used for admission and setup.
    compat: Compatibility,
    /// Connection state indexed by transport ID.
    peers: BTreeMap<u64, Peer>,
    /// Current resume grants indexed by seat.
    grants: [Option<Grant>; 3],
    /// Last allocated snapshot transfer ID.
    snapshot: u64,
    /// Time at which the relay connection was lost.
    outage: Option<u64>,
    /// Reported round-trip time by seat.
    pub latency: [u16; 3],
    /// Milliseconds of simulation time discarded when the clock falls behind.
    pub overdue: u64,
    /// Elapsed simulation time waiting to be consumed.
    debt: u64,
    /// Time of the last simulation clock update.
    last: Option<u64>,
}
/// Convert a lobby rejection into a wire message.
///
/// - `reason` reason reported by the lobby.
///
/// Returns its protocol code and associated detail in a reject message.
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
    /// Check whether the room tracks a transport connection.
    ///
    /// - `id` connection ID to look up.
    ///
    /// Returns whether the connection ID belongs to a registered peer.
    pub(super) fn attached(&self, id: u64) -> bool {
        self.peers.contains_key(&id)
    }
    /// Create a host server with a new lobby.
    ///
    /// - `compat` compatibility fingerprint published by the host.
    ///
    /// Returns the initialized server or an error generating IDs or validating the lobby.
    pub fn new(compat: Compatibility) -> Result<Self> {
        Ok(Self {
            room: random_id()?,
            #[cfg(test)]
            seed: None,
            replay: None,
            cues: Vec::new(),
            recording: true,
            results: Default::default(),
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
    #[cfg(test)]
    pub(super) fn fixture(&mut self) {
        self.room = 1;
        self.lobby = Lobby::new(1, self.compat.clone()).unwrap();
        self.seed = Some([1, 2, 3]);
    }
    /// Borrow the lobby state.
    /// Returns the current room roster, settings, and phase.
    pub fn state(&self) -> &RoomState {
        self.lobby.state()
    }
    /// Register a newly opened transport connection.
    ///
    /// - `id` fresh transport connection ID.
    /// - `now` monotonic time in milliseconds.
    ///
    /// Returns success or an error for a duplicate, invalid, or over-capacity connection.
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
    /// Enumerate requests awaiting the host's decision.
    /// Returns the connection IDs and proposed guest names.
    pub fn pending(&self) -> impl Iterator<Item = (u64, &str)> {
        self.peers
            .iter()
            .filter(|(_, p)| p.seat.is_none())
            .filter_map(|(&id, p)| Some((id, p.name.as_deref()?)))
    }
    /// Find the transport to which a seat is attached.
    ///
    /// - `seat` seat to look up.
    ///
    /// Returns its current connection ID, if bound.
    fn route(&self, seat: u8) -> Option<u64> {
        self.grants.get(seat as usize)?.as_ref()?.connection
    }
    /// Encode and queue a host message for one peer.
    ///
    /// - `id` destination connection ID.
    /// - `message` protocol message to send.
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
    /// Queue a host message for all seated guests.
    ///
    /// - `message` payload to send to each attached guest.
    fn broadcast(&mut self, message: Message) {
        for seat in 1..3 {
            if let Some(id) = self.route(seat) {
                self.send(id, message.clone())
            }
        }
    }
    /// Reopen the lobby after failed initial synchronization.
    fn cancel_loading(&mut self) {
        for p in self.peers.values_mut().filter(|p| p.seat.is_some()) {
            p.transfer = None;
            p.out = Buffer::default();
            p.retries = 0;
        }
        self.replay = None;
    }
    /// Publish the latest roster to seated guests.
    fn roster(&mut self) {
        self.broadcast(Message::Room {
            state: self.state().clone(),
        })
    }
    /// Drain the oldest packet for a peer.
    ///
    /// - `id` destination connection ID.
    ///
    /// Returns encoded bytes if the connection has pending output.
    pub fn pop(&mut self, id: u64) -> Option<Vec<u8>> {
        self.peers.get_mut(&id)?.out.pop()
    }
    /// Approve or refuse a pending guest admission request.
    ///
    /// - `allow` whether the host accepts the request.
    /// - `id` pending connection ID.
    ///
    /// Returns success or an identity error if no eligible request exists.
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
    /// Apply a host lobby action and publish changes.
    ///
    /// - `action` action issued by the host.
    /// - `now` current time used for lobby deadlines.
    ///
    /// Returns success or the lobby's rejection reason.
    pub fn configure(&mut self, action: Action, now: u64) -> std::result::Result<(), Rejection> {
        if action == Action::Rematch && self.peers.values().any(|p| p.transfer.is_some()) {
            return Err(Rejection::NotReady);
        }
        let revision = self.state().revision;
        self.lobby.action(HOST, revision, action, now)?;
        if let Action::StartWithout { guests, .. } = action {
            for seat in 1..3 {
                if guests & (1 << seat) == 0 {
                    continue;
                }
                if let Some(id) = self.route(seat) {
                    self.send(
                        id,
                        Message::Reject {
                            code: 12,
                            detail: 0,
                        },
                    );
                    if let Some(peer) = self.peers.get_mut(&id) {
                        peer.seat = None;
                        peer.failed = true;
                    }
                }
                self.grants[seat as usize] = None;
            }
        }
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
    /// Construct the authoritative match and start initial synchronization.
    ///
    /// - `assets` assets borrowed by the authority.
    /// - `now` current time in milliseconds.
    ///
    /// Returns the prepared authority, or a setup, recording, or snapshot error.
    pub fn prepare<'a>(&mut self, assets: &'a mut GameAssets, now: u64) -> Result<Authority<'a>> {
        if self.state().phase != LOADING {
            return Err(Error::Invalid);
        }
        let state = self.state().clone();
        let setup = state.setup_digest(&self.compat);
        let preset = Preset::authored(assets, state.preset())
            .map_err(|_| Error::Invalid)?
            .digest();
        let seed = secret()?;
        #[cfg(test)]
        let seed = self.seed.unwrap_or(seed);
        let mut game = Authority::prepare(assets, self.room, state.clone(), setup, seed)?;
        self.replay = if self.recording {
            Some(replay::Replay::new(game.stream(0)?.cut(1, now)?)?)
        } else {
            None
        };
        self.results = Default::default();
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
        if state.humans() == 1 {
            self.lobby
                .installed(HOST, state.match_id, now)
                .map_err(|_| Error::Invalid)?;
        }
        Ok(game)
    }
    /// Start transferring a new snapshot to one guest.
    ///
    /// - `game` authority supplying the projected stream.
    /// - `id` receiving connection ID.
    /// - `now` start time for the transfer deadline.
    /// - `request` guest request ID, or zero for a host-initiated transfer.
    /// - `seat` seat whose view is being sent.
    ///
    /// Returns success or an error cutting, encoding, or registering the snapshot.
    fn begin(
        &mut self,
        id: u64,
        seat: u8,
        request: u64,
        game: &mut Authority,
        now: u64,
    ) -> Result<()> {
        self.snapshot = self.snapshot.checked_add(1).ok_or(Error::Limit)?;
        #[cfg(test)]
        qualification::profile::record(|p| p.cuts[seat as usize] = now);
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
    /// Retry snapshot recovery or mark the peer for closure.
    ///
    /// - `game` authority supplying the replacement snapshot.
    /// - `id` connection to retry.
    /// - `now` timestamp used for the new transfer.
    /// - `seat` recovering seat.
    ///
    /// Returns success or an error starting the replacement transfer.
    fn retry(&mut self, id: u64, seat: u8, game: &mut Authority, now: u64) -> Result<()> {
        let p = self.peers.get_mut(&id).ok_or(Error::Identity)?;
        if p.retries >= 2 {
            p.failed = true;
            return Ok(());
        }
        p.retries += 1;
        self.begin(id, seat, 0, game, now)
    }
    /// Queue the batches that bring the guest up to date.
    ///
    /// - `base` sequence already installed by the guest.
    /// - `game` authority supplying the stream history.
    /// - `id` destination connection ID.
    /// - `now` time used to seal and prune history.
    /// - `seat` seat being synchronized.
    ///
    /// Returns success or an error if history or queue capacity is insufficient.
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
    /// Bind a connection and resume credential to a seat.
    ///
    /// - `id` connection receiving the grant.
    /// - `seat` assigned human seat.
    /// - `token` credential for later reattachment.
    fn grant(&mut self, id: u64, seat: u8, token: Token) {
        self.peers.get_mut(&id).unwrap().seat = Some(seat);
        self.grants[seat as usize] = Some(Grant {
            token,
            connection: Some(id),
            expires: u64::MAX,
        });
    }
    /// Remove a connection and adjust its seat or resume grant.
    ///
    /// - `id` closed connection ID.
    /// - `now` current time used to schedule any resume deadline.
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
    /// Process one guest message for the attached connection.
    ///
    /// - `bytes` complete encoded guest packet.
    /// - `game` authority when a match has been prepared.
    /// - `id` sending connection ID.
    /// - `now` packet arrival time in milliseconds.
    ///
    /// Returns success or an error from protocol, admission, or game processing.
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
                    #[cfg(test)]
                    qualification::profile::record(|p| p.retries[0] += 1);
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
                        #[cfg(test)]
                        qualification::profile::record(|p| p.retries[1] += 1);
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
    /// Mark when the current relay outage began.
    ///
    /// - `now` monotonic time at which the outage was observed.
    pub fn outage(&mut self, now: u64) {
        self.outage.get_or_insert(now);
    }
    /// Restore the room after a relay reattachment.
    ///
    /// - `now` recovery time in milliseconds.
    ///
    /// Returns success or an error if no outage was recorded or its deadline expired.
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
    /// Abort the match and notify seated guests.
    pub fn abort(&mut self) {
        let _ = self.lobby.end(true);
        self.broadcast(Message::Abort { reason: 1 })
    }
    /// Poll deadlines, snapshot transfers, and due simulation ticks.
    ///
    /// - `game` current match authority when available.
    /// - `now` monotonic time in milliseconds.
    ///
    /// Returns connection IDs that the transport should close, or a processing error.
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
                    #[cfg(test)]
                    qualification::profile::record(|p| p.retries[2] += 1);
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
                #[cfg(all(test, not(target_arch = "wasm32")))]
                let timer = qualification::profile::timer();
                let outputs = game.step(now)?;
                #[cfg(all(test, not(target_arch = "wasm32")))]
                qualification::profile::elapsed(timer, |p, ns| p.steps.push((ns / 1000) as u64));
                self.cues.extend_from_slice(&outputs[0].cues);
                for r in &outputs[0].receipts {
                    self.results.record(r.clone());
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

#[cfg(test)]
mod pacing;
