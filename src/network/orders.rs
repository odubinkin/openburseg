//! The authenticated connection supplies the issuing seat. An order has no sender field.
use super::{wire::*, *};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    Move(u16),
    AttackGround(u16),
    Attack(Handle),
    Guard,
    Stop,
    Return,
    Harvest(u16),
    Deploy,
    Produce(u8),
    Hold,
    Resume,
    Cancel,
    Upgrade,
    Place(u16),
    Repair(bool),
    Sell,
    Purchase { revision: u64, items: Vec<(u8, u8)> },
    Palace { ability: u8, target: Option<u16> },
    Surrender,
}
impl Wire for Intent {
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
        }
    }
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
            _ => return Err(Error::Invalid),
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub match_id: u64,
    pub id: u64,
    pub subjects: Vec<Handle>,
    pub intent: Intent,
}
impl Order {
    pub fn validate(&self) -> Result<()> {
        use Intent::*;
        if self.match_id == 0
            || self.id == 0
            || self.subjects.len() > 128
            || !self.subjects.windows(2).all(|p| p[0] < p[1])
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
            Move(_) | AttackGround(_) | Attack(_) | Guard | Stop | Return | Harvest(_) | Deploy => {
                UNIT
            }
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
            Move(c)
            | AttackGround(c)
            | Harvest(c)
            | Place(c)
            | Palace {
                target: Some(c), ..
            } if *c >= 4096 => Err(Error::Invalid),
            Attack(h) if !matches!(h.kind, UNIT | BUILDING) || h.serial == 0 => Err(Error::Invalid),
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
    fn put(&self, out: &mut Vec<u8>) {
        self.match_id.put(out);
        self.id.put(out);
        self.intent.put(out);
        (self.subjects.len() as u16).put(out);
        for h in &self.subjects {
            h.put(out)
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self> {
        let match_id = u64::read(input)?;
        let id = u64::read(input)?;
        let intent = Intent::read(input)?;
        let subjects = (0..count(input, 128)?)
            .map(|_| Handle::read(input))
            .collect::<Result<_>>()?;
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub id: u64,
    pub tick: u64,
    pub accepted: bool,
    pub applied: Vec<bool>,
}
impl Wire for Receipt {
    fn put(&self, out: &mut Vec<u8>) {
        self.id.put(out);
        self.tick.put(out);
        self.accepted.put(out);
        (self.applied.len() as u16).put(out);
        for success in &self.applied {
            success.put(out)
        }
    }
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Admission {
    Queued,
    Pending,
    Cached(Receipt),
    AlreadyFinalized,
    Expected(u64),
    Overloaded,
}
#[derive(Default)]
pub(super) struct Queue {
    finalized: u64,
    pending: VecDeque<Order>,
    cache: VecDeque<(Order, Receipt)>,
}
impl Queue {
    pub fn receipt(&self, id: u64) -> Option<Receipt> {
        self.cache
            .iter()
            .find(|(o, _)| o.id == id)
            .map(|(_, r)| r.clone())
    }
    pub fn window(&self) -> (u64, u8) {
        (self.finalized, self.pending.len() as u8)
    }
    pub fn next(&self) -> u64 {
        self.finalized
            .saturating_add(self.pending.len() as u64)
            .saturating_add(1)
    }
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
    pub fn take(&self) -> impl Iterator<Item = &Order> {
        self.pending.iter().take(32)
    }
    pub fn finalize(&mut self, r: Receipt) {
        let order = self.pending.pop_front().expect("executed order");
        debug_assert_eq!(order.id, r.id);
        self.finalized = r.id;
        self.cache.push_back((order, r));
        if self.cache.len() > 256 {
            self.cache.pop_front();
        }
    }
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
