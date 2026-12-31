//! Wire data for the world state visible to one multiplayer seat.
use super::{wire::*, RULES, SCHEMA};
use crate::catalog::{BUILDING_COUNT, FIELD_COUNT};
use std::collections::BTreeMap;

record!(Identity {
    room: u64,
    match_id: u64,
    seat: u8,
    stream: u64,
    setup: [u8; 32]
});
record!(Settings {
    schema: u16,
    rules: u16,
    players: u16,
    credits: u16,
    map_id: u8,
    houses: [u8; 3],
    bot: u8,
    fast: bool
});
/// Sentinel for an unassigned seat or house.
pub const EMPTY: u8 = 255;
/// Match outcome identifying a draw.
pub const DRAW: u8 = 3;
record!(HouseTotals {
    income: u64,
    unit_kills: u32,
    structure_kills: u32,
});

/// Final totals indexed by house, independent of the lobby seat order.
impl Wire for [HouseTotals; 3] {
    /// Write totals in house order.
    /// - `out` Destination wire buffer.
    fn put(&self, out: &mut Vec<u8>) {
        for house in self {
            house.put(out);
        }
    }
    /// Decode the three house totals in order.
    /// - `input` Unread wire data.
    /// Returns the totals or a decoding error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        Ok([
            HouseTotals::read(input)?,
            HouseTotals::read(input)?,
            HouseTotals::read(input)?,
        ])
    }
}

/// Published outcome and the authoritative animation clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// Seats that no longer control their armies.
    pub eliminated: u8,
    /// Zero drains destruction effects, then frames 1 through 180 play the ceremony.
    pub ending: Option<u16>,
    /// Announced only after the last ceremony observation.
    pub winner: Option<u8>,
    /// Final statistics in house order.
    pub totals: Option<[HouseTotals; 3]>,
}
impl Wire for Status {
    /// Preserve the original layout outside the finishing interval.
    /// - `out` Encoded observation.
    fn put(&self, out: &mut Vec<u8>) {
        (self.eliminated | if self.ending.is_some() { 128 } else { 0 }).put(out);
        if let Some(frame) = self.ending {
            frame.put(out)
        }
        self.winner.put(out);
        self.totals.put(out);
    }
    /// Decode an ordinary observation or the extended ending clock.
    /// - `input` Unread status bytes.
    /// Returns the decoded status or a truncated field error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        let mask = u8::read(input)?;
        Ok(Self {
            eliminated: mask & 127,
            ending: if mask & 128 != 0 {
                Some(u16::read(input)?)
            } else {
                None
            },
            winner: Option::read(input)?,
            totals: Option::read(input)?,
        })
    }
}
record!(Quote {
    product: u8,
    price: u16,
    stock: u16
});
/// Replicated starport quotes for the observing seat.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Market {
    /// Revision the client must supply when ordering from these quotes.
    pub revision: u64,
    /// Quotes sorted by product identifier.
    pub quotes: Vec<Quote>,
}
impl Wire for Market {
    /// Append the market revision and its quotes.
    ///
    /// - `out` destination wire buffer.
    fn put(&self, out: &mut Vec<u8>) {
        self.revision.put(out);
        (self.quotes.len() as u16).put(out);
        for q in &self.quotes {
            q.put(out)
        }
    }
    /// Decode the market and verify quote ordering and ranges.
    ///
    /// - `input` unread market payload.
    ///
    /// Returns the validated market or a wire error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        let revision = u64::read(input)?;
        let quotes = (0..count(input, FIELD_COUNT)?)
            .map(|_| Quote::read(input))
            .collect::<Result<Vec<_>>>()?;
        if quotes
            .iter()
            .any(|q| q.product as usize >= FIELD_COUNT || q.price == 0)
            || !quotes.windows(2).all(|p| p[0].product < p[1].product)
        {
            return Err(Error::Invalid);
        }
        Ok(Self { revision, quotes })
    }
}
record!(Economy {
    unit_limit: u16,
    quota_used: u16,
    ground_full: bool,
    aircraft_full: bool,
    structures_full: bool,
    income: u64,
    unit_kills: u32,
    structure_kills: u32,
    delivery: u16,
    pending_delivery: u16,
    finalized: u64,
    pending: u8,
    credits: i32,
    storage: u32,
    power: u32,
    usage: u32,
    technology: u32,
    radar: bool
});
record!(Terrain {
    owner: Option<u8>,
    marker: Option<u8>,
    spice: bool,
    ground: u16,
    overlay: u8,
    visible: bool
});
/// Seat-local identifier for a unit, structure, or effect.
#[derive(Debug, Clone, Eq, PartialEq, Copy, Ord, PartialOrd, Hash)]
pub struct Handle {
    /// Wire tag identifying the represented entity kind.
    pub kind: u8,
    /// Serial allocated within the contact stream.
    pub serial: u32,
}
impl Wire for Handle {
    /// Write the handle kind and serial.
    ///
    /// - `out` destination wire buffer.
    fn put(&self, out: &mut Vec<u8>) {
        self.kind.put(out);
        self.serial.put(out)
    }
    /// Decode the kind and serial from the stream.
    ///
    /// - `input` unread handle bytes.
    ///
    /// Returns the handle or an error if the bytes are incomplete.
    fn read(input: &mut &[u8]) -> Result<Self> {
        Ok(Self {
            kind: u8::read(input)?,
            serial: u32::read(input)?,
        })
    }
}
/// Handle kind for a unit contact.
pub const UNIT: u8 = 1;
/// Handle kind for a structure contact.
pub const BUILDING: u8 = 2;
/// Handle kind for a transient effect.
pub const EFFECT: u8 = 3;
record!(Pose {
    tick: u64,
    x: i32,
    y: i32,
    dx: i16,
    dy: i16,
    heading: u8,
    turret: u8
});
impl Pose {
    /// Sample a pose within its bounded prediction interval.
    ///
    /// - `tick` simulation tick at which to sample.
    ///
    /// Returns horizontal and vertical fixed-point coordinates at the sampled position.
    pub fn sample(&self, tick: u64) -> (i32, i32) {
        let age = tick.saturating_sub(self.tick).min(5) as i32;
        (
            self.x.saturating_add(age * i32::from(self.dx)),
            self.y.saturating_add(age * i32::from(self.dy)),
        )
    }
}
record!(Production {
    product: u8,
    structure: bool,
    remaining: u16,
    fraction: u8,
    paused: bool
});
record!(Facility{faction:u8,products:u32,upgradable:bool,production:Option<Production>,blocked:bool,repairing:bool,upgrade:u8,upgrading:Option<u8>,choice:u16,cooldown:u16,ready:bool});
// Visible sprite inputs only. Never transfer a carrier roster or a target identity.
record!(UnitVisual {
    firing: bool,
    carrying: bool,
    waiting: bool,
    rough: u8,
    hidden: bool,
    armed: bool,
    harvest: Option<u8>
});
record!(Entity{visual:Option<UnitVisual>,model:u16,owner:u8,health:u16,pose:Option<Pose>,transported:bool,animation:u8,cargo:Option<u8>,facility:Option<Facility>,expires:Option<u64>});
/// A one-shot event already filtered for the observing seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// Visible map impact with its logical animation ID.
    Impact {
        /// Logical animation identifier.
        effect: u16,
        /// Visible impact cell.
        cell: u16,
    },
    /// Sound effect selected by campaign dispatch.
    Effect(u16),
    /// Private production announcement.
    Voice(i16),
    /// Duration of a witnessed camera shake.
    Shake(u16),
}
impl Wire for Cue {
    /// Encode the cue tag and its payload.
    /// - `out` Destination byte buffer.
    fn put(&self, out: &mut Vec<u8>) {
        match self {
            Self::Impact { effect, cell } => {
                out.push(0);
                effect.put(out);
                cell.put(out)
            }
            Self::Effect(id) => {
                out.push(1);
                id.put(out)
            }
            Self::Voice(id) => {
                out.push(2);
                id.put(out)
            }
            Self::Shake(n) => {
                out.push(3);
                n.put(out)
            }
        }
    }
    /// Decode one tagged seat cue.
    /// - `input` Encoded input to consume.
    /// Returns the decoded cue or a protocol error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        match u8::read(input)? {
            0 => Ok(Self::Impact {
                effect: u16::read(input)?,
                cell: u16::read(input)?,
            }),
            1 => Ok(Self::Effect(u16::read(input)?)),
            2 => Ok(Self::Voice(i16::read(input)?)),
            3 => match u16::read(input)? {
                n @ (16 | 60) => Ok(Self::Shake(n)),
                _ => Err(Error::Invalid),
            },
            _ => Err(Error::Invalid),
        }
    }
}
/// Complete replicated world state as observed by one seat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerWorldView {
    /// Room, match, seat, and stream identifiers.
    pub identity: Identity,
    /// Match settings agreed during the lobby setup.
    pub settings: Settings,
    /// Match result and eliminated seats.
    pub status: Status,
    /// Authoritative observation tick.
    pub tick: u64,
    /// Economy information for the local house.
    pub economy: Economy,
    /// Starport market information for the seat.
    pub market: Market,
    // Undiscovered cells are absent, even when the preset is available locally.
    /// Discovered terrain cells keyed by grid index.
    pub cells: BTreeMap<u16, Terrain>,
    /// Observed actors and effects keyed by seat-local handles.
    pub entities: BTreeMap<Handle, Entity>,
}
impl PlayerWorldView {
    /// Hash only logical seat data at a common sealed boundary.
    ///
    /// - `sequence` stream sequence at the common boundary.
    /// - `tick` agreed observation tick, at or after the stored tick.
    ///
    /// Returns the canonical snapshot digest or an error for an invalid boundary.
    pub fn digest(&self, sequence: u64, tick: u64) -> Result<[u8; 32]> {
        if tick < self.tick {
            return Err(Error::Gap);
        }
        let mut view = self.clone();
        view.tick = tick;
        Ok(super::Snapshot::new(1, sequence, view)?.encode()?.0.digest)
    }
    /// Resolve the house assigned to this seat.
    /// Returns the local house ID.
    pub fn house(&self) -> u8 {
        self.settings.houses[self.identity.seat as usize]
    }
    /// Check whether a cell is currently visible.
    ///
    /// - `cell` row-major map cell index.
    ///
    /// Returns whether the observation contains the cell and marks it visible.
    pub fn visible(&self, cell: u16) -> bool {
        self.cells.get(&cell).is_some_and(|t| t.visible)
    }
    /// Check whether this view's seat has been eliminated.
    /// Returns whether the match status marks the seat defeated.
    pub fn defeated(&self) -> bool {
        self.status.eliminated & (1 << self.identity.seat) != 0
    }
    /// Validate the replicated observation and its match identity.
    /// Returns success for a consistent view or a version, identity, or data error.
    pub fn validate(&self) -> Result<()> {
        let i = &self.identity;
        let s = &self.settings;
        if s.schema != SCHEMA || !matches!(s.rules, super::LEGACY_RULES..=RULES) {
            return Err(Error::Version);
        }
        if i.room == 0 || i.match_id == 0 || i.stream == 0 || i.seat >= 3 || self.house() >= 3 {
            return Err(Error::Identity);
        }
        let mut occupied = 0u8;
        for (seat, &house) in s.houses.iter().enumerate() {
            if house == EMPTY {
                continue;
            }
            if house >= 3 || s.houses[..seat].contains(&house) {
                return Err(Error::Invalid);
            }
            occupied |= 1 << seat;
        }
        if occupied & 1 == 0
            || occupied.count_ones() < 2
            || (s.bot != EMPTY && (!matches!(s.bot, 1..=3) || (s.bot << 1) & !occupied != 0))
            || self.status.eliminated & !occupied != 0
        {
            return Err(Error::Invalid);
        }
        let survivors = occupied & !self.status.eliminated;
        let expected = match survivors.count_ones() {
            0 => Some(DRAW),
            1 => Some(survivors.trailing_zeros() as u8),
            _ => None,
        };
        let announced = if let Some(frame) = self.status.ending {
            if expected.is_none()
                || frame > crate::campaign::Ceremony::DURATION
                || s.rules == super::LEGACY_RULES
            {
                return Err(Error::Invalid);
            }
            None
        } else {
            expected
        };
        if self.status.winner != announced
            || self.status.totals.is_some() != announced.is_some()
            || self.cells.iter().any(|(&c, t)| {
                c >= 4096
                    || t.owner.is_some_and(|h| h >= 6)
                    || t.marker.is_some_and(|h| h >= 6 || t.overlay != 22 + h)
            })
        {
            return Err(Error::Invalid);
        }
        if !matches!(s.credits, 1000 | 2000 | 5000)
            || !crate::world::skirmish::maps::MAPS
                .iter()
                .any(|m| m.0 == s.map_id)
            || s.players != occupied.count_ones() as u16
            || self.economy.pending > 128
        {
            return Err(Error::Invalid);
        }
        for (id, e) in &self.entities {
            if let Some(f) = &e.facility {
                let count = if e.model == 8 {
                    BUILDING_COUNT
                } else {
                    FIELD_COUNT
                };
                if f.faction >= 6
                    || f.products >> count != 0
                    || f.production.as_ref().is_some_and(|p| {
                        p.structure != (e.model == 8) || p.product as usize >= count
                    })
                {
                    return Err(Error::Invalid);
                }
            }
            if (id.kind == UNIT) != e.visual.is_some()
                || e.visual.as_ref().is_some_and(|s| {
                    (s.armed && (e.owner != self.house() || !matches!(e.model, 11 | 17)))
                        || s.harvest.is_some_and(|frame| frame >= 24 || e.model != 16)
                })
                || id.serial == 0
                || e.owner >= 6
                || e.pose.as_ref().is_some_and(|p| p.tick > self.tick)
                || (e.owner != self.house()
                    && (e.facility.is_some() || e.cargo.is_some() || e.pose.is_none()))
            {
                return Err(Error::Invalid);
            }
            match id.kind {
                UNIT if usize::from(e.model) < FIELD_COUNT
                    && e.facility.is_none()
                    && e.expires.is_none() =>
                {
                    ()
                }
                BUILDING
                    if usize::from(e.model) < BUILDING_COUNT
                        && e.pose.is_some()
                        && e.expires.is_none() =>
                {
                    ()
                }
                EFFECT
                    if e.expires.is_some_and(|t| self.defeated() || t > self.tick)
                        && e.pose.is_some() =>
                {
                    ()
                }
                _ => return Err(Error::Invalid),
            }
        }
        Ok(())
    }
}
