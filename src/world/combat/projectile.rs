//! Shared stock projectile constructor and bounded motion/impact pass.
use super::super::{
    geometry::Position,
    live::{LiveError, MotionTick, MoveResult, PendingEffect},
    motion::{MotionProposal, MotionState, Speed},
    scripts::{GameRandom, ScriptState},
    spice::HarvesterState,
    transport::TransportState,
    traversal::Target,
    Unit, UnitId, UnitLocation, World,
};
use super::{CombatState, FireAction, FireResult};
use crate::{
    assets::GameAssets,
    emc::Module,
    mission::{FieldKind, Heading, House},
};

/// The shot used by the projectile module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shot {
    /// The origin relative to which coordinates are interpreted.
    pub origin: Position,
    /// The entity, resource, or operation type.
    pub kind: FieldKind,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The strength stored for this shot.
    pub strength: u16,
    /// The selected entity, cell, or other target.
    pub target: Target,
    /// The source record or origin of the operation.
    pub source: Option<Target>,
    /// Whether heavy bullet applies to this shot.
    pub heavy_bullet: bool,
}

impl World {
    /// Source 047BCC assignment resolves occupied terrain and preserves
    /// the source's aircraft-eligibility and self-target rules.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn assign_combat_target(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<(), LiveError> {
        let p = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if p.kind.id() == 16 || target == p.attack_target {
            return Ok(());
        }
        // Assignment uses the script status, not the deployed-position gate.
        let Some(target) = target.filter(|t| self.script_target_exists(*t)) else {
            return Ok(());
        };
        if let Target::Unit(q) = target {
            if self
                .unit(q)
                .is_some_and(|u| assets.catalog.fields[u.kind.id()].movement_class == 4)
                && assets.catalog.fields[p.kind.id()].stats.flags & 0x1000 == 0
            {
                return Ok(());
            }
        }
        let mut resolved = match target.inline_cell() {
            Some(c) => self.inline_assignment_target(id, target, false, c),
            None => Some(target),
        };
        // The source compares encoded operands after occupancy conversion.
        // Two unencodable FIELD identities therefore compare equal too.
        let own = (!p.combat.target_disabled).then_some(Target::Unit(id));
        if resolved == own {
            resolved = Some(Target::Cell(p.script_position().wrapped_cell()));
        }
        let secondary = assets.catalog.fields[p.kind.id()].stats.flags & 0x40 != 0;
        let p = self.unit_mut(id)?;
        p.attack_target = resolved;
        if !secondary {
            p.movement_target = resolved;
            p.motion.route.clear();
        }
        Ok(())
    }
    /// Spawn the projectile.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `shot` The shot used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the projectile if available, or an error if the operation fails.
    pub fn spawn_projectile(
        &mut self,
        assets: &GameAssets,
        shot: Shot,
        random: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let k = shot.kind.id();
        if !(18..=24).contains(&k) || !self.category_space(shot.kind) {
            return Ok(None);
        }
        if !self.script_target_exists(shot.target) {
            return Ok(None);
        }
        let Some(target) = self.script_target_position(assets, shot.target) else {
            return Ok(None);
        };
        if shot.origin.cell().is_none() {
            return Err(LiveError::InvalidPosition);
        }
        let meta = &assets.catalog.fields[k];
        let direction = assets.geometry.bearing(shot.origin, target);
        let pos = if k <= 22 {
            shot.origin
        } else {
            assets.geometry.fixed_motion(
                assets
                    .geometry
                    .fixed_motion(shot.origin, 32, Heading::from_byte(0)),
                128,
                direction,
            )
        };
        let mut aim = target;
        let mut rng = *random;
        if k <= 22 && meta.movement_flags & 0x4000 != 0 {
            let magnitude = if rng.next_byte() & 15 != 0 {
                (shot.origin.source_word_distance(target) as i16 >> 8) as u16
            } else {
                u16::from(rng.next_byte())
            };
            aim = assets
                .geometry
                .random_motion(target, magnitude.wrapping_add(8), false, &mut rng);
        }
        let mut life = if k <= 22 || k == 24 {
            meta.attack_range as u8
        } else {
            0
        };
        if k <= 22
            && matches!(shot.target,Target::Unit(id) if self.unit(id).is_some_and(|u|assets.catalog.fields[u.kind.id()].movement_class==4))
        {
            life = life.wrapping_mul(2);
        }
        let command = self.spawn_order(assets, shot.owner, shot.kind);
        let program = assets
            .programs
            .get(&Module::Unit)
            .ok_or(LiveError::InvalidPosition)?;
        let (order, script) = ScriptState::dynamic_field(program, k, Some(command), shot.owner)
            .map_err(|_| LiveError::InvalidPosition)?;
        let mut motion = MotionState::new(direction);
        motion.destination = Some(aim);
        motion.history = [Some(pos); 2];
        motion.previous_distance = Some(0x7fff);
        motion.speed = Speed::tune(assets.world_rules.fields[k].speed_coefficient, 255);
        let id = UnitId(self.units.len());
        if !self.reserve_field(shot.kind, id) {
            // coverage-exclude-start: The earlier capacity check found a vacancy in the same pool, which has not changed.
            return Ok(None);
            // coverage-exclude-end
        }
        self.units.push(Unit {
            id,
            owner: shot.owner,
            kind: shot.kind,
            location: UnitLocation::Deployed(pos),
            health: shot.strength,
            motion,
            order,
            permanent_owner: shot.owner,
            control_timer: 0,
            birth_trait: false,
            scenario_linked: false,
            movement_target: None,
            attack_target: (k <= 22).then_some(shot.target),
            home: shot.source,
            spice: HarvesterState::default(),
            transport: TransportState::default(),
            combat: CombatState {
                reload: life,
                source: shot.source,
                heavy_bullet: shot.heavy_bullet,
                strong_projectile: k >= 23 && (shot.strength as i16) > 15,
                ..Default::default()
            },
            animation_frame: 0,
            animation_delay: 0,
            sprite: crate::battlefield::sprites::FieldSprite::initial(
                &assets.battlefield,
                shot.kind,
                shot.owner,
                direction,
            ),
            sprite_priority_class: assets
                .battlefield
                .sprites
                .constructor_class(&assets.battlefield, shot.kind),
            sprite_rough_marker: assets.world_rules.field_sprite_markers[shot.kind.id()],
            air_frame_alternate: false,
        });
        self.map
            .admit_field_sprites(&assets.battlefield, &self.units, &self.units[id.0], false);
        self.note_field_allocation(assets, shot.owner, shot.kind);
        self.scripts.units.insert(id, script);
        if k <= 22 {
            if let Some(sound) = meta.attack_sound {
                self.sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(sound));
            }
        }
        // An offset air launch may start outside the physical map. The
        // source tests the additive packed cell for reveal independently
        // of the actual subcell coordinate retained for flight.
        if k != 18 {
            if let Some(cell) = pos.impact_cell() {
                // A local campaign observes launch flashes. In a match only the
                // firing side and the attacked house participate, never a third seat.
                if self.skirmish.is_some() {
                    let victim = match shot.target {
                        Target::Unit(q) => self.unit(q).map(|u| u.owner),
                        Target::Building(b) => self.building(b).map(|b| b.owner),
                        _ => None,
                    };
                    for observer in [Some(shot.owner), victim].into_iter().flatten() {
                        let house = if observer == House::Fremen {
                            House::Atreides
                        } else {
                            observer
                        };
                        self.reveal_for_house(assets, house, cell, 2)?;
                    }
                } else if !self.field_observers(id).contains(self.mission.house) {
                    self.reveal_for_house(assets, self.mission.house, cell, 2)?;
                }
            }
        }
        *random = rng;
        Ok(Some(id))
    }
    /// `UNIT[8]`: preserve turning, range, cooldown and angle gates; only
    /// an actual allocated shot consumes the reload jitter and sound cue.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the fire unit if available, or an error if the operation fails.
    pub fn fire_unit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<Option<FireResult>, LiveError> {
        let p = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let Some(target) = p.attack_target.filter(|t| self.script_target_exists(*t)) else {
            return Ok(None);
        };
        let Some(pos) = p.position() else {
            return Ok(None);
        };
        let special = p.kind.id() == 25;
        let meta = &assets.catalog.fields[p.kind.id()];
        if !special && target == Target::Cell(pos.wrapped_cell()) {
            self.unit_mut(id)?.attack_target = None;
            self.assign_combat_target(assets, id, Some(target))?;
            return Ok(None);
        }
        let axis = if meta.stats.flags & 0x40 != 0 {
            p.motion.secondary
        } else {
            p.motion.primary
        };
        if !special
            && (meta.stats.flags & 0x40 != 0 || meta.movement_class != 4)
            && axis.current != axis.desired
        {
            return Ok(None);
        }
        let mut trial = self.clone();
        if let Some(c) = target.inline_cell() {
            if trial.map.at(c).has_registered_object() {
                trial.assign_combat_target(assets, id, Some(target))?;
            }
        }
        if p.combat.reload != 0 {
            *self = trial;
            return Ok(None);
        }
        let aim = trial
            .script_target_position(assets, target)
            .ok_or(LiveError::InvalidPosition)?;
        let distance = trial
            .attack_distance(assets, pos, target)
            .ok_or(LiveError::InvalidPosition)?;
        if (distance as u16 as i16) > (meta.attack_range.wrapping_shl(8) as i16) {
            *self = trial;
            return Ok(None);
        }
        let mut difference = axis
            .current
            .units()
            .abs_diff(assets.geometry.bearing(pos, aim).units());
        if meta.movement_class == 4 {
            difference >>= 3
        }
        if matches!(target,Target::Unit(q) if trial.unit(q).is_some_and(|u|assets.catalog.fields[u.kind.id()].movement_class==4))
        {
            difference = 0
        }
        if !special && difference >= 8 {
            *self = trial;
            return Ok(None);
        }
        let Some(mut weapon) = meta.projectile else {
            *self = trial;
            return Ok(None);
        };
        if weapon == 25 {
            let mut rng = *random;
            let victim = trial.worm_bite(assets, id, target)?;
            let reload = trial.finish_fire(assets, id, &p, &mut rng)?;
            trial.refresh_field_visibility(assets, id)?;
            *self = trial;
            *random = rng;
            return Ok(Some(FireResult {
                action: FireAction::WormBite { victim },
                reload,
            }));
        }
        let mut strength = meta.attack_strength;
        let mut sound = meta.attack_sound;
        if matches!(p.kind.id(), 3 | 5) {
            if distance as u16 as i16 > 512 {
                weapon = 22;
                sound = Some(42);
            }
            if p.owner == House::Fremen {
                strength = strength.wrapping_shl(2);
            }
        }
        if weapon == 22 {
            strength = strength.wrapping_sub((strength as i16 >> 2) as u16);
        }
        let kind = FieldKind::from_id(weapon).map_err(|_| LiveError::InvalidPosition)?;
        let mut rng = *random;
        let Some(projectile) = trial.spawn_projectile(
            assets,
            Shot {
                origin: pos,
                kind,
                owner: p.owner,
                strength,
                target,
                source: trial
                    .script_target_exists(Target::Unit(id))
                    .then_some(Target::Unit(id)),
                heavy_bullet: weapon == 23 && matches!(p.kind.id(), 9..=11),
            },
            &mut rng,
        )?
        else {
            *self = trial;
            *random = rng;
            return Ok(None);
        };
        if let Some(sound) = sound {
            trial
                .sound_cues
                .push(crate::audio::dispatch::Cue::Effect(sound));
        }
        trial.expire_control(assets, id, 20)?;
        if weapon == 23 && matches!(p.kind.id(), 9 | 10) {
            trial.unit_mut(id)?.combat.firing = true;
            trial.publish_firing_sprite(assets, id)?;
        }
        if trial.unit(id).is_some_and(|u| u.combat.guard_after_fire) {
            trial.unit_mut(id)?.combat.guard_after_fire = false;
            trial.request_combat_order(assets, id, 3)?;
        }
        let reload = trial.finish_fire(assets, id, &p, &mut rng)?;
        trial.refresh_field_visibility(assets, id)?;
        *self = trial;
        *random = rng;
        Ok(Some(FireResult {
            action: FireAction::Projectile(projectile),
            reload,
        }))
    }

    /// Finish the fire.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `before` The before used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the resulting byte, or a live-world error if the action cannot be resolved.
    fn finish_fire(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        before: &Unit,
        rng: &mut GameRandom,
    ) -> Result<u8, LiveError> {
        let meta = &assets.catalog.fields[before.kind.id()];
        let actor = self.unit_mut(id)?;
        let alternate =
            meta.movement_flags & 0x400 != 0 && before.health > meta.stats.max_health / 2;
        actor.combat.alternate_reload = alternate && !actor.combat.alternate_reload;
        let reload = if actor.combat.alternate_reload {
            5
        } else {
            meta.reload_base.wrapping_mul(2) as u8
        };
        actor.combat.reload = reload.wrapping_add(rng.next_byte() & 1);
        Ok(actor.combat.reload)
    }

    /// The source special weapon swallows a field actor outright, not
    /// via the projectile pool or ordinary score-producing damage path.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the worm bite if available, or an error if the operation fails.
    fn worm_bite(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        target: Target,
    ) -> Result<Option<UnitId>, LiveError> {
        let worm = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let pos = worm.position().ok_or(LiveError::InvalidPosition)?;
        let victim = match target {
            Target::Unit(q) if q != id => Some(q),
            // The source field-only lookup returns no victim for inline
            // coordinates or buildings, but the bite still spends a meal.
            Target::Cell(_) | Target::Point(_) | Target::Building(_) => None,
            // Stock ranking gives type 25 a zero score; its other
            // script target is an inline home cell.
            _ => return Err(LiveError::Pending(PendingEffect::Projectile)),
        };
        self.refresh_field_visibility(assets, id)?;
        self.map.unregister_live(&worm, assets);
        if let Some(q) = victim {
            // Swallowing clears the selected actor before the common death
            // gate, so that gate cannot cancel the current cursor mode.
            if self.command_unit == Some(q) {
                self.command_unit = None;
            }
            self.disable_owned_dying_target(assets, q)?;
            self.forget_field_visibility(&assets.world_rules, q);
            self.release_unit(assets, q)?;
        }
        self.emit_impact(
            assets,
            assets.catalog.fields[25].impact_effect.unwrap_or(13),
            pos,
            0,
        );
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Effect(63));
        let left = {
            let u = self.unit_mut(id)?;
            u.combat.worm_meals_remaining = u.combat.worm_meals_remaining.saturating_sub(1);
            u.combat.worm_meals_remaining
        };
        self.register_field_at(assets, id, pos)?;
        if left == 0 {
            self.request_combat_order(assets, id, 10)?;
        }
        Ok(victim)
    }

    /// One projectile motion-cadence pass, including residual phase and
    /// lifetime steering. All impact effects are committed atomically.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the motion state observed during this tick, or a live-world error if the action cannot be resolved.
    pub fn tick_projectile(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<MotionTick, LiveError> {
        let mut trial = self.clone();
        let mut rng = *random;
        let out = trial.projectile_tick_inner(assets, id, &mut rng)?;
        trial.tick_field_reload(assets, id);
        *self = trial;
        *random = rng;
        Ok(out)
    }
    /// Obtain the projectile tick inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the motion state observed during this tick, or a live-world error if the action cannot be resolved.
    fn projectile_tick_inner(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        rng: &mut GameRandom,
    ) -> Result<MotionTick, LiveError> {
        let mut u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let k = u.kind.id();
        if !(18..=24).contains(&k) {
            return Err(LiveError::InvalidPosition);
        }
        let from = u.position().ok_or(LiveError::InvalidPosition)?;
        let meta = &assets.catalog.fields[k];
        let proposal = u.motion.propose_tick(&assets.geometry, from, 4);
        let mut result = MotionTick::Idle;
        if let MotionProposal::Move { to, .. } = proposal {
            if to != from {
                let Some(c) = to.cell() else {
                    self.release_unit(assets, id)?;
                    return Ok(MotionTick::Moved(MoveResult {
                        from,
                        to: from,
                        arrived: true,
                        restored_ground: false,
                    }));
                };
                let mut terrain = self.map.spice_class(assets, c);
                let distance = to.distance(u.motion.destination.unwrap_or_default());
                let reached =
                    distance <= 12 || u.motion.previous_distance.is_some_and(|old| distance > old);
                if k == 24 {
                    let strength = ((u.health as i16 >> 2) + 1) as u16;
                    if self.map.at(c).has_field_object() {
                        if let Some(q) = self.map.field_at(c) {
                            if self.unit(q).is_some_and(|v| {
                                assets.catalog.fields[v.kind.id()].movement_flags & 8 == 0
                            }) {
                                self.damage_unit_inner(assets, q, strength, false, rng)?;
                            }
                        }
                    } else {
                        self.damage_registered_building(assets, c, strength)?;
                    }
                    let set_strength_flag = (meta.attack_strength as i16 >> 1) > u.health as i16;
                    u.combat.strong_projectile |= set_strength_flag;
                    u.health = u.health.wrapping_sub(1);
                    let expired = u.health == 0 || u.combat.reload == 0;
                    if expired {
                        self.release_after_impact(assets, id)?;
                    }
                    if self.unit(id).is_none() {
                        // Strength and the final move stores belong to the
                        // retained record. Terminal removal clears the
                        // strength flag, even after a nested release.
                        let retired = &mut self.units[id.0];
                        retired.health = u.health;
                        retired.combat.strong_projectile = !expired && set_strength_flag;
                        retired.location = UnitLocation::Released(to);
                        retired.motion.previous_distance = Some(distance);
                        retired.motion.destination = u.motion.destination;
                        return Ok(MotionTick::Moved(MoveResult {
                            from,
                            to,
                            arrived: false,
                            restored_ground: false,
                        }));
                    }
                } else {
                    if k == 23 && matches!(terrain, 6 | 11 | 12) {
                        let owned = matches!(terrain, 11 | 12)
                            && matches!(u.combat.source, Some(Target::Building(_)))
                            && self.map.at(c).owner == Some(u.owner);
                        if !owned {
                            // Terrain collision commits the contact coordinate
                            // before damage and final release. The radial
                            // transaction observes the live projectile there.
                            u.location = UnitLocation::Deployed(to);
                            u.air_frame_alternate = !u.air_frame_alternate;
                            self.units[id.0] = u.clone();
                            self.impact_inner(
                                assets,
                                u16::from(u.combat.heavy_bullet),
                                to,
                                u.health,
                                u.combat.source,
                                rng,
                            )?;
                            self.release_after_impact(assets, id)?;
                            return Ok(MotionTick::Moved(MoveResult {
                                from,
                                to,
                                arrived: true,
                                restored_ground: false,
                            }));
                        }
                        terrain = 0;
                    }
                    if k == 23 && terrain == 14 {
                        // Commit the frame toggle before bloom resolves the FIELD
                        // marker: it can retire this projectile. No position is stored.
                        u.air_frame_alternate = !u.air_frame_alternate;
                        self.units[id.0] = u;
                        self.bloom(assets, c, None, super::BloomMode::Burst, rng)?;
                        return Ok(MotionTick::Moved(MoveResult {
                            from,
                            to: from,
                            arrived: true,
                            restored_ground: false,
                        }));
                    }
                    if reached && meta.movement_flags & 2 != 0 && (u.combat.reload == 0 || k == 20)
                    {
                        if k == 18 {
                            for off in assets.world_rules.missile_offsets {
                                // Source signed low-axis addition may borrow
                                // into the high coordinate at a map boundary.
                                let x = to.x + off.x;
                                let y = to.y + off.y + (x >> 16);
                                let pos = Position { x: x & 65535, y };
                                self.impact_inner(
                                    assets,
                                    meta.impact_effect.unwrap_or(11),
                                    pos,
                                    200,
                                    None,
                                    rng,
                                )?;
                                self.terrain_impact(assets, pos, rng)?;
                            }
                            self.sound_cues
                                .push(crate::audio::dispatch::Cue::Effect(14));
                        } else if meta.impact_effect.is_some() {
                            if terrain == 14 {
                                self.bloom(assets, c, None, super::BloomMode::Burst, rng)?;
                            }
                            if meta.movement_flags & 0x800 != 0
                                && from.impact_cell().is_some_and(|old| {
                                    !self.map.at(old).has_field_registration()
                                        && self.map.spice_class(assets, old) == 0
                                })
                            {
                                self.impact_inner(assets, 8, to, u.health, u.combat.source, rng)?;
                                if k != 23 || u.combat.heavy_bullet {
                                    self.terrain_impact(assets, to, rng)?;
                                }
                            } else if k == 21 {
                                self.control_impact(assets, 7, to, u.owner, &mut *rng)?;
                            } else if matches!(k, 19 | 22) {
                                self.impact_inner(
                                    assets,
                                    if k == 22 { 2 } else { 3 },
                                    to,
                                    u.health,
                                    u.combat.source,
                                    rng,
                                )?;
                                self.terrain_impact(assets, to, rng)?;
                            } else {
                                let pos = Self::scatter_impact(assets, to, rng);
                                let effect = u16::from(u.combat.heavy_bullet);
                                self.impact_inner(
                                    assets,
                                    effect,
                                    pos,
                                    u.health,
                                    u.combat.source,
                                    rng,
                                )?;
                                if effect == 1 {
                                    self.terrain_impact(assets, pos, rng)?;
                                }
                            }
                        }
                        self.release_after_impact(assets, id)?;
                        return Ok(MotionTick::Moved(MoveResult {
                            from,
                            to: from,
                            arrived: true,
                            restored_ground: false,
                        }));
                    }
                }
                u.location = UnitLocation::Deployed(to);
                u.motion.previous_distance = Some(distance);
                u.air_frame_alternate = !u.air_frame_alternate;
                result = MotionTick::Moved(MoveResult {
                    from,
                    to,
                    arrived: false,
                    restored_ground: false,
                });
            }
        }
        self.units[id.0] = u;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{Cell, HealthRatio, MissionDefinition, Order, Setup, UnitSpawn},
        test_fixtures,
    };

    #[test]
    fn sandworm_bite_spends_its_last_meal_without_allocating_a_projectile() {
        let mut assets = test_fixtures::assets();
        let kind = FieldKind::from_id(25).unwrap();
        assets.catalog.fields[kind.id()].projectile = Some(25);
        let house = House::Atreides;
        let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
        let attacker = Cell { x: 22, y: 26 };
        let defender = Cell { x: 23, y: 26 };
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner: House::Ordos,
            kind,
            cell: attacker,
            health: HealthRatio::from_raw(256),
            heading: Heading::from_byte(0),
            order: Order::Guard,
        }));
        let mut world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let worm = world
            .units()
            .iter()
            .find(|unit| unit.kind == kind)
            .unwrap()
            .id;
        let victim = world.map.at(defender).unit.unwrap();
        let initial_count = world.units().len();
        let mut random = GameRandom::new([19, 141, 58]);
        let before = random;
        world.unit_mut(worm).unwrap().attack_target = Some(Target::Unit(worm));
        assert_eq!(
            world.fire_unit(&assets, worm, &mut random),
            Err(LiveError::Pending(PendingEffect::Projectile))
        );
        assert_eq!(random, before);
        assert_eq!(world.unit(worm).unwrap().combat.worm_meals_remaining, 3);

        let mut miss = world.clone();
        miss.unit_mut(worm).unwrap().attack_target = Some(Target::Cell(attacker));
        let fire = miss.fire_unit(&assets, worm, &mut random).unwrap().unwrap();
        assert_eq!(fire.action, FireAction::WormBite { victim: None });
        assert_eq!(fire.script_delay(), Some(12));
        assert_eq!(miss.unit(worm).unwrap().combat.worm_meals_remaining, 2);

        let unit = world.unit_mut(worm).unwrap();
        unit.attack_target = Some(Target::Unit(victim));
        unit.combat.worm_meals_remaining = 1;
        world.command_unit = Some(victim);
        let fire = world
            .fire_unit(&assets, worm, &mut random)
            .unwrap()
            .unwrap();
        assert_eq!(
            fire.action,
            FireAction::WormBite {
                victim: Some(victim)
            }
        );
        assert_eq!(fire.projectile(), None);
        assert_eq!(world.units().len(), initial_count);
        assert!(world.unit(victim).is_none());
        assert_eq!(world.command_unit, None);
        assert_eq!(world.unit(worm).unwrap().combat.worm_meals_remaining, 0);
        assert_eq!(world.unit(worm).unwrap().order, Order::Hunt);
        assert_eq!(world.unit(worm).unwrap().cell(), Some(attacker));
    }
}

#[cfg(test)]
mod flight_tests {
    use super::*;
    use crate::{audio::dispatch::Cue, mission::Cell, test_fixtures};

    fn launch(
        world: &mut World,
        assets: &GameAssets,
        random: &mut GameRandom,
        kind: u16,
        from: Position,
        target: Target,
        strength: u16,
    ) -> UnitId {
        world
            .spawn_projectile(
                assets,
                Shot {
                    origin: from,
                    kind: FieldKind::from_id(kind).unwrap(),
                    owner: House::Atreides,
                    strength,
                    target,
                    source: None,
                    heavy_bullet: true,
                },
                random,
            )
            .unwrap()
            .unwrap()
    }

    pub(super) fn contact(world: &mut World, assets: &GameAssets, id: UnitId) -> Position {
        let projectile = world.unit_mut(id).unwrap();
        let position = projectile.position().unwrap();
        projectile.combat.reload = 0;
        projectile.motion.previous_distance = Some(0);
        projectile.motion.speed.phase = 2;
        let mut motion = projectile.motion.clone();
        match motion.propose_tick(&assets.geometry, position, 4) {
            MotionProposal::Move { to, .. } => to,
            other => panic!("expected flight pulse, got {other:?}"), // coverage-exclude: This diagnostic runs only when the test fails.
        }
    }

    #[test]
    fn projectile_assignment_filters_aircraft_and_preserves_secondary_movement() {
        let mut assets = test_fixtures::assets();
        let house = House::Atreides;
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        let cell = Cell { x: 23, y: 26 };
        let attacker = world.map.at(cell).unit.unwrap();
        let aircraft = world
            .create_transport_actor(
                &assets,
                House::Ordos,
                FieldKind::from_id(0).unwrap(),
                UnitLocation::Deployed(Position::center(Cell { x: 27, y: 26 })),
                Heading::from_byte(63),
                &mut GameRandom::new([38, 72, 169]),
            )
            .unwrap()
            .unwrap();
        let waypoint = Target::Cell(Cell { x: 25, y: 30 });
        world.unit_mut(attacker).unwrap().movement_target = Some(waypoint);
        world
            .assign_combat_target(&assets, attacker, Some(Target::Unit(aircraft)))
            .unwrap();
        assert_eq!(world.unit(attacker).unwrap().attack_target, None);
        assets.catalog.fields[9].stats.flags |= 0x1040;
        world
            .assign_combat_target(&assets, attacker, Some(Target::Unit(aircraft)))
            .unwrap();
        assert_eq!(
            world.unit(attacker).unwrap().attack_target,
            Some(Target::Unit(aircraft))
        );
        assert_eq!(
            world.unit(attacker).unwrap().movement_target,
            Some(waypoint)
        );

        let mut random = GameRandom::new([27, 125, 198]);
        let rocket = launch(
            &mut world,
            &assets,
            &mut random,
            19,
            Position::center(cell),
            Target::Unit(aircraft),
            9,
        );
        assert_eq!(
            world.unit(rocket).unwrap().combat.reload,
            2 * assets.catalog.fields[19].attack_range as u8
        );
        world
            .assign_combat_target(&assets, attacker, Some(Target::Unit(attacker)))
            .unwrap();
        assert_eq!(
            world.unit(attacker).unwrap().attack_target,
            Some(Target::Cell(cell))
        );
        assert_eq!(
            world.unit(attacker).unwrap().movement_target,
            Some(waypoint)
        );
    }

    #[test]
    fn flight_impacts_dispatch_by_weapon_and_release_the_projectile() {
        let assets = test_fixtures::assets();
        let house = House::Atreides;
        let from = Position::center(Cell { x: 30, y: 39 });
        let target = Target::Cell(Cell { x: 37, y: 39 });
        for (kind, effect) in [(18, 2), (19, 3), (20, 1), (21, 7), (22, 2), (23, 1)] {
            let mut world = World::from_assets(&assets, house, 1).unwrap();
            let mut random = GameRandom::new([17, 73, 212]);
            let id = launch(&mut world, &assets, &mut random, kind, from, target, 8);
            let to = contact(&mut world, &assets, id);
            let cell = to.cell().unwrap();
            world.map.at_mut(cell).ground = 5;
            world.map.at_mut(cell).overlay = 0;
            let tick = world.tick_projectile(&assets, id, &mut random).unwrap();
            assert!(
                matches!(tick, MotionTick::Moved(MoveResult { arrived: true, .. })),
                "kind {kind}" // coverage-exclude: This diagnostic runs only when the test fails.
            );
            assert!(world.unit(id).is_none(), "kind {kind}");
            assert_eq!(
                world.impact_cues.last().unwrap().effect,
                effect,
                "kind {kind}" // coverage-exclude: This diagnostic runs only when the test fails.
            );
            if kind == 18 {
                assert_eq!(world.impact_cues.len(), 17);
                assert!(world.sound_cues.contains(&Cue::Effect(14)));
            }
        }
    }

    #[test]
    fn bullet_collides_with_rough_terrain_and_bloom_keeps_its_previous_position() {
        let assets = test_fixtures::assets();
        let from = Position::center(Cell { x: 30, y: 39 });
        let target = Target::Cell(Cell { x: 37, y: 39 });
        for (ground, retires) in [(100, true), (143, false)] {
            let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
            let mut random = GameRandom::new([17, 73, 212]);
            let id = launch(&mut world, &assets, &mut random, 23, from, target, 29);
            let origin = world.unit(id).unwrap().position().unwrap();
            let to = contact(&mut world, &assets, id);
            let cell = to.cell().unwrap();
            world.map.at_mut(cell).ground = ground;
            world.map.at_mut(cell).overlay = 0;
            let tick = world.tick_projectile(&assets, id, &mut random).unwrap();
            assert!(matches!(
                tick,
                MotionTick::Moved(MoveResult { arrived: true, .. })
            ));
            if retires {
                assert!(world.unit(id).is_none());
            } else {
                let projectile = world.unit(id).unwrap();
                assert_eq!(projectile.position(), Some(origin));
                assert!(projectile.air_frame_alternate);
                assert_ne!(world.map.at(cell).ground, 143);
            }
        }
    }

    #[test]
    fn sonic_round_damages_ground_registration_before_its_last_pulse_retires() {
        let mut assets = test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let from = Position::center(Cell { x: 30, y: 39 });
        let target = Target::Cell(Cell { x: 37, y: 39 });
        let mut random = GameRandom::new([17, 73, 212]);
        let id = launch(&mut world, &assets, &mut random, 24, from, target, 20);
        let to = contact(&mut world, &assets, id);
        let cell = to.cell().unwrap();
        let victim = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
        let before = world.unit(victim).unwrap().health;
        world.map.at_mut(cell).unit = Some(victim);
        let mut shielded = world.clone();
        let mut shielded_random = random;
        let kind = world.unit(victim).unwrap().kind.id();
        let movement_flags = assets.catalog.fields[kind].movement_flags;
        assets.catalog.fields[kind].movement_flags |= 8;
        let tick = shielded
            .tick_projectile(&assets, id, &mut shielded_random)
            .unwrap();
        assert!(
            matches!(tick, MotionTick::Moved(MoveResult { to: end, arrived: false, .. }) if end == to)
        );
        assert_eq!(shielded.unit(victim).unwrap().health, before);
        assert!(shielded.unit(id).is_none());
        assets.catalog.fields[kind].movement_flags = movement_flags;

        let tick = world.tick_projectile(&assets, id, &mut random).unwrap();
        assert!(
            matches!(tick, MotionTick::Moved(MoveResult { to: end, arrived: false, .. }) if end == to)
        );
        assert_eq!(world.unit(victim).unwrap().health, before - 6);
        assert!(world.unit(id).is_none());
        assert_eq!(world.issued_unit(id).unwrap().health, 19);
        assert_eq!(
            world.issued_unit(id).unwrap().location,
            UnitLocation::Released(to)
        );
    }
}

#[cfg(test)]
mod firing_tests;
