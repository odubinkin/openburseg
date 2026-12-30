//! No sockets or presentation work occur here. A call advances one complete boundary.
use super::{bot::Bot, lobby::RoomState, orders::*, *};
use crate::{assets::GameAssets, world::skirmish::Host};

/// Outputs from a simulation tick for one seat.
#[derive(Default)]
pub struct Output {
    /// Finalized orders and their outcomes.
    pub receipts: Vec<Receipt>,
    /// Sound cues for the local host.
    pub cues: Vec<Cue>,
    /// Sealed world delta, if the stream produced one.
    pub batch: Option<Batch>,
    /// Whether the guest needs a fresh snapshot.
    pub refresh: bool,
}
/// Authoritative command and observation state for one occupied seat.
struct Seat {
    /// Fog-filtered view for the seat.
    projection: Projection,
    /// Ordered command queue and recent receipts.
    commands: Queue,
    /// Delta stream for a human-controlled seat.
    stream: Option<Stream>,
    /// Decision state for a computer-controlled seat.
    bot: Option<Bot>,
}
/// Host simulation and per-seat replication state.
pub struct Authority<'a> {
    /// Owns and advances the authoritative game world.
    host: Host<'a>,
    /// Seat state indexed by lobby seat number.
    seats: [Option<Seat>; 3],
    /// Whether the match has been released from setup.
    started: bool,
    /// Whether a simulation step started but did not complete.
    failed: bool,
}
impl<'a> Authority<'a> {
    /// Construct the host world and initialize each occupied seat.
    ///
    /// - `assets` game assets borrowed by the match.
    /// - `room` room identifier used in view identities.
    /// - `seed` seed for deterministic simulation.
    /// - `setup` digest identifying the agreed setup.
    /// - `state` validated lobby state.
    ///
    /// Returns the prepared authority, or an error from setup or projection.
    pub fn prepare(
        assets: &'a mut GameAssets,
        room: u64,
        state: RoomState,
        setup: [u8; 32],
        seed: [u8; 3],
    ) -> Result<Self> {
        let host = Host::new(assets, state.clone(), seed).map_err(|_| Error::Invalid)?;
        let mut seats: [Option<Seat>; 3] = Default::default();
        for seat in 0..3u8 {
            if state.occupied & (1 << seat) == 0 {
                continue;
            }
            let identity = Identity {
                room,
                match_id: state.match_id,
                seat,
                stream: state
                    .match_id
                    .wrapping_mul(4)
                    .wrapping_add(1 + u64::from(seat)),
                setup,
            };
            let projection =
                Projection::new(identity, state.settings(), host.world(), host.assets())?;
            let bot =
                (state.bot_mask() & (1 << seat) != 0).then(|| Bot::new(seed.map(|b| b ^ 0x5a)));
            let stream = bot
                .is_none()
                .then(|| Stream::new(projection.view()))
                .transpose()?;
            seats[seat as usize] = Some(Seat {
                projection,
                commands: Queue::default(),
                stream,
                bot,
            });
        }
        Ok(Self {
            host,
            seats,
            started: false,
            failed: false,
        })
    }
    /// Create a full-map observation outside all guest streams.
    /// Returns the spectator or a setup error.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn spectator(&self) -> Result<Projection> {
        let seat = self.view(0)?;
        let mut projection = Projection::new(
            seat.identity.clone(),
            seat.settings.clone(),
            self.host.world(),
            self.assets(),
        )?;
        projection.spectator();
        self.observe_replay(&mut projection)?;
        Ok(projection)
    }

    /// Refresh the full-map observation.
    /// - `projection` Recorder-owned contact table.
    /// Returns observed sounds or a projection error.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn observe_replay(&self, projection: &mut Projection) -> Result<Vec<Cue>> {
        projection.observe(
            self.host.world(),
            self.assets(),
            self.tick(),
            self.status().clone(),
        )
    }

    /// Allow the prepared simulation to process commands and advance.
    pub fn go(&mut self) {
        self.started = true
    }
    /// Read the authoritative simulation tick.
    /// Returns the host world's current tick.
    pub fn tick(&self) -> u64 {
        self.host.tick()
    }
    /// Borrow the assets used by the simulation.
    /// Returns the current game assets.
    pub fn assets(&self) -> &GameAssets {
        self.host.assets()
    }
    /// Inspect the current match status.
    /// Returns the authoritative status.
    pub fn status(&self) -> &Status {
        self.host.status()
    }
    /// Look up an occupied seat.
    ///
    /// - `id` numeric seat index.
    ///
    /// Returns the seat state or an identity error.
    fn seat(&self, id: u8) -> Result<&Seat> {
        self.seats
            .get(id as usize)
            .and_then(Option::as_ref)
            .ok_or(Error::Identity)
    }
    /// Read the observation available to one seat.
    ///
    /// - `seat` observing seat.
    ///
    /// Returns the seat's projected view or an identity error.
    pub fn view(&self, seat: u8) -> Result<&PlayerWorldView> {
        Ok(self.seat(seat)?.projection.view())
    }
    /// Look up a finalized order receipt.
    ///
    /// - `id` client order ID.
    /// - `seat` seat that submitted the order.
    ///
    /// Returns the cached receipt if present, or an error for an unknown seat.
    pub fn receipt(&self, seat: u8, id: u64) -> Result<Option<Receipt>> {
        Ok(self.seat(seat)?.commands.receipt(id))
    }
    /// Read the next expected order ID.
    ///
    /// - `seat` issuing seat.
    ///
    /// Returns the queue's next ID or an error for an unknown seat.
    pub fn next_id(&self, seat: u8) -> Result<u64> {
        Ok(self.seat(seat)?.commands.next())
    }
    /// Access a seat's replication stream.
    ///
    /// - `seat` seat whose stream is requested.
    ///
    /// Returns the mutable stream for a human seat or an identity error.
    pub fn stream(&mut self, seat: u8) -> Result<&mut Stream> {
        self.seats
            .get_mut(seat as usize)
            .and_then(Option::as_mut)
            .and_then(|s| s.stream.as_mut())
            .ok_or(Error::Identity)
    }
    /// Admit one order into the issuing seat's queue.
    ///
    /// - `order` requested command with match identity and sequence ID.
    /// - `seat` issuing seat.
    ///
    /// Returns an admission outcome or an error if the match or seat cannot accept the order.
    pub fn submit(&mut self, seat: u8, order: Order) -> Result<Admission> {
        if !self.started || self.failed || order.match_id != self.host.room().match_id {
            return Err(Error::Identity);
        }
        let s = self
            .seats
            .get_mut(seat as usize)
            .and_then(Option::as_mut)
            .ok_or(Error::Identity)?;
        if s.bot.is_some()
            || ((self.host.status().ending.is_some()
                || self.host.status().winner.is_some()
                || s.projection.view().defeated())
                && order.id >= s.commands.next())
        {
            return Err(Error::Unavailable);
        }
        s.commands.submit(order)
    }
    /// Surrender a seat through the authoritative simulation.
    ///
    /// - `seat` seat to surrender.
    pub fn forfeit(&mut self, seat: u8) {
        self.host.surrender(seat)
    }
    /// Process queued orders, advance the world, and publish observations.
    ///
    /// - `now_ms` monotonic milliseconds used by replication streams.
    ///
    /// Returns the outputs indexed by seat, or an error if the tick fails.
    pub fn step(&mut self, now_ms: u64) -> Result<[Output; 3]> {
        if !self.started || self.failed || self.status().winner.is_some() {
            return Err(Error::Unavailable);
        }
        let mut output: [Output; 3] = Default::default();
        self.failed = true;
        self.host.clear_transients();
        let n = self.host.room().occupied.count_ones() as usize;
        let first = (self.tick() % n as u64) as usize;
        let roster: Vec<_> = (0..3).filter(|&i| self.seats[i].is_some()).collect();
        for i in 0..n {
            let index = roster[(i + first) % n];
            let seat = self.seats[index].as_ref().unwrap();
            if self.host.status().ending.is_some() || seat.projection.view().defeated() {
                continue;
            }
            for command in seat.commands.take() {
                let receipt = self.host.execute(&seat.projection, command);
                output[index].receipts.push(receipt);
                if command.intent == Intent::Surrender {
                    break;
                }
            }
        }
        self.host.step().map_err(|_| Error::Invalid)?;
        let tick = self.tick();
        for (i, slot) in self.seats.iter_mut().enumerate() {
            let Some(seat) = slot else { continue };
            let out = &mut output[i];
            for r in &out.receipts {
                seat.commands.finalize(r.clone())
            }
            let status = self.host.status();
            if status.ending.is_some()
                || status.winner.is_some()
                || status.eliminated & (1 << i) != 0
            {
                out.receipts.extend(seat.commands.cancel(tick))
            }
            #[cfg(all(test, not(target_arch = "wasm32")))]
            let timer = qualification::profile::timer();
            let cues = seat.projection.observe(
                self.host.world(),
                self.host.assets(),
                tick,
                status.clone(),
            )?;
            #[cfg(all(test, not(target_arch = "wasm32")))]
            qualification::profile::elapsed(timer, |p, ns| p.projection_ns += ns);
            let (finalized, pending) = seat.commands.window();
            seat.projection.commands(finalized, pending);
            let view = seat.projection.view();
            if let Some(bot) = &mut seat.bot {
                for order in bot.decide(view, seat.commands.next()) {
                    seat.commands.submit(order)?;
                }
                out.receipts.clear()
            }
            if i == 0 {
                out.cues = cues.clone()
            }
            if let Some(stream) = &mut seat.stream {
                match stream.observe(view, &cues, now_ms) {
                    Ok(batch) => out.batch = batch,
                    Err(Error::Limit) => out.refresh = true,
                    Err(e) => return Err(e),
                }
            }
        }
        self.failed = false;
        Ok(output)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod end_tests;
