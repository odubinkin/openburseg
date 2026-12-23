//! Movement and targeting orders issued by live entity scripts.

use super::*;

impl World {
    /// `UNIT[27]`: signed request clamp, scenario-linked reduction and
    /// the stride returned by the same tuning operation that sets motion.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `requested` The requested used by this operation.
    ///
    /// Returns the resulting byte, or a live-world error if the action cannot be resolved.
    pub fn set_script_speed(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        requested: i16,
    ) -> Result<u8, LiveError> {
        let u = self.unit_mut(id)?;
        let mut throttle = requested.clamp(0, 255) as u16;
        if u.scenario_linked {
            throttle = HealthRatio::from_raw(throttle).initial_health(192);
        }
        u.motion.speed = Speed::tune(
            assets.world_rules.fields[u.kind.id()].speed_coefficient,
            throttle,
        );
        Ok(u.motion.speed.stride)
    }

    /// `UNIT[48]`: only inline operands enable the two independent random
    /// motions. The argument selects the operation, not its origin.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `operand` The operand used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the random script destination if available, or an error if the operation fails.
    pub fn random_script_destination(
        &self,
        assets: &GameAssets,
        id: UnitId,
        operand: u16,
        random: &mut GameRandom,
    ) -> Result<Option<Target>, LiveError> {
        if operand_class(operand) != OperandClass::Inline {
            return Ok(None);
        }
        let origin = self
            .unit(id)
            .ok_or(LiveError::MissingUnit)?
            .position()
            .filter(|p| p.cell().is_some())
            .ok_or(LiveError::InvalidPosition)?;
        let mut trial = *random;
        let x = assets
            .geometry
            .random_motion(origin, 80, true, &mut trial)
            .cell()
            .ok_or(LiveError::InvalidPosition)?
            .x;
        let y = assets
            .geometry
            .random_motion(origin, 80, true, &mut trial)
            .cell()
            .ok_or(LiveError::InvalidPosition)?
            .y;
        *random = trial;
        Ok(Some(Target::Cell(Cell { x, y })))
    }

    /// Assignment probes FIELD and BUILD independently. A present FIELD
    /// record takes precedence even if its encoded identifier is zero.
    /// For movement only, a selector returning the actor itself leaves
    /// the inline operand unchanged.
    ///
    /// - `actor` The actor used by this operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `movement` Whether movement applies to this operation.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the inline assignment target if it is available.
    pub(in crate::world) fn inline_assignment_target(
        &self,
        actor: UnitId,
        target: Target,
        movement: bool,
        cell: Cell,
    ) -> Option<Target> {
        use super::super::map::FieldMarker;
        // Blind cell orders must never turn into tracking references through fog.
        if let Some(rules) = &self.skirmish {
            let owner = self.unit(actor)?.owner;
            if rules.sight[cell.index()] & (1 << owner.id()) == 0 {
                return Some(target);
            }
        }
        match self.map.at(cell).field_marker() {
            Some(FieldMarker::Issued(id)) if movement && id == actor => Some(target),
            Some(FieldMarker::Issued(id)) => {
                let target = Target::Unit(id);
                self.script_target_exists(target).then_some(target)
            }
            Some(FieldMarker::Unissued(_)) => self.unissued_field_target().map(Target::Unit),
            None => self
                .building_marker_target(cell)
                .map(Target::Building)
                .or(Some(target)),
        }
    }

    /// Assign the destination.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn assign_destination(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<(), LiveError> {
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?;
        // The shared destination procedure rejects an invalid operand
        // without touching the previous target. UNIT[5] has its own
        // invalid-operand clearing branch.
        let Some(mut target) = target.filter(|t| self.script_target_exists(*t)) else {
            return Ok(());
        };
        if actor.movement_target == Some(target) {
            return Ok(());
        }
        if let Some(c) = target.inline_cell() {
            let Some(resolved) = self.inline_assignment_target(id, target, true, c) else {
                let actor = self.unit_mut(id)?;
                actor.movement_target = None;
                actor.motion.route.clear();
                return Ok(());
            };
            target = resolved;
        }
        // The initial operand was valid, but inline resolution can encode
        // an inactive BUILD record. The source link helper checks status
        // again; the destination word itself is nevertheless stored.
        if let Target::Building(b) = target {
            if let Some(building) = self.allocated_building(b) {
                let a = self
                    .traversal_actor(assets, id, actor.movement_target)
                    .ok_or(LiveError::MissingUnit)?;
                let f = self
                    .script_facility(assets, b)
                    .ok_or(LiveError::InvalidPosition)?;
                let entry = super::super::traversal::building_entry(a, f);
                if (actor.owner == building.owner
                    && entry == super::super::traversal::Entry::Available)
                    || a.movement_class == 4
                {
                    self.link_facility(assets, id, b)?;
                }
            }
        }
        let u = self.unit_mut(id)?;
        u.movement_target = Some(target);
        u.motion.route.clear();
        Ok(())
    }

    /// `UNIT[5]` wraps the common destination procedure. Unlike player
    /// commands it preserves raw non-building harvester targets and
    /// refuses to replace a refinery's existing link.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn assign_script_destination(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<(), LiveError> {
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let Some(target) = target.filter(|t| self.script_target_exists(*t)) else {
            // 044D7E clears only the stored target. The route cache and
            // any already running short movement are not changed.
            self.unit_mut(id)?.movement_target = None;
            return Ok(());
        };
        if actor.kind.id() == 16 {
            match target {
                Target::Building(b) => {
                    if self.facility_link(b).is_some() {
                        return Ok(());
                    }
                }
                _ => {
                    let u = self.unit_mut(id)?;
                    u.movement_target = Some(target);
                    u.motion.route.clear();
                    return Ok(());
                }
            }
        }
        self.assign_destination(assets, id, Some(target))
    }

    /// Request the unit destination.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn request_unit_destination(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<(), LiveError> {
        self.assign_destination(assets, id, target)
    }

    /// `UNIT[51]`, source 045D6E. Iterate the live map allocation
    /// order, choose a free owned facility by rounded distance,
    /// issue order 1, then assign the facility through 047D18.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn route_to_idle_facility(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        kind: u16,
    ) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let from = u.script_position();
        let mut best = None;
        let mut distance = 0;
        for b in self.active_buildings() {
            if b.owner != u.owner
                || (kind != u16::MAX && b.kind.id() != usize::from(kind))
                || b.cargo_status != super::super::refinery::CargoStatus::Empty
                || b.access.occupant.is_some()
                || b.access.reserved_for.is_some()
            {
                continue;
            }
            let origin = super::super::geometry::Position {
                x: i32::from(b.origin.x) * 256,
                y: i32::from(b.origin.y) * 256,
            };
            let d = from.source_word_distance(origin).wrapping_add(128) >> 8;
            if distance == 0 || d < distance {
                best = Some(b.id);
                distance = d;
            }
        }
        let Some(b) = best else {
            return Ok(false);
        };
        self.request_combat_order(assets, id, 1)?;
        self.assign_destination(assets, id, Some(Target::Building(b)))?;
        Ok(true)
    }

    /// Reveal the unit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn reveal_unit(&mut self, assets: &GameAssets, id: UnitId) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.owner == self.mission.house {
            let radius = assets.world_rules.fields[u.kind.id()].sight;
            if radius > 0 {
                if let Some(c) = u.cell() {
                    self.reveal_radius(assets, c, radius)?;
                }
            }
        }
        self.publish_map_contacts(assets)?;
        Ok(())
    }

    /// Obtain the query unit with words for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `selector` The selector used by this operation.
    /// - `words` The words used by this operation.
    ///
    /// Returns the query unit with words if available, or an error if the operation fails.
    pub(in crate::world) fn query_unit_with_words(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        selector: i16,
        words: OperandWords,
    ) -> Result<Option<i16>, LiveError> {
        if selector == 6 {
            let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
            if u.kind.id() == 16 || u.home.is_none() {
                self.refresh_home(id)?;
            }
            return Ok(Some(words.encode(self.unit(id).unwrap().home, self)));
        }
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let meta = &assets.catalog.fields[u.kind.id()];
        let secondary = meta.stats.flags & 0x40 != 0;
        let axis = if secondary {
            u.motion.secondary
        } else {
            u.motion.primary
        };
        let value = match selector {
            0 => HealthRatio::scaled_fraction(meta.stats.max_health, u.health) as i16,
            1 => words.encode(
                u.movement_target.filter(|t| self.script_target_exists(*t)),
                self,
            ),
            2 => meta.attack_range.wrapping_shl(8) as i16,
            3 => match words {
                OperandWords::Entity => id.0 as i16,
                OperandWords::Admission => {
                    self.field_allocations
                        .issued_global_rank(id)
                        .expect("an allocated unit has an admission") as i16
                }
            },
            4 => i16::from(u.heading().units()),
            5 => words.encode(u.attack_target, self),
            7 => u.kind.id() as i16,
            8 => words.encode(
                (!u.combat.target_disabled).then_some(Target::Unit(id)),
                self,
            ),
            9 => i16::from(u.motion.speed.throttle),
            10 => i16::from(
                u.motion
                    .primary
                    .desired
                    .units()
                    .abs_diff(u.heading().units()),
            ),
            11 => i16::from(u.motion.destination.is_some()),
            13 => (meta.movement_flags & 4) as i16,
            14 => u.owner.id() as i16,
            16 => i16::from(axis.current.units()),
            17 => i16::from(axis.desired.units().abs_diff(axis.current.units())),
            18 => i16::from(secondary),
            // The scenario/visibility flags require the actual
            // corresponding state and are not guessed.
            12 => i16::from(u.combat.reload == 0),
            15 => i16::from(u.scenario_linked),
            // Source 045066 reads the historical observer bit, not
            // ownership, current shroud or an inferred sight predicate.
            19 => i16::from(self.field_observers(id).contains(self.mission.house)),
            _ => 0,
        };
        Ok(Some(value))
    }

    /// Request the turn.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `desired` The desired used by this operation.
    /// - `secondary` Whether secondary applies to this operation.
    ///
    /// Returns the corresponding facing direction, or a live-world error if the action cannot be resolved.
    pub fn request_turn(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        desired: Heading,
        secondary: bool,
    ) -> Result<Heading, LiveError> {
        let u = self.unit_mut(id)?;
        let axis = if secondary {
            &mut u.motion.secondary
        } else {
            &mut u.motion.primary
        };
        axis.request(
            desired,
            false,
            assets.catalog.fields[u.kind.id()].turn_rate_base,
        );
        Ok(axis.current)
    }

    /// Track the target.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn track_target(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<(), LiveError> {
        let Some(target) = target.filter(|t| self.script_target_exists(*t)) else {
            return Ok(());
        };
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let from = u.script_position();
        let dest = if u.motion.destination.is_none()
            || assets.catalog.fields[u.kind.id()].movement_flags & 0x8000 != 0
        {
            self.script_target_position(assets, target)
                .ok_or(LiveError::InvalidPosition)?
        } else {
            u.motion.destination.unwrap()
        };
        let angle = assets.geometry.bearing(from, dest);
        // The origin coordinate is also the source's absent short
        // destination; the direction request still executes.
        self.unit_mut(id)?.motion.destination = (dest != Position::default()).then_some(dest);
        self.request_turn(assets, id, angle, false)?;
        Ok(())
    }

    /// Obtain the aim ready for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the resulting signed 16-bit value, or a live-world error if the action cannot be resolved.
    pub fn aim_ready(&mut self, assets: &GameAssets, id: UnitId) -> Result<i16, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let meta = &assets.catalog.fields[u.kind.id()];
        if meta.movement_class != 4 && u.motion.destination.is_some() {
            return Ok(1);
        }
        let secondary = meta.stats.flags & 0x40 != 0;
        let axis = if secondary {
            u.motion.secondary
        } else {
            u.motion.primary
        };
        if axis.step != 0 {
            return Ok(1);
        }
        let Some(target) = u.attack_target.filter(|t| self.script_target_exists(*t)) else {
            return Ok(0);
        };
        let from = u.script_position();
        let to = self
            .script_target_position(assets, target)
            .ok_or(LiveError::InvalidPosition)?;
        let desired = assets.geometry.bearing(from, to);
        if desired == axis.current {
            return Ok(0);
        }
        self.request_turn(assets, id, desired, secondary)?;
        Ok(1)
    }

    /// Set the script attack target.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the script attack target if available, or an error if the operation fails.
    pub(in crate::world) fn set_script_attack_target(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<Option<Target>, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.kind.id() == 16 {
            return Ok(None);
        }
        let from = u.script_position();
        if u.kind.id() == 25 {
            if let Some(old) = u.attack_target {
                if old.inline_cell().is_some_and(|cell| {
                    from.cell() != Some(cell) || from.x % 128 != 0 || from.y % 128 != 0
                }) && u.movement_target == Some(old)
                {
                    return Ok(Some(old));
                }
            }
        }
        let Some(target) = target.filter(|t| self.script_target_exists(*t)) else {
            self.unit_mut(id)?.attack_target = None;
            return Ok(None);
        };
        let to = self
            .script_target_position(assets, target)
            .ok_or(LiveError::InvalidPosition)?;
        let angle = assets.geometry.bearing(from, to);
        let secondary = assets.catalog.fields[u.kind.id()].stats.flags & 0x40 != 0;
        let u = self.unit_mut(id)?;
        u.attack_target = Some(target);
        if !secondary {
            u.movement_target = Some(target);
            self.request_turn(assets, id, angle, false)?;
        }
        self.request_turn(assets, id, angle, true)?;
        Ok(Some(target))
    }

    /// The destination-approach callback can retry the same script
    /// instruction after a delay; near movement keeps subcell precision.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the script host response, or a live-world error if the action cannot be resolved.
    pub fn approach_target(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<HostReply, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let Some(target) = u.movement_target else {
            return Ok(HostReply::value(0));
        };
        let current = u.position().ok_or(LiveError::InvalidPosition)?;
        // UNIT[22] uses the stored operand, including the last coordinate
        // of a vacant admission and the current coordinate after reuse.
        let Some(to) = self.retained_operand_position(assets, target) else {
            return Ok(HostReply::value(0));
        };
        let facility_kind = match target {
            Target::Building(b) => self.building_operand_geometry(b).map(|(kind, _)| kind.id()),
            _ => None,
        };
        let to = to.translated(match facility_kind {
            Some(12) => Displacement { x: 256, y: 128 },
            Some(11) => Displacement { x: 224, y: 224 },
            _ => Displacement::default(),
        });
        let distance = current.source_word_distance(to) as i16;
        let meta = &assets.catalog.fields[u.kind.id()];
        if distance < 128 {
            let step = |from: i32, to: i32| {
                let delta = (to as i16).wrapping_sub(from as i16).clamp(-16, 16);
                i32::from(from as i16) + i32::from(delta)
            };
            let x = step(current.x, to.x);
            // The short step adds signed X to the combined coordinate.
            // Crossing zero borrows one subcell from Y.
            let y = step(current.y, to.y) + x.div_euclid(1 << 16);
            let next = Position {
                x: i32::from(x as i16),
                y: i32::from(y as i16),
            };
            // Mode-two refresh observes the position without moving map
            // occupancy, including when the script position is off-map.
            let u = self.unit_mut(id)?;
            u.motion.speed = Speed::default();
            u.location = UnitLocation::Deployed(next);
            self.refresh_field_visibility(assets, id)?;
            if distance <= 64 {
                self.unit_mut(id)?.location = UnitLocation::Deployed(to);
                self.refresh_field_visibility(assets, id)?;
                return Ok(HostReply::value(1));
            }
            return Ok(HostReply {
                reply: CallbackReply {
                    value: 0,
                    delay: Some(2),
                },
                retry: true,
                argument0: None,
            });
        }
        let desired = assets.geometry.bearing(current, to);
        let difference = desired.units().abs_diff(u.heading().units());
        let speed = HealthRatio::from_raw(u16::from(255 - difference))
            .initial_health((distance / 8).min(255) as u16);
        let u = self.unit_mut(id)?;
        u.motion
            .primary
            .request(desired, false, meta.turn_rate_base);
        u.motion.speed = Speed::tune(
            assets.world_rules.fields[u.kind.id()].speed_coefficient,
            speed,
        );
        self.refresh_field_visibility(assets, id)?;
        Ok(HostReply {
            reply: CallbackReply {
                value: 0,
                delay: Some((distance / 1024).max(1) as u16),
            },
            retry: true,
            argument0: None,
        })
    }

    /// Obtain the random idle for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn random_idle(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let class = assets.catalog.fields[self.unit(id).ok_or(LiveError::MissingUnit)?.kind.id()]
            .movement_class;
        let roll = random.range(0, 10);
        if class == 0 && roll > 8 {
            self.unit_mut(id)?.animation_frame = random.next_byte() & 63;
            self.refresh_field_visibility(assets, id)?;
        }
        if matches!(class, 0 | 1 | 3) && roll <= 2 {
            let secondary = random.next_byte() & 1 == 0;
            self.request_turn(
                assets,
                id,
                Heading::from_byte(random.next_byte()),
                secondary,
            )?; // coverage-exclude: The actor was just read and no intervening operation can release it.
        }
        Ok(())
    }

    /// Tick the unit animation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn tick_unit_animation(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.animation_delay != 0 {
            self.unit_mut(id)?.animation_delay -= 1;
            return Ok(());
        }
        let harvester = u.kind.id() == 16;
        let terrain = harvester
            && u.order == crate::mission::Order::Return
            && u.cell()
                .is_some_and(|c| matches!(self.map.spice_class(assets, c), 8 | 9));
        let heading = u.heading().octant() as u8;
        let secondary_admitted = self
            .map
            .sprite_publication(super::super::map::MissionSprite::Secondary(id))
            .is_some();
        let u = self.unit_mut(id)?;
        if harvester {
            if terrain {
                let frame = u.animation_frame.wrapping_add(1);
                u.animation_frame = if frame as i8 > 2 { 0 } else { frame };
                u.animation_delay = 1;
                if secondary_admitted && u.animation_frame < 3 {
                    u.spice.terrain_sprite.show(u.animation_frame * 8 + heading);
                }
            } else {
                u.spice.terrain_sprite.hide();
            }
            return Ok(());
        }
        let meta = &assets.catalog.fields[u.kind.id()];
        if meta.movement_class == 0 && u.motion.speed.stride != 0 && u.animation_frame < 128 {
            u.animation_frame = (u.animation_frame & 63) + 1;
            u.animation_delay = assets.world_rules.fields[u.kind.id()].walk_animation_ticks;
        }
        Ok(())
    }
}
