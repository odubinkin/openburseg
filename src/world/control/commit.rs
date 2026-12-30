//! Apply resolved battlefield orders after caller-specific authorization.
use super::*;

/// A command with its destination already resolved by the caller.
pub(in crate::world) enum ResolvedOrder {
    /// Travel to the supplied cell or admission.
    Move(Target),
    /// Seek the designated spice cell.
    Harvest(Cell),
    /// Assign a combat or special-action target using the supplied script order.
    Target(u16, Target),
}

/// Immediate orders bypass contextual confirmation and clear both targets.
pub(in crate::world) enum DirectOrder {
    /// Resume ordinary guarding.
    Guard,
    /// Halt the actor.
    Stop,
    /// Return a harvester to base.
    Return,
}

impl World {
    /// Finish the pulse while retaining the action latch for the next FIELD pass.
    /// - `id` Selected actor.
    /// Returns whether an armed action was found and finished.
    pub(in crate::world) fn finish_special(&mut self, id: UnitId) -> Result<bool, LiveError> {
        if !self.unit(id).is_some_and(|u| u.combat.effect.armed()) {
            return Ok(false);
        }
        self.unit_mut(id)?.combat.effect.stop_special(false);
        Ok(true)
    }

    /// Confirm the selected palace ability, including the missile's second step.
    /// - `assets` Ability rules.
    /// - `id` Charged palace.
    /// - `target` Confirmed map cell.
    /// - `viewport` Local view used by the campaign.
    /// - `rng` Simulation random stream.
    /// Returns whether the action and any required launch succeeded.
    pub(in crate::world) fn confirm_palace(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        target: Cell,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let owner = self.building(id).ok_or(LiveError::InvalidPosition)?.owner;
        let activated = self.palace_action(assets, id, Some(target), viewport, rng)?;
        if owner == House::Harkonnen {
            let launched = self.palace_launch(assets, target, rng)?.is_some();
            return Ok(activated && launched);
        }
        Ok(activated)
    }

    /// Confirm the placement preview locally before issuing a placement.
    /// - `assets` Terrain rules.
    /// - `kind` Completed structure.
    /// - `cell` Requested origin.
    /// Returns whether the local surface admits the structure.
    pub(super) fn confirm_site(
        &mut self,
        assets: &GameAssets,
        kind: BuildingKind,
        cell: Cell,
    ) -> bool {
        let valid = self.check_control_placement(assets, kind, cell);
        if !valid {
            self.reject_input();
        }
        valid
    }

    /// Apply a direct order without targeting or feedback.
    /// - `assets` Script definitions.
    /// - `id` Authorized actor.
    /// - `action` Requested direct order.
    /// Returns the dispatch result or an invalid return order.
    pub(in crate::world) fn direct_order(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        action: DirectOrder,
    ) -> Result<(), LiveError> {
        let actor = self.unit_mut(id)?;
        let order = match action {
            DirectOrder::Guard => 3,
            DirectOrder::Stop => 7,
            DirectOrder::Return if actor.kind.id() == 16 => 6,
            DirectOrder::Return => return Err(LiveError::InvalidPosition),
        };
        actor.movement_target = None;
        actor.attack_target = None;
        actor.motion.route.clear();
        self.request_combat_order(assets, id, order)
    }

    /// Apply the campaign confirmation gate and install the new route or target.
    /// - `assets` Terrain and actor definitions.
    /// - `id` Authorized unit receiving the order.
    /// - `action` Resolved script command and target.
    /// Returns success, including suppressed confirmation, or a live actor error.
    pub(in crate::world) fn commit_order(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        action: ResolvedOrder,
    ) -> Result<(), LiveError> {
        let unit = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let kind = unit.kind;
        // The carrier and facility operands can outlive physical placement.
        let facility = match unit.transport.link {
            Some(Target::Unit(q)) => self.field_operand_record(q).and_then(|v| v.attack_target),
            _ => None,
        }
        .and_then(|target| match target {
            Target::Building(b) => self.building_operand_geometry(b).map(|(kind, _)| kind),
            _ => None,
        });
        let command = match action {
            ResolvedOrder::Move(_) => 1,
            ResolvedOrder::Harvest(cell) => {
                // These latches precede confirmation even if a carrier suppresses it.
                let waiting = self.map.selected_spice_neighbor(assets, cell) != cell;
                let actor = self.unit_mut(id)?;
                actor.spice.search_failed = false;
                actor.spice.waiting |= waiting;
                5
            }
            ResolvedOrder::Target(order, _) => order,
        };
        if linked_confirmation_blocks(kind, facility) {
            return Ok(());
        }
        let actor = self.unit_mut(id)?;
        if kind.id() != 16 {
            actor.attack_target = None;
        }
        actor.movement_target = None;
        actor.motion.route.clear();
        self.request_combat_order(assets, id, command)?;
        match action {
            ResolvedOrder::Move(target) => {
                self.request_unit_destination(assets, id, Some(target))?
            }
            ResolvedOrder::Harvest(cell) => {
                self.units[id.0].movement_target = Some(Target::Cell(cell))
            }
            ResolvedOrder::Target(_, target) => {
                self.assign_combat_target(assets, id, Some(target))?
            }
        }
        Ok(())
    }
}

impl Building {
    /// Check the damage condition shared by both repair cards and seat orders.
    /// - `assets` Structure definitions with the undamaged health values.
    /// Returns whether the structure has lost health.
    pub(in crate::world) fn needs_repair(&self, assets: &GameAssets) -> bool {
        self.health < assets.catalog.buildings[self.kind.id()].stats.max_health
    }
}

impl Building {
    /// Determine whether secondary input can request the retained product.
    /// - `assets` Producer flags.
    /// Returns true for idle producers.
    pub(in crate::world) fn can_repeat(&self, assets: &GameAssets) -> bool {
        let b = self;
        assets.catalog.buildings[b.kind.id()].stats.flags & 2 != 0
            && !b.construction.repairing
            && b.construction.production.is_none()
            && b.construction.upgrade.is_none()
    }
}
impl Control {
    /// Execute an idle producer's retained choice without opening a menu.
    /// - `world` Live producer and available capacity.
    /// - `assets` Product definitions.
    /// - `id` Selected producer.
    /// - `rng` Simulation random stream.
    /// Returns the input outcome or production error.
    pub(in crate::world) fn repeat(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        rng: &mut GameRandom,
        id: BuildingId,
    ) -> Result<InputResult, LiveError> {
        let b = world.building(id).ok_or(LiveError::InvalidPosition)?;

        // The original quick-production command consults the
        // same capacity indicator displayed in the selected HUD.
        // Concrete and wall orders are exempt at a full map pool.
        if self.quick_production_blocked(assets, world, id) {
            world.reject_input();
            return Ok(InputResult::Rejected);
        }
        // B uses the retained choice directly. The menu's
        // current availability is not a second gate.
        let started = if b.kind.id() == 11 {
            // The Starport retains the catalog initializer,
            // which returns zero instead of placing a batch.
            false
        } else {
            let Some(p) = product(world, id, b.construction.choice) else {
                return Ok(InputResult::Rejected);
            };
            world.request_production(assets, id, p, rng)?
        };
        if !started {
            // Show the indicator until the input tail refreshes it.
            self.set_production_gate(true);
        }
        world.production_feedback(started);
        Ok(if started {
            InputResult::Changed
        } else {
            InputResult::Rejected
        })
    }
}
