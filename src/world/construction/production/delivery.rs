//! Delivery of completed products and transfer into repair facilities.

use super::*;

#[cfg(test)]
mod tests;

impl World {
    /// Obtain the place produced for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `yard` The yard used by this operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns the resulting `PlacementResult`, or a live-world error if the action cannot be resolved.
    pub fn place_produced(
        &mut self,
        assets: &GameAssets,
        yard: BuildingId,
        c: crate::mission::Cell,
    ) -> Result<PlacementResult, LiveError> {
        let mut w = self.clone();
        let b = w.building(yard).ok_or(LiveError::InvalidPosition)?.clone();
        let Some(p) = b.construction.production else {
            return Ok(PlacementResult::Rejected);
        };
        let Product::Structure(k) = p.product else {
            return Err(LiveError::InvalidPosition);
        };
        if p.remaining != 0 {
            return Ok(PlacementResult::Rejected);
        }
        let Some(snapshot) = p.structure else {
            // Another confirmation can pass preflight after the earlier
            // one detached the child. It has no record left to position.
            return Ok(PlacementResult::Rejected);
        };
        if !k.is_terrain() && w.structure_child(yard).is_none() {
            return Err(LiveError::InvalidPosition);
        }
        // The placement primitive can be used by AI retries as well as by
        // input. Only input owns the earlier detachment on rejection.
        w.buildings[yard.0].construction.production = None;
        let selected = w.manual_owner(b.owner);
        let tech = w.mission.stage.saturating_sub(1);
        let defaults = selected
            .then(|| super::super::placed_defaults(k, b.owner, tech, snapshot.upgrade_level));
        if selected {
            // The selected yard acknowledges before revealing any cells.
            w.sound_cues.push(crate::audio::dispatch::Cue::Effect(20));
        }
        let result = w.construct_with_defaults(assets, b.owner, k, c, defaults, Some(snapshot))?;
        if result != PlacementResult::Rejected {
            if result == PlacementResult::Terrain {
                w.retire_structure_order(p);
            }
            w.buildings[yard.0].cargo_status = CargoStatus::Empty;
            if selected {
                if matches!(k.id(), 2 | 11) {
                    w.buildings[yard.0].construction.choice = 1;
                }
                w.update_radar();
            }
            *self = w;
        }
        Ok(result)
    }
    /// Deliver the produced.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the produced if available, or an error if the operation fails.
    pub fn deliver_produced(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.cargo_status != CargoStatus::Ready {
            return Ok(None);
        }
        let unit = if b.kind.id() == 11 {
            b.access.occupant
        } else if b.kind.id() == 13 {
            if b.construction.repair_remaining != 0 {
                return Ok(None);
            }
            b.access.occupant
        } else {
            let Some(p) = b.construction.production else {
                return Ok(None);
            };
            if p.remaining != 0 {
                return Ok(None);
            }
            p.unit
        };
        let Some(unit) = unit else { return Ok(None) };
        let u = self
            .field_operand_record(unit)
            .ok_or(LiveError::MissingUnit)?
            .clone();
        let unit = u.id;
        let vacant = !u.allocated();
        let air = assets.catalog.fields[u.kind.id()].movement_class == 4;
        let mut w = self.clone();
        let mut random = *rng;
        if !vacant && b.kind.id() == 13 && u.kind.id() == 16 {
            w.unit_mut(unit)?.attack_target = b.construction.repair_saved_target;
        }
        let deploy = |world: &mut World, cell, heading| {
            if vacant {
                Ok(world.deploy_vacant_cargo(assets, unit, cell))
            } else {
                world.deploy_payload(assets, unit, cell, heading)
            }
        };
        // Air cargo first attempts centered placement. If that is
        // rejected, the original continues through the perimeter path,
        // including its RNG draw, orientation and delivery sound.
        let direct_air = air && deploy(&mut w, b.origin, u.heading())?;
        if direct_air && !vacant {
            w.unit_mut(unit)?.motion.speed = u.motion.speed;
        } else if !direct_air {
            let Some(c) = w.facility_exit_cell(assets, id, u.kind.id() == 16, &mut random)? else {
                *self = w;
                *rng = random;
                return Ok(None);
            };
            let pos = Position {
                x: i32::from(b.origin.x) * 256,
                y: i32::from(b.origin.y) * 256,
            };
            let heading = Heading::from_byte(
                assets.geometry.bearing(pos, Position::center(c)).units() & 0xe0,
            );
            w.merge_facility_visibility(unit, id);
            if !deploy(&mut w, c, heading)? {
                *self = w;
                *rng = random;
                return Ok(None);
            }
            if !vacant {
                w.unit_mut(unit)?.motion.secondary.request(
                    heading,
                    true,
                    assets.catalog.fields[u.kind.id()].turn_rate_base,
                );
            }
        }
        if let Some(carrier) = b.access.reserved_for {
            w.unlink_transport(assets, carrier);
        }
        let b = &mut w.buildings[id.0];
        b.construction.production = None;
        b.construction.repair_remaining = 0;
        b.construction.repair_total = 0;
        b.access.reserved_for = None;
        b.advance_cargo_head();
        let empty = b.access.occupant.is_none();
        let voice = (b.owner == w.mission.house && b.kind.id() != 13 && !direct_air)
            .then_some(b.owner.id() as i16 + if u.kind.id() == 16 { 0x44 } else { 0x1e });
        if empty {
            b.construction.repair_saved_target = None;
            w.set_building_cargo_status(id, CargoStatus::Empty);
        }
        if let Some(voice) = voice {
            w.sound_cues.push(crate::audio::dispatch::Cue::Voice(voice));
        }
        *self = w;
        *rng = random;
        Ok(Some(unit))
    }
    /// Allied repair-bay entry transfers an existing unit, sets health to
    /// maximum immediately and charges over the source repair duration.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the resulting world-space position, or a live-world error if the action cannot be resolved.
    pub fn enter_repair_bay(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        id: BuildingId,
    ) -> Result<Position, LiveError> {
        let u = self.unit(actor).ok_or(LiveError::MissingUnit)?;
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?;
        if b.kind.id() != 13
            || !assets
                .world_rules
                .related(self.mission.house, b.owner, u.owner)
            || b.destroying
            || (u.position().is_none() && !matches!(u.location, UnitLocation::InCarrier(_)))
            || assets.world_rules.buildings[13].allowed_cargo & (1 << u.kind.id()) == 0
        {
            return Err(LiveError::Pending(PendingEffect::BuildingEntry));
        }
        self.receive_repair_payload(assets, actor, id)
    }

    /// Receive the repair payload.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the resulting world-space position, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn receive_repair_payload(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        id: BuildingId,
    ) -> Result<Position, LiveError> {
        let u = self.unit(actor).ok_or(LiveError::MissingUnit)?;
        let target = if u.kind.id() == 16 {
            u.attack_target
        } else {
            None
        };
        let stats = &assets.catalog.fields[u.kind.id()].stats;
        let duration = scale(
            stats.build_duration.wrapping_shl(6),
            HealthRatio::scaled_fraction(stats.max_health, stats.max_health.wrapping_sub(u.health)),
        )
        .max(1);
        let b = self.buildings.get(id.0).ok_or(LiveError::InvalidPosition)?;
        let interior = Position {
            x: i32::from(b.origin.x) * 256 + 256,
            y: i32::from(b.origin.y) * 256 + 256,
        };
        self.suspend_for_facility(assets, actor, id)?;
        let unit = self.unit_mut(actor)?;
        unit.transport.drop_candidate = Some(interior);
        unit.health = stats.max_health;
        unit.combat.damaged = false;
        unit.animation_frame = 0;
        let b = &mut self.buildings[id.0];
        b.prepend_cargo(actor);
        b.construction.repair_remaining = duration;
        b.construction.repair_total = duration;
        b.construction.repair_saved_target = target;
        self.set_building_cargo_status(id, CargoStatus::Reserved);
        Ok(interior)
    }
}
