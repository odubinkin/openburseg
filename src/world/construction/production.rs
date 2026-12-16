//! Production orders, upkeep and repairs, and delivery of completed products.

mod delivery;

use super::super::{
    geometry::Position,
    live::{LiveError, PendingEffect},
    refinery::CargoStatus,
    scripts::GameRandom,
    Building, BuildingId, UnitId, UnitLocation, World,
};
use super::{BuildingState, DeferredStructure, EconomyTick, PlacementResult, Product, ProductionOrder, Upgrade};
use crate::{
    assets::GameAssets,
    mission::{fraction_8_8, BuildingKind, FieldKind, Heading, HealthRatio, House},
};

/// Obtain the scale for the production.
///
/// - `value` The value supplied for conversion or assignment.
/// - `ratio` The ratio used by this operation.
///
/// Returns the scale.
fn scale(value: u16, ratio: u16) -> u16 {
    HealthRatio::from_raw(ratio).initial_health(value)
}
/// Obtain the ratio for the production.
///
/// - `max` The max used by this operation.
/// - `hp` The hp used by this operation.
///
/// Returns the ratio.
fn ratio(max: u16, hp: u16) -> u16 {
    if max == hp {
        256
    } else {
        HealthRatio::scaled_fraction(max, hp)
    }
}

/// Quantize a production rate before adjusting for factory speed.
///
/// - `cost` The listed cost of the order in credits.
/// - `duration` The duration at full factory speed.
///
/// Returns the charge per economy visit in units of 1/256 credit.
fn production_rate(cost: u16, duration: u16) -> u16 {
    fraction_8_8(duration, cost)
}

impl World {
    /// E580 reserves an allocated constructor record at the origin sentinel.
    /// Relation membership is allocated immediately for general objects,
    /// but no footprint, visibility, or ordinary BUILD pass is published.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `snapshot` The snapshot used by this operation.
    ///
    /// Returns the structure identity.
    fn reserve_structure_identity(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        snapshot: DeferredStructure,
    ) -> BuildingId {
        let id = BuildingId(self.buildings.len());
        let health = assets.catalog.buildings[kind.id()].stats.max_health;
        let mut construction = BuildingState::new(owner, health);
        construction.deferred = true;
        construction.upgrade_level = snapshot.upgrade_level;
        construction.upgrade_available = snapshot.upgrade_available;
        construction.choice = snapshot.choice;
        self.buildings.push(Building {
            id,
            admission: None,
            owner,
            kind,
            origin: crate::mission::Cell { x: 0, y: 0 },
            footprint: Vec::new(),
            health,
            access: Default::default(),
            cargo_status: CargoStatus::Unavailable,
            destroying: false,
            construction,
        });
        if !kind.is_terrain() {
            self.building_relation_order.push(id);
        }
        id
    }

    /// Retire the reserved child without demolition, rubble, or a BUILD pass.
    ///
    /// - `order` The order to assign or inspect.
    pub(in crate::world) fn retire_structure_order(&mut self, order: ProductionOrder) {
        let Some(snapshot) = order.structure else { return };
        if matches!(order.product, Product::Structure(kind) if kind.is_terrain()) {
            if let Some(rank) = snapshot.admission {
                self.release_terrain_admission(rank);
            }
            return;
        }
        let Some(id) = snapshot.identity else { return };
        let Some(b) = self.allocated_building(id).filter(|b| b.construction.deferred) else { return };
        let (owner, kind) = (b.owner, b.kind);
        // 0103A6 releases the BUILD record without the capture/lethal
        // reference scan. Stored opponents keep the word through vacancy.
        self.building_relation_order.retain(|&q| q != id);
        self.scripts.buildings.remove(&id);
        let b = &mut self.buildings[id.0];
        b.construction.released = true;
        if let Some(rank) = snapshot.admission {
            self.retire_structure_admission(rank, id, owner, kind);
        }
    }

    /// F59E recurses into the detached yard child, clearing its order
    /// while retaining its allocated status and detached flag. The child
    /// is therefore still queryable but excluded from ordinary BUILD.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `order` The order to assign or inspect.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn mark_deferred_structure_destroying(
        &mut self,
        assets: &GameAssets,
        order: ProductionOrder,
    ) -> Result<(), LiveError> {
        let Some(snapshot) = order.structure else { return Ok(()) };
        let terrain = matches!(order.product, Product::Structure(kind) if kind.is_terrain());
        let (owner, kind) = if let Some(id) = self.structure_order_resident(order) {
            let b = self.allocated_building(id).ok_or(LiveError::InvalidPosition)?;
            if !b.construction.deferred {
                return Err(LiveError::InvalidPosition); // coverage-exclude: An order can resolve only its deferred child. Placement consumes the order, and terrain placement retires its shared admission in the same operation.
            }
            let metadata = (b.owner, b.kind);
            // F59E is a recursive teardown, not the F8D6 HP gate.
            // It restarts an already dying child if the yard still owns it.
            self.schedule_building_destruction(assets, id)?;
            metadata
        } else if terrain {
            let rank = snapshot.admission.ok_or(LiveError::InvalidPosition)?;
            let metadata = self.structure_admission_metadata(rank).ok_or(LiveError::InvalidPosition)?;
            // A previous cancellation can leave this yard pointing at the
            // retained record. Restart its script without making it a
            // live structure or registering a footprint.
            self.schedule_retained_terrain_destruction(assets, metadata.1)?;
            metadata
        } else {
            return Ok(()); // coverage-exclude: Every stored nonterrain structure order carries the identity assigned by request_production.
        };
        // The source child death path does not perform a second HP hit,
        // score update, or owner voice. It does dispatch the death effect
        // and apply the child's storage loss and AI construction refund.
        self.apply_building_death_balance(assets, owner, kind);
        Ok(())
    }

    /// Check the debit building condition for the mission world.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `cost` The amount to debit or test for affordability.
    ///
    /// Returns whether the debit building test or action succeeded.
    fn debit_building(&mut self, owner: House, cost: u16) -> bool {
        let balance = &mut self.houses[owner.id()].credits;
        if *balance < i32::from(cost) {
            false
        } else {
            *balance -= i32::from(cost);
            true
        }
    }
    /// Obtain the structure order resident for the mission world.
    ///
    /// - `order` The order to assign or inspect.
    ///
    /// Returns the structure order resident if it is available.
    fn structure_order_resident(&self, order: ProductionOrder) -> Option<BuildingId> {
        let snapshot = order.structure?;
        if matches!(order.product, Product::Structure(kind) if kind.is_terrain()) {
            self.structure_at_admission(snapshot.admission?)
        } else {
            snapshot.identity
        }
    }

    /// A general order owns its reserved structure. A terrain order
    /// addresses whatever currently occupies its shared admission.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the structure child if it is available.
    pub fn structure_child(&self, id: BuildingId) -> Option<BuildingId> {
        let order = self.allocated_building(id)?.construction.production?;
        let child = self.structure_order_resident(order)?;
        self.allocated_building(child)
            .filter(|b| b.construction.deferred)
            .map(|b| b.id)
    }

    /// Cancel the production.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the resulting 16-bit word, or a live-world error if the action cannot be resolved.
    pub fn cancel_production(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> Result<u16, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        let mut refund = 0u16;
        if let Some(order) = b.construction.production.filter(|order| {
            !matches!(order.product, Product::Structure(_)) || order.structure.is_some()
        }) {
            // The carrier reserves the facility independently of the paid
            // child. Its later pickup visit handles an empty or busy facility.
            if let Some(u) = order.unit {
                self.release_unit_slot(assets, u)?;
            }
            self.retire_structure_order(order);
            refund = order.paid;
            self.buildings[id.0].construction.retained_production_fraction = order.fraction;
            self.buildings[id.0].construction.production = None;
            self.buildings[id.0].construction.credit_blocked = false;
            self.buildings[id.0].access.occupant = None;
            // BUILD reads the last cargo status until a later status
            // update, even though the paid child has been removed.
            self.buildings[id.0].cargo_status = b.cargo_status;
        }
        if let Some(up) = b.construction.upgrade {
            refund = refund.wrapping_add(up.paid);
            self.buildings[id.0].construction.upgrade = None;
            self.buildings[id.0].construction.upgrade_available = false;
            if b.kind.id() == 8 {
                self.buildings[id.0].construction.choice = 1;
            }
        }
        self.houses[b.owner.id()].credits = self.houses[b.owner.id()]
            .credits
            .wrapping_add(i32::from(refund));
        Ok(refund)
    }
    /// FA84 ordinary producer request. The source availability query is a
    /// separate gate at the interactive/AI caller, not an extra FA84 gate.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `product` The unit, structure, or terrain product under production.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn request_production(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        product: Product,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let mut w = self.clone();
        let mut random = *rng;
        let b = w.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.destroying || assets.catalog.buildings[b.kind.id()].stats.flags & 2 == 0 {
            return Ok(false);
        }
        if b.kind.id() == 11 {
            return Err(LiveError::Pending(PendingEffect::Construction));
        }
        if (b.kind.id() == 8) != matches!(product, Product::Structure(_)) {
            return Err(LiveError::InvalidPosition);
        }
        if let Some(old) = b.construction.production {
            // FA84 protects a completed selected-house vehicle/air order
            // immediately, and an infantry order after its ready status
            // is announced. Yard and autonomous AI orders remain replaceable.
            let protected_ready = old.remaining == 0
                && b.owner == w.mission.house
                && b.kind.id() != 8
                && !old.pickup_dispatched
                && (old.completion_observed || !matches!(b.kind.id(), 7 | 10));
            let detached = matches!(old.product, Product::Structure(_)) && old.structure.is_none();
            if (!detached && b.construction.choice == product.kind() as u16) || protected_ready {
                return Ok(false);
            }
        }
        if b.construction.production.is_some() || b.construction.upgrade.is_some() {
            w.cancel_production(assets, id)?;
        }
        if w.buildings[id.0].access.occupant.is_some() {
            return Ok(false);
        }
        w.buildings[id.0].construction.credit_blocked = false;
        let (duration, unit, structure) = match product {
            Product::Structure(k) => {
                if !w.building_capacity(k) {
                    *self = w;
                    return Ok(false);
                }
                let mut snapshot = w.deferred_structure(assets, b.owner, k);
                let child = w.reserve_structure_identity(assets, b.owner, k, snapshot);
                snapshot.identity = Some(child);
                snapshot.admission = Some(
                    w.reserve_structure_admission(child, b.owner, k)
                        .ok_or(LiveError::InvalidPosition)?,
                );
                (
                    assets.catalog.buildings[k.id()].stats.build_duration,
                    None,
                    Some(snapshot),
                )
            }
            Product::Field(k) => {
                // Ordinary FA84 production obeys the owner quota, even
                // while its children are reserved inside a factory. Forced
                // reinforcements and Starport batches use separate callers.
                if !w.ordinary_allocation_allowed(assets, b.owner, k) {
                    *self = w;
                    *rng = random;
                    return Ok(false);
                }
                let Some(u) = w.create_transport_actor(
                    assets,
                    b.owner,
                    k,
                    UnitLocation::InBuilding(id),
                    Heading::from_byte(0),
                    &mut random,
                )?
                else {
                    *self = w;
                    *rng = random;
                    return Ok(false);
                };
                (assets.catalog.fields[k.id()].stats.build_duration, Some(u), None)
            }
        };
        let dependency_managed = b.owner == w.mission.house;
        let b = &mut w.buildings[id.0];
        b.construction.production = Some(ProductionOrder {
            product,
            unit,
            structure,
            dependency_managed,
            remaining: duration.wrapping_shl(8),
            completion_observed: false,
            pickup_dispatched: false,
            fraction: std::mem::take(&mut b.construction.retained_production_fraction),
            paid: 0,
            paused: false,
        });
        b.construction.choice = product.kind() as u16;
        b.construction.credit_blocked = false;
        b.access.occupant = unit;
        w.set_building_cargo_status(id, CargoStatus::Reserved);
        *self = w;
        *rng = random;
        Ok(true)
    }
    /// Set the production paused.
    ///
    /// - `id` The identity of the structure involved in the operation.
    /// - `paused` Whether paused applies to this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn set_production_paused(&mut self, id: BuildingId, paused: bool) -> Result<(), LiveError> {
        let p = self
            .buildings
            .get_mut(id.0)
            .and_then(|b| b.construction.production.as_mut())
            .ok_or(LiveError::InvalidPosition)?;
        p.paused = paused;
        Ok(())
    }
    /// Set the building repair.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `on` Whether on applies to this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn set_building_repair(&mut self, assets: &GameAssets, id: BuildingId, on: bool) -> Result<(), LiveError> {
        let b = self
            .buildings
            .get_mut(id.0)
            .filter(|b| !b.destroying && b.placed())
            .ok_or(LiveError::InvalidPosition)?;
        b.construction.repairing = on;
        let selected_owner = b.owner == self.mission.house;
        let shape = assets.catalog.buildings[b.kind.id()].footprint_id;
        if on && selected_owner {
            self.show_building_indicator(assets, id, super::status::Marker::Repair(shape));
        } else if !on {
            self.clear_building_indicator_mode(id, super::status::IndicatorMode::Repair);
        }
        Ok(())
    }
    /// Start the upgrade.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn start_upgrade(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> Result<bool, LiveError> {
        let choice = self.building(id).ok_or(LiveError::InvalidPosition)?.construction.choice;
        self.start_upgrade_for_product(assets, id, choice)
    }

    /// The interactive catalog passes the actual upgrade product, which
    /// may differ from the previously highlighted production choice.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `completion_choice` The completion choice used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(crate) fn start_upgrade_for_product(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        completion_choice: u16,
    ) -> Result<bool, LiveError> {
        if !self.can_upgrade_building(assets, id) {
            return Ok(false);
        }
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.construction.upgrade.is_some()
            || b.access.occupant.is_some()
            || b.construction.production.is_some()
        {
            return Ok(false);
        }
        self.buildings[id.0].construction.upgrade = Some(Upgrade {
            remaining: 100,
            paid: 0,
            prior_choice: completion_choice,
        });
        Ok(true)
    }
    /// Obtain the building economy tick for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the resulting `EconomyTick`, or a live-world error if the action cannot be resolved.
    pub fn building_economy_tick(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<EconomyTick, LiveError> {
        let mut w = self.clone();
        let mut random = *rng;
        let tick = w.economy_inner(assets, id, &mut random)?;
        *self = w;
        *rng = random;
        Ok(tick)
    }
    /// Run a building economy visit within the caller's world transaction.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the resulting `EconomyTick`, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn economy_inner(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<EconomyTick, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        let k = b.kind.id();
        let def = &assets.catalog.buildings[k];
        let owner = b.owner;
        if let Some(mut upgrade) = b.construction.upgrade {
            let cost = def.stats.cost / 20;
            if !self.debit_building(owner, cost) {
                return Ok(EconomyTick::Blocked);
            }
            upgrade.paid = upgrade.paid.wrapping_add(cost);
            upgrade.remaining = upgrade.remaining.saturating_sub(10);
            if upgrade.remaining > 0 {
                self.buildings[id.0].construction.upgrade = Some(upgrade);
                return Ok(EconomyTick::Upgrade {
                    cost,
                    complete: false,
                });
            }
            let b = &mut self.buildings[id.0];
            b.construction.upgrade = None;
            b.construction.choice = upgrade.prior_choice;
            b.construction.upgrade_level += 1;
            if b.construction.upgrade_level == 2 && (k == 3 || k == 10 && owner == House::Ordos) {
                let next = if k == 3 { 4 } else { 7 };
                b.kind = BuildingKind::from_id(next).unwrap();
                b.construction.upgrade_level = 0;
                b.health = assets.catalog.buildings[next as usize].stats.max_health;
                b.construction.health_limit = b.health;
                let counts = &mut self.building_count_adjustments[owner.id()];
                counts[k] = counts[k].wrapping_add(1);
                counts[next as usize] = counts[next as usize].wrapping_sub(1);
                self.houses[owner.id()].technology |= 1 << next;
            }
            if owner == House::Ordos && b.kind.id() == 4 && b.construction.upgrade_level == 2 {
                b.construction.upgrade_level = 3
            }
            // Upgrade completion checks owned structure counts, not
            // the potentially shared or stale technology mask.
            let counts = self.building_counts(owner);
            let b = &mut self.buildings[id.0];
            if b.kind.id() == 8
                && b.construction.choice == 16
                && (counts[9] == 0 || counts[18] == 0)
            {
                b.construction.choice = 1;
            }
            if b.kind.id() == 4 && counts[18] == 0 {
                b.construction.choice = match owner {
                    House::Atreides => 13,
                    House::Ordos => 14,
                    _ => 15,
                };
            }
            self.buildings[id.0].construction.upgrade_available =
                self.can_upgrade_building(assets, id);
            return Ok(EconomyTick::Upgrade {
                cost,
                complete: true,
            });
        }
        // A funded production visit clears the retained block, even
        // when capture or damage already removed the order. The snapshot
        // still determines whether an active order can advance this visit.
        if !b.construction.repairing && self.houses[owner.id()].credits != 0 {
            self.buildings[id.0].construction.credit_blocked = false;
        }
        if b.destroying {
            return Ok(EconomyTick::Idle);
        }
        if b.construction.repairing {
            let max = def.stats.max_health;
            let cost = if k == 2 {
                0
            } else {
                scale(def.stats.cost, HealthRatio::scaled_fraction(max, 8))
            };
            if !self.debit_building(owner, cost) {
                self.buildings[id.0].construction.repairing = false;
                self.clear_building_indicator_mode(id, super::status::IndicatorMode::Repair);
                return Ok(EconomyTick::Blocked);
            }
            let n = if owner == self.mission.house {
                14
            } else if self.mission.stage.saturating_sub(1) < 3 {
                6
            } else {
                8
            };
            let b = &mut self.buildings[id.0];
            let hp = b.health.saturating_add(n);
            b.health = hp.min(max);
            if hp > max {
                b.construction.repairing = false;
                b.construction.credit_blocked = false;
                self.clear_building_indicator_mode(id, super::status::IndicatorMode::Repair);
            }
            return Ok(EconomyTick::Repair { cost });
        }
        if let Some(mut p) = b.construction.production {
            if b.construction.credit_blocked {
                return Ok(EconomyTick::Idle);
            }
            if p.paused || p.remaining == 0 || b.cargo_status != CargoStatus::Reserved {
                return Ok(EconomyTick::Idle);
            }
            let child = match p.product {
                Product::Structure(k) => &assets.catalog.buildings[k.id()].stats,
                Product::Field(k) => &assets.catalog.fields[k.id()].stats,
            };
            let selected = owner == self.mission.house;
            let mut speed = ratio(def.stats.max_health, b.health);
            if !selected {
                speed = speed.min(u16::from(self.mission.stage.saturating_sub(1)) * 20 + 95)
            }
            let mut cost = production_rate(child.cost, child.build_duration);
            if speed != 256 {
                cost = scale(cost, speed)
            }
            if k == 13 {
                cost = (cost >> 2).max(1)
            }
            let charge = cost.wrapping_add(u16::from(p.fraction));
            cost = charge >> 8;
            let credits = self.houses[owner.id()].credits.max(0) as u32;
            if credits != 0 && u32::from(cost) >= credits {
                cost = credits as u16
            }
            if !self.debit_building(owner, cost) {
                if selected {
                    self.buildings[id.0].construction.credit_blocked = true;
                }
                return Ok(EconomyTick::Blocked);
            }
            p.fraction = (charge & 255) as u8;
            p.paid = p.paid.wrapping_add(cost);
            p.remaining = p.remaining.saturating_sub(speed);
            let complete = p.remaining == 0;
            if complete {
                p.fraction = 0;
                self.set_building_cargo_status(id, CargoStatus::Ready);
                if selected && !matches!(k, 7 | 10) {
                    self.sound_cues.push(crate::audio::dispatch::Cue::Voice(0));
                }
            }
            self.buildings[id.0].construction.production = Some(p);
            if complete && !selected && k == 8 {
                let Product::Structure(kind) = p.product else {
                    // coverage-exclude-start: Production orders are constructed by request_production, which rejects FIELD products for a construction yard.
                    return Err(LiveError::InvalidPosition);
                    // coverage-exclude-end
                };
                self.set_building_cargo_status(id, CargoStatus::Empty);
                let orders = self.rebuild_orders[owner.id()];
                let mut placed = false;
                for (n, order) in orders.iter().enumerate() {
                    let Some(order) = order else { continue };
                    if order.kind != kind {
                        continue;
                    }
                    match self.place_produced(assets, id, order.cell)? {
                        PlacementResult::Rejected => continue,
                        PlacementResult::Building(child) => self.publish_rebuilt_building(child),
                        PlacementResult::Terrain => {}
                    }
                    self.rebuild_orders[owner.id()][n] = None;
                    placed = true;
                    break;
                }
                if !placed {
                    self.retire_structure_order(p);
                    self.buildings[id.0].construction.production = None;
                    self.houses[owner.id()].credits += i32::from(child.cost);
                }
            }
            return Ok(EconomyTick::Production { cost, complete });
        }
        if k == 13 && b.construction.repair_remaining != 0 {
            let id_unit = b.access.occupant.ok_or(LiveError::MissingUnit)?;
            // The repair head can still address a vacant FIELD admission
            // after another BUILD placed over an alias of the cargo.
            let u = self.field_operand_record(id_unit).ok_or(LiveError::MissingUnit)?;
            let harvester = (u.kind.id() == 16 && u.allocated()).then_some(u.id);
            let cost = scale(assets.catalog.fields[u.kind.id()].stats.cost, 2);
            if b.construction.credit_blocked {
                return Ok(EconomyTick::Idle);
            }
            if !self.debit_building(owner, cost) {
                return Ok(EconomyTick::Blocked);
            }
            let left = b
                .construction
                .repair_remaining
                .saturating_sub(ratio(def.stats.max_health, b.health));
            self.buildings[id.0].construction.repair_remaining = left;
            if left == 0 {
                self.set_building_cargo_status(id, CargoStatus::Ready);
                if let Some(harvester) = harvester {
                    self.unit_mut(harvester)?.attack_target = b.construction.repair_saved_target;
                }
                if owner == self.mission.house {
                    self.sound_cues
                        .push(crate::audio::dispatch::Cue::Voice(owner.id() as i16 + 0x37));
                }
            }
            return Ok(EconomyTick::Production {
                cost,
                complete: left == 0,
            });
        }
        // Explicit AI production entry; the caller supplies the source
        // owner-automation gate rather than inventing a mission scheduler.
        let _ = rng;
        Ok(EconomyTick::Idle)
    }
    /// Check the ground owner has quota condition for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns whether the ground owner has quota test or action succeeded.
    pub(super) fn ground_owner_has_quota(&self, assets: &GameAssets, owner: House) -> bool {
        self.owner_quota_used(assets, owner) < usize::from(self.houses[owner.id()].unit_limit)
    }
    /// Obtain the AI start production for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn ai_start_production(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?;
        if b.owner == self.mission.house
            || b.destroying
            || b.construction.repairing
            || b.construction.upgrade.is_some()
            || self.houses[b.owner.id()].credits == 0
        {
            return Ok(false);
        }
        // The repair branch precedes the empty-order/child gate in the
        // source: a damaged factory may pause its ongoing production.
        if b.health < assets.catalog.buildings[b.kind.id()].stats.max_health / 2 {
            self.set_building_repair(assets, id, true)?;
            return Ok(false);
        }
        if assets.catalog.buildings[b.kind.id()].stats.flags & 2 == 0
            || b.construction.production.is_some()
            || b.construction.repair_remaining != 0
            || b.access.occupant.is_some()
        {
            return Ok(false);
        }
        if b.kind.id() == 11 {
            // All 32 bits participate in the source search. If none
            // takes the random exit, later stock production weights
            // exceed selector one's, so the fallback cannot submit.
            let mut random = *rng;
            if (0..32).find(|_| random.next_byte() & 3 == 0) == Some(1) {
                let mut trial = self.clone();
                trial.submit_market_orders(assets, id, &mut random)?;
                *self = trial;
            }
            *rng = random;
            return Ok(true);
        }
        let yard = b.kind.id() == 8;
        let Some(k) = self.ai_product(assets, id, rng) else {
            return Ok(false);
        };
        let product = if yard {
            Product::Structure(BuildingKind::from_id(k).unwrap())
        } else {
            Product::Field(FieldKind::from_id(k).unwrap())
        };
        self.request_production(assets, id, product, rng)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{Cell, MissionDefinition, Setup, StructureMode, StructureSpawn},
        test_fixtures,
    };

    #[test]
    fn paused_production_preserves_the_reservation_and_does_not_charge_credits() {
        let assets = test_fixtures::assets();
        let owner = House::Atreides;
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let yard = world.buildings().iter().find(|b| b.owner == owner && b.kind.id() == 8).unwrap().id;
        let product = Product::Structure(BuildingKind::from_id(9).unwrap());
        let mut random = GameRandom::new([19, 141, 58]);

        assert_eq!(world.set_production_paused(yard, true), Err(LiveError::InvalidPosition));
        assert_eq!(world.request_production(&assets, yard, product, &mut random), Ok(true));
        let initial = world.building(yard).unwrap().construction.production.unwrap();
        let balance = world.houses[owner.id()].credits;
        world.set_production_paused(yard, true).unwrap();
        for _ in 0..4 {
            assert_eq!(world.building_economy_tick(&assets, yard, &mut random), Ok(EconomyTick::Idle));
        }
        assert_eq!(world.houses[owner.id()].credits, balance);
        let paused = world.building(yard).unwrap().construction.production.unwrap();
        assert_eq!(paused.remaining, initial.remaining);
        assert_eq!(paused.structure, initial.structure);

        world.set_production_paused(yard, false).unwrap();
        assert!(matches!(
            world.building_economy_tick(&assets, yard, &mut random),
            Ok(EconomyTick::Production { complete: false, .. })
        ));
        let active = world.building(yard).unwrap().construction.production.unwrap();
        assert!(active.remaining < paused.remaining);
        assert_eq!(world.cancel_production(&assets, yard), Ok(active.paid));
        assert_eq!(world.houses[owner.id()].credits, balance);
        assert!(world.building(yard).unwrap().construction.production.is_none());
    }

    #[test]
    fn completed_factory_upgrade_converts_the_facility_after_all_payments() {
        let mut assets = test_fixtures::assets();
        let owner = House::Atreides;
        assets.world_rules.buildings[3].upgrade_levels = [1, 2, 0];
        let mut mission = MissionDefinition::from_assets(&assets, owner, 5).unwrap();
        let kind = BuildingKind::from_id(3).unwrap();
        let origin = Cell { x: 32, y: 32 };
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind,
            cell: origin,
            mode: StructureMode::FindOrCreate {
                scenario_id: 3,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
        let mut world = World::initialize(
            mission, &assets.catalog, &assets.battlefield, &assets.world_rules, &assets.programs,
        )
        .unwrap();
        let id = world.map.at(origin).building.unwrap();
        assert_eq!(world.building(id).unwrap().kind, kind);
        assert_eq!(world.building(id).unwrap().construction.upgrade_level, 0);
        let mut random = GameRandom::new([19, 141, 58]);
        let price = assets.catalog.buildings[3].stats.cost / 20;
        world.houses[owner.id()].credits = 0;
        assert_eq!(world.start_upgrade(&assets, id), Ok(true));
        assert_eq!(world.start_upgrade(&assets, id), Ok(false));
        assert_eq!(world.building_economy_tick(&assets, id, &mut random), Ok(EconomyTick::Blocked));
        assert_eq!(world.building(id).unwrap().construction.upgrade.unwrap().remaining, 100);

        let funds = i32::from(20 * price);
        world.houses[owner.id()].credits = funds;
        for tick in 1..=20 {
            if tick == 11 {
                assert_eq!(world.building(id).unwrap().construction.upgrade_level, 1);
                assert_eq!(world.start_upgrade(&assets, id), Ok(true));
            }
            assert_eq!(
                world.building_economy_tick(&assets, id, &mut random),
                Ok(EconomyTick::Upgrade { cost: price, complete: tick % 10 == 0 })
            );
            assert_eq!(world.houses[owner.id()].credits, funds - tick * i32::from(price));
        }
        let factory = world.building(id).unwrap();
        assert_eq!(factory.kind.id(), 4);
        assert_eq!(factory.construction.upgrade_level, 0);
        assert_eq!(factory.health, assets.catalog.buildings[4].stats.max_health);
        assert_eq!(factory.construction.choice, 13);
        assert_eq!(world.houses[owner.id()].technology & (1 << 4), 1 << 4);
        assert_eq!(world.map.at(origin).building, Some(id));
    }

    #[test]
    fn canceling_an_upgrade_refunds_only_the_payments_already_made() {
        let mut assets = test_fixtures::assets();
        let owner = House::Atreides;
        assets.world_rules.buildings[8].upgrade_levels = [1, 2, 0];
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let yard = world.buildings().iter().find(|b| b.owner == owner && b.kind.id() == 8).unwrap().id;
        let mut random = GameRandom::new([19, 141, 58]);
        let balance = world.houses[owner.id()].credits;
        assert_eq!(world.start_upgrade_for_product(&assets, yard, 16), Ok(true));
        for _ in 0..3 {
            assert!(matches!(
                world.building_economy_tick(&assets, yard, &mut random),
                Ok(EconomyTick::Upgrade { complete: false, .. })
            ));
        }
        let paid = world.building(yard).unwrap().construction.upgrade.unwrap().paid;
        assert!(paid > 0);
        assert_eq!(world.houses[owner.id()].credits, balance - i32::from(paid));
        assert_eq!(world.cancel_production(&assets, yard), Ok(paid));
        let yard = world.building(yard).unwrap();
        assert!(yard.construction.upgrade.is_none());
        assert_eq!(yard.construction.choice, 1);
        assert_eq!(world.houses[owner.id()].credits, balance);
    }

    #[test]
    fn ai_yard_publishes_a_rebuilt_structure_or_refunds_when_no_site_remains() {
        use crate::world::construction::RebuildOrder;

        let assets = test_fixtures::assets();
        let selected = House::Atreides;
        let owner = House::Ordos;
        let mut mission = MissionDefinition::from_assets(&assets, selected, 5).unwrap();
        mission.setup.retain(|record| !matches!(record, Setup::Structure(b) if b.owner == owner));
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(8).unwrap(),
            cell: Cell { x: 36, y: 38 },
            mode: StructureMode::FindOrCreate {
                scenario_id: 17,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
        let original = World::initialize(
            mission, &assets.catalog, &assets.battlefield, &assets.world_rules, &assets.programs,
        )
        .unwrap();
        let yard = original
            .buildings()
            .iter()
            .find(|b| b.owner == owner && b.kind.id() == 8)
            .unwrap()
            .id;
        let kind = BuildingKind::from_id(9).unwrap();
        let site = (36..47)
            .flat_map(|y| (36..47).map(move |x| Cell { x, y }))
            .find(|&cell| {
                original.map.at(cell).building.is_none()
                    && original.placement(&assets, owner, kind, cell).valid
            })
            .unwrap();
        for place in [false, true] {
            let mut world = original.clone();
            let before = 1100;
            world.houses[owner.id()].credits = before;
            let mut random = GameRandom::new([19, 141, 58]);
            if place {
                world.rebuild_orders[owner.id()][0] = Some(RebuildOrder { kind, cell: site });
                assert_eq!(world.ai_product(&assets, yard, &mut random), Some(kind.id() as u16));
            }
            assert_eq!(
                world.request_production(&assets, yard, Product::Structure(kind), &mut random),
                Ok(true)
            );
            let reserved = world.building(yard).unwrap().construction.production
                .and_then(|order| order.structure)
                .and_then(|structure| structure.identity)
                .unwrap();
            let mut spent = 0;
            let mut completed = false;
            for _ in 0..90 {
                let tick = world.building_economy_tick(&assets, yard, &mut random).unwrap();
                let EconomyTick::Production { cost, complete } = tick else {
                    panic!("each funded yard visit must make progress"); // coverage-exclude: This diagnostic runs only when the test fails.
                };
                spent += i32::from(cost);
                if complete {
                    completed = true;
                    break;
                }
            }
            assert!(completed);
            assert!(world.building(yard).unwrap().construction.production.is_none());
            assert!(world.rebuild_orders[owner.id()][0].is_none());
            if place {
                assert_eq!(world.map.at(site).building, Some(reserved));
                assert_eq!(world.building(reserved).unwrap().owner, owner);
                assert_eq!(world.houses[owner.id()].credits, before - spent);
            } else {
                assert!(world.building(reserved).is_none());
                assert_eq!(
                    world.houses[owner.id()].credits,
                    before - spent + i32::from(assets.catalog.buildings[kind.id()].stats.cost)
                );
            }
        }
    }
}

#[cfg(test)]
mod lifecycle_tests;

#[cfg(test)]
mod special_producer_tests;
