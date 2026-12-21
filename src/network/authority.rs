//! No sockets or presentation work occur here. A call advances one complete boundary.
use super::{bot::Bot, lobby::RoomState, orders::*, *};
use crate::{assets::GameAssets, world::skirmish::Host};

#[derive(Default)]
pub struct Output {
    pub receipts: Vec<Receipt>,
    pub cues: Vec<Cue>,
    pub batch: Option<Batch>,
    pub refresh: bool,
}
struct Seat {
    projection: Projection,
    commands: Queue,
    stream: Option<Stream>,
    bot: Option<Bot>,
}
pub struct Authority<'a> {
    host: Host<'a>,
    seats: [Option<Seat>; 3],
    started: bool,
    failed: bool,
}
impl<'a> Authority<'a> {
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
            let bot = (state.bot == seat).then(|| Bot::new(seed.map(|b| b ^ 0x5a)));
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
    pub fn go(&mut self) {
        self.started = true
    }
    pub fn tick(&self) -> u64 {
        self.host.tick()
    }
    pub fn assets(&self) -> &GameAssets {
        self.host.assets()
    }
    pub fn status(&self) -> &Status {
        self.host.status()
    }
    fn seat(&self, id: u8) -> Result<&Seat> {
        self.seats
            .get(id as usize)
            .and_then(Option::as_ref)
            .ok_or(Error::Identity)
    }
    pub fn view(&self, seat: u8) -> Result<&PlayerWorldView> {
        Ok(self.seat(seat)?.projection.view())
    }
    pub fn receipt(&self, seat: u8, id: u64) -> Result<Option<Receipt>> {
        Ok(self.seat(seat)?.commands.receipt(id))
    }
    pub fn next_id(&self, seat: u8) -> Result<u64> {
        Ok(self.seat(seat)?.commands.next())
    }
    pub fn stream(&mut self, seat: u8) -> Result<&mut Stream> {
        self.seats
            .get_mut(seat as usize)
            .and_then(Option::as_mut)
            .and_then(|s| s.stream.as_mut())
            .ok_or(Error::Identity)
    }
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
            || ((self.host.status().winner.is_some() || s.projection.view().defeated())
                && order.id >= s.commands.next())
        {
            return Err(Error::Unavailable);
        }
        s.commands.submit(order)
    }
    pub fn forfeit(&mut self, seat: u8) {
        self.host.surrender(seat)
    }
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
            if seat.projection.view().defeated() {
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
            if status.winner.is_some() || status.eliminated & (1 << i) != 0 {
                out.receipts.extend(seat.commands.cancel(tick))
            }
            let cues = seat.projection.observe(
                self.host.world(),
                self.host.assets(),
                tick,
                status.clone(),
            )?;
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
