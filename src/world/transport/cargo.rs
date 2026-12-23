//! Suspension, placement, and transfer of cargo carried by field units.

use super::*;

impl World {
    /// Detach a deployed actor without releasing its identity or house count.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `location` The location used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn suspend_payload(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        location: UnitLocation,
    ) -> Result<(), LiveError> {
        self.unit(id).ok_or(LiveError::MissingUnit)?;
        if let UnitLocation::InBuilding(building) = location {
            self.merge_facility_visibility(id, building);
        }
        // The source enters mode zero while the actor still has its actual
        // position, then forgets observations after unregistering the field.
        self.refresh_field_visibility(assets, id)?;
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        self.map.unregister_for_release(&u, assets);
        // The same source clear-reference routine is used by
        // suspension, crushing and owner changes, including turrets.
        self.clear_field_references(assets, id);
        self.forget_field_visibility(&assets.world_rules, id);
        // Re-read the actor after shared reference cleanup instead of
        // restoring a stale clone over its cleared self-target.
        let mut u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        u.transport.link = None;
        u.transport.drop_candidate = None;
        u.transport.orphan_successor = None;
        // Only the body is hidden. Keep the secondary descriptor and
        // any owned cargo; individual pickup/entry callers may change them.
        u.location = location;
        // Suspension leaves the movement state intact. Detached actors do not
        // advance it, and successful deployment initializes it anew.
        self.units[id.0] = u;
        // Suspension resets execution, but retains script-local data and
        // the existing countdown. The later deployment order may reset it.
        self.scripts
            .units
            .entry(id)
            .or_insert_with(|| ScriptState {
                vm: Vm::inactive(Module::Unit),
                delay: 0,
            })
            .vm
            .deactivate();
        Ok(())
    }

    /// A facility replaces the actor's cargo link with its previous head.
    /// Any chain formerly led by this actor retains its independent order.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `building` The identity of the structure to inspect or update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn suspend_for_facility(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        building: BuildingId,
    ) -> Result<(), LiveError> {
        let previous = self.unit(id).ok_or(LiveError::MissingUnit)?.location;
        self.suspend_payload(assets, id, UnitLocation::InBuilding(building))?;
        let old_chain = std::mem::take(&mut self.unit_mut(id)?.transport.cargo);
        self.detach_cargo_chain(&old_chain);
        if let UnitLocation::InCarrier(carrier) = previous {
            self.unlink_transport(assets, carrier);
        }
        Ok(())
    }
    /// 046F68 placement predicate. A tracked vehicle may share an enemy
    /// infantry cell; the source admission itself does not kill the actor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn cargo_placement(
        &self,
        assets: &GameAssets,
        id: UnitId,
        c: Cell,
    ) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        Ok(self.cargo_placement_for(assets, u, c))
    }

    /// Check the cargo placement for condition for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `u` The u used by this operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns whether the cargo placement for test or action succeeded.
    pub(super) fn cargo_placement_for(&self, assets: &GameAssets, u: &Unit, c: Cell) -> bool {
        if c.x >= 64 || c.y >= 64 {
            return false;
        }
        let class = assets.catalog.fields[u.kind.id()].movement_class as usize;
        let terrain = self.map.spice_class(assets, c);
        if usize::try_from(terrain)
            .ok()
            .and_then(|t| assets.world_rules.terrain.get(t))
            .and_then(|t| t.speed.get(class))
            .is_none_or(|&s| s == 0)
        {
            return false;
        }
        if class == 4 || u.kind.id() == 25 {
            return true;
        }
        let tile = self.map.at(c);
        if tile.has_building_object() || (tile.has_field_object() && tile.unit.is_none()) {
            return false;
        }
        if let Some(q) = self.field_marker_actor(c).filter(|q| q.id != u.id) {
            return class == 1
                && assets.catalog.fields[q.kind.id()].movement_class == 0
                && !assets
                    .world_rules
                    .related(self.mission.house, q.owner, u.owner);
        }
        true
    }

    /// A facility or carrier can deploy the stale head of a vacant admission. The
    /// placement predicate still runs and stores the attempted position,
    /// but a released FIELD never registers a body or occupies the exit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns whether the vacant cargo test or action succeeded.
    pub(in crate::world) fn deploy_vacant_cargo(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        c: Cell,
    ) -> bool {
        let allowed = self.cargo_placement_for(assets, &self.units[id.0], c);
        let unit = &mut self.units[id.0];
        let position = Position::center(c);
        unit.location = UnitLocation::Released(position);
        unit.transport.drop_candidate = Some(position);
        if allowed && unit.transport.ordered {
            unit.transport.ordered = false;
            self.starport.outstanding = self.starport.outstanding.saturating_sub(1);
        }
        allowed
    }
    /// `UNIT[47]` probes the linked FIELD's placement without deploying it.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn cargo_destination_rejected(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        target: Option<Target>,
    ) -> Result<bool, LiveError> {
        let owner = self.unit(actor).ok_or(LiveError::MissingUnit)?.owner;
        match target {
            Some(target) if target.inline_cell().is_some_and(|c| self.map.active(c)) => {
                let Some(cargo) = self.field_chain_record(Target::Unit(actor)) else {
                    return Ok(true);
                };
                let position = target.inline_position().expect("inline target");
                let accepted = self.cargo_placement_for(assets, cargo, position.cell().unwrap());
                let id = cargo.id;
                let cargo = &mut self.units[id.0];
                cargo.transport.drop_candidate = accepted.then_some(position);
                if !cargo.allocated() {
                    cargo.location = UnitLocation::Released(
                        cargo.transport.drop_candidate.unwrap_or(Position::OFF_MAP),
                    );
                }
                Ok(!accepted)
            }
            Some(Target::Building(b)) => {
                let Some(facility) = self.script_facility(assets, b) else {
                    return Ok(true);
                };
                if facility.owner == owner {
                    return Ok(false);
                }
                let Some(cargo) = self.field_chain_record(Target::Unit(actor)) else {
                    return Ok(true);
                };
                let a = Self::traversal_actor_from(assets, cargo, cargo.movement_target);
                Ok(super::super::traversal::building_entry(a, facility)
                    != super::super::traversal::Entry::Denied)
            }
            _ => Ok(true),
        }
    }
    /// Deploy the payload.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `c` The relevant map cell.
    /// - `heading` The heading used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn deploy_payload(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        c: Cell,
        heading: Heading,
    ) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if !matches!(
            u.location,
            UnitLocation::Reserve | UnitLocation::InCarrier(_) | UnitLocation::InBuilding(_)
        ) {
            return Err(LiveError::InvalidPosition);
        }
        if c.x >= 64 || c.y >= 64 {
            return Ok(false);
        }
        // Source 048534 stores the attempted centered position,
        // initializes an absent home, and clears the local reservation
        // before testing placement. Rejection preserves these stores
        // but cannot register a physical unit or restart its script.
        self.unit_mut(id)?.transport.drop_candidate = Some(Position::center(c));
        if self.unit(id).unwrap().home.is_none() {
            self.refresh_home(id)?;
        }
        self.unit_mut(id)?.transport.link = None;
        if !self.cargo_placement(assets, id, c)? {
            return Ok(false);
        }
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let kind = u.kind.id();
        let owner = u.owner;
        let history = u.motion.history;
        let secondary = u.motion.secondary;
        let order = if self.manual_owner(owner) && !matches!(kind, 6 | 16) {
            assets.world_rules.fields[kind].player_order
        } else {
            assets.world_rules.fields[kind].ai_order
        };
        let pos = Position::center(c);
        // Deployment tests the marker before mode-one registration can
        // reveal this cell. In particular, a newly revealed friendly
        // destination must not overwrite the pre-existing observer mask.
        let previously_revealed = self.map.at(c).revealed;
        self.unlink_transport(assets, id);
        let u = self.unit_mut(id)?;
        u.location = UnitLocation::Deployed(pos);
        u.transport.drop_candidate = None;
        u.transport.orphan_successor = None;
        u.motion = MotionState::new(heading);
        u.motion.history = history;
        u.motion.secondary = secondary;
        u.motion
            .secondary
            .request(heading, false, assets.catalog.fields[kind].turn_rate_base);
        u.movement_target = None;
        u.animation_frame = 0;
        u.animation_delay = 0;
        if kind != 16 {
            u.attack_target = None;
        }
        let ordered = u.transport.ordered;
        if previously_revealed {
            self.reset_field_visibility(id);
            self.observe_ground_contact(assets, id, self.mission.house)?;
        }
        // The explicit observation precedes default-order initialization;
        // mode-one registration subsequently observes the actual position
        // again before any map reveal or occupancy write.
        self.request_combat_order(assets, id, order)?;
        self.register_field_at(assets, id, pos)?;
        // Deployment shows the resident body at the new position. FIELD
        // publishes its new pose on the next ordinary visual refresh.
        self.unit_mut(id)?.transport.ordered = false;
        if ordered {
            self.starport.outstanding = self.starport.outstanding.saturating_sub(1);
        }
        Ok(true)
    }
    /// `UNIT[34]`: field pickup returns zero even after a successful transfer;
    /// a ready facility pickup returns one. The two results are not synonyms.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `carrier` The carrier used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn load_carrier(
        &mut self,
        assets: &GameAssets,
        carrier: UnitId,
    ) -> Result<bool, LiveError> {
        let p = self.unit(carrier).ok_or(LiveError::MissingUnit)?.clone();
        if p.kind.id() != 0 || p.position().is_none() {
            return Err(LiveError::Pending(PendingEffect::Transport));
        }
        if !p.transport.cargo.is_empty() {
            return Ok(false);
        }
        match p.movement_target {
            Some(Target::Building(b)) => {
                let f = self
                    .allocated_building(b)
                    .ok_or(LiveError::InvalidPosition)?;
                if f.cargo_status != CargoStatus::Ready {
                    self.unlink_transport(assets, carrier);
                    self.unit_mut(carrier)?.movement_target = None;
                    return Ok(false);
                }
                let Some(q) = self.field_chain_record(Target::Building(b)).cloned() else {
                    return Err(LiveError::Pending(PendingEffect::Transport));
                };
                let id = q.id;
                self.unlink_transport(assets, carrier);
                let f = &mut self.buildings[b.0];
                f.advance_cargo_head();
                f.construction.production = None;
                f.construction.repair_remaining = 0;
                f.construction.repair_total = 0;
                if f.access.occupant.is_none() {
                    f.construction.repair_saved_target = None;
                    self.set_building_cargo_status(b, CargoStatus::Empty);
                }
                // A ready facility still hands over its cargo admission
                // if a prior map visit freed the FIELD record.
                if q.allocated() {
                    self.unit_mut(id)?.location = UnitLocation::InCarrier(carrier);
                }
                let mut next = q.motion.history[0]
                    .and_then(|pos| pos.cell())
                    .map(Target::Cell);
                if next.is_none()
                    && q.kind.id() == 16
                    && !self.manual_owner(q.owner)
                    && !p.spice.search_failed
                {
                    next = self
                        .map
                        .find_spice(assets, p.cell().unwrap(), 32)
                        .map(Target::Cell);
                    if next.is_none() {
                        self.unit_mut(carrier)?.spice.search_failed = true;
                    }
                }
                let p = self.unit_mut(carrier)?;
                p.transport.cargo.push(id);
                p.movement_target = next;
                Ok(true)
            }
            Some(Target::Unit(id)) => {
                let q = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
                // The pickup visit clears this selection before checking
                // the actor or looking for a free destination facility.
                self.invalidate_field_selection(id);
                // A dying actor can still be an encoded pickup target.
                // Pickup tests that status before its later UNIT visit.
                if q.position().is_none() || q.combat.target_disabled {
                    return Ok(false);
                }
                if q.kind.id() == 16 {
                    // The original hides the secondary before searching
                    // for a refinery, even when no destination accepts it.
                    self.unit_mut(id)?.spice.terrain_sprite.hide();
                }
                let group =
                    assets
                        .world_rules
                        .related(self.mission.house, p.owner, self.mission.house);
                let kind = if q.kind.id() == 16 { 12 } else { 13 };
                let from = p.position().ok_or(LiveError::InvalidPosition)?;
                let mut destination = None;
                let mut distance = 0;
                for b in self
                    .related_buildings(&assets.world_rules, group)
                    .filter(|b| self.skirmish.is_none() || b.owner == p.owner)
                    .filter(|b| {
                        b.kind.id() == kind
                            && b.cargo_status == CargoStatus::Empty
                            && b.access.reserved_for.is_none()
                    })
                {
                    let d = from.source_word_distance(Position {
                        x: i32::from(b.origin.x) * 256,
                        y: i32::from(b.origin.y) * 256,
                    }) as i16;
                    if distance == 0 || d < distance {
                        destination = Some(b.id);
                        distance = d;
                        if kind == 12 {
                            break;
                        }
                    }
                }
                let Some(b) = destination else {
                    return Ok(false);
                };
                // Field pickup performs a mode-zero pass before suspension.
                self.refresh_field_visibility(assets, id)?;
                self.map.unregister_live(&q, assets);
                self.suspend_payload(assets, id, UnitLocation::InCarrier(carrier))?;
                if q.kind.id() == 16 {
                    self.unit_mut(id)?.motion.history = [None; 2];
                }
                self.unit_mut(carrier)?.transport.cargo.push(id);
                self.link_facility(assets, carrier, b)?;
                self.unit_mut(carrier)?.movement_target = Some(Target::Building(b));
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    /// Unload the carrier for unit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `carrier` The carrier used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn unload_carrier_for_unit(
        &mut self,
        assets: &GameAssets,
        carrier: UnitId,
        random: Option<&mut GameRandom>,
    ) -> Result<bool, LiveError> {
        let p = self.unit(carrier).ok_or(LiveError::MissingUnit)?.clone();
        if !matches!(p.kind.id(), 0 | 26) {
            return Err(LiveError::Pending(PendingEffect::Transport));
        }
        let Some(&head) = p.transport.cargo.first() else {
            return Ok(false);
        };
        let q = self
            .field_operand_record(head)
            .ok_or(LiveError::MissingUnit)?;
        let id = q.id;
        match p.movement_target {
            Some(Target::Unit(_)) => {
                let p = self.unit_mut(carrier)?;
                p.movement_target = None;
                p.attack_target = None;
                Ok(false)
            }
            Some(Target::Building(b)) => {
                let f = self
                    .building_operand_record(b)
                    .ok_or(LiveError::InvalidPosition)?;
                let b = f.id;
                if f.kind.id() == 11 {
                    return self.unload_starport_chain(assets, carrier, b);
                }
                // The saved BUILD destination can outlive a yard order.
                // Check its retained status before dispatching facility entry.
                if f.access.occupant.is_some()
                    || !(f.cargo_status == CargoStatus::Empty
                        || (assets.catalog.buildings[f.kind.id()].stats.flags & 16 != 0
                            && f.cargo_status == CargoStatus::Reserved))
                {
                    self.unlink_transport(assets, carrier);
                    self.unit_mut(carrier)?.movement_target = None;
                    return Ok(false);
                }
                let allied = assets
                    .world_rules
                    .related(self.mission.house, f.owner, q.owner);
                let mut trial = self.clone();
                let mut next_random = random.as_deref().copied();
                trial.invalidate_field_selection(id);
                if !q.allocated() {
                    trial.forget_marker_visibility(&assets.world_rules, FieldMarker::Issued(id));
                    trial.adjust_field_type_tally(q.owner, q.kind, -1);
                } else if q.combat.target_disabled || f.health == 0 {
                    trial.release_unit(assets, id)?;
                } else if !allied {
                    // Only the normal UNIT callback owns the shared RNG
                    // that may be consumed by sabotage's radial effect.
                    let next = next_random
                        .as_mut()
                        .ok_or(LiveError::Pending(PendingEffect::BuildingEntry))?;
                    trial.enter_hostile_building(assets, id, b, next)?;
                } else {
                    trial.receive_allied_building_payload(assets, id, b)?;
                }
                // Facility entry replaces the head's link; clear the
                // carrier's head without retiring any other payloads.
                trial.detach_cargo_chain(&p.transport.cargo[1..]);
                trial.unlink_transport(assets, carrier);
                let p = trial.unit_mut(carrier)?;
                p.transport.cargo.clear();
                p.movement_target = None;
                if let (Some(random), Some(next)) = (random, next_random) {
                    *random = next;
                }
                *self = trial;
                Ok(true)
            }
            _ => {
                let Some(c) = p.cell().filter(|&cell| self.map.active(cell)) else {
                    self.unit_mut(carrier)?.movement_target = None;
                    return Ok(false);
                };
                let owner = q.owner;
                let deployed = if q.allocated() {
                    self.deploy_payload(assets, id, c, p.heading())?
                } else {
                    self.deploy_vacant_cargo(assets, id, c)
                };
                if !deployed {
                    return Ok(false);
                }
                if owner == self.mission.house {
                    self.sound_cues
                        .push(crate::audio::dispatch::Cue::Effect(24));
                }
                let p = self.unit_mut(carrier)?;
                p.transport.cargo.remove(0);
                if p.transport.cargo.is_empty() {
                    self.unlink_transport(assets, carrier);
                    self.unit_mut(carrier)?.movement_target = None;
                }
                Ok(true)
            }
        }
    }
}

#[cfg(test)]
mod tests;
