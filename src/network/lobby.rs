//! Serialized host decisions. A connection is mapped to a seat before dispatch.
use super::{wire::*, *};
pub const HOST: u8 = 0;
pub const OPEN: u8 = 0;
pub const LOADING: u8 = 1;
pub const COUNTDOWN: u8 = 2;
pub const PLAY: u8 = 3;
pub const RESULTS: u8 = 4;
pub const ABORTED: u8 = 5;
record!(Compatibility {
    protocol: u16,
    schema: u16,
    rules: u16,
    catalog: [u8; 32],
    layouts: [u8; 32]
});
record!(RoomState {
    revision: u64,
    match_id: u64,
    phase: u8,
    occupied: u8,
    houses: [u8; 3],
    bot: u8,
    ready: u8,
    credits: u16,
    fast: bool,
    rotation: u8
});
impl RoomState {
    pub fn humans(&self) -> u8 {
        self.occupied & !self.bot_mask()
    }
    fn bot_mask(&self) -> u8 {
        if self.bot < 3 {
            1 << self.bot
        } else {
            0
        }
    }
    pub fn free(&self) -> u8 {
        if self.phase == OPEN {
            3 - self.occupied.count_ones() as u8
        } else {
            0
        }
    }
    pub fn preset(&self) -> u16 {
        self.occupied.count_ones() as u16
    }
    pub fn choices(&self, seat: u8) -> impl Iterator<Item = u8> + '_ {
        (0..3).filter(move |&house| {
            self.houses
                .iter()
                .enumerate()
                .all(|(i, &h)| i == seat as usize || h != house)
        })
    }
    pub fn settings(&self) -> Settings {
        Settings {
            schema: SCHEMA,
            rules: RULES,
            preset: self.preset(),
            credits: self.credits,
            rotation: self.rotation,
            houses: self.houses,
            bot: self.bot,
            fast: self.fast,
        }
    }
    pub fn setup_digest(&self, compat: &Compatibility) -> [u8; 32] {
        let mut bytes = compat.bytes();
        self.settings().put(&mut bytes);

        *blake3::hash(&bytes).as_bytes()
    }
    pub fn validate(&self) -> Result<()> {
        if self.occupied & 1 == 0
            || self.occupied > 7
            || self.phase > ABORTED
            || self.match_id == 0
            || self.revision == 0
            || self.rotation >= 6
            || !matches!(self.credits, 1000 | 2000 | 5000)
            || self.ready & !self.humans() != 0
        {
            return Err(Error::Invalid);
        }
        if self.bot != EMPTY
            && (!matches!(self.bot, 1 | 2)
                || self.bot_mask() & self.occupied == 0
                || self.houses[self.bot as usize] == EMPTY)
        {
            return Err(Error::Invalid);
        }
        for (i, &h) in self.houses.iter().enumerate() {
            if h == EMPTY {
                if self.ready & (1 << i) != 0 {
                    return Err(Error::Invalid);
                }
            } else if self.occupied & (1 << i) == 0 || h >= 3 || self.houses[..i].contains(&h) {
                return Err(Error::Invalid);
            }
        }
        if matches!(self.phase, LOADING | COUNTDOWN | PLAY)
            && (self.humans().count_ones() < 2 || self.ready != self.humans())
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Choose(u8),
    Ready(bool),
    Configure { credits: u16, fast: bool },
    AddBot(u8),
    RemoveBot,
    Start,
    Rematch,
    Leave,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    Stale(u64),
    Full,
    Duplicate,
    HostOnly,
    Phase,
    Invalid,
    Incompatible,
    NotReady,
    Occupied,
}
type Decision<T> = std::result::Result<T, Rejection>;
pub struct Lobby {
    state: RoomState,
    compat: Compatibility,
    installed: u8,
    deadline: u64,
}
impl Lobby {
    pub fn new(match_id: u64, compat: Compatibility) -> Result<Self> {
        let state = RoomState {
            revision: 1,
            match_id,
            phase: OPEN,
            occupied: 1,
            houses: [EMPTY; 3],
            bot: EMPTY,
            ready: 0,
            credits: 2000,
            fast: false,
            rotation: 0,
        };
        state.validate()?;
        if compat.protocol != 1 || compat.rules != RULES || compat.schema != SCHEMA {
            return Err(Error::Version);
        }
        Ok(Self {
            state,
            compat,
            installed: 0,
            deadline: 0,
        })
    }
    pub fn state(&self) -> &RoomState {
        &self.state
    }
    fn check(&self, revision: u64) -> Decision<()> {
        if self.state.revision != revision {
            Err(Rejection::Stale(self.state.revision))
        } else {
            Ok(())
        }
    }
    fn change(&mut self, mut next: RoomState) -> Decision<()> {
        next.revision = next.revision.checked_add(1).ok_or(Rejection::Invalid)?;
        next.ready = 0;
        next.validate().map_err(|_| Rejection::Invalid)?;
        self.state = next;
        self.installed = 0;
        self.deadline = 0;
        Ok(())
    }
    fn vacancy(&self) -> Decision<u8> {
        (1..3)
            .find(|i| self.state.occupied & (1 << i) == 0)
            .ok_or(Rejection::Full)
    }
    pub fn join(&mut self, revision: u64, compat: &Compatibility) -> Decision<u8> {
        self.check(revision)?;
        if self.state.phase != OPEN {
            return Err(Rejection::Phase);
        }
        if compat != &self.compat {
            return Err(Rejection::Incompatible);
        }
        let seat = self.vacancy()?;
        let mut next = self.state.clone();
        next.occupied |= 1 << seat;
        self.change(next)?;
        Ok(seat)
    }
    pub fn action(&mut self, seat: u8, revision: u64, action: Action, now: u64) -> Decision<()> {
        self.check(revision)?;
        let mut next = self.state.clone();
        if seat >= 3 || next.humans() & (1 << seat) == 0 {
            return Err(Rejection::Invalid);
        }
        if seat != HOST && !matches!(action, Action::Choose(_) | Action::Ready(_) | Action::Leave) {
            return Err(Rejection::HostOnly);
        }
        if action == Action::Rematch && next.phase == RESULTS {
            next.match_id = next.match_id.checked_add(1).ok_or(Rejection::Invalid)?;
            next.rotation = (next.rotation + 1) % 6;
            next.phase = OPEN;
            if next.bot != EMPTY {
                next.houses[next.bot as usize] = EMPTY;
                next.occupied = next.humans();
                next.bot = EMPTY
            }
            return self.change(next);
        }
        if action == Action::Leave
            && seat != HOST
            && matches!(next.phase, OPEN | LOADING | COUNTDOWN | RESULTS)
        {
            if matches!(next.phase, LOADING | COUNTDOWN) {
                next.match_id = next.match_id.checked_add(1).ok_or(Rejection::Invalid)?;
            }
            if next.phase != RESULTS {
                next.phase = OPEN
            }
            next.houses[seat as usize] = EMPTY;
            next.occupied &= !(1 << seat);
            return self.change(next);
        }
        if next.phase != OPEN {
            return Err(Rejection::Phase);
        }
        match action {
            Action::Choose(h) => {
                if !next.choices(seat).any(|v| v == h) {
                    return Err(Rejection::Duplicate);
                }
                next.houses[seat as usize] = h;
            }
            Action::Ready(on) => {
                if next.houses[seat as usize] == EMPTY {
                    return Err(Rejection::NotReady);
                }
                if on {
                    self.state.ready |= 1 << seat
                } else {
                    self.state.ready &= !(1 << seat)
                }
                return Ok(());
            }
            Action::AddBot(h) => {
                if next.bot != EMPTY {
                    return Err(Rejection::Occupied);
                }
                let i = self.vacancy()?;
                if !next.choices(i).any(|v| v == h) {
                    return Err(Rejection::Duplicate);
                }
                next.bot = i;
                next.occupied |= 1 << i;
                next.houses[i as usize] = h
            }
            Action::RemoveBot => {
                if next.bot == EMPTY {
                    return Err(Rejection::Invalid);
                }
                next.houses[next.bot as usize] = EMPTY;
                next.occupied = next.humans();
                next.bot = EMPTY
            }
            Action::Configure { credits, fast } => {
                next.credits = credits;
                next.fast = fast
            }
            Action::Start => {
                if next.humans().count_ones() < 2 || next.ready != next.humans() {
                    return Err(Rejection::NotReady);
                }
                self.state.phase = LOADING;
                self.installed = 1;
                self.deadline = now.saturating_add(60000);
                return Ok(());
            }
            _ => return Err(Rejection::Invalid),
        }
        self.change(next)
    }
    pub fn installed(&mut self, seat: u8, match_id: u64, now: u64) -> Decision<()> {
        if self.state.phase != LOADING
            || match_id != self.state.match_id
            || seat >= 3
            || self.state.humans() & (1 << seat) == 0
            || now >= self.deadline
        {
            return Err(Rejection::Phase);
        }
        self.installed |= 1 << seat;
        if self.installed == self.state.humans() {
            self.state.phase = COUNTDOWN;
            self.deadline = now.saturating_add(3000)
        }
        Ok(())
    }
    pub fn poll(&mut self, now: u64) -> Decision<()> {
        if now >= self.deadline {
            match self.state.phase {
                LOADING => {
                    let mut next = self.state.clone();
                    next.phase = OPEN;
                    next.match_id = next.match_id.checked_add(1).ok_or(Rejection::Invalid)?;
                    self.change(next)?
                }
                COUNTDOWN => self.state.phase = PLAY,
                _ => (),
            }
        }
        Ok(())
    }
    pub fn end(&mut self, aborted: bool) -> Decision<()> {
        if !aborted && self.state.phase != PLAY {
            return Err(Rejection::Phase);
        }
        self.state.phase = if aborted { ABORTED } else { RESULTS };
        Ok(())
    }
}
