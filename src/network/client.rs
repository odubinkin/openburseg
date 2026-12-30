//! Shared desktop/browser guest. Host observations are the only game state.
use super::{lobby::*, orders::*, protocol::*, transport::Buffer, *};
use crate::{assets::GameAssets, world::skirmish::Preset};
use std::collections::BTreeSet;

/// Guest protocol state shared by the desktop and browser transports.
pub struct Client {
    /// Guest-side transport and recovery counters.
    pub diagnostics: transport::Diagnostics,
    /// Timestamp at which the current reconnect sequence began.
    reconnecting_since: Option<u64>,
    /// Local compatibility data sent to the host.
    compat: Compatibility,
    /// Local setup digests for the full-size maps.
    presets: std::collections::BTreeMap<u8, [u8; 32]>,
    /// Room ID assigned during admission.
    room: u64,
    /// Credential used to resume this seat.
    token: Option<Token>,
    /// Latest accepted lobby state.
    pub state: Option<RoomState>,
    /// Assigned seat, or the empty-seat sentinel before admission.
    pub seat: u8,
    /// Identity of the current match stream.
    identity: Option<Identity>,
    /// Latest installed and applied world state.
    pub replica: WorldReplica,
    /// Active snapshot ID and its partial transfer.
    transfer: Option<(u64, Transfer)>,
    /// Highest snapshot manifest ID already seen.
    latest: u64,
    /// Last issued snapshot request ID.
    request: u64,
    /// Verified, cached download for this result only.
    #[cfg(not(target_arch = "wasm32"))]
    pub replay: Option<replay::Archive>,
    /// Browser cache availability marker.
    #[cfg(target_arch = "wasm32")]
    pub replay: Option<()>,
    /// One pending replay transfer.
    download: Option<replay::Download>,
    /// IDs of issued orders that still await receipts.
    pub pending: BTreeSet<u64>,
    /// Reported round-trip times per seat.
    pub latency: [u16; 3],
    /// Latest protocol error code and its associated detail.
    pub error: Option<(u8, u64)>,
    /// Replicated sound cues awaiting local playback.
    pub cues: Vec<Cue>,
    /// Finalized commands waiting for the battlefield.
    pub results: Results,
    /// Whether snapshot or stream recovery is in progress.
    pub refreshing: bool,
    /// Whether the guest considers its session connected.
    pub connected: bool,
    /// Most recent authoritative tick observed by this client.
    pub observed_tick: u64,
    /// Order ID to allocate next.
    next: u64,
    /// Encoded packets awaiting the guest transport.
    out: Buffer,
    /// Timestamp of the last accepted host packet.
    last_seen: u64,
}
impl Client {
    /// Prepare a guest and queue its initial hello.
    ///
    /// - `assets` locally installed game assets.
    /// - `name` name advertised to the host.
    /// - `now` initial monotonic time in milliseconds.
    ///
    /// Returns the client, or an error from compatibility checks or packet encoding.
    pub fn new(assets: &GameAssets, name: String, now: u64) -> Result<Self> {
        let compat = Compatibility::local(assets)?;
        let mut presets = std::collections::BTreeMap::new();
        for &(id, _) in crate::world::skirmish::maps::MAPS {
            presets.insert(
                id,
                Preset::authored(assets, id)
                    .map_err(|_| Error::Invalid)?
                    .digest(),
            );
        }
        let mut client = Self {
            diagnostics: Default::default(),
            reconnecting_since: None,
            compat: compat.clone(),
            presets,
            room: 0,
            token: None,
            state: None,
            seat: EMPTY,
            identity: None,
            replica: WorldReplica::default(),
            transfer: None,
            latest: 0,
            request: 0,
            replay: None,
            download: None,
            pending: Default::default(),
            latency: [0; 3],
            error: None,
            cues: Vec::new(),
            results: Default::default(),
            refreshing: false,
            connected: true,
            observed_tick: 0,
            next: 1,
            out: Default::default(),
            last_seen: now,
        };
        client.send(Message::Hello { compat, name })?;
        Ok(client)
    }
    /// Encode and queue a guest packet for the current room.
    ///
    /// - `message` protocol message to wrap and queue.
    ///
    /// Returns success or an encoding or queue-limit error.
    fn send(&mut self, message: Message) -> Result<()> {
        let packet = Packet {
            room: self.room,
            match_id: self.state.as_ref().map_or(0, |s| s.match_id),
            message,
        };
        self.out.push(packet.encode()?)?;
        self.diagnostics.up.peak = self.diagnostics.up.peak.max(self.out.size());
        Ok(())
    }
    /// Remove the oldest outgoing packet.
    /// Returns encoded bytes when the transport has a packet to send.
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        let bytes = self.out.pop()?;
        self.diagnostics.up.sent(bytes.len(), true);
        Some(bytes)
    }
    /// Inspect the current lobby phase.
    /// Returns the host-reported phase, or the default phase before a roster is installed.
    pub fn phase(&self) -> u8 {
        self.state.as_ref().map_or(OPEN, |s| s.phase)
    }
    /// Ask the host to assign a house to this seat.
    ///
    /// - `house` requested house ID.
    ///
    /// Returns success if the selection was queued.
    pub fn choose(&mut self, house: u8) -> Result<()> {
        self.send(Message::Choose {
            revision: self.state.as_ref().ok_or(Error::Unavailable)?.revision,
            house,
        })
    }
    /// Send a change to the seat's readiness.
    ///
    /// - `on` whether the seat should be marked ready.
    ///
    /// Returns success if the change was queued.
    pub fn ready(&mut self, on: bool) -> Result<()> {
        self.send(Message::Ready {
            revision: self.state.as_ref().ok_or(Error::Unavailable)?.revision,
            on,
        })
    }
    /// Check whether the local seat can currently issue orders.
    /// Returns whether the connection and replicated state permit an order.
    pub fn can_order(&self) -> bool {
        self.connected && self.phase() == PLAY && !self.refreshing && self.replica.can_order()
    }
    /// Allocate an order ID and queue the command.
    ///
    /// - `intent` command to execute.
    /// - `subjects` actor handles targeted by the command.
    ///
    /// Returns the assigned ID, or an error if orders are unavailable or invalid.
    pub fn order(&mut self, subjects: Vec<Handle>, intent: Intent) -> Result<u64> {
        if !self.can_order() || self.pending.len() >= 128 {
            return Err(Error::Unavailable);
        }
        let id = self.next;
        let order = Order {
            match_id: self.state.as_ref().unwrap().match_id,
            id,
            subjects,
            intent,
        };
        order.validate()?;
        self.send(Message::Submit { order })?;
        self.pending.insert(id);
        self.next += 1;
        Ok(id)
    }
    /// Begin snapshot recovery from the current stream position.
    ///
    /// - `reason` protocol reason for requesting recovery.
    ///
    /// Returns success if the request was queued, or an error if the state or reason is invalid.
    pub fn request(&mut self, reason: u8) -> Result<()> {
        if self.refreshing && reason != 2 {
            return Ok(());
        }
        let stream = self.identity.as_ref().ok_or(Error::Unavailable)?.stream;
        *self
            .diagnostics
            .requests
            .get_mut(reason as usize)
            .ok_or(Error::Invalid)? += 1;
        self.request += 1;
        self.refreshing = true;
        self.send(Message::Request {
            request: self.request,
            reason,
            stream,
            seq: self.replica.sequence(),
        })
    }
    /// Start an on-demand download, never during play or for cached matches.
    /// Returns success or a connection, output or storage error.
    pub fn fetch_replay(&mut self) -> Result<()> {
        if self.phase() != RESULTS || !self.connected {
            return Err(Error::Unavailable);
        }
        if self.download.is_none() && self.replay.is_none() {
            let d = replay::Download::new()?;
            self.send(Message::FetchReplay { offset: 0 })?;
            self.download = Some(d);
        }
        Ok(())
    }
    /// Inspect replay download status.
    /// Returns percentage complete while a transfer is active.
    pub fn progress(&self) -> Option<usize> {
        self.download
            .as_ref()
            .map(|d| 100 * d.offset / d.total.max(1))
    }
    /// Apply backpressure until IndexedDB has committed the previous window.
    /// - `store` Commit a window and report whether it is durable.
    /// Returns success or a storage or network error.
    #[cfg(target_arch = "wasm32")]
    pub fn flush_replay(
        &mut self,
        store: impl FnOnce(usize, &[u8], bool) -> Result<bool>,
    ) -> Result<()> {
        let Some(mut d) = self.download.take() else {
            return Ok(());
        };
        if d.window.len() == replay::WINDOW * CHUNK || (d.total != 0 && d.offset == d.total) {
            if store(d.offset - d.window.len(), &d.window, d.offset == d.total)? {
                if d.offset == d.total {
                    self.replay = Some(());
                    return Ok(());
                }
                d.window.clear();
                self.send(Message::FetchReplay {
                    offset: d.offset as u32,
                })?;
            }
        }
        self.download = Some(d);
        Ok(())
    }
    /// Drop outgoing and partial transfer state after disconnection.
    pub fn disconnect(&mut self) {
        self.download = None;
        self.connected = false;
        self.out = Default::default();
        self.transfer = None;
    }
    /// Queue a resume request that describes the retained view.
    ///
    /// - `now` start time of this reconnection attempt in milliseconds.
    ///
    /// Returns success or an error if the credential or queue is unavailable.
    pub fn resume(&mut self, now: u64) -> Result<()> {
        let token = self.token.ok_or(Error::Identity)?;
        let retained = self.replica.view().is_some() && !self.refreshing;
        self.reconnecting_since.get_or_insert(now);
        self.disconnect();
        self.last_seen = now;
        self.refreshing = true;
        self.replica.refresh();
        self.send(Message::Resume {
            token,
            stream: self.identity.as_ref().map_or(0, |i| i.stream),
            seq: self.replica.sequence(),
            retained,
            first_pending: self.pending.first().copied(),
        })
    }
    /// Check whether the host has been silent for too long.
    ///
    /// - `now` current monotonic time in milliseconds.
    ///
    /// Returns whether the admission or in-session deadline has elapsed.
    pub fn timed_out(&self, now: u64) -> bool {
        now.saturating_sub(self.last_seen) >= if self.seat == EMPTY { 60000 } else { 6000 }
    }
    /// Clear match-specific state before joining a new match.
    fn reset(&mut self) {
        self.replica = Default::default();
        self.transfer = None;
        self.identity = None;
        self.pending.clear();
        self.refreshing = false;
        self.observed_tick = 0;
        self.next = 1;
        self.latest = 0;
        self.download = None;
        self.replay = None;
        self.results = Default::default();
        self.cues.clear()
    }
    /// Process one host packet and update guest state.
    ///
    /// - `bytes` encoded host packet.
    /// - `now` timestamp at which the packet was received.
    ///
    /// Returns success or a decoding, identity, or state-transition error.
    pub fn receive(&mut self, bytes: &[u8], now: u64) -> Result<()> {
        use Message::*;
        let p = Packet::parse(bytes, Sender::Host)?;
        self.diagnostics.down.sent(bytes.len(), false);
        if self.room != 0 && self.room != p.room {
            return Err(Error::Identity);
        }
        if let Some(state) = &self.state {
            if state.match_id != p.match_id
                && !(state.match_id.checked_add(1) == Some(p.match_id)
                    && matches!(p.message, Rematch { .. } | Room { .. }))
            {
                return Err(Error::Identity);
            }
        }
        self.last_seen = now;
        match p.message {
            Offer { state } if self.seat == EMPTY => {
                self.room = p.room;
                let revision = state.revision;
                self.state = Some(state);
                self.send(Join { revision })?
            }
            Granted { seat, token } if self.seat == EMPTY && seat != 0 => {
                self.seat = seat;
                self.token = Some(token)
            }
            Room { state } if self.seat < 3 => {
                if state.humans() & (1 << self.seat) == 0
                    || self
                        .state
                        .as_ref()
                        .is_some_and(|old| state.revision < old.revision)
                {
                    return Err(Error::Identity);
                }
                if state.phase == OPEN && self.phase() != OPEN {
                    self.reset()
                }
                self.state = Some(state)
            }
            Rematch { state, token } if self.phase() == RESULTS => {
                self.reset();
                self.token = Some(token);
                self.state = Some(state)
            }
            Reject { code, detail } => {
                self.error = Some((code, detail));
                if code == 7 {
                    self.refreshing = false
                }
            }
            Prepare {
                state,
                setup,
                preset,
                stream,
            } if self.seat < 3 => {
                if state.phase != LOADING
                    || state.humans() & (1 << self.seat) == 0
                    || state.setup_digest(&self.compat) != setup
                    || state.validate().is_err()
                    || self.presets.get(&state.map_id) != Some(&preset)
                {
                    return Err(Error::Identity);
                }
                self.reset();
                self.identity = Some(Identity {
                    room: self.room,
                    match_id: p.match_id,
                    seat: self.seat,
                    stream,
                    setup,
                });
                self.state = Some(state);
                self.refreshing = true
            }
            Countdown { .. } if self.phase() == LOADING => {
                self.state.as_mut().unwrap().phase = COUNTDOWN
            }
            Go {} if self.phase() == COUNTDOWN => self.state.as_mut().unwrap().phase = PLAY,
            Ping {
                time,
                tick,
                seq,
                digest,
            } => {
                self.observed_tick = self.observed_tick.max(tick);
                self.send(Pong {
                    time,
                    seq: self.replica.sequence(),
                })?;
                if !self.refreshing && seq == self.replica.sequence() {
                    if let (Some(expected), Some(view)) = (digest, self.replica.view()) {
                        if view.digest(seq, tick)? != expected {
                            self.request(2)?;
                        }
                    }
                }
                if seq > self.replica.sequence() && !self.refreshing {
                    self.request(1)?
                }
            }
            ReplayBlock {
                offset,
                total,
                bytes,
            } if self.phase() == RESULTS => {
                if let Some(mut d) = self.download.take() {
                    if d.accept(offset as usize, total as usize, &bytes).is_err() {
                        return Ok(());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if d.offset == d.total {
                            self.replay = d.spool.complete().ok();
                            return Ok(());
                        }
                        if d.offset.is_multiple_of(replay::WINDOW * CHUNK) {
                            self.send(FetchReplay {
                                offset: d.offset as u32,
                            })?;
                        }
                    }
                    self.download = Some(d);
                }
            }
            Latency { seat, ms } => self.latency[seat as usize] = ms,
            Resumed { seat, token, next } if seat == self.seat => {
                self.connected = true;
                self.token = Some(token);
                self.next = next;
                self.reject_from(next);
            }
            Begin { manifest, .. } => {
                if manifest.id <= self.latest {
                    return Ok(());
                }
                let id = manifest.id;
                let transfer = Transfer::begin(
                    manifest,
                    self.identity.as_ref().ok_or(Error::Identity)?,
                    now,
                )?;
                self.transfer = Some((id, transfer));
                self.latest = id;
                self.refreshing = true;
                self.replica.refresh();
            }
            Chunk { id, index, bytes } => {
                if let Some((active, t)) = &mut self.transfer {
                    if *active == id && t.store(id, index, bytes.into(), now).is_err() {
                        self.transfer = None;
                        self.request(2)?
                    }
                }
            }
            Cancelled { id } => {
                if self.transfer.as_ref().is_some_and(|(n, _)| *n == id) {
                    self.transfer = None
                }
            }
            End { id } => {
                if !self.transfer.as_ref().is_some_and(|(n, _)| *n == id) {
                    return Ok(());
                }
                let (_, t) = self.transfer.take().unwrap();
                let Ok(s) = t.finish(id, now) else {
                    return self.request(2);
                };
                // A terminal room announcement may overtake a transfer cut in play.
                if !(s.phase == self.phase()
                    || (matches!(s.phase, PLAY | RESULTS)
                        && matches!(self.phase(), PLAY | RESULTS)))
                    || s.view.settings != self.state.as_ref().ok_or(Error::Identity)?.settings()
                {
                    return Err(Error::Identity);
                }
                self.replica.install(s.clone())?;
                self.diagnostics.installations += 1;
                self.pending.retain(|&id| id > s.view.economy.finalized);
                self.observed_tick = s.view.tick;
                let seq = s.seq;
                self.send(Installed { id, seq })?
            }
            CaughtUp { stream, seq, tick } => {
                if self.replica.caught_up(stream, seq, tick).is_err() {
                    return self.request(2);
                }
                self.observed_tick = tick;
                if let Some(start) = self.reconnecting_since.take() {
                    self.diagnostics.reconnect_ms = now.saturating_sub(start);
                }
                self.refreshing = false;
                self.connected = true;
            }
            Events { batch } => {
                let before = self.replica.sequence();
                match self.replica.apply(&batch) {
                    Ok(cues) => {
                        self.observed_tick = self.observed_tick.max(batch.tick);
                        if !self.refreshing {
                            self.cues.extend(cues)
                        }
                        if before != self.replica.sequence() {
                            if !self.refreshing && batch.seq.is_multiple_of(10) {
                                self.send(Progress {
                                    stream: batch.identity.stream,
                                    seq: batch.seq,
                                    tick: batch.tick,
                                })?
                            }
                        }
                    }
                    Err(_) => self.request(2)?,
                }
            }
            Result { receipt } => {
                if self.pending.remove(&receipt.id) {
                    if !receipt.accepted {
                        self.diagnostics.rejected += 1;
                    }
                    self.results.record(receipt);
                }
            }
            Acknowledged { id, code, next } => {
                self.diagnostics.rejected += 1;
                self.next = next;
                self.reject_from(next);
                self.reject_from_id(id);
                if code == 1 {
                    self.request(1)?
                }
            }
            Abort { reason } => {
                self.disconnect();
                self.error = Some((9, u64::from(reason)));
                if let Some(s) = &mut self.state {
                    s.phase = ABORTED
                }
            }
            _ => return Err(Error::Invalid),
        }
        Ok(())
    }
}

impl Client {
    /// Resolve commands the authority did not receive before reconnect.
    /// - `next` First unaccepted ID.
    fn reject_from(&mut self, next: u64) {
        while let Some(&id) = self.pending.range(next..).next() {
            self.reject_from_id(id);
        }
    }
    /// Report a refused admission once.
    /// - `id` Unaccepted command.
    fn reject_from_id(&mut self, id: u64) {
        if self.pending.remove(&id) {
            self.results.record(Receipt {
                id,
                tick: self.observed_tick,
                accepted: false,
                applied: vec![],
            });
        }
    }
}
