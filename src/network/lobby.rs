//! Serialized host decisions. A connection is mapped to a seat before dispatch.
use super::{wire::*, *};
use crate::world::skirmish::maps::MAPS;

/// Draw a different map using the match ID and room revision.
/// - `state` Current room settings and draw inputs.
/// Returns the ID of a map other than the current one.
fn next_map(state: &RoomState) -> u8 {
    let mut draw = blake3::Hasher::new();
    draw.update(&state.match_id.to_le_bytes());
    draw.update(&state.revision.to_le_bytes());
    let mut bytes = [0; 4];
    draw.finalize_xof().fill(&mut bytes);
    let index = u32::from_le_bytes(bytes) as usize % (MAPS.len() - 1);
    MAPS.iter()
        .filter(|m| m.0 != state.map_id)
        .nth(index)
        .unwrap()
        .0
}
/// Seat reserved for the authoritative host.
pub const HOST: u8 = 0;
/// Phase in which the roster can accept new guests.
pub const OPEN: u8 = 0;
/// Phase in which players install their initial snapshots.
pub const LOADING: u8 = 1;
/// Phase after installation and before simulation begins.
pub const COUNTDOWN: u8 = 2;
/// Phase in which the match is running.
pub const PLAY: u8 = 3;
/// Phase after a completed match.
pub const RESULTS: u8 = 4;
/// Phase after an aborted match.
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
    map_id: u8
});
impl RoomState {
    /// Identify the occupied human seats.
    /// Returns the bit mask of occupied seats excluding bots.
    pub fn humans(&self) -> u8 {
        self.occupied & !self.bot_mask()
    }
    /// Return the bot seats. Wire values 1 and 2 retain their original
    /// meaning, 3 combines both guest bits and EMPTY means no bots.
    /// Returns the bit mask of automated seats.
    pub fn bot_mask(&self) -> u8 {
        if self.bot == EMPTY {
            0
        } else {
            self.bot << 1
        }
    }
    /// Return all ready seats, including automatically ready bots.
    /// Returns the ready seat mask.
    pub fn ready_seats(&self) -> u8 {
        self.ready | self.bot_mask()
    }
    /// Return the guests the host would leave out by starting now.
    /// Returns the mask of guests awaiting confirmation.
    pub fn unready_guests(&self) -> u8 {
        self.humans() & !self.ready & !1
    }
    /// Return the available host action. StartWithout requires explicit confirmation.
    /// Returns the permitted start action, if any.
    pub fn start_action(&self) -> Option<Action> {
        if self.phase != OPEN || self.ready & 1 == 0 || self.ready_seats().count_ones() < 2 {
            return None;
        }
        let guests = self.unready_guests();
        Some(if guests == 0 {
            Action::Start
        } else {
            Action::StartWithout {
                revision: self.revision,
                guests,
            }
        })
    }
    /// Count seats currently open to new guests.
    /// Returns the number of free seats in an open lobby, or zero in other phases.
    pub fn free(&self) -> u8 {
        if self.phase == OPEN {
            3 - self.occupied.count_ones() as u8
        } else {
            0
        }
    }
    /// List houses that the seat can choose.
    ///
    /// - `seat` seat whose current house remains an available choice.
    ///
    /// Returns an iterator over houses not assigned to other seats.
    pub fn choices(&self, seat: u8) -> impl Iterator<Item = u8> + '_ {
        (0..3).filter(move |&house| {
            self.houses
                .iter()
                .enumerate()
                .all(|(i, &h)| i == seat as usize || h != house)
        })
    }
    /// Convert the lobby configuration into match settings.
    /// Returns the settings distributed to players.
    pub fn settings(&self) -> Settings {
        Settings {
            schema: SCHEMA,
            rules: RULES,
            players: self.occupied.count_ones() as u16,
            credits: self.credits,
            map_id: self.map_id,
            houses: self.houses,
            bot: self.bot,
            fast: self.fast,
        }
    }
    /// Compute the setup digest agreed by host and guests.
    ///
    /// - `compat` compatibility fingerprint included in the setup.
    ///
    /// Returns the digest of compatibility information and serialized settings.
    pub fn setup_digest(&self, compat: &Compatibility) -> [u8; 32] {
        let mut bytes = compat.bytes();
        self.settings().put(&mut bytes);

        *blake3::hash(&bytes).as_bytes()
    }
    /// Validate phase, roster, and settings invariants.
    /// Returns success for a valid roster, or an invalid-state error.
    pub fn validate(&self) -> Result<()> {
        if self.occupied & 1 == 0
            || self.occupied > 7
            || self.phase > ABORTED
            || self.match_id == 0
            || self.revision == 0
            || !MAPS.iter().any(|m| m.0 == self.map_id)
            || !matches!(self.credits, 1000 | 2000 | 5000)
            || self.ready & !self.humans() != 0
        {
            return Err(Error::Invalid);
        }
        if self.bot != EMPTY
            && (!matches!(self.bot, 1..=3) || self.bot_mask() & !self.occupied != 0)
        {
            return Err(Error::Invalid);
        }
        for (i, &h) in self.houses.iter().enumerate() {
            if h == EMPTY {
                if self.ready_seats() & (1 << i) != 0 {
                    return Err(Error::Invalid);
                }
            } else if self.occupied & (1 << i) == 0 || h >= 3 || self.houses[..i].contains(&h) {
                return Err(Error::Invalid);
            }
        }
        if matches!(self.phase, LOADING | COUNTDOWN | PLAY)
            && (self.occupied.count_ones() < 2 || self.ready != self.humans())
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}
/// Player or host request to change lobby state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Select a house for the issuing player.
    Choose(u8),
    /// Mark the issuing player ready or unready.
    Ready(bool),
    /// Draw a different full-size terrain in the open lobby.
    RefreshMap,
    /// Change starting credits and match speed.
    Configure {
        /// Starting credits for each participating house.
        credits: u16,
        /// Whether the match uses the faster simulation clock.
        fast: bool,
    },
    /// Fill a free seat with a bot using the selected house.
    AddBot(u8),
    /// Remove the highest-numbered bot from the roster.
    RemoveBot,
    /// Begin initial match synchronization.
    Start,
    /// Confirm the exact revision and unready guest mask reviewed by the host.
    StartWithout {
        /// Lobby revision the host reviewed.
        revision: u64,
        /// Mask of unready guests excluded from play.
        guests: u8,
    },
    /// Reopen the room for another match.
    Rematch,
    /// Release the issuing guest's seat.
    Leave,
}
/// Reason a lobby operation was declined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    /// Request used an old revision and carries the current revision.
    Stale(u64),
    /// No guest seats are available.
    Full,
    /// Requested house is already assigned to another seat.
    Duplicate,
    /// Operation requires the host seat.
    HostOnly,
    /// Current phase does not permit the operation.
    Phase,
    /// Action or roster data was invalid.
    Invalid,
    /// Guest and host compatibility fingerprints differ.
    Incompatible,
    /// Human players are not ready to begin.
    NotReady,
    /// No free seat remains for another bot.
    Occupied,
}
/// Result of validating and applying a lobby operation.
type Decision<T> = std::result::Result<T, Rejection>;
/// Authoritative roster and setup progression for a room.
pub struct Lobby {
    /// Versioned roster sent to guests.
    state: RoomState,
    /// Host compatibility fingerprint used for admission.
    compat: Compatibility,
    /// Mask of human seats that installed the initial snapshot.
    installed: u8,
    /// Deadline for synchronization or countdown.
    deadline: u64,
}
impl Lobby {
    /// Create an open lobby with the host in its reserved seat.
    ///
    /// - `compat` host compatibility fingerprint.
    /// - `match_id` identity of the first match in the room.
    ///
    /// Returns the initialized lobby or an invalid-state error.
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
            map_id: MAPS[(match_id % MAPS.len() as u64) as usize].0,
        };
        state.validate()?;
        if compat.protocol != protocol::VERSION || compat.rules != RULES || compat.schema != SCHEMA
        {
            return Err(Error::Version);
        }
        Ok(Self {
            state,
            compat,
            installed: 0,
            deadline: 0,
        })
    }
    /// Inspect the authoritative room state.
    /// Returns the current roster and settings.
    pub fn state(&self) -> &RoomState {
        &self.state
    }
    /// Check that an action refers to the current roster revision.
    ///
    /// - `revision` revision supplied by the caller.
    ///
    /// Returns success or a stale-revision rejection containing the expected revision.
    fn check(&self, revision: u64) -> Decision<()> {
        if self.state.revision != revision {
            Err(Rejection::Stale(self.state.revision))
        } else {
            Ok(())
        }
    }
    /// Validate a roster change and retain only the applicable readiness flags.
    ///
    /// - `next` candidate roster before the revision is incremented.
    ///
    /// Returns success or a rejection if the revision or proposed state is invalid.
    fn change(&mut self, mut next: RoomState) -> Decision<()> {
        next.revision = next.revision.checked_add(1).ok_or(Rejection::Invalid)?;
        // Roster edits preserve every remaining player's confirmation.
        next.ready &= next.humans();
        next.validate().map_err(|_| Rejection::Invalid)?;
        self.state = next;
        self.installed = 0;
        self.deadline = 0;
        Ok(())
    }
    /// Select a free guest seat.
    /// Returns the first vacant guest seat, or a full-room rejection.
    fn vacancy(&self) -> Decision<u8> {
        (1..3)
            .find(|i| self.state.occupied & (1 << i) == 0)
            .ok_or(Rejection::Full)
    }
    /// Add a compatible guest to the open roster.
    ///
    /// - `compat` guest's compatibility fingerprint.
    /// - `revision` roster revision on which the join is based.
    ///
    /// Returns the assigned seat or the rejection reason.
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
    /// Apply a requested lobby operation.
    ///
    /// - `action` requested change.
    /// - `now` current time for phase deadlines.
    /// - `revision` roster revision seen by the sender.
    /// - `seat` seat issuing the action.
    ///
    /// Returns success or the reason the application was rejected.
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
            next.map_id = next_map(&next);
            next.ready = 0;
            next.phase = OPEN;
            if next.bot != EMPTY {
                for i in 1..3 {
                    if next.bot_mask() & (1 << i) != 0 {
                        next.houses[i] = EMPTY;
                    }
                }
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
                if next.ready & (1 << seat) != 0 {
                    return Err(Rejection::NotReady);
                }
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
                if next.free() == 0 {
                    return Err(Rejection::Occupied);
                }
                let i = self.vacancy()?;
                if !next.choices(i).any(|v| v == h) {
                    return Err(Rejection::Duplicate);
                }
                next.bot = (next.bot_mask() | (1 << i)) >> 1;
                next.occupied |= 1 << i;
                next.houses[i as usize] = h
            }
            Action::RemoveBot => {
                if next.bot == EMPTY {
                    return Err(Rejection::Invalid);
                }
                let i = if next.bot_mask() & 4 != 0 { 2 } else { 1 };
                next.houses[i] = EMPTY;
                next.occupied &= !(1 << i);
                next.bot = if next.bot == 3 { 1 } else { EMPTY };
            }
            Action::RefreshMap => next.map_id = next_map(&next),
            Action::Configure { credits, fast } => {
                next.credits = credits;
                next.fast = fast
            }
            Action::Start | Action::StartWithout { .. } => {
                if next.start_action() != Some(action) {
                    return Err(Rejection::NotReady);
                }
                let excluded = next.unready_guests();
                for i in 1..3 {
                    if excluded & (1 << i) != 0 {
                        next.houses[i] = EMPTY;
                    }
                }
                next.occupied &= !excluded;
                next.phase = LOADING;
                next.validate().map_err(|_| Rejection::Invalid)?;
                self.state = next;
                self.installed = 1;
                self.deadline = now.saturating_add(60000);
                return Ok(());
            }
            _ => return Err(Rejection::Invalid),
        }
        if matches!(action, Action::RefreshMap | Action::Configure { .. }) {
            next.ready = 0;
        }
        self.change(next)
    }
    /// Record that one seat installed its initial snapshot.
    ///
    /// - `match_id` match whose snapshot was installed.
    /// - `now` time used to check the deadline and start countdown.
    /// - `seat` confirming human seat.
    ///
    /// Returns success, or a phase rejection if the confirmation is stale or unexpected.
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
    /// Advance or cancel setup when its deadline expires.
    ///
    /// - `now` current time in milliseconds.
    ///
    /// Returns success or a rejection if reopening would produce an invalid roster.
    pub fn poll(&mut self, now: u64) -> Decision<()> {
        if now >= self.deadline {
            match self.state.phase {
                LOADING => {
                    let mut next = self.state.clone();
                    next.phase = OPEN;
                    next.match_id = next.match_id.checked_add(1).ok_or(Rejection::Invalid)?;
                    next.ready = 0;
                    self.change(next)?
                }
                COUNTDOWN => self.state.phase = PLAY,
                _ => (),
            }
        }
        Ok(())
    }
    /// Mark the match completed or aborted.
    ///
    /// - `aborted` whether the match ended without normal results.
    ///
    /// Returns success or a phase rejection if a normal result cannot be applied.
    pub fn end(&mut self, aborted: bool) -> Decision<()> {
        if !aborted && self.state.phase != PLAY {
            return Err(Rejection::Phase);
        }
        self.state.phase = if aborted { ABORTED } else { RESULTS };
        Ok(())
    }
}
