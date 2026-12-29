//! Immutable row facts. Settlement remains with the original transaction owner.
use super::{FieldKind, MarketRow};

/// One quoted product before payment or allocation.
#[derive(Clone, Copy)]
pub(in crate::world) struct Offer {
    /// Requested unit type.
    kind: FieldKind,
    /// Signed campaign inventory or full-width shared inventory.
    stock: i32,
    /// Original price bits.
    price: u16,
}

impl Offer {
    /// Decode the signed campaign stock byte.
    /// - `row` Retained menu row.
    /// Returns the offer without changing inventory.
    pub(super) fn campaign(row: MarketRow) -> Self {
        Self {
            kind: row.kind,
            stock: i32::from(row.stock as i8),
            price: row.price,
        }
    }

    /// Read a batch quote without interpreting its price as signed.
    /// - `product` Catalog identifier.
    /// - `stock` Available items.
    /// - `price` Locked unit price.
    /// Returns none for an unknown product.
    pub(in crate::world) fn batch(product: u8, stock: u16, price: u16) -> Option<Self> {
        Some(Self {
            kind: FieldKind::from_id(product.into()).ok()?,
            stock: i32::from(stock),
            price,
        })
    }

    /// Returns the sign extended campaign debit.
    pub(super) fn single_debit(self) -> i32 {
        i32::from(self.price as i16)
    }

    /// Test a single purchase after the flight check.
    /// - `credits` Current house balance.
    /// - `open` Published aircraft availability.
    /// Returns whether stock, unsigned comparison and aircraft capacity permit payment.
    pub(super) fn admits_single(self, credits: i32, open: bool) -> bool {
        self.stock > 0
            && credits as u32 >= self.single_debit() as u32
            && self.transport_available(open)
    }

    /// Check the aircraft signal for the offered product.
    /// - `open` Published aircraft availability.
    /// Returns whether the product can be reserved.
    fn transport_available(self, open: bool) -> bool {
        self.kind.id() != 1 || open
    }
}

/// A fully checked set of purchases before any cargo allocation.
pub(in crate::world) struct Checkout {
    /// Total debit in credits.
    pub cost: i32,
    /// Number of admissions required for an atomic batch.
    pub count: usize,
    /// Product, quantity and locked price per row.
    pub orders: Vec<(FieldKind, u8, u16)>,
}

/// Validate a network quote against one house's observed or live limits.
/// - `current` Current market revision.
/// - `lookup` Resolve a product from live or disclosed facts.
/// - `revision` Revision confirmed by the issuer.
/// - `items` Canonical shopping list.
/// - `credits` Spendable balance.
/// - `remaining` Remaining house quota.
/// - `aircraft_open` Published aircraft availability.
/// Returns the fully priced order if all rows are admissible.
pub(in crate::world) fn checkout(
    current: u64,
    lookup: impl Fn(u8) -> Option<Offer>,
    revision: u64,
    items: &[(u8, u8)],
    credits: i32,
    remaining: u16,
    aircraft_open: bool,
) -> Option<Checkout> {
    if revision != current || items.is_empty() || !items.windows(2).all(|p| p[0].0 < p[1].0) {
        return None;
    }
    let mut bill = Checkout {
        cost: 0,
        count: 0,
        orders: Vec::new(),
    };
    for &(product, n) in items {
        let quote = lookup(product)?;
        if n == 0 || quote.stock < i32::from(n) || !quote.transport_available(aircraft_open) {
            return None;
        }
        bill.count += usize::from(n);
        if bill.count > usize::from(remaining) || bill.count > 32 {
            return None;
        }
        bill.cost += i32::from(n) * i32::from(quote.price);
        bill.orders.push((quote.kind, n, quote.price));
    }
    (bill.cost <= credits).then_some(bill)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_menu_and_unsigned_batch_boundaries() {
        let kind = FieldKind::from_id(9).unwrap();
        for (price, balance, single, batch) in [
            (32767, 32767, true, true),
            (32768, 32768, false, true),
            (65535, -1, true, false),
            (65535, 65535, false, true),
        ] {
            let offer = Offer::campaign(MarketRow {
                kind,
                stock: 1,
                price,
                ordered: 0,
            });
            assert_eq!(offer.admits_single(balance, true), single);
            assert_eq!(
                balance.wrapping_sub(offer.single_debit()),
                balance.wrapping_sub(i32::from(price as i16))
            );
            let bill = checkout(
                1,
                |id| Offer::batch(id, 1, price),
                1,
                &[(9, 1)],
                balance,
                1,
                true,
            );
            assert_eq!(bill.map(|b| b.cost), batch.then_some(i32::from(price)));
        }
        for stock in [0, 128, 255] {
            assert!(!Offer::campaign(MarketRow {
                kind,
                stock,
                price: 1,
                ordered: 0
            })
            .admits_single(1, true));
        }
    }

    #[test]
    fn batch_preflight_checks_every_row_before_payment() {
        let buy = |revision, items: &[(u8, u8)], open| {
            checkout(
                2,
                |id| Offer::batch(id, 2, 20),
                revision,
                items,
                60,
                3,
                open,
            )
        };
        assert_eq!(buy(2, &[(1, 1), (9, 2)], true).unwrap().cost, 60);
        assert!(buy(1, &[(9, 1)], true).is_none());
        assert!(buy(2, &[(1, 1), (9, 2)], false).is_none());
        for items in [
            vec![],
            vec![(9, 0)],
            vec![(9, 3)],
            vec![(9, 1), (9, 1)],
            vec![(9, 1), (1, 1)],
            vec![(1, 2), (9, 2)],
        ] {
            assert!(buy(2, &items, true).is_none());
        }
    }
}
