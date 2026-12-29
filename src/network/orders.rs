//! The authenticated connection supplies the issuing seat. An order has no sender field.
use super::{wire::*, *};
use std::collections::VecDeque;

/// Ordered local notifications bounded by the command window.
#[derive(Default)]
pub struct Results(VecDeque<Receipt>);
impl Results {
    /// Store an outcome until the next presentation poll.
    /// - `receipt` Newly finalized command.
    pub(crate) fn record(&mut self, receipt: Receipt) {
        if self.0.len() == 128 {
            self.0.pop_front();
        }
        self.0.push_back(receipt);
    }
    /// Take all outstanding results in delivery order.
    /// Returns the queued receipts.
    pub fn drain(&mut self) -> impl Iterator<Item = Receipt> + '_ {
        self.0.drain(..)
    }
}

/// Command intent carried by an authoritative order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    /// A contextual click with an optional disclosed occupant.
    Click(u16, Option<Handle>),
    /// Contextual action permitting fire on the issuer's own building.
    OwnBuilding(u16, Handle),
    /// Repeat only if the retained production choice still matches.
    Repeat(u16),
    /// Secondary input on an armed unit.
    FinishSpecial,
    /// Move units to a target map cell.
    Move(u16),
    /// Attack a ground cell.
    AttackGround(u16),
    /// Attack a visible actor by its projected handle.
    Attack(Handle),
    /// Enter guard behavior.
    Guard,
    /// Stop the current unit action.
    Stop,
    /// Return the selected unit to its associated facility.
    Return,
    /// Harvest spice at the target cell.
    Harvest(u16),
    /// Deploy the selected unit.
    Deploy,
    /// Start production of the selected product.
    Produce(u8),
    /// Pause the facility's current production.
    Hold,
    /// Resume production already on hold.
    Resume,
    /// Cancel the current production entry.
    Cancel,
    /// Request the facility's next upgrade.
    Upgrade,
    /// Place a completed structure at the target cell.
    Place(u16),
    /// Enable or disable repairs for the facility.
    Repair(bool),
    /// Sell the selected structure.
    Sell,
    /// Submit a starport cart against the quoted market revision.
    Purchase {
        /// Market revision used to price the cart.
        revision: u64,
        /// Product IDs and requested quantities, sorted by product ID.
        items: Vec<(u8, u8)>,
    },
    /// Activate a palace ability with an optional map target.
    Palace {
        /// Ability ID to activate at the selected palace.
        ability: u8,
        /// Target cell for abilities that require one.
        target: Option<u16>,
    },
    /// Surrender the issuing seat.
    Surrender,
}
impl Wire for Intent {
    /// Encode an intent tag and its operands.
    ///
    /// - `out` wire buffer to append to.
    fn put(&self, out: &mut Vec<u8>) {
        use Intent::*;
        match self {
            Move(c) => {
                out.push(1);
                c.put(out)
            }
            AttackGround(c) => {
                out.push(2);
                c.put(out)
            }
            Attack(h) => {
                out.push(3);
                h.put(out)
            }
            Guard => out.push(4),
            Stop => out.push(5),
            Return => out.push(6),
            Harvest(c) => {
                out.push(7);
                c.put(out)
            }
            Deploy => out.push(8),
            Produce(k) => {
                out.push(9);
                k.put(out)
            }
            Hold => out.push(10),
            Resume => out.push(11),
            Cancel => out.push(12),
            Upgrade => out.push(13),
            Place(c) => {
                out.push(14);
                c.put(out)
            }
            Repair(on) => {
                out.push(15);
                on.put(out)
            }
            Sell => out.push(16),
            Purchase { revision, items } => {
                out.push(17);
                revision.put(out);
                (items.len() as u16).put(out);
                for (k, n) in items {
                    k.put(out);
                    n.put(out)
                }
            }
            Palace { ability, target } => {
                out.push(18);
                ability.put(out);
                target.put(out)
            }
            Surrender => out.push(19),
            Click(c, h) => {
                out.push(20);
                c.put(out);
                h.put(out)
            }
            FinishSpecial => out.push(21),
            Repeat(choice) => {
                out.push(22);
                choice.put(out);
            }
            OwnBuilding(cell, handle) => {
                out.push(23);
                cell.put(out);
                handle.put(out);
            }
        }
    }
    /// Decode a tagged order intent.
    ///
    /// - `input` unread portion of the packet.
    ///
    /// Returns the decoded intent, or an error for malformed operands or an unknown tag.
    fn read(input: &mut &[u8]) -> Result<Self> {
        use Intent::*;
        Ok(match u8::read(input)? {
            1 => Move(u16::read(input)?),
            2 => AttackGround(u16::read(input)?),
            3 => Attack(Handle::read(input)?),
            4 => Guard,
            5 => Stop,
            6 => Return,
            7 => Harvest(u16::read(input)?),
            8 => Deploy,
            9 => Produce(u8::read(input)?),
            10 => Hold,
            11 => Resume,
            12 => Cancel,
            13 => Upgrade,
            14 => Place(u16::read(input)?),
            15 => Repair(bool::read(input)?),
            16 => Sell,
            17 => {
                let revision = u64::read(input)?;
                let mut items = Vec::new();
                for _ in 0..count(input, 32)? {
                    items.push((u8::read(input)?, u8::read(input)?))
                }
                Purchase { revision, items }
            }
            18 => Palace {
                ability: u8::read(input)?,
                target: Option::read(input)?,
            },
            19 => Surrender,
            20 => Click(u16::read(input)?, Option::read(input)?),
            21 => FinishSpecial,
            22 => Repeat(u16::read(input)?),
            23 => OwnBuilding(u16::read(input)?, Handle::read(input)?),
            _ => return Err(Error::Invalid),
        })
    }
}
/// Sequenced command submitted for one match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// Match in which the command is valid.
    pub match_id: u64,
    /// Monotonically increasing order ID within the seat.
    pub id: u64,
    /// Unique handles in selection order. The wire stores a sorted table and its permutation.
    pub subjects: Vec<Handle>,
    /// Operation to perform with those actors.
    pub intent: Intent,
}
impl Order {
    /// Map each selected actor to its canonical receipt index.
    /// Returns the sorted wire table and selection-to-table indices.
    pub(crate) fn canonical(&self) -> (Vec<Handle>, Vec<u8>) {
        let mut sorted = self.subjects.clone();
        sorted.sort_unstable();
        let indices = self
            .subjects
            .iter()
            .map(|h| sorted.binary_search(h).unwrap() as u8)
            .collect();
        (sorted, indices)
    }

    /// Validate the order's shape before queueing it.
    /// Returns success, or an error for invalid identifiers, actor selection, or intent operands.
    pub fn validate(&self) -> Result<()> {
        use Intent::*;
        if self.match_id == 0
            || self.id == 0
            || self.subjects.len() > 128
            || self
                .subjects
                .iter()
                .enumerate()
                .any(|(i, h)| self.subjects[..i].contains(h))
        {
            return Err(Error::Invalid);
        }
        let kind = match self.intent {
            Surrender => {
                return if self.subjects.is_empty() {
                    Ok(())
                } else {
                    Err(Error::Invalid)
                }
            }
            Click(..) | OwnBuilding(..) | FinishSpecial | Move(_) | AttackGround(_) | Attack(_)
            | Guard | Stop | Return | Harvest(_) | Deploy => UNIT,
            _ => BUILDING,
        };
        if self.subjects.is_empty()
            || (kind == BUILDING && self.subjects.len() != 1)
            || self
                .subjects
                .iter()
                .any(|h| h.kind != kind || h.serial == 0)
        {
            return Err(Error::Invalid);
        }
        match &self.intent {
            OwnBuilding(c, h) if *c >= 4096 || h.kind != BUILDING || h.serial == 0 => {
                Err(Error::Invalid)
            }
            Repeat(choice) if *choice >= 27 => Err(Error::Invalid),
            Click(c, _)
            | Move(c)
            | AttackGround(c)
            | Harvest(c)
            | Place(c)
            | Palace {
                target: Some(c), ..
            } if *c >= 4096 => Err(Error::Invalid),
            Click(_, Some(h)) | Attack(h)
                if !matches!(h.kind, UNIT | BUILDING) || h.serial == 0 =>
            {
                Err(Error::Invalid)
            }
            Purchase { items, .. }
                if items.is_empty()
                    || items.len() > 32
                    || items.iter().any(|&(k, n)| k >= 27 || n == 0)
                    || items.iter().map(|&(_, n)| usize::from(n)).sum::<usize>() > 32
                    || !items.windows(2).all(|p| p[0].0 < p[1].0) =>
            {
                Err(Error::Invalid)
            }
            _ => Ok(()),
        }
    }
}
impl Wire for Order {
    /// Append an order in canonical wire format.
    ///
    /// - `out` destination packet buffer.
    fn put(&self, out: &mut Vec<u8>) {
        self.match_id.put(out);
        self.id.put(out);
        self.intent.put(out);
        (self.subjects.len() as u16).put(out);
        let (table, selection) = self.canonical();
        for h in table {
            h.put(out)
        }
        out.extend(selection);
    }
    /// Decode an order and validate its shape.
    ///
    /// - `input` unread packet bytes, advanced past the encoded order.
    ///
    /// Returns a validated order or a decoding error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        let match_id = u64::read(input)?;
        let id = u64::read(input)?;
        let intent = Intent::read(input)?;
        let table = (0..count(input, 128)?)
            .map(|_| Handle::read(input))
            .collect::<Result<Vec<_>>>()?;
        if !table.windows(2).all(|p| p[0] < p[1]) {
            return Err(Error::Invalid);
        }
        // Exactly one index per table entry. Validation rejects repeated handles.
        let subjects = (0..table.len())
            .map(|_| {
                table
                    .get(usize::from(u8::read(input)?))
                    .copied()
                    .ok_or(Error::Invalid)
            })
            .collect::<Result<Vec<_>>>()?;
        let order = Self {
            match_id,
            id,
            subjects,
            intent,
        };
        order.validate()?;
        Ok(order)
    }
}
/// Authoritative outcome of a finalized order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// ID of the order that was finalized.
    pub id: u64,
    /// Simulation tick at which the order was finalized.
    pub tick: u64,
    /// Whether the authority accepted the command.
    pub accepted: bool,
    /// Application flags corresponding to the subject handles.
    pub applied: Vec<bool>,
}
impl Receipt {
    /// Return the accepted and submitted counts when only some subjects succeeded.
    /// Returns the accepted and total counts for a partial result.
    pub fn partial(&self) -> Option<(usize, usize)> {
        let accepted = self.applied.iter().filter(|&&ok| ok).count();
        (accepted > 0 && accepted < self.applied.len()).then_some((accepted, self.applied.len()))
    }
}
impl Wire for Receipt {
    /// Append a finalized order receipt in wire format.
    ///
    /// - `out` destination packet buffer.
    fn put(&self, out: &mut Vec<u8>) {
        self.id.put(out);
        self.tick.put(out);
        self.accepted.put(out);
        (self.applied.len() as u16).put(out);
        for success in &self.applied {
            success.put(out)
        }
    }
    /// Decode an order receipt and its subject outcomes.
    ///
    /// - `input` unread packet bytes.
    ///
    /// Returns the receipt or a decoding error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        Ok(Self {
            id: u64::read(input)?,
            tick: u64::read(input)?,
            accepted: bool::read(input)?,
            applied: (0..count(input, 128)?)
                .map(|_| bool::read(input))
                .collect::<Result<_>>()?,
        })
    }
}
/// Outcome of attempting to admit an order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Admission {
    /// New order was queued for execution.
    Queued,
    /// An identical order is already pending.
    Pending,
    /// An identical finalized order has a cached receipt.
    Cached(Receipt),
    /// Order was finalized earlier and its receipt has expired.
    AlreadyFinalized,
    /// Queue is waiting for the supplied earlier order ID.
    Expected(u64),
    /// Pending queue reached capacity.
    Overloaded,
}
/// Per-seat order window with bounded pending and receipt queues.
#[derive(Default)]
pub(super) struct Queue {
    /// Highest order ID that has been finalized.
    finalized: u64,
    /// Accepted commands waiting to execute.
    pending: VecDeque<Order>,
    /// Recent order and receipt pairs used to recognize retransmissions.
    cache: VecDeque<(Order, Receipt)>,
}
impl Queue {
    /// Look up a recent finalized command.
    ///
    /// - `id` order ID to find.
    ///
    /// Returns a copy of its receipt, if still cached.
    pub fn receipt(&self, id: u64) -> Option<Receipt> {
        self.cache
            .iter()
            .find(|(o, _)| o.id == id)
            .map(|(_, r)| r.clone())
    }
    /// Summarize the queue's progress.
    /// Returns the last finalized ID and pending command count.
    pub fn window(&self) -> (u64, u8) {
        (self.finalized, self.pending.len() as u8)
    }
    /// Determine the next order ID eligible for admission.
    /// Returns the ID after the finalized and pending range.
    pub fn next(&self) -> u64 {
        self.finalized
            .saturating_add(self.pending.len() as u64)
            .saturating_add(1)
    }
    /// Validate, deduplicate, and admit an order.
    ///
    /// - `order` command to check and queue.
    ///
    /// Returns the admission outcome, or an error for an invalid or conflicting order.
    pub fn submit(&mut self, order: Order) -> Result<Admission> {
        order.validate()?;
        if order.id == u64::MAX {
            return Err(Error::Limit);
        }
        if order.id <= self.finalized {
            return match self.cache.iter().find(|(o, _)| o.id == order.id) {
                Some((o, r)) if *o == order => Ok(Admission::Cached(r.clone())),
                Some(_) => Err(Error::Conflict),
                None => Ok(Admission::AlreadyFinalized),
            };
        }
        if order.id < self.next() {
            return if self.pending.iter().any(|o| o == &order) {
                Ok(Admission::Pending)
            } else {
                Err(Error::Conflict)
            };
        }
        if order.id > self.next() {
            return Ok(Admission::Expected(self.next()));
        }
        if self.pending.len() >= 128 {
            return Ok(Admission::Overloaded);
        }
        self.pending.push_back(order);
        Ok(Admission::Queued)
    }
    /// Read the commands eligible for execution this tick.
    /// Returns an iterator over the oldest commands within the per-tick limit.
    pub fn take(&self) -> impl Iterator<Item = &Order> {
        self.pending.iter().take(32)
    }
    /// Finalize the oldest pending order and cache its result.
    ///
    /// - `r` receipt corresponding to the front of the queue.
    pub fn finalize(&mut self, r: Receipt) {
        let order = self.pending.pop_front().expect("executed order");
        debug_assert_eq!(order.id, r.id);
        self.finalized = r.id;
        self.cache.push_back((order, r));
        if self.cache.len() > 256 {
            self.cache.pop_front();
        }
    }
    /// Finalize all remaining pending commands as unapplied.
    ///
    /// - `tick` authoritative tick at which they were canceled.
    ///
    /// Returns the cancellation receipts in order ID sequence.
    pub fn cancel(&mut self, tick: u64) -> Vec<Receipt> {
        let mut receipts = Vec::new();
        while let Some(order) = self.pending.front() {
            let receipt = Receipt {
                id: order.id,
                tick,
                accepted: false,
                applied: vec![false; order.subjects.len()],
            };
            self.finalize(receipt.clone());
            receipts.push(receipt)
        }
        receipts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn order(id: u64) -> Order {
        Order {
            match_id: 9,
            id,
            subjects: vec![Handle {
                kind: UNIT,
                serial: 1,
            }],
            intent: Intent::Guard,
        }
    }
    #[test]
    fn bounded_fifo_and_finalized_window() {
        let mut q = Queue::default();
        for round in 0..3 {
            for i in 1..=128 {
                let cmd = order(round * 128 + i);
                assert_eq!(q.submit(cmd.clone()), Ok(Admission::Queued));
                assert_eq!(q.submit(cmd), Ok(Admission::Pending));
            }
            assert_eq!(q.submit(order(q.next())), Ok(Admission::Overloaded));
            for _ in 0..4 {
                let ids = q.take().map(|o| o.id).collect::<Vec<_>>();
                assert_eq!(ids.len(), 32);
                for id in ids {
                    assert_eq!(id, q.window().0 + 1);
                    q.finalize(Receipt {
                        id,
                        tick: id.div_ceil(32),
                        accepted: true,
                        applied: vec![true],
                    });
                }
            }
        }
        assert_eq!(q.submit(order(128)), Ok(Admission::AlreadyFinalized));
        assert!(matches!(q.submit(order(129)), Ok(Admission::Cached(_))));
        let mut conflict = order(384);
        conflict.intent = Intent::Stop;
        assert_eq!(q.submit(conflict), Err(Error::Conflict));
        assert_eq!(q.window(), (384, 0));
    }
}
