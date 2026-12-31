//! Preparation and commit of live movement and turning.

use super::*;

impl World {
    /// Commit the prepared step.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `motion` The motion used by this operation.
    ///
    /// Returns the resulting `RouteProgress`, or a live-world error if the action cannot be resolved.
    pub(super) fn commit_prepared_step(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
        motion: MotionState,
    ) -> Result<RouteProgress, LiveError> {
        let mut prepared = self.prepare_unit_step(assets, id, target)?;
        prepared.motion.route = motion.route;
        match prepared.decision {
            StepDecision::Rejected => {
                prepared.motion.route.clear();
                self.unit_mut(id)?.motion = prepared.motion;
                Ok(RouteProgress::Rejected)
            }
            StepDecision::Ready {
                destination,
                reservation,
                rough,
            } => {
                // Source reserves before assigning its new short-step target.
                if reservation.is_some() {
                    self.register_field_at(assets, id, destination)?;
                }
                prepared.motion.route.consume();
                prepared.motion.rough = rough;
                self.unit_mut(id)?.motion = prepared.motion;
                self.expire_control(assets, id, 10)?;
                Ok(RouteProgress::Started)
            }
        }
    }

    /// Prepare the live step.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the resulting `RouteProgress`, or a live-world error if the action cannot be resolved.
    pub fn prepare_live_step(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<RouteProgress, LiveError> {
        let motion = self.unit(id).ok_or(LiveError::MissingUnit)?.motion.clone();
        self.commit_prepared_step(assets, id, target, motion)
    }

    /// Ordinary ground and unlinked aircraft motion with original arrival
    /// distance, target snap, history, speed reset and patch restoration.
    /// Combat/cargo/ownership effects must be implemented before taking
    /// their branches; failed transactions preserve all current state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `unit` The field unit to inspect or update.
    /// - `candidate` The candidate used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the movement result and effects to observe, or a live-world error if the action cannot be resolved.
    pub(super) fn commit_movement(
        &mut self,
        assets: &GameAssets,
        unit: Unit,
        candidate: Position,
        random: &mut GameRandom,
    ) -> Result<MoveResult, LiveError> {
        // Nested crush, damage, explosions and release may affect many
        // objects. Publish only when the entire movement returns.
        let mut w = self.clone();
        let mut rng = *random;
        let result = w.commit_movement_inner(assets, unit, candidate, &mut rng)?;
        *self = w;
        *random = rng;
        Ok(result)
    }
    /// Commit the movement inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `unit` The field unit to inspect or update.
    /// - `candidate` The candidate used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the movement result and effects to observe, or a live-world error if the action cannot be resolved.
    pub(super) fn commit_movement_inner(
        &mut self,
        assets: &GameAssets,
        mut unit: Unit,
        mut candidate: Position,
        random: &mut GameRandom,
    ) -> Result<MoveResult, LiveError> {
        let from = unit.position().ok_or(LiveError::InvalidPosition)?;
        let unchanged = MoveResult {
            from,
            to: from,
            arrived: false,
            restored_ground: false,
        };
        // The Carryall tests the order at the linked FIELD admission
        // before movement. A reservation for a BUILD cannot enter this
        // branch, regardless of its upgrade stage.
        if unit.kind.id() == 0
            && matches!(unit.transport.link, Some(Target::Unit(id))
            if self.field_operand_record(id).is_some_and(|record| {
                matches!(record.order, crate::mission::Order::Move | crate::mission::Order::Deploy)
            }))
        {
            let id = unit.id;
            self.units[id.0] = unit;
            self.unlink_transport(assets, id);
            return Ok(unchanged);
        }
        if candidate == from {
            let id = unit.id;
            self.units[id.0] = unit;
            return Ok(unchanged);
        }
        let meta = &assets.catalog.fields[unit.kind.id()];
        let class = meta.movement_class;
        let flags = meta.movement_flags;
        if matches!(unit.kind.id(), 18..=24) {
            return Err(LiveError::Pending(PendingEffect::Projectile));
        }
        let mut rng = *random;
        // 04607C: the prospective fixed-angle coordinate may leave the
        // full world (not merely the scenario rectangle). Non-retained
        // types are released; retained aircraft turn by one source draw.
        if candidate.cell().is_none() {
            if flags & 0x80 != 0 {
                candidate = from;
                let angle = unit.heading().units().wrapping_add(rng.next_byte() & 15);
                unit.motion.primary.request(
                    crate::mission::Heading::from_byte(angle),
                    false,
                    meta.turn_rate_base,
                );
            }
            if flags & 0x80 == 0
                || (unit.scenario_linked
                    && unit.transport.cargo.is_empty()
                    && unit.transport.link.is_none())
            {
                self.release_unit(assets, unit.id)?;
                *random = rng;
                return Ok(MoveResult {
                    arrived: true,
                    ..unchanged
                });
            }
        }
        let c = candidate.cell().ok_or(LiveError::InvalidPosition)?;
        // 04607C clears the rough-motion offset, then samples it only
        // for eligible types on a rough step. This consumes the same
        // shared stream as later gameplay callbacks.
        unit.motion.rough_offset = if flags & 0x10 != 0 && unit.motion.rough {
            rng.next_byte() & 7
        } else {
            0
        };
        let d = candidate.distance(unit.motion.destination.unwrap_or_default());
        if flags & 0x20 != 0 && d < 48 {
            if let Some(other) = self.map.field_at(c).and_then(|id| self.unit(id)) {
                if other.id != unit.id
                    && !other.combat.target_disabled
                    && assets.catalog.fields[other.kind.id()].movement_class == 0
                    && !assets
                        .world_rules
                        .related(self.mission.house, unit.owner, other.owner)
                    && other.position().is_some_and(|p| collision_window(from, p))
                {
                    let victim = other.id;
                    let id = unit.id;
                    self.units[id.0] = unit;
                    self.crush_unit(assets, victim, self.units[id.0].owner)?;
                    unit = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
                }
            }
        }
        let reached = d <= 12 || unit.motion.previous_distance.is_some_and(|old| d > old);
        let arrived = reached && flags & 2 == 0 && flags & 0x40 != 0;
        // Mode zero observes the old actual position before unregistering.
        let id = unit.id;
        self.units[id.0] = unit;
        self.refresh_field_visibility(assets, id)?;
        unit = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        self.map.unregister_live(&unit, assets);
        let mut to = candidate;
        let mut restored_ground = false;
        if class == 4 {
            unit.air_frame_alternate = !unit.air_frame_alternate;
        }
        if arrived {
            // Script tracking can supply the off-map coordinate of
            // suspended cargo. Commit it without occupying a map cell
            // or suspending the moving actor's FIELD visit.
            to = unit.motion.destination.unwrap_or(candidate);
            unit.motion.history = [Some(from), unit.motion.history[0]];
            unit.motion.destination = None;
            // The constructor's 0400 trait causes a one-point arrival
            // injury on one of four RNG outcomes (04607C).
            if unit.birth_trait && rng.next_byte() & 3 == 0 {
                let id = unit.id;
                self.units[id.0] = unit;
                self.damage_unit(assets, id, 1, false, &mut rng)?;
                let Some(updated) = self.unit(id) else {
                    *random = rng;
                    return Ok(MoveResult {
                        arrived: true,
                        ..unchanged
                    });
                };
                unit = updated.clone();
            }
            let contact = self.map.at(c);
            if unit.kind.id() == 6
                && ((contact.has_field_object() && contact.unit != Some(unit.id))
                    || unit.movement_target.is_some_and(|t| {
                        self.retained_operand_position(assets, t)
                            .is_some_and(|p| (from.source_word_distance(p) as i16) < 32)
                    }))
            {
                let id = unit.id;
                self.units[id.0] = unit;
                self.impact_from(
                    assets,
                    4,
                    to,
                    500,
                    (None, Some(self.units[id.0].owner)),
                    &mut rng,
                )?;
                self.release_after_impact(assets, id)?;
                *random = rng;
                return Ok(MoveResult {
                    arrived: true,
                    ..unchanged
                });
            }
            unit.motion.speed = Speed::default();
            if unit.movement_target == Some(Target::Cell(c)) {
                unit.movement_target = None;
            }
            if class != 4 {
                if let Some(building) = self.map.building_at(c) {
                    let id = unit.id;
                    // Source history is cleared before entering the building.
                    unit.motion.history = [None; 2];
                    self.units[id.0] = unit;
                    let to = self.enter_building_at(assets, id, building, candidate, &mut rng)?;
                    *random = rng;
                    return Ok(MoveResult {
                        from,
                        to,
                        arrived: true,
                        restored_ground: false,
                    });
                }
                // A valid BUILD marker can name a vacant admission.
                // A zero-health record still takes entry and retires the
                // actor before the ground-patch and coordinate stores.
                if self.building_marker_health(c) == Some(0) {
                    unit.motion.history = [None; 2];
                    let id = unit.id;
                    self.units[id.0] = unit;
                    self.release_unit(assets, id)?;
                    *random = rng;
                    return Ok(MoveResult {
                        arrived: true,
                        ..unchanged
                    });
                }
            }
            if unit.kind.id() != 25 {
                restored_ground = self.map.restore_patch(c, &assets.world_rules);
            }
        }
        unit.motion.previous_distance = Some(d);
        unit.location = UnitLocation::Deployed(to);
        let id = unit.id;
        if self.selection_marker_motion == Some(id) && !self.selection_marker_motion_held {
            self.selection_marker = Some((super::super::control::Selection::Unit(id), to));
        }
        self.units[id.0] = unit;
        self.register_field_at(assets, id, to)?;
        if restored_ground {
            let owner = self.units[id.0].owner;
            self.bloom(
                assets,
                c,
                Some(owner),
                super::super::combat::BloomMode::Burst,
                &mut rng,
            )?;
        }
        *random = rng;
        Ok(MoveResult {
            from,
            to,
            arrived,
            restored_ground,
        })
    }

    /// Move the unit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `magnitude` The magnitude used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the movement result and effects to observe, or a live-world error if the action cannot be resolved.
    pub fn move_unit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        magnitude: u16,
        random: &mut GameRandom,
    ) -> Result<MoveResult, LiveError> {
        let unit = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let from = unit.position().ok_or(LiveError::InvalidPosition)?;
        let class = assets.catalog.fields[unit.kind.id()].movement_class;
        let candidate = if class == 4 {
            assets
                .geometry
                .fixed_motion(from, magnitude, unit.heading())
        } else {
            from.wrapped_translation(unit.motion.ground_vector)
        };
        self.commit_movement(assets, unit, candidate, random)
    }

    /// Tick the motion.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the motion state observed during this tick, or a live-world error if the action cannot be resolved.
    pub fn tick_motion(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<MotionTick, LiveError> {
        self.tick_motion_inner::<false>(assets, id, random)
    }

    /// Inside FIELD the prefix already owns the world and RNG checkpoint.
    ///
    /// - `assets` Game rules and entity definitions.
    /// - `id` Actor to advance.
    /// - `random` Simulation random stream.
    ///
    /// Returns the movement outcome or a simulation error.
    pub(super) fn tick_motion_inner<const IN_FIELD: bool>(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<MotionTick, LiveError> {
        let mut unit = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let from = unit.position().ok_or(LiveError::InvalidPosition)?;
        let class = assets.catalog.fields[unit.kind.id()].movement_class;
        let proposal = unit.motion.propose_tick(&assets.geometry, from, class);
        match proposal {
            MotionProposal::Idle => {
                self.units[id.0] = unit;
                Ok(MotionTick::Idle)
            }
            MotionProposal::Turned(update) => {
                self.units[id.0] = unit;
                // The turn gate in the motion deadline invokes the same
                // mode-two observation refresh as an ordinary turn pass.
                if update.sector_changed {
                    self.refresh_field_visibility(assets, id)?;
                }
                self.refresh_unit_sprite(assets, id)?;
                Ok(MotionTick::Turned(update))
            }
            MotionProposal::Move { to, .. } => {
                // The original accumulator writes the residual phase after
                // the move child, including when arrival reset the speed.
                let phase = unit.motion.speed.phase;
                let report = if IN_FIELD {
                    self.commit_movement_inner(assets, unit, to, random)?
                } else {
                    self.commit_movement(assets, unit, to, random)?
                };
                if let Ok(u) = self.unit_mut(id) {
                    u.motion.speed.phase = phase;
                }
                Ok(MotionTick::Moved(report))
            }
        }
    }

    /// Turn the unit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the populated output array, or a live-world error if the action cannot be resolved.
    pub fn turn_unit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<[TurnUpdate; 2], LiveError> {
        let first = self.unit_mut(id)?.motion.primary.advance();
        if first.sector_changed {
            self.refresh_field_visibility(assets, id)?;
        }
        let u = self.unit_mut(id)?;
        let second = if assets.catalog.fields[u.kind.id()].stats.flags & 0x40 != 0 {
            u.motion.secondary.advance()
        } else {
            TurnUpdate::default()
        };
        if second.sector_changed {
            self.refresh_field_visibility(assets, id)?;
        }
        self.refresh_unit_sprite(assets, id)?;
        Ok([first, second])
    }
}
