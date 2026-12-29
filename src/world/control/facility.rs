//! Translate panel cards at the boundary. Only live production methods commit a job.
use super::*;

/// A semantic request independent of a menu slot or retained repeat choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world) enum FacilityAction {
    /// Dismiss without an order.
    Close,
    /// Set the repair latch.
    Repair(bool),
    /// Cancel the current job.
    Cancel,
    /// Research the next product.
    Upgrade,
    /// Start or replace a job.
    Produce(u8),
}

impl FacilityAction {
    /// Return the upgrade slot immediately following the producer's products.
    /// - `kind` Structure type.
    /// Returns the exclusive upper bound on product identifiers.
    pub(in crate::world) fn limit(kind: usize) -> i16 {
        if kind == 8 {
            19
        } else {
            27
        }
    }

    /// Resolve an available ordinary or market card without changing the facility.
    /// - `kind` Structure type.
    /// - `choice` Signed card returned by the panel.
    /// - `products` Current or disclosed production mask.
    /// - `upgrade` Whether the upgrade is offered.
    /// Returns the request, or none for a disabled or absent card.
    pub(super) fn resolve(kind: usize, choice: i16, products: u32, upgrade: bool) -> Option<Self> {
        match choice {
            -1 | 28 => Some(Self::Close),
            -2 | 29 => Some(Self::Repair(true)),
            30 => Some(Self::Repair(false)),
            -3 => Some(Self::Cancel),
            n if n == Self::limit(kind) && upgrade => Some(Self::Upgrade),
            n if (0..Self::limit(kind)).contains(&n) && products & (1 << n) != 0 => {
                Some(Self::Produce(n as u8))
            }
            _ => None,
        }
    }

    /// Convert an authoritative request to its live ordinary grid card.
    /// - `kind` Producer type.
    /// Returns none when a product would alias another action.
    pub(in crate::world) fn card(self, kind: usize) -> Option<i16> {
        match self {
            Self::Produce(k) if i16::from(k) < Self::limit(kind) => Some(i16::from(k)),
            Self::Upgrade => Some(Self::limit(kind)),
            Self::Cancel => Some(-3),
            _ => None,
        }
    }
}

impl Building {
    /// Check for a finished structure before starting placement.
    /// - `owner` Acting house.
    /// Returns the structure waiting in the owner's yard.
    pub(in crate::world) fn ready_structure(&self, owner: House) -> Option<BuildingKind> {
        let job = self.construction.production?;
        match job.product {
            Product::Structure(kind)
                if self.owner == owner && self.kind.id() == 8 && job.remaining == 0 =>
            {
                Some(kind)
            }
            _ => None,
        }
    }
}
