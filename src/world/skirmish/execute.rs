//! Resolve opaque references against the issuing view, then recheck the current
//! record. Each member commits independently, including its random draws.
use super::*;
use crate::network::{
    orders::{Intent, Order as Command, Receipt},
    Actor, Market, Projection, Quote,
};
use construction::PlacementResult;
use live::LiveError;
use traversal::Target;

/// Translate a linear tile index into a map cell.
///
/// - `index` row-major cell index in the 64-column world.
///
/// Returns column and row coordinates.
fn cell(index: u16) -> Cell {
    Cell {
        x: (index % 64) as u8,
        y: (index / 64) as u8,
    }
}
/// Require an order precondition before making changes.
///
/// - `ok` whether the checked condition is satisfied.
///
/// Returns success when the condition holds or an invalid-position error.
fn require(ok: bool) -> std::result::Result<(), LiveError> {
    ok.then_some(()).ok_or(LiveError::InvalidPosition)
}
impl World {
    /// Route newly generated order sounds to the issuer.
    /// - `first` Start of the new command feedback.
    /// - `owner` Acting or observing house.
    fn command_sounds(&mut self, owner: House, first: usize) {
        for i in first..self.sound_cues.len() {
            if let crate::audio::dispatch::Cue::Effect(sound) = self.sound_cues[i] {
                self.feedback(Some(owner), None, crate::network::Cue::Effect(sound));
            }
        }
    }

    /// Read the currently advertised starport market.
    /// Returns a copy of the skirmish quotes, or the default empty market in other modes.
    pub(crate) fn current_market(&self) -> Market {
        let Some(net) = &self.skirmish else {
            return Market::default();
        };
        Market {
            revision: net.market_revision,
            quotes: self
                .starport
                .rows
                .iter()
                .map(|row| Quote {
                    product: row.kind.id() as u8,
                    price: row.price.max(1),
                    stock: self.starport_stock[row.kind.id()].unwrap_or_default(),
                })
                .collect(),
        }
    }

    /// Publish campaign prices without opening a local menu.
    /// - `assets` Loaded game assets.
    /// - `rng` Simulation random stream.
    /// Returns success or a market refresh error.
    pub(super) fn reprice(
        &mut self,
        assets: &GameAssets,
        rng: &mut GameRandom,
    ) -> std::result::Result<(), LiveError> {
        self.refresh_market_rows(assets, rng)?;
        self.invalidate_market_quotes();
        Ok(())
    }

    /// Price changes, purchases and replenishment invalidate earlier quotes.
    pub(in crate::world) fn invalidate_market_quotes(&mut self) {
        if let Some(net) = &mut self.skirmish {
            net.market_revision += 1;
        }
    }

    /// Validate and apply a starport purchase.
    ///
    /// - `assets` definitions used by starport production.
    /// - `id` starport handling the order.
    /// - `items` product IDs and requested quantities.
    /// - `owner` house paying for the order.
    /// - `revision` market revision quoted to the player.
    /// - `rng` simulation random state used by starport ordering.
    ///
    /// Returns success or an error for stale quotes, insufficient capacity or credits, or a failed
    /// order.
    fn purchase(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        owner: House,
        revision: u64,
        items: &[(u8, u8)],
        rng: &mut GameRandom,
    ) -> std::result::Result<(), LiveError> {
        let market = self.current_market();
        require(revision == market.revision)?;
        let mut orders = Vec::new();
        let mut cost = 0i32;
        let mut total = 0;
        for &(product, n) in items {
            let quote = market
                .quotes
                .iter()
                .find(|q| q.product == product)
                .ok_or(LiveError::InvalidPosition)?;
            require(quote.stock >= u16::from(n))?;
            let kind =
                FieldKind::from_id(product.into()).map_err(|_| LiveError::InvalidPosition)?;
            orders.push((kind, n, quote.price));
            cost += i32::from(n) * i32::from(quote.price);
            total += usize::from(n)
        }
        let h = &mut self.houses[owner.id()];
        require(
            h.credits >= cost && usize::from(h.quota_used) + total <= usize::from(h.unit_limit),
        )?;
        h.credits -= cost;
        require(self.starport_order_batch(assets, id, &orders, rng)? == total)?;
        self.invalidate_market_quotes();
        Ok(())
    }
    /// Apply a unit order after checking ownership and the current actor.
    ///
    /// - `assets` game data used by unit behavior.
    /// - `id` authoritative unit receiving the order.
    /// - `intent` requested action and target.
    /// - `owner` house issuing the command.
    /// - `projection` issuing seat's connection between visible handles and world actors.
    ///
    /// Returns success if the unit accepted the action, or an error if the command or target is
    /// invalid.
    fn issue_unit(
        &mut self,
        assets: &GameAssets,
        owner: House,
        id: UnitId,
        intent: &Intent,
        projection: &Projection,
    ) -> std::result::Result<(), LiveError> {
        use Intent::*;
        let unit = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let kind = unit.kind.id();
        require(
            unit.owner == owner
                && unit.alive()
                && unit.cell().is_some()
                && kind <= 17
                && !matches!(unit.order, Order::Hunt | Order::ScriptOnly | Order::Die),
        )?;
        if matches!(intent, FinishSpecial) {
            require(unit.combat.effect.armed())?;
            self.unit_mut(id)?.combat.effect.stop_special(false);
            return Ok(());
        }
        if matches!(intent, Click(..) | OwnBuilding(..) | Deploy) {
            let (c, target) = match *intent {
                Deploy if kind == 17 && !unit.combat.effect.armed() => {
                    (unit.cell().unwrap(), Target::Unit(id))
                }
                Click(index, None) => (cell(index), Target::Cell(cell(index))),
                Click(index, Some(h)) | OwnBuilding(index, h) => {
                    let c = cell(index);
                    let (c, target) = match projection.resolve(h) {
                        Some(Actor::Unit(q)) if !matches!(intent, OwnBuilding(..)) => {
                            let u = self.unit(q).ok_or(LiveError::MissingUnit)?;
                            require(
                                u.alive()
                                    && (u.owner == owner
                                        || !assets.world_rules.related(
                                            self.mission.house,
                                            owner,
                                            u.owner,
                                        )),
                            )?;
                            (u.cell().ok_or(LiveError::InvalidPosition)?, Target::Unit(q))
                        }
                        Some(Actor::Building(q)) => {
                            let b = self.building(q).ok_or(LiveError::InvalidPosition)?;
                            require(
                                b.placed()
                                    && !b.destroying
                                    && b.footprint.contains(&c)
                                    && if b.owner == owner {
                                        self.can_enter_facility(assets, id, c, q)?
                                            || (matches!(intent, OwnBuilding(..))
                                                && b.kind.id() != 13
                                                && !matches!(kind, 16 | 17)
                                                && assets.catalog.fields[kind].attack_strength > 0)
                                    } else {
                                        !matches!(intent, OwnBuilding(..))
                                            && !assets.world_rules.related(
                                                self.mission.house,
                                                owner,
                                                b.owner,
                                            )
                                    },
                            )?;
                            (c, Target::Building(q))
                        }
                        _ => return Err(LiveError::InvalidPosition),
                    };
                    require(
                        self.combat_visible(owner, target)
                            && projection.view().visible(c.index() as u16),
                    )?;
                    (c, target)
                }
                _ => return Err(LiveError::InvalidPosition),
            };
            require(self.map.active(c))?;
            let first = self.sound_cues.len();
            control::Control::default().contextual_command(assets, self, id, c, Some(target))?;
            self.command_sounds(owner, first);
            if matches!(intent, Deploy) {
                require(self.unit(id).is_some_and(|u| u.combat.effect.armed()))?;
            }
            return Ok(());
        }
        use control::ResolvedOrder;
        let action = match intent {
            Move(c) => ResolvedOrder::Move(Target::Cell(cell(*c))),
            AttackGround(c) => ResolvedOrder::Target(0, Target::Cell(cell(*c))),
            Attack(h) => {
                let t = match projection.resolve(*h) {
                    Some(Actor::Unit(q))
                        if self.unit(q).is_some_and(|u| {
                            !assets
                                .world_rules
                                .related(self.mission.house, owner, u.owner)
                                && u.alive()
                        }) =>
                    {
                        Target::Unit(q)
                    }
                    Some(Actor::Building(q))
                        if self.building(q).is_some_and(|b| {
                            !assets
                                .world_rules
                                .related(self.mission.house, owner, b.owner)
                                && !b.destroying
                        }) =>
                    {
                        Target::Building(q)
                    }
                    _ => return Err(LiveError::InvalidPosition),
                };
                require(self.combat_visible(owner, t))?;
                ResolvedOrder::Target(0, t)
            }
            Harvest(c) if kind == 16 => {
                require(projection.view().visible(*c))?;
                let target = cell(*c);
                require(
                    self.map.active(target)
                        && self
                            .skirmish
                            .as_ref()
                            .is_some_and(|net| net.sight[target.index()] & (1 << owner.id()) != 0),
                )?;
                require(matches!(self.map.spice_class(assets, target), 8 | 9))?;
                ResolvedOrder::Harvest(target)
            }
            Guard | Stop | Return => {
                let order = match intent {
                    Guard => 3,
                    Stop => 7,
                    Return if kind == 16 => 6,
                    _ => return Err(LiveError::InvalidPosition),
                };
                let unit = self.unit_mut(id)?;
                unit.movement_target = None;
                unit.attack_target = None;
                unit.motion.route.clear();
                return self.request_combat_order(assets, id, order);
            }
            _ => return Err(LiveError::InvalidPosition),
        };
        if let Move(c) | AttackGround(c) = intent {
            require(self.map.active(cell(*c)))?;
        }
        let attack = matches!(intent, Attack(_) | AttackGround(_));
        if attack {
            require(!matches!(kind, 16 | 17) && assets.catalog.fields[kind].attack_strength > 0)?;
        }
        self.commit_order(assets, id, action)?;
        require(!attack || self.unit(id).is_some_and(|u| u.attack_target.is_some()))
    }
    /// Apply a facility order after checking ownership and state.
    ///
    /// - `assets` game data used by building and production behavior.
    /// - `id` authoritative structure receiving the order.
    /// - `intent` requested facility action.
    /// - `owner` house issuing the command.
    /// - `rng` simulation random state shared with the operation.
    ///
    /// Returns success if the facility accepted the action, or an error if it is invalid or
    /// unavailable.
    fn issue_facility(
        &mut self,
        assets: &GameAssets,
        owner: House,
        id: BuildingId,
        intent: &Intent,
        rng: &mut GameRandom,
    ) -> std::result::Result<(), LiveError> {
        use Intent::*;
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?;
        require(b.owner == owner && !b.destroying && b.health > 0)?;
        let kind = b.kind.id();
        let job = b.construction.production;
        match intent {
            Repeat(choice) => {
                require(b.can_repeat(assets) && b.construction.choice == *choice)?;
                let first = self.sound_cues.len();
                let result = control::Control::default().repeat(assets, self, rng, id)?;
                require(result == control::InputResult::Changed)?;
                self.command_sounds(owner, first);
                Ok(())
            }
            Produce(_) | Cancel | Upgrade => {
                let limit = if kind == 8 { 19 } else { 27 };
                let choice = match intent {
                    Produce(k) if i16::from(*k) < limit => i16::from(*k),
                    Cancel => -3,
                    Upgrade => limit,
                    _ => return Err(LiveError::InvalidPosition),
                };
                let first = self.sound_cues.len();
                let result = control::Control::default()
                    .confirm_product(assets, self, rng, id, choice, false)?;
                require(result == control::InputResult::Changed)?;
                self.command_sounds(owner, first);
                Ok(())
            }
            Hold | Resume => {
                let pause = matches!(intent, Hold);
                require(job.is_some_and(|q| q.paused != pause && q.remaining > 0))?;
                self.set_production_paused(id, pause)
            }
            Place(c) => {
                require(
                    kind == 8 && job.is_some_and(|q| q.remaining == 0) && self.map.active(cell(*c)),
                )?;
                require(
                    self.place_player_product(assets, id, cell(*c), HOST_VIEWPORT, rng)?
                        != PlacementResult::Rejected,
                )
            }
            Repair(on) => {
                require(!on || b.needs_repair(assets))?;
                self.set_building_repair(assets, id, *on)
            }
            Sell => {
                let refund = i32::from(assets.catalog.buildings[kind].stats.cost / 2);
                if job.is_some() {
                    self.cancel_production(assets, id)?;
                }
                self.demolish_building(assets, id)?;
                self.houses[owner.id()].credits =
                    self.houses[owner.id()].credits.saturating_add(refund);
                Ok(())
            }
            Purchase { revision, items } if kind == 11 && self.starport_accepts_orders(b) => {
                self.purchase(assets, id, owner, *revision, items, rng)
            }
            Palace { ability, target } => {
                let weapon = match assets.world_rules.palace_weapon[owner.id()] {
                    palace::Weapon::Missile => 1,
                    palace::Weapon::Fremen => 2,
                    palace::Weapon::Saboteur => 3,
                };
                require(
                    *ability == weapon
                        && self.usable_palace_charge(id).is_some()
                        && target.is_none_or(|c| self.map.active(cell(c)))
                        && target.is_some(),
                )?;
                require(self.palace_action(assets, id, target.map(cell), HOST_VIEWPORT, rng)?)?;
                if weapon == 1 {
                    require(
                        self.palace_launch(assets, cell(target.unwrap()), rng)?
                            .is_some(),
                    )?
                }
                Ok(())
            }
            _ => Err(LiveError::InvalidPosition),
        }
    }
}
impl Host<'_> {
    /// Clear impact and sound cues before a new simulation tick.
    pub(crate) fn clear_transients(&mut self) {
        if let Some(w) = self.simulation.world_mut() {
            if let Some(net) = &mut w.skirmish {
                net.feedback.clear();
            }
            w.impact_cues.clear();
            w.sound_cues.clear();
        }
    }
    /// Apply a command separately to each resolved subject.
    ///
    /// - `order` command with selected subject handles and requested intent.
    /// - `projection` issuing seat's filtered view and contact map.
    ///
    /// Returns a receipt reporting surrender or the per-subject outcomes.
    pub(crate) fn execute(&mut self, projection: &Projection, order: &Command) -> Receipt {
        let seat = projection.view().identity.seat;
        let owner = House::ALL[self.room.houses[seat as usize] as usize];
        if order.validate().is_err() {
            return Receipt {
                id: order.id,
                tick: self.tick() + 1,
                accepted: false,
                applied: vec![],
            };
        }
        let surrender = order.intent == Intent::Surrender;
        if surrender {
            self.surrender(seat)
        }
        let (_, positions) = order.canonical();
        let mut applied = vec![false; positions.len()];
        for (&id, position) in order.subjects.iter().zip(positions) {
            applied[position as usize] = self
                .simulation
                .transaction(|w, rng| {
                    match projection.resolve(id) {
                        Some(Actor::Unit(u)) => {
                            w.issue_unit(self.assets, owner, u, &order.intent, projection)?
                        }
                        Some(Actor::Building(b)) => {
                            w.issue_facility(self.assets, owner, b, &order.intent, rng)?
                        }
                        None => return Err(LiveError::InvalidPosition.into()),
                    }
                    Ok(())
                })
                .is_ok();
        }
        if matches!(order.intent, Intent::Repeat(_)) && !applied.contains(&true) {
            if let Some(world) = self.simulation.world_mut() {
                world.feedback(Some(owner), None, crate::network::Cue::Effect(47));
            }
        }
        Receipt {
            id: order.id,
            tick: self.tick() + 1,
            accepted: surrender || applied.contains(&true),
            applied,
        }
    }
}
