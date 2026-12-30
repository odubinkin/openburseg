//! Logical carrier links and cargo lifecycle. Payload identities stay allocated
//! and retain health, owner and cargo while detached from the battlefield.
mod cargo;

pub(super) mod spawn;
use super::{
    allocation::FieldPresence,
    geometry::Position,
    live::{LiveError, PendingEffect},
    map::FieldMarker,
    motion::MotionState,
    refinery::CargoStatus,
    scripts::{GameRandom, ScriptState},
    traversal::Target,
    BuildingId, Unit, UnitId, UnitLocation, World,
};
use crate::{
    assets::GameAssets,
    emc::{Module, Vm},
    mission::{Cell, FieldKind, Heading, House},
};
pub use spawn::ReinforcementReport;

/// The transport state maintained across observations.
#[derive(Debug, Clone, Default, PartialEq, Eq, save_derive::Save)]
pub struct TransportState {
    /// Reciprocal reservation, independent of the movement and attack targets.
    pub link: Option<Target>,
    /// Head-first cargo list. Reinforcement arrivals prepend to this list.
    pub cargo: Vec<UnitId>,
    /// Successor of an allocated payload whose former chain owner was released.
    /// This preserves the detached chain without keeping the carrier alive.
    pub orphan_successor: Option<UnitId>,
    /// Retained logical coordinate while detached: facility interior,
    /// accepted cargo destination, or last deployment attempt. None is
    /// the off-map sentinel. It never registers physical occupancy.
    pub drop_candidate: Option<Position>,
    /// Source delivery-count bit, consumed by the successful deployment.
    pub ordered: bool,
    /// Frigate waits at the port until the global outstanding count is zero.
    pub frigate_waiting: bool,
}

impl World {
    /// Check the field exists condition for the mission world.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the field exists test or action succeeded.
    pub fn field_exists(&self, owner: Option<House>, kind: Option<FieldKind>) -> bool {
        self.matching_fields(FieldPresence::Allocated, owner, kind)
            .next()
            .is_some()
    }
    /// Count the deployed.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the deployed.
    pub fn count_deployed(&self, owner: House, kind: u16) -> usize {
        let kind = if kind == u16::MAX {
            None
        } else if let Ok(kind) = FieldKind::from_id(kind) {
            Some(kind)
        } else {
            return 0;
        };
        self.matching_fields(FieldPresence::Deployed, Some(owner), kind)
            .count()
    }
    /// Obtain the linked target for the mission world.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the linked target if it is available.
    pub fn linked_target(&self, id: UnitId) -> Option<Target> {
        self.unit(id)?.transport.link
    }
    /// Obtain the cargo head for the mission world.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the cargo head if it is available.
    pub fn cargo_head(&self, id: UnitId) -> Option<UnitId> {
        self.unit(id)?
            .transport
            .cargo
            .first()
            .copied()
            .filter(|&q| self.unit(q).is_some())
    }

    /// Typed field chain link: a carrier/facility owns a head, while a
    /// detached member can have a following member in the same chain.
    /// These are distinct from reciprocal transport reservations.
    ///
    /// - `object` The object used by this operation.
    ///
    /// Returns the field chain link if it is available.
    pub fn field_chain_link(&self, object: Target) -> Option<UnitId> {
        self.field_chain_operand(object)
            .filter(|&q| self.unit(q).is_some())
    }

    /// Obtain the field chain record for the mission world.
    ///
    /// - `object` The object used by this operation.
    ///
    /// Returns the field chain record if it is available.
    pub(super) fn field_chain_record(&self, object: Target) -> Option<&Unit> {
        self.field_operand_record(self.field_chain_operand(object)?)
    }

    /// Obtain the field chain operand for the mission world.
    ///
    /// - `object` The object used by this operation.
    ///
    /// Returns the field chain operand if it is available.
    fn field_chain_operand(&self, object: Target) -> Option<UnitId> {
        let next = |chain: &[UnitId], id: UnitId| {
            let index = chain.iter().position(|&q| q == id)?;
            chain.get(index + 1).copied()
        };
        match object {
            Target::Building(id) => self.allocated_building(id)?.access.occupant,
            Target::Unit(id) => {
                let u = self.unit(id)?;
                if let Some(&head) = u.transport.cargo.first() {
                    return Some(head);
                }
                match u.location {
                    UnitLocation::InCarrier(carrier) => {
                        next(&self.unit(carrier)?.transport.cargo, id)
                    }
                    UnitLocation::InBuilding(building) => {
                        let b = self.allocated_building(building)?;
                        if b.access.occupant == Some(id) {
                            b.construction.cargo_tail.first().copied()
                        } else {
                            next(&b.construction.cargo_tail, id)
                        }
                    }
                    UnitLocation::Reserve => self
                        .starport
                        .pending
                        .iter()
                        .find_map(|chain| next(chain, id))
                        .or(u.transport.orphan_successor),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Retain the logical successor order after a carrier or port loses its chain.
    ///
    /// - `chain` The chain used by this operation.
    pub(super) fn detach_cargo_chain(&mut self, chain: &[UnitId]) {
        for (i, &id) in chain.iter().enumerate() {
            if let Ok(u) = self.unit_mut(id) {
                u.location = UnitLocation::Reserve;
                u.transport.orphan_successor = chain.get(i + 1).copied();
            }
        }
    }

    /// Obtain the facility link for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the facility link if it is available.
    pub fn facility_link(&self, id: BuildingId) -> Option<UnitId> {
        self.allocated_building(id)?.access.reserved_for
    }
    /// A reservation is an independent object relation, not a movement
    /// target. Even asymmetric links can occur while a source callback
    /// publishes one endpoint before completing the pair.
    ///
    /// - `object` The object used by this operation.
    ///
    /// Returns the object link if it is available.
    fn object_link(&self, object: Target) -> Option<Target> {
        match object {
            Target::Unit(id) => self.linked_target(id),
            Target::Building(id) => self.facility_link(id).map(Target::Unit),
            _ => None, // coverage-exclude: Object-link callers supply FIELD or BUILD identities, and the link constructor rejects inline operands before reading either endpoint.
        }
    }

    /// Resolve the link operand.
    ///
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the link operand.
    fn resolve_link_operand(&self, target: Target) -> Target {
        match target {
            Target::Unit(id) => self
                .field_operand_record(id)
                .map_or(target, |u| Target::Unit(u.id)),
            Target::Building(id) => self
                .building_operand_record(id)
                .map_or(target, |b| Target::Building(b.id)),
            _ => target,
        }
    }

    /// 023D70 stores a single endpoint, even when the supplied target
    /// encodes as zero. The status effect of a store is distinct from
    /// the 023E9E clear operation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `object` The object used by this operation.
    /// - `link` The link, if supplied.
    fn set_object_link(&mut self, assets: &GameAssets, object: Target, link: Option<Target>) {
        self.write_object_link(assets, object, link, CargoStatus::Reserved);
    }
    /// Clear the object link.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `object` The object used by this operation.
    fn clear_object_link(&mut self, assets: &GameAssets, object: Target) {
        self.write_object_link(assets, object, None, CargoStatus::Empty);
    }
    /// Write the object link.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `object` The object used by this operation.
    /// - `link` The link, if supplied.
    /// - `status` Status returned by the operation being checked.
    fn write_object_link(
        &mut self,
        assets: &GameAssets,
        object: Target,
        link: Option<Target>,
        status: CargoStatus,
    ) {
        match object {
            Target::Unit(id) => {
                if let Some(u) = self.units.get_mut(id.0).filter(|u| u.allocated()) {
                    u.transport.link = link;
                }
            }
            Target::Building(id) => {
                let Some(b) = self
                    .buildings
                    .get_mut(id.0)
                    .filter(|b| !b.construction.released)
                else {
                    return;
                };
                b.access.reserved_for = match link {
                    Some(Target::Unit(id)) => Some(id),
                    _ => None,
                };
                if b.access.occupant.is_none()
                    && assets.catalog.buildings[b.kind.id()].stats.flags & 16 != 0
                {
                    self.set_building_cargo_status(id, status);
                }
            }
            _ => {}
        }
    }

    /// 023E04: resolve the old endpoint first, then clear both endpoints.
    /// The old reverse link need not point back. Do not follow it to a
    /// third object and do not clear a movement destination or route.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `object` The object used by this operation.
    pub(super) fn unlink_object(&mut self, assets: &GameAssets, object: Target) {
        let previous = self
            .object_link(object)
            .map(|target| self.resolve_link_operand(target));
        self.clear_object_link(assets, object);
        if let Some(other) = previous {
            self.clear_object_link(assets, other);
        }
    }

    /// Unlink the transport.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    pub(super) fn unlink_transport(&mut self, assets: &GameAssets, id: UnitId) {
        self.unlink_object(assets, Target::Unit(id));
    }

    /// 023CCC: compare the two link values, not whether they are a
    /// reciprocal pair. Equal nonempty values leave the links unchanged;
    /// differing values clear the first and then the second endpoint.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `first` The first item in the operation.
    /// - `second` The second used by this operation.
    fn link_objects(&mut self, assets: &GameAssets, first: Target, second: Target) {
        if !matches!(first, Target::Unit(_) | Target::Building(_))
            || !matches!(second, Target::Unit(_) | Target::Building(_))
            || !self.script_target_exists(first)
            || !self.script_target_exists(second)
        {
            return;
        }
        if self.object_link(first) != self.object_link(second) {
            self.unlink_object(assets, first);
            self.unlink_object(assets, second);
        }
        if self.object_link(first).is_none() {
            self.set_object_link(assets, first, Some(second));
            self.set_object_link(assets, second, Some(first));
        }
    }

    /// Link the facility.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn link_facility(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        id: BuildingId,
    ) -> Result<(), LiveError> {
        self.unit(actor).ok_or(LiveError::MissingUnit)?;
        self.allocated_building(id)
            .ok_or(LiveError::InvalidPosition)?;
        self.link_objects(assets, Target::Unit(actor), Target::Building(id));
        Ok(())
    }

    /// `UNIT[55]` clears the linked field's movement target on validation
    /// failure, independently of the generic two-endpoint unlink.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn validate_transport_link(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<bool, LiveError> {
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let target = actor
            .transport
            .link
            .map(|target| self.resolve_link_operand(target));
        let owner = actor.owner;
        let own = self
            .script_target_exists(Target::Unit(id))
            .then_some(Target::Unit(id));
        // The source compares the reverse word and owner even when the
        // endpoint's allocation flags have been cleared.
        let good = match target {
            Some(Target::Unit(other)) => self.issued_unit(other).is_some_and(|u| {
                u.owner == owner
                    && u.transport
                        .link
                        .map(|target| self.resolve_link_operand(target))
                        == own
            }),
            Some(Target::Building(b)) => self.buildings.get(b.0).is_some_and(|b| {
                b.owner == owner && b.access.reserved_for.map(Target::Unit) == own
            }),
            _ => false,
        };
        if !good {
            if let Some(Target::Unit(other)) = target {
                if let Ok(u) = self.unit_mut(other) {
                    u.movement_target = None;
                }
            }
            self.unlink_transport(assets, id);
        }
        Ok(good)
    }
    /// Obtain the available facility for the mission world.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `require_empty` Whether require empty applies to this operation.
    ///
    /// Returns the available facility if it is available.
    pub fn available_facility(
        &self,
        owner: House,
        kind: u16,
        require_empty: bool,
    ) -> Option<BuildingId> {
        self.active_buildings()
            .find(|b| {
                b.owner == owner
                    && (kind == u16::MAX || b.kind.id() == usize::from(kind))
                    && b.cargo_status == CargoStatus::Empty
                    && (!require_empty
                        || (b.access.occupant.is_none() && b.access.reserved_for.is_none()))
            })
            .map(|b| b.id)
    }
    /// Reserve the cargo facility.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the cargo facility if available, or an error if the operation fails.
    pub fn reserve_cargo_facility(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        kind: u16,
    ) -> Result<Option<BuildingId>, LiveError> {
        let u = self.unit(actor).ok_or(LiveError::MissingUnit)?;
        let idle = |b: &super::Building| {
            b.cargo_status == CargoStatus::Empty && b.access.reserved_for.is_none()
        };
        let home = self
            .cargo_head(actor)
            .and_then(|q| self.unit(q))
            .and_then(|q| match q.home {
                Some(Target::Building(id)) => Some(id),
                _ => None,
            });
        let preferred = home
            .and_then(|b| self.remembered_facility(b))
            .filter(|b| idle(b))
            .map(|b| b.id);
        let best = preferred.or_else(|| {
            self.active_buildings()
                .find(|b| {
                    idle(b)
                        && b.owner == u.owner
                        && (kind == u16::MAX || b.kind.id() == usize::from(kind))
                })
                .map(|b| b.id)
        });
        if let Some(b) = best {
            self.link_objects(assets, Target::Unit(actor), Target::Building(b));
            // The preferred-home branch reads the actual reservation
            // after link validation; the fallback stores the candidate.
            let destination = if preferred.is_some() {
                self.linked_target(actor)
            } else {
                Some(Target::Building(b))
            };
            self.unit_mut(actor)?.movement_target = destination;
        }
        Ok(best)
    }
    /// Request the pickup.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the pickup if available, or an error if the operation fails.
    pub fn request_pickup(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        kind: u16,
    ) -> Result<Option<Target>, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if let Some(target) = u.transport.link {
            return Ok(Some(target));
        }
        if u.controlled() || assets.catalog.fields[u.kind.id()].stats.flags & 0x100 == 0 {
            return Ok(None);
        }
        let owner = u.owner;
        let carrier = self.idle_carrier(owner, kind, |_| true);
        match carrier {
            Some(c) => Ok(self.assign_carrier_pickup(assets, id, c)?.map(Target::Unit)),
            None => Ok(None),
        }
    }

    /// 04875A writes the selected record before 045912 encodes it.
    /// A dying selected-house carrier can be chosen but encode as zero;
    /// preserve its one-way request without creating a reciprocal pair.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `carrier` The carrier used by this operation.
    ///
    /// Returns the carrier pickup if available, or an error if the operation fails.
    fn assign_carrier_pickup(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        carrier: UnitId,
    ) -> Result<Option<UnitId>, LiveError> {
        let target = self
            .script_target_exists(Target::Unit(actor))
            .then_some(Target::Unit(actor));
        let encoded = self
            .script_target_exists(Target::Unit(carrier))
            .then_some(carrier);
        // 04875A first overwrites the chosen carrier's link/destination.
        // 045912/0452C2 then attempt the two-endpoint connection. A stale
        // old partner is not traversed by the overwrite itself.
        self.unit_mut(carrier)?.movement_target = target;
        self.set_object_link(assets, Target::Unit(carrier), target);
        if target.is_some() && encoded.is_some() {
            self.link_objects(assets, Target::Unit(actor), Target::Unit(carrier));
        }
        self.unit_mut(carrier)?.movement_target = target;
        Ok(encoded)
    }
    /// 0452C2 -> 04875A: unlike `UNIT[35]`, this fallback can create a
    /// Carryall at the source zero origin and heading, without RNG draws.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn request_route_transport(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut super::scripts::GameRandom,
    ) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let owner = u.owner;
        if let Some(Target::Unit(q)) = u.transport.link {
            // The source examines the stored type before clearing the
            // reservation. A retired Carryall still short-circuits the
            // request, without becoming a usable carrier again.
            if self.issued_unit(q).is_some_and(|v| v.kind.id() == 0) {
                return Ok(());
            }
        }
        self.unlink_transport(assets, id);
        let q = match self.idle_carrier(owner, 0, |_| true) {
            Some(q) => Some(q),
            None => self.create_rescue_carrier(assets, owner, random)?,
        };
        if let Some(q) = q {
            self.assign_carrier_pickup(assets, id, q)?;
        }
        Ok(())
    }
    /// Cancel the pickup.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn cancel_pickup(&mut self, assets: &GameAssets, id: UnitId) -> Result<(), LiveError> {
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if let Some(Target::Unit(c)) = actor
            .transport
            .link
            .map(|target| self.resolve_link_operand(target))
        {
            // UNIT[36] reads the linked FIELD type without checking its
            // allocation flags. A stale Carryall link still cancels.
            if self.issued_unit(c).is_some_and(|u| u.kind.id() == 0) {
                if let Ok(carrier) = self.unit_mut(c) {
                    carrier.movement_target = None;
                }
                self.unlink_transport(assets, id);
            }
        }
        Ok(())
    }
    /// Obtain the idle carrier for the mission world.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `allowed` The allowed used by this operation.
    ///
    /// Returns the idle carrier if it is available.
    pub(super) fn idle_carrier(
        &self,
        owner: House,
        kind: u16,
        allowed: impl Fn(&Unit) -> bool,
    ) -> Option<UnitId> {
        self.matching_fields(FieldPresence::Deployed, Some(owner), None)
            .find(|u| {
                (kind == u16::MAX || u.kind.id() == usize::from(kind))
                    && u.transport.cargo.is_empty()
                    && u.movement_target.is_none()
                    && allowed(u)
            })
            .map(|u| u.id)
    }
    /// Check the category space condition for the mission world.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the category space test or action succeeded.
    pub(super) fn category_space(&self, kind: FieldKind) -> bool {
        self.field_capacity_available(kind)
    }
}

#[cfg(test)]
mod tests;
