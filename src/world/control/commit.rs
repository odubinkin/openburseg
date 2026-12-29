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

impl World {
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
