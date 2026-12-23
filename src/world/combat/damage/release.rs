//! Release of field records, cargo links, and completed death animations.

use super::*;

impl World {
    /// 04900E: remove live incoming references independently of allocation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    pub(in crate::world) fn clear_field_references(&mut self, assets: &GameAssets, id: UnitId) {
        self.clear_field_references_in(assets, id, FieldPresence::Deployed);
    }

    /// Forced creation can retire a rejected actor while detached records
    /// participate in the original traversal. Keep the scan domain an
    /// explicit caller policy rather than a global mutable mode flag.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `presence` The presence used by this operation.
    pub(super) fn clear_field_references_in(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        presence: FieldPresence,
    ) {
        let has_target_word = self.script_target_exists(Target::Unit(id));
        self.unlink_transport(assets, id);
        if !has_target_word {
            // A disabled record encodes as zero, so its ID cannot match
            // an incoming destination, attack target, or reservation.
            self.detach_team(id);
            return;
        }
        self.clear_incoming_field_references(assets, id, presence);
        self.detach_team(id);
    }

    /// Clear the incoming field references.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `presence` The presence used by this operation.
    pub(super) fn clear_incoming_field_references(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        presence: FieldPresence,
    ) {
        let mut cursor = ActiveRosterCursor::default();
        while let Some(qid) = cursor.next_matching_field(self, presence, None, None) {
            let q = self.unit_mut(qid).expect("allocated roster member");
            if q.movement_target == Some(Target::Unit(id)) {
                q.movement_target = None;
            }
            if q.kind.id() != 16 && q.attack_target == Some(Target::Unit(id)) {
                q.attack_target = None;
            }
            if q.transport.link == Some(Target::Unit(id)) {
                self.unlink_transport(assets, qid);
            }
        }
        for b in self.buildings.matching_mut(|b| {
            b.allocated()
                && (presence == FieldPresence::Allocated || b.placed())
                && matches!(b.kind.id(), 15 | 16)
                && b.construction.turret_target == Some(Target::Unit(id))
        }) {
            b.construction.turret_target = None;
        }
        self.forget_team_target(Target::Unit(id));
    }
    /// A map removal addresses a registration, not a stable actor handle.
    /// The source may visit the same suspended/retired admission more than
    /// once. Only the first visit can retire a live actor or debit quota;
    /// every visit still forgets observers and debits the retained type tally.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn release_registered_field(
        &mut self,
        assets: &GameAssets,
        cell: crate::mission::Cell,
    ) -> Result<(), LiveError> {
        let Some(marker) = self.map.at(cell).field_marker() else {
            return Ok(());
        };
        if let FieldMarker::Issued(id) = marker {
            if self.unit(id).is_some() {
                return self.remove_registered_unit(assets, id, true);
            }
        }
        let Some((owner, kind)) = self.field_marker_metadata(marker) else {
            return Ok(());
        };
        self.forget_marker_visibility(&assets.world_rules, marker);
        if matches!(marker, FieldMarker::Unissued(_)) {
            // The reset admission's default target ordinal can select the
            // first allocated FIELD for incoming-reference cleanup, but
            // never for retirement of that distinct identity.
            if let Some(first) = self.unissued_field_target() {
                self.clear_incoming_field_references(assets, first, FieldPresence::Deployed);
            }
        }
        self.adjust_field_type_tally(owner, kind, -1);
        Ok(())
    }
    /// Final release invalidates the logical handle and frees category space.
    /// The source field-release wrapper does not destroy its own cargo
    /// chain; those identities remain suspended, no longer attached to a
    /// live carrier. Building destruction explicitly releases its cargo.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn release_unit(&mut self, assets: &GameAssets, id: UnitId) -> Result<(), LiveError> {
        self.remove_registered_unit(assets, id, false)
    }

    /// Release the after impact.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn release_after_impact(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        if self.unit(id).is_some() {
            return self.release_unit(assets, id);
        }
        // A nested bloom can release this actor before the impact returns.
        // The outer removal still debits its type tally once more.
        let retired = self.issued_unit(id).ok_or(LiveError::MissingUnit)?;
        self.adjust_field_type_tally(retired.owner, retired.kind, -1);
        Ok(())
    }

    /// Remove the registered unit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `retain_cargo` Whether to retain cargo.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn remove_registered_unit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        retain_cargo: bool,
    ) -> Result<(), LiveError> {
        // The public removal wrapper unregisters in mode zero before
        // forgetting observers and releasing the allocation. Deferred
        // identities have no actual position and skip the observation.
        if self.allocation_rank(id).is_none() {
            return Err(LiveError::MissingUnit);
        }
        // Public removal enables encoding before the unregister callback,
        // not merely before retirement. Direct release leaves it unchanged.
        self.unit_mut(id)?.combat.target_disabled = false;
        self.refresh_field_visibility(assets, id)?;
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        self.map.unregister_for_release(&u, assets);
        self.forget_field_visibility(&assets.world_rules, id);
        self.release_unit_slot_inner(assets, id, FieldPresence::Deployed, retain_cargo)
    }

    /// Release the unit slot.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn release_unit_slot(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        self.release_unit_slot_in(assets, id, FieldPresence::Deployed)
    }

    /// Release the unit slot in.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `presence` The presence used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn release_unit_slot_in(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        presence: FieldPresence,
    ) -> Result<(), LiveError> {
        self.release_unit_slot_inner(assets, id, presence, false)
    }

    /// Release the unit slot inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `presence` The presence used by this operation.
    /// - `retain_cargo` Whether to retain cargo.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn release_unit_slot_inner(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        presence: FieldPresence,
        retain_cargo: bool,
    ) -> Result<(), LiveError> {
        let mut u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        // A shared map registration may address detached cargo. Removing
        // that FIELD does not consume a facility head, carrier head or order.
        let retain_order = retain_cargo && u.transport.ordered;
        let retained_facility = match u.location {
            UnitLocation::InBuilding(building) if retain_cargo => Some(building),
            _ => None,
        };
        let retained_carrier = match u.location {
            UnitLocation::InCarrier(carrier) if retain_cargo => Some(carrier),
            _ => None,
        };
        // Final removal uses the same deployed-roster cleanup as
        // suspension. Unpaired incoming links and targets on suspended
        // actors retain the old identity without resolving a replacement.
        self.clear_field_references_in(assets, id, presence);
        // The source clears the carrier record but does not walk and
        // release its payloads. Keep their successor links independently.
        self.detach_cargo_chain(&u.transport.cargo);
        for q in self.units.matching_mut(|q| {
            q.home == Some(Target::Unit(id))
                || (retained_carrier != Some(q.id) && q.transport.cargo.contains(&id))
                || q.transport.orphan_successor == Some(id)
                || q.location == UnitLocation::InCarrier(id)
        }) {
            if q.home == Some(Target::Unit(id)) {
                q.home = None;
            }
            if retained_carrier != Some(q.id) {
                q.transport.cargo.retain(|&v| v != id);
            }
            if q.transport.orphan_successor == Some(id) {
                q.transport.orphan_successor = None;
            }
            if q.location == UnitLocation::InCarrier(id) {
                q.location = UnitLocation::Reserve;
                // Releasing the carrier does not rewrite the retained
                // coordinate of its still-allocated payload.
            }
            // The projectile's source operand survives here. Impact looks
            // up the current record of the admission that issued it.
        }
        for b in self.buildings.matching_mut(|b| {
            retained_facility != Some(b.id)
                && (b.access.occupant == Some(id) || b.construction.cargo_tail.contains(&id))
        }) {
            // Script targets and reservations are not ownership of the
            // cargo container. Only the source cleanup above can clear
            // their words; an unmatched stale identity remains invalid.
            if b.access.occupant == Some(id) {
                b.advance_cargo_head();
                if b.construction
                    .production
                    .is_some_and(|p| p.unit == Some(id))
                {
                    b.construction.production = None;
                }
                if b.access.occupant.is_none() {
                    b.cargo_status = CargoStatus::Empty;
                    b.construction.repair_remaining = 0;
                    b.construction.repair_total = 0;
                    b.construction.repair_saved_target = None;
                    b.construction.credit_blocked = false;
                }
            }
            b.construction.cargo_tail.retain(|&q| q != id);
        }
        if !retain_order {
            for queue in &mut self.starport.pending {
                queue.retain(|&q| q != id);
            }
        }
        if self.starport.frigate == Some(id) {
            self.starport.frigate = None;
        }
        self.scripts.units.remove(&id);
        self.note_field_release(assets, u.permanent_owner, u.kind);
        self.field_relation_order.retain(|&q| q != id);
        // Returning a seat updates the source category signal but never
        // reuses the released actor's logical identity.
        let freed = self.field_allocations.release(u.kind, id);
        debug_assert!(freed, "allocated actor must own a category seat");
        u.location = UnitLocation::Released(u.script_position());
        u.health = 0;
        // The FIELD motion suffix still steers a retired aircraft with
        // a running fuse, using the operands left after reference cleanup.
        if assets.catalog.fields[u.kind.id()].movement_class == 4 && u.combat.reload != 0 {
            u.attack_target = self.units[id.0].attack_target;
        } else {
            u.motion.destination = None;
            u.attack_target = None;
        }
        u.motion.speed = Speed::default();
        u.movement_target = None;
        u.home = None;
        u.transport = Default::default();
        u.transport.ordered = retain_order;
        self.units[id.0] = u;
        self.map.release_field_sprites(id);
        Ok(())
    }
    /// Obtain the death animation for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn death_animation(&mut self, assets: &GameAssets, id: UnitId) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let pos = u.position().ok_or(LiveError::InvalidPosition)?;
        let effect = (if u.combat.crushed { 23 } else { 21 })
            - u16::from(assets.world_rules.fields[u.kind.id()].death_style == 3);
        let owner = if u.combat.crushed {
            House::Harkonnen
        } else {
            u.owner
        };
        let sound = if u.combat.crushed { 35 } else { 30 };
        let victim = u.owner;
        self.feedback(Some(victim), pos.cell(), crate::network::Cue::Effect(sound));
        if let Some(clip) = self.push_impact(
            assets,
            ImpactCue {
                effect,
                position: pos,
                owner,
                duration: None,
            },
        ) {
            clip.victim = Some(victim);
        }
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Effect(sound));
        Ok(())
    }
    /// Finish the unit death.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn finish_unit_death(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        let u = w.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        // 0445EE hides the retained descriptor before score and any
        // nested saboteur explosion. Physical release is still last.
        w.unit_mut(id)?.combat.body_hidden = true;
        if assets.catalog.fields[u.kind.id()].movement_class != 4 {
            let score = (assets.catalog.fields[u.kind.id()].stats.cost / 100).max(1);
            if let Some(net) = w.skirmish.as_mut() {
                let losses = &mut net.unit_losses[u.owner.id()];
                *losses = losses.saturating_add(1);
            } else if u.owner == w.mission.house {
                w.combat_statistics.unit_losses = w.combat_statistics.unit_losses.wrapping_add(1);
                w.combat_statistics.deduct_loss(score);
            } else {
                w.combat_statistics.unit_kills = w.combat_statistics.unit_kills.wrapping_add(1);
                w.combat_statistics.score = w.combat_statistics.score.wrapping_add(score);
            }
        }
        // The final death callback forgets observations before the
        // special explosion, even though the record still occupies its
        // cell. The later removal wrapper does its own refresh/forget.
        w.forget_field_visibility(&assets.world_rules, id);
        if u.kind.id() == 6 {
            let pos = u.position().ok_or(LiveError::InvalidPosition)?;
            w.impact_inner(assets, 4, pos, 500, None, &mut rng)?;
            w.terrain_impact(assets, pos, &mut rng)?;
        }
        w.release_after_impact(assets, id)?;
        *self = w;
        *random = rng;
        Ok(())
    }
}
