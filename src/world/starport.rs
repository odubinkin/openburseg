//! Native Starport: cached market rows, per-house order chains and the
//! singleton frigate. Original prices, stock and delay tables are logical
//! data; no original slot/address space is required.
use super::{
    live::LiveError,
    refinery::CargoStatus,
    scripts::{GameRandom, Viewport},
    traversal::Target,
    BuildingId, UnitId, UnitLocation, World,
};
use crate::{
    assets::GameAssets,
    mission::{FieldKind, Heading, House},
};

/// A fully checked set of purchases before any cargo allocation.
pub(super) struct Checkout {
    /// Total debit in credits.
    pub cost: i32,
    /// Number of admissions required for an atomic batch.
    pub count: usize,
    /// Product, quantity and locked price per row.
    pub orders: Vec<(FieldKind, u8, u16)>,
}

/// Validate a network quote against one house's observed or live limits.
/// - `market` Current prices and shared stock.
/// - `revision` Revision confirmed by the issuer.
/// - `items` Canonical shopping list.
/// - `credits` Spendable balance.
/// - `remaining` Remaining house quota.
/// - `aircraft_open` Published aircraft availability.
/// Returns the fully priced order if all rows are admissible.
pub(super) fn checkout(
    market: &crate::network::Market,
    revision: u64,
    items: &[(u8, u8)],
    credits: i32,
    remaining: u16,
    aircraft_open: bool,
) -> Option<Checkout> {
    if revision != market.revision || items.is_empty() || !items.windows(2).all(|p| p[0].0 < p[1].0)
    {
        return None;
    }
    let mut bill = Checkout {
        cost: 0,
        count: 0,
        orders: Vec::new(),
    };
    for &(product, n) in items {
        let quote = market.quotes.iter().find(|q| q.product == product)?;
        if n == 0
            || quote.stock < u16::from(n)
            || !transport_available(product as usize, aircraft_open)
        {
            return None;
        }
        bill.count += usize::from(n);
        if bill.count > usize::from(remaining) || bill.count > 32 {
            return None;
        }
        bill.cost += i32::from(n) * i32::from(quote.price);
        bill.orders
            .push((FieldKind::from_id(product.into()).ok()?, n, quote.price));
    }
    (bill.cost <= credits).then_some(bill)
}

/// Apply the aircraft allocation indicator at confirmation.
/// - `kind` Product index.
/// - `open` Last aircraft availability signal.
/// Returns whether aircraft capacity permits this product.
fn transport_available(kind: usize, open: bool) -> bool {
    kind != 1 || open
}

/// The market row used by the starport module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct MarketRow {
    /// The entity, resource, or operation type.
    pub kind: FieldKind,
    /// The stock stored for this market row.
    pub stock: u8,
    /// The credit amount charged for the selection.
    pub price: u16,
    /// Requests waiting for a FIELD admission. A failed allocation
    /// refunds one price and leaves the count for a later command.
    pub ordered: u8,
}
/// Source 0088D6 idle timers; retained map frame and sprite selectors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct MarketAnimation {
    /// The clock stored for this market animation.
    pub clock: u32,
    /// The crane stored for this market animation.
    pub crane: usize,
    /// The crane position stored for this market animation.
    pub(crate) crane_position: usize,
    /// The flight stored for this market animation.
    pub flight: usize,
    /// The flight flip stored for this market animation.
    pub flight_flip: u8,
    /// The map frames stored for this market animation.
    pub map_frames: [Option<usize>; 2],
    /// Whether motion positioned applies to this market animation.
    pub(crate) motion_positioned: bool,
    /// The cursor blink stored for this market animation.
    pub(super) cursor_blink: u16,
    /// The crane period stored for this market animation.
    crane_period: u16,
    /// The crane timer stored for this market animation.
    crane_timer: u16,
    /// The crane step stored for this market animation.
    crane_step: u16,
    /// Whether crane back applies to this market animation.
    crane_back: bool,
    /// The map timers stored for this market animation.
    map_timers: [u16; 2],
    /// Whether flight back applies to this market animation.
    flight_back: bool,
}
impl MarketAnimation {
    /// Obtain the for next mission for the market animation.
    ///
    /// Returns the constructed market animation.
    pub(super) fn for_next_mission(self) -> Self {
        // A scenario load clears stock and the price cache. The retained
        // screen motion and cursor phase belong to the game session.
        Self {
            clock: self.clock,
            crane_position: self.crane_position,
            flight: self.flight,
            flight_back: self.flight_back,
            cursor_blink: self.cursor_blink,
            motion_positioned: self.motion_positioned,
            ..Default::default()
        }
    }

    /// Open the market animation.
    fn open(&mut self) {
        // Reopening admits fresh descriptors over the retained coordinates.
        // Artwork and timers reset; flight progress and cursor phase do not.
        self.crane = 0;
        self.flight_flip = 0;
        self.crane_period = 11;
        self.crane_timer = 0;
        self.crane_step = 0;
        self.map_timers = [0; 2];
        self.map_frames = [None; 2];
    }
    /// Apply the idle operation to the market animation.
    ///
    /// - `rng` The random number generator from which to draw.
    pub fn idle(&mut self, rng: &mut GameRandom) {
        self.idle_at(self.clock.wrapping_add(1), rng);
    }
    /// Several idle children may run in one source display observation.
    /// Frame selectors use that observation's clock, not the child count.
    ///
    /// - `clock` The clock used by this operation.
    /// - `rng` The random number generator from which to draw.
    pub fn idle_at(&mut self, clock: u32, rng: &mut GameRandom) {
        self.clock = clock;
        self.crane_timer = self.crane_timer.wrapping_sub(1);
        if (self.crane_timer as i16) < 0 {
            self.crane_timer = self.crane_period;
            self.crane_step = self.crane_step.wrapping_sub(1);
            if (self.crane_step as i16) < 0 {
                self.crane_step = 9;
                self.crane_period = u16::from(rng.range(7, 17));
                self.crane_back = self.clock & 1 != 0;
            }
            self.crane = usize::from(if self.crane_back {
                self.crane_step
            } else {
                9 - self.crane_step
            });
            self.crane_position = self.crane;
        }
        for (i, (lo, hi, mask)) in [(7, 27, 3), (4, 11, 15)].into_iter().enumerate() {
            self.map_timers[i] = self.map_timers[i].wrapping_sub(1);
            if (self.map_timers[i] as i16) < 0 {
                self.map_timers[i] = u16::from(rng.range(lo, hi));
                self.map_frames[i] = Some((self.clock as usize) & mask);
            }
        }
        let next = self.flight as i16 + if self.flight_back { -1 } else { 1 };
        self.flight = if !(0..=179).contains(&next) {
            self.flight_flip = rng.range(0, 3);
            self.flight_back = rng.next_byte() & 1 != 0;
            if self.flight_back {
                179
            } else {
                0
            }
        } else {
            next as usize
        };
        self.motion_positioned = true;
    }
}
/// The four source controller bits dispatch one axis or the idle child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// The left alternative for direction.
    Left,
    /// The right alternative for direction.
    Right,
    /// The up alternative for direction.
    Up,
    /// The down alternative for direction.
    Down,
}
impl Direction {
    /// Construct the direction from the supplied mask.
    ///
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the mask if it is available.
    pub fn from_mask(mask: u8) -> Option<Self> {
        match mask & 15 {
            1 | 5 | 9 => Some(Self::Up),
            2 | 6 | 10 => Some(Self::Down),
            4 => Some(Self::Left),
            8 => Some(Self::Right),
            _ => None,
        }
    }
    /// Distinguish a boundary rejection (idle child) from an empty slot.
    ///
    /// - `selected` The selected used by this operation.
    /// - `rows` The rows used by this operation.
    ///
    /// Returns the candidate if it is available.
    pub fn candidate(self, selected: usize, rows: usize) -> Option<usize> {
        let (x, y) = (selected % 3, selected / 3);
        match self {
            Self::Left if x > 0 => Some(selected - 1),
            Self::Right if x < 2 => Some(selected + 1),
            Self::Up if y > 0 => Some(selected - 3),
            Self::Down if y + 1 < rows => Some(selected + 3),
            _ => None,
        }
    }
    /// True is the source's additional intermediate wait, including
    /// equality on a leftward step. Final publication sets both words.
    ///
    /// - `pos` The position to update.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns whether the cursor step test or action succeeded.
    pub fn cursor_step(self, pos: &mut (i32, i32), target: (i32, i32)) -> bool {
        let wait = match self {
            Self::Left => {
                pos.0 -= 4;
                pos.0 >= target.0
            }
            Self::Right => {
                pos.0 += 4;
                pos.0 < target.0
            }
            Self::Up => {
                pos.1 -= 3;
                pos.1 > target.1
            }
            Self::Down => {
                pos.1 += 3;
                pos.1 < target.1
            }
        };
        if !wait {
            *pos = target;
        }
        wait
    }
}

/// 02793C logical fixed-width text. Commands have no numeric fields;
/// a zero stock row has the original twelve-byte sold-out title.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `row` The row to read or update.
/// - `selection` The selection used by this operation.
///
/// Returns the detail text values in the order shown by the signature.
pub fn detail_text(assets: &GameAssets, row: Option<&MarketRow>, selection: i16) -> [u8; 36] {
    let mut text = [b' '; 36];
    if matches!(selection, 29 | 31) {
        text[..12].copy_from_slice(b"Dmg:        ");
    } else if let Some(row) = row {
        let meta = &assets.catalog.fields[row.kind.id()];
        let name = if row.stock == 0 {
            "Out Of Stock"
        } else {
            &meta.stats.name
        };
        let n = name.len().min(12);
        let start = (12 - n) / 2;
        text[start..start + n].copy_from_slice(&name.as_bytes()[..n]);
        for (i, num) in [
            row.price as i16,
            meta.attack_strength as i16,
            meta.stats.max_health as i16,
        ]
        .iter()
        .enumerate()
        {
            text[12 + 8 * i..20 + 8 * i].copy_from_slice(format!("{num:>8}").as_bytes());
        }
    }
    text
}

/// The starport state maintained across observations.
#[derive(Debug, Clone, Default, PartialEq, Eq, save_derive::Save)]
pub struct StarportState {
    /// The rows stored for this starport state.
    pub rows: Vec<MarketRow>,
    /// The animation state or sequence to use.
    pub animation: MarketAnimation,
    /// The price timer stored for this starport state.
    pub price_timer: u16,
    /// The cached prices stored for this starport state.
    cached_prices: [u16; 10],
    /// The pending stored for this starport state.
    pub pending: [Vec<UnitId>; 6],
    /// A filtered seat receives the queue size without local cargo IDs.
    #[transient]
    pub(crate) projected_pending: bool,
    /// The delivery timer stored for this starport state.
    pub delivery_timer: [u16; 6],
    /// The preferred associated with this starport state, when present.
    pub preferred: Option<BuildingId>,
    /// The frigate associated with this starport state, when present.
    pub frigate: Option<UnitId>,
    /// The outstanding stored for this starport state.
    pub outstanding: u16,
}
impl StarportState {
    /// Apply the elapse operation to the starport state.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub fn elapse(&mut self, elapsed: u16) {
        self.animation.clock = self.animation.clock.wrapping_add(u32::from(elapsed));
        if self.price_timer as i16 > 0 {
            self.price_timer = self.price_timer.wrapping_sub(elapsed);
        }
    }
    /// Obtain the row for the starport state.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the row if it is available.
    pub fn row(&self, kind: usize) -> Option<&MarketRow> {
        self.rows.iter().take(9).find(|r| r.kind.id() == kind)
    }
}
/// 027330: two independent source range draws, integer truncation.
///
/// - `cost` The amount to debit or test for affordability.
/// - `rng` The random number generator from which to draw.
///
/// Returns the price.
pub fn price(cost: u16, rng: &mut GameRandom) -> u16 {
    ((60 + u32::from(rng.range(0, 50)) + u32::from(rng.range(0, 50))) * u32::from(cost) / 100)
        as u16
}
impl World {
    /// 008F10 stock scan: zero is an available row (sold out), not absent.
    /// A positive cache timer retains prices by row position.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn open_starport(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?;
        if b.kind.id() != 11 || b.owner != self.mission.house || b.destroying {
            return Err(LiveError::InvalidPosition);
        }
        self.refresh_market_rows(assets, rng)?;
        self.starport.animation.open();
        Ok(())
    }

    /// Read live stock and reuse campaign prices until the shared price clock expires.
    /// - `assets` Loaded game assets.
    /// - `rng` Simulation random stream.
    /// Returns success or a market data error.
    pub(super) fn refresh_market_rows(
        &mut self,
        assets: &GameAssets,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let refresh = self.starport.price_timer as i16 <= 0;
        let mut rows = Vec::new();
        for (k, qty) in self.starport_stock.iter().enumerate() {
            let Some(qty) = qty.filter(|q| *q as i16 >= 0) else {
                continue;
            };
            let kind = FieldKind::from_id(k as u16).map_err(|_| LiveError::InvalidPosition)?;
            if rows.len() == 10 {
                break;
            }
            let cost = assets.catalog.fields[k].stats.cost;
            if refresh {
                self.starport.cached_prices[rows.len()] = price(cost, rng);
            }
            let price = self.starport.cached_prices[rows.len()];
            rows.push(MarketRow {
                kind,
                stock: qty as u8,
                price,
                ordered: 0,
            });
        }
        if rows.len() < 10 {
            self.starport.cached_prices[rows.len()] = u16::MAX;
        }
        self.starport.rows = rows;
        if refresh {
            self.starport.price_timer = 0x4650;
        }
        Ok(())
    }
    /// Obtain the starport grid for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the collection of starport grid.
    pub fn starport_grid(&self, assets: &GameAssets, id: BuildingId) -> Vec<i16> {
        let Some(b) = self.building(id) else {
            return vec![];
        };
        if b.kind.id() != 11 {
            return vec![];
        }
        let mut out = vec![
            28,
            if b.health < assets.catalog.buildings[11].stats.max_health {
                29
            } else {
                31
            },
            if b.construction.repairing { 30 } else { 32 },
        ];
        out.extend(
            self.starport
                .rows
                .iter()
                .take(9)
                .map(|r| r.kind.id() as i16),
        );
        out
    }
    /// The campaign owns one flight. A match can have one per trading house.
    /// - `owner` Acting or observing house.
    /// Returns the active delivery unit, if any.
    pub(super) fn market_frigate(&self, owner: House) -> Option<UnitId> {
        match &self.skirmish {
            None => self.starport.frigate,
            Some(net) => net.deliveries[owner.id()]
                .map(|(ship, _)| ship)
                .filter(|&ship| self.unit(ship).is_some()),
        }
    }

    /// Check the last BUILD result and the owner's flight before accepting payment.
    /// - `port` Starport receiving the order.
    /// Returns whether the port can accept another purchase.
    pub(crate) fn starport_accepts_orders(&self, port: &super::Building) -> bool {
        port.construction.restriction.is_none() && self.market_frigate(port.owner).is_none()
    }

    /// Both the scheduler and direct FIELD passes must resume the ship on the same tick.
    /// - `ship` Frigate being evaluated.
    /// Returns whether the delivery must wait.
    pub(super) fn frigate_blocked(&self, ship: &super::Unit) -> bool {
        if ship.kind.id() != 26 || !ship.transport.frigate_waiting {
            return false;
        }
        match &self.skirmish {
            None => self.starport.outstanding != 0,
            Some(net) => net.deliveries[ship.owner.id()].is_some_and(|(id, port)| {
                id == ship.id
                    && self
                        .building(port)
                        .is_some_and(|b| b.access.occupant.is_some())
            }),
        }
    }

    /// 028AD6/FA84: one visible purchase debits the cached price, calls
    /// the owner order loop and closes the menu even when allocation fails
    /// (the constructor failure refunds the source amount).
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `kind` The entity, resource, or operation type.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn starport_purchase(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        kind: FieldKind,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let mut w = self.clone();
        let mut random = *rng;
        let b = w.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.kind.id() != 11 || b.destroying || b.owner != w.mission.house {
            return Err(LiveError::InvalidPosition);
        }
        // Unlike the ordinary quick-production gate, market confirmation
        // reads the building's last BUILD result directly. The flag
        // starts clear before the first pass.
        if b.construction.restriction.is_some() {
            w.sound_cues.push(crate::audio::dispatch::Cue::Effect(47));
            *self = w;
            return Ok(false);
        }
        let Some(row) = w.starport.row(kind.id()).copied() else {
            return Ok(false);
        };
        if w.market_frigate(b.owner).is_some()
            || row.stock as i8 <= 0
            || (w.houses[b.owner.id()].credits as u32) < (row.price as i16 as i32 as u32)
            || !transport_available(kind.id(), w.field_availability().aircraft_open)
        {
            w.sound_cues.push(crate::audio::dispatch::Cue::Effect(47));
            *self = w;
            return Ok(false);
        }
        w.houses[b.owner.id()].credits = w.houses[b.owner.id()]
            .credits
            .wrapping_sub(i32::from(row.price as i16));
        let record = w.starport.rows.iter_mut().find(|r| r.kind == kind).unwrap();
        record.stock = record.stock.wrapping_sub(1);
        record.ordered = record.ordered.wrapping_add(1);
        w.submit_market_orders(assets, id, &mut random)?;
        *self = w;
        *rng = random;
        Ok(true)
    }
    /// FC8A..FDAA: prepend each successful allocated payload and preserve
    /// the existing owner deadline. Each failed record refunds one price.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `orders` The orders used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the computed index or count, or a live-world error if the action cannot be resolved.
    pub fn starport_order_batch(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        orders: &[(FieldKind, u8, u16)],
        rng: &mut GameRandom,
    ) -> Result<usize, LiveError> {
        let mut w = self.clone();
        let mut random = *rng;
        let mut orders = orders.iter().copied().take(9).collect::<Vec<_>>();
        let n = w.starport_order_batch_inner(assets, id, &mut orders, &mut random)?;
        *self = w;
        *rng = random;
        Ok(n)
    }

    /// Submit the market orders.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the computed index or count, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn submit_market_orders(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<usize, LiveError> {
        let mut orders: Vec<_> = self
            .starport
            .rows
            .iter()
            .take(9)
            .map(|row| (row.kind, row.ordered, row.price))
            .collect();
        let admitted = self.starport_order_batch_inner(assets, id, &mut orders, rng)?;
        for (row, (_, remaining, _)) in self.starport.rows.iter_mut().zip(orders) {
            row.ordered = remaining;
        }
        Ok(admitted)
    }

    /// Obtain the starport order batch inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `orders` The orders to update.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the computed index or count, or a live-world error if the action cannot be resolved.
    fn starport_order_batch_inner(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        orders: &mut [(FieldKind, u8, u16)],
        rng: &mut GameRandom,
    ) -> Result<usize, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.kind.id() != 11 || b.destroying {
            return Err(LiveError::InvalidPosition);
        }
        let h = b.owner;
        let mut n = 0;
        for (kind, count, price) in orders {
            let kind = *kind;
            for _ in 0..(*count as i8).max(0) {
                let child = self.create_transport_actor(
                    assets,
                    h,
                    kind,
                    UnitLocation::Reserve,
                    Heading::from_byte(0),
                    rng,
                )?;
                let Some(q) = child else {
                    let refund = if h == self.mission.house {
                        *price
                    } else {
                        assets.catalog.fields[kind.id()].stats.cost
                    };
                    self.houses[h.id()].credits = self.houses[h.id()]
                        .credits
                        .wrapping_add(i32::from(refund as i16));
                    break;
                };
                self.unit_mut(q)?.transport.ordered = true;
                self.buildings[id.0].cargo_status = CargoStatus::Reserved;
                if let Some(net) = &mut self.skirmish {
                    net.preferred_ports[h.id()] = Some(id);
                } else {
                    self.starport.preferred = Some(id);
                }
                if self.starport.delivery_timer[h.id()] == 0 {
                    self.starport.delivery_timer[h.id()] =
                        assets.world_rules.starport_delay[h.id()];
                }
                self.starport.pending[h.id()].insert(0, q);
                if let Some(stock) = &mut self.starport_stock[kind.id()] {
                    if *stock != 0 {
                        *stock = stock.wrapping_sub(1);
                    }
                }
                self.starport.outstanding = self.starport.outstanding.wrapping_add(1);
                *count = count.wrapping_sub(1);
                n += 1;
            }
        }
        Ok(n)
    }
    /// HOUSE delivery deadline, including destination fallback and a
    /// one-pass retry when the singleton frigate cannot be allocated.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn starport_house_tick(
        &mut self,
        assets: &GameAssets,
        house: House,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let h = house.id();
        if self.starport.pending[h].is_empty() {
            return Ok(false);
        }
        let mut w = self.clone();
        let mut random = *rng;
        let timer = w.starport.delivery_timer[h].wrapping_sub(1);
        w.starport.delivery_timer[h] = if timer as i16 > 0 { timer } else { 0 };
        let mut delivered = false;
        if w.starport.delivery_timer[h] == 0 {
            let preferred = w
                .skirmish
                .as_ref()
                .map_or(w.starport.preferred, |net| net.preferred_ports[h]);
            let target = preferred
                .and_then(|id| w.remembered_structure_record(id))
                .filter(|(owner, kind, _)| *owner == house && kind.id() == 11)
                .map(|(_, _, destination)| destination)
                .or_else(|| {
                    w.buildings
                        .iter()
                        .find(|b| {
                            b.placed()
                                && b.owner == house
                                && b.kind.id() == 11
                                && b.access.occupant.is_none()
                        })
                        .map(|b| Some(b.id))
                });
            // A matching but vacant admission still permits a flight. Its
            // invalid target is rejected without scanning another Starport.
            if let Some(destination) = target {
                if let Some(ship) = w.spawn_transport(
                    assets,
                    house,
                    FieldKind::from_id(26).unwrap(),
                    destination.map(Target::Building),
                    viewport,
                    &mut random,
                )? {
                    let chain = std::mem::take(&mut w.starport.pending[h]);
                    for &q in &chain {
                        let record = w.field_operand_record(q).ok_or(LiveError::MissingUnit)?;
                        if record.allocated() {
                            let id = record.id;
                            w.unit_mut(id)?.location = UnitLocation::InCarrier(ship);
                        }
                    }
                    w.unit_mut(ship)?.transport.cargo = chain;
                    if let (Some(net), Some(port)) = (&mut w.skirmish, destination) {
                        net.deliveries[h] = Some((ship, port));
                    }
                    w.starport.frigate = Some(ship);
                    w.starport.delivery_timer[h] = assets.world_rules.starport_delay[h];
                    delivered = true;
                }
            }
            if !delivered {
                w.starport.delivery_timer[h] = 1;
            }
        }
        *self = w;
        *rng = random;
        Ok(delivered)
    }
    /// `UNIT[20]` Starport branch: transfer the whole chain, not one unit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `ship` The ship used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(super) fn unload_starport_chain(
        &mut self,
        assets: &GameAssets,
        ship: UnitId,
        id: BuildingId,
    ) -> Result<bool, LiveError> {
        let mut w = self.clone();
        let p = w.unit(ship).ok_or(LiveError::MissingUnit)?.clone();
        let Some((&head, tail)) = p.transport.cargo.split_first() else {
            return Ok(false);
        };
        let b = w.buildings.get(id.0).ok_or(LiveError::InvalidPosition)?;
        // The Starport branch overwrites its cargo head regardless of the
        // retained status. The old chain survives outside the delivery.
        if let Some(old_head) = b.access.occupant {
            let old_chain: Vec<_> = std::iter::once(old_head)
                .chain(b.construction.cargo_tail.iter().copied())
                .collect();
            w.detach_cargo_chain(&old_chain);
        }
        for &q in &p.transport.cargo {
            let record = w.field_operand_record(q).ok_or(LiveError::MissingUnit)?;
            if record.allocated() {
                if record.location != UnitLocation::InCarrier(ship) {
                    return Err(LiveError::InvalidPosition);
                }
                let cargo = record.id;
                w.unit_mut(cargo)?.location = UnitLocation::InBuilding(id);
            }
        }
        w.unlink_transport(assets, ship);
        let b = &mut w.buildings[id.0];
        b.access.occupant = Some(head);
        b.construction.cargo_tail = tail.to_vec();
        w.set_building_cargo_status(id, CargoStatus::Ready);
        let frigate = w.market_frigate(p.owner);
        let p = w.unit_mut(ship)?;
        p.transport.cargo.clear();
        p.transport.frigate_waiting = true;
        p.movement_target = None;
        if let Some(frigate) = frigate {
            w.refresh_unit_sprite(assets, frigate)?;
        }
        *self = w;
        Ok(true)
    }
    /// D1EA between the two demolition waves: release all delivered cargo
    /// and remove the waiting frigate. Do not destroy a flight in transit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn destroy_starport_cargo(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> Result<(), LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if let Some(head) = b.access.occupant {
            let mut cargo = vec![head];
            cargo.extend(b.construction.cargo_tail);
            for q in cargo {
                if self.skirmish.is_some() && self.unit(q).is_some_and(|u| u.transport.ordered) {
                    self.starport.outstanding = self.starport.outstanding.saturating_sub(1);
                }
                if self.unit(q).is_some() {
                    self.release_unit(assets, q)?;
                }
            }
            if self.skirmish.is_none() {
                self.starport.outstanding = 0;
            }
        }
        if let Some(ship) = self
            .market_frigate(b.owner)
            .filter(|&ship| {
                self.skirmish
                    .as_ref()
                    .is_none_or(|net| net.deliveries[b.owner.id()] == Some((ship, id)))
            })
            .filter(|&q| self.unit(q).is_some_and(|u| u.transport.frigate_waiting))
        {
            self.release_unit(assets, ship)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
