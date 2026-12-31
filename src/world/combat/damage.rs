//! Source damage is separate from final release. Suspended cargo retains
//! its logical identity; no raw pool slot is reused after removal.
mod impact;
mod release;
mod structure;

use super::super::{
    allocation::{ActiveRosterCursor, FieldPresence, MapAdmission},
    geometry::Position,
    live::{LiveError, PendingEffect},
    map::FieldMarker,
    motion::Speed,
    refinery::CargoStatus,
    scripts::{GameRandom, ScriptState},
    traversal::Target,
    BuildingId, Category, Unit, UnitId, UnitLocation, World,
};
use super::{BloomMode, ImpactCue};
use crate::{
    assets::GameAssets,
    emc::{Module, Vm},
    mission::{BuildingKind, Cell, FieldKind, Heading, HealthRatio, House, Order},
};

impl ImpactCue {
    /// Resolve a visible impact through the same local sound table in live and replica play.
    ///
    /// - `effect` visual impact effect ID.
    ///
    /// Returns a sound event ID when this effect has a mapped cue.
    pub fn sound_event(effect: u16) -> Option<u16> {
        match effect {
            1 => Some(41),
            2 => Some(50),
            3 => Some(49),
            4 => Some(56),
            8 | 19 => Some(57),
            13 => Some(63),
            14 | 18 => Some(51),
            _ => None,
        }
    }
}

impl World {
    /// Award a multiplayer kill only to an opposing house.
    ///
    /// - `attacker` House responsible for the hit, when known.
    /// - `victim` House that owned the destroyed unit.
    fn credit_unit_kill(&mut self, attacker: Option<House>, victim: House) {
        if let (Some(net), Some(house)) = (&mut self.skirmish, attacker.filter(|&h| h != victim)) {
            let count = &mut net.unit_kills[house.id()];
            *count = count.saturating_add(1);
        }
    }

    /// Select one of four impact displacements in logical subcell units.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `pos` The position used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the scatter impact.
    pub fn scatter_impact(assets: &GameAssets, pos: Position, random: &mut GameRandom) -> Position {
        pos.translated(assets.world_rules.scatter_offsets[usize::from(random.range(0, 3))])
    }
    /// Push the impact.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cue` The cue used by this operation.
    fn push_impact(&mut self, assets: &GameAssets, cue: ImpactCue) {
        self.map
            .refresh_field_keys(&assets.battlefield, &self.units);
        self.impact_cues.push(cue);
        self.map.start_sprite_animation(&assets.battlefield, cue);
    }

    /// Emit the impact.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `effect` The effect used by this operation.
    /// - `pos` The position used by this operation.
    /// - `amount` Quantity to apply to the current record or balance.
    pub(in crate::world) fn emit_impact(
        &mut self,
        assets: &GameAssets,
        effect: u16,
        pos: Position,
        amount: u16,
    ) {
        self.push_impact(
            assets,
            ImpactCue {
                effect,
                position: pos,
                owner: if effect == 19 {
                    House::Harkonnen
                } else {
                    House::Fremen
                },
                duration: (effect == 6).then_some(amount),
            },
        );
        if let Some(code) = ImpactCue::sound_event(effect) {
            self.sound_cues
                .push(crate::audio::dispatch::Cue::Effect(code))
        }
    }
    /// Prepare a new UNIT context before changing any live reservations.
    /// A failed asset/context lookup must not leave a half-applied order.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `order` The order to assign or inspect.
    ///
    /// Returns the resulting `ScriptState`, or a live-world error if the action cannot be resolved.
    fn prepare_unit_order(
        &self,
        assets: &GameAssets,
        id: UnitId,
        order: Order,
    ) -> Result<ScriptState, LiveError> {
        let kind = self.unit(id).ok_or(LiveError::MissingUnit)?.kind.id();
        let program = assets
            .programs
            .get(&Module::Unit)
            .ok_or(LiveError::InvalidPosition)?;
        let mut vm = self
            .scripts
            .units
            .get(&id)
            .map(|s| s.vm.clone())
            .unwrap_or_else(|| Vm::inactive(Module::Unit));
        vm.restart(program, kind)
            .map_err(|_| LiveError::InvalidPosition)?;
        vm.registers[0] = order as i16;
        Ok(ScriptState { vm, delay: 0 })
    }
    /// Source order requests may defer while a short move is active.
    /// A new context takes effect only after the current host callback.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `command` The command to execute or queue.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn request_combat_order(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        command: u16,
    ) -> Result<(), LiveError> {
        self.dispatch_combat_order(assets, id, command).map(|_| ())
    }

    /// Report whether the request replaced the live script context.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `command` The command to execute or queue.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn dispatch_combat_order(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        command: u16,
    ) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        if matches!(u.order, Order::Hunt | Order::ScriptOnly) || command == u16::MAX {
            return Ok(false);
        }
        let command = if u.owner == House::Fremen && command == 3 {
            11
        } else {
            command
        };
        let Ok(order) = Order::from_id(command) else {
            return Ok(false);
        };
        // A zero-class command is deferred while a short movement is
        // retained. Orders 10 and 13 always enter immediately. Prepare
        // a replacement context only for the immediate branch.
        let deferred =
            !matches!(order, Order::Hunt | Order::ScriptOnly) && u.motion.destination.is_some();
        let replacement = if deferred {
            None
        } else {
            Some(self.prepare_unit_order(assets, id, order)?)
        };
        // The refinery unlink precedes both the queued and immediate
        // transition; locked/disabled commands returned before this.
        if u.kind.id() == 16
            && matches!(u.transport.link, Some(Target::Building(b))
                if self.buildings.get(b.0).is_some_and(|b| b.kind.id() == 12))
        {
            self.unlink_transport(assets, id);
        }
        let actor = self.unit_mut(id)?;
        if let Some(state) = replacement {
            actor.order = order;
            actor.combat.queued_order = None;
            actor.motion.destination = None;
            self.scripts.units.insert(id, state);
        } else {
            actor.combat.queued_order = Some(order);
            return Ok(false);
        }
        Ok(true)
    }

    /// FIELD consumes a queued order only after the current UNIT pass
    /// and only once the active short movement is finished. Re-enter
    /// the regular order dispatcher: a locked death/script action may
    /// reject the request, but the queued slot is still consumed.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn finish_queued_order(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        let Some(u) = self.unit(id).filter(|u| u.motion.destination.is_none()) else {
            return Ok(());
        };
        if let Some(order) = u.combat.queued_order {
            self.request_combat_order(assets, id, order as u16)?;
            self.unit_mut(id)?.combat.queued_order = None;
        }
        Ok(())
    }
    /// Obtain the explosion chain for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn explosion_chain(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        let p = w
            .unit(id)
            .and_then(|u| u.position())
            .ok_or(LiveError::InvalidPosition)?;
        let attacker = w.unit(id).map(|u| u.owner);
        let first = u16::from(rng.range(25, 50));
        w.impact_from(assets, 11, p, first, (None, attacker), &mut rng)?;
        let mut strength = 1u16;
        for _ in 0..7 {
            strength = strength.wrapping_add(u16::from(rng.range(10, 25)));
            let mut x = i32::from(rng.range(3, 10)) * 16;
            if rng.next_byte() & 1 != 0 {
                x = -x
            }
            let mut y = i32::from(rng.range(3, 10)) * 16;
            if rng.next_byte() & 1 == 0 {
                y = -y
            }
            let pos = Position {
                x: (p.x + x).rem_euclid(65536),
                y: p.y + y + if x < 0 { -1 } else { 0 },
            };
            w.impact_from(assets, 6, pos, strength, (None, attacker), &mut rng)?;
        }
        w.terrain_impact(assets, p, &mut rng)?;
        w.camera_effects.request_shake(16);
        w.feedback(
            self.unit(id).map(|u| u.owner),
            p.cell(),
            crate::network::Cue::Shake(16),
        );
        *self = w;
        *random = rng;
        Ok(())
    }

    /// Obtain the damage unit for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `amount` Quantity to apply to the current record or balance.
    /// - `effects` Whether effects applies to this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn damage_unit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        amount: u16,
        effects: bool,
        random: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        let dead = w.damage_unit_inner(assets, id, amount, effects, None, &mut rng)?;
        *self = w;
        *random = rng;
        Ok(dead)
    }
    /// Obtain the damage unit inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `amount` Quantity to apply to the current record or balance.
    /// - `effects` Whether effects applies to this operation.
    /// - `rng` The random number generator from which to draw.
    /// - `attacker` House responsible for the hit, when known.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(super) fn damage_unit_inner(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        amount: u16,
        effects: bool,
        attacker: Option<House>,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let k = u.kind.id();
        let meta = &assets.catalog.fields[k];
        // The source admits a still-encoded record, independently of HP
        // or the death-script order. A nonselected dying actor can receive
        // another hit; selected-house death clears its encoded status.
        if u.combat.target_disabled
            || self.damage_protected && u.owner == self.mission.house
            || meta.movement_flags & 0x8000 == 0 && k != 25
        {
            return Ok(false);
        }
        let hp = if (amount as i16) > (u.health as i16) {
            0
        } else {
            u.health.wrapping_sub(amount)
        };
        if hp == 0
            && u.health != 0
            && !u.combat.dying
            && matches!(
                Category::for_kind(u.kind),
                Category::Ground | Category::Aircraft | Category::Saboteur
            )
        {
            self.credit_unit_kill(attacker, u.owner);
        }
        self.unit_mut(id)?.health = hp;
        self.expire_control(assets, id, 0)?;
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        // The FIELD selector can reach a suspended record through a
        // retained reservation. Damage uses its script coordinate even
        // though it has no physical footprint.
        let pos = u.script_position();
        if hp == 0 {
            self.disable_owned_dying_target(assets, id)?;
            if k == 16 {
                if let Some(cell) = pos.impact_cell() {
                    self.map
                        .spread_spice(assets, cell, i16::from(u.spice.load >> 5), rng);
                }
            }
            match meta.movement_class {
                2 => self.emit_impact(assets, 19, pos, 0),
                1 => {
                    self.emit_impact(assets, 3, pos, 0);
                    self.terrain_impact(
                        assets,
                        Position {
                            x: i32::from(pos.source_cell_index()),
                            y: 0,
                        },
                        rng,
                    )?;
                }
                3 => self.emit_impact(assets, 1, pos, 0),
                4 => self.emit_impact(assets, 3, pos, 0),
                _ => {}
            }
            if self.unit(id).is_none() {
                // Terrain aftermath may already have retired this
                // actor. No new death context may revive its identity.
                return Ok(true);
            }
            // Use the same dispatcher as the source. In particular a
            // repeated lethal hit must not restart an existing death VM.
            self.request_combat_order(assets, id, 10)?;
            let actor = self.unit_mut(id)?;
            actor.combat.dying = true;
            actor.combat.body_hidden = true;
            return Ok(true);
        }
        if effects {
            self.emit_impact(assets, u16::from((amount as i16) >= 25), pos, 0);
            if k != 23 || u.combat.heavy_bullet {
                self.terrain_impact(assets, pos, rng)?;
            }
        }
        if self.unit(id).is_none() {
            // A nonlethal hit can burst a bloom under its target.
            // The source still executes the independent infantry
            // degradation cue, type-count changes and random draw,
            // but its stale record must not become a live native actor.
            if (meta.stats.max_health as i16 >> 1) > hp as i16 && matches!(k, 2 | 3) {
                self.push_impact(
                    assets,
                    ImpactCue {
                        effect: 21,
                        position: pos,
                        owner: u.owner,
                        duration: None,
                    },
                );
                self.adjust_field_type_tally(u.owner, u.kind, -1);
                self.adjust_field_type_tally(
                    u.owner,
                    FieldKind::from_id((k + 2) as u16).unwrap(),
                    1,
                );
                rng.next_byte();
            } else if k == 25
                && (meta.stats.max_health as i16 >> 1) <= hp as i16
                && u.attack_target.is_none()
            {
                self.worm_reaction_cell(assets, pos, rng);
            }
            // The return reports the original HP-zero test, not the
            // independent removal by terrain aftermath.
            return Ok(false);
        }
        if !self.manual_owner(u.owner) && u.order == Order::Sabotage && k != 16 {
            self.request_combat_order(assets, id, 0)?;
        }
        if (meta.stats.max_health as i16 >> 1) > hp as i16 {
            if k == 25 {
                self.request_combat_order(assets, id, 10)?;
            }
            if matches!(k, 2 | 3) {
                self.push_impact(
                    assets,
                    ImpactCue {
                        effect: 21,
                        position: pos,
                        owner: u.owner,
                        duration: None,
                    },
                );
                let next = FieldKind::from_id((k + 2) as u16).unwrap();
                let actor = self.unit_mut(id)?;
                actor.kind = next;
                actor.health = assets.catalog.fields[k + 2].stats.max_health;
                self.refresh_field_visibility(assets, id)?;
                let roll = u16::from(rng.next_byte());
                if roll < assets.world_rules.infantry_guard_threshold[u.owner.id()]
                    && u.owner != House::Sardaukar
                {
                    self.request_combat_order(assets, id, 2)?;
                }
            }
            let live_kind = self.unit(id).ok_or(LiveError::MissingUnit)?.kind.id();
            if matches!(assets.catalog.fields[live_kind].movement_class, 1..=3) {
                let actor = self.unit_mut(id)?;
                actor.combat.damaged = true;
                actor.animation_frame = 0;
                actor.animation_delay = 0;
            }
        } else if k == 25 && u.attack_target.is_none() {
            // 046BA6: two draws per attempt, signed packed cell offsets;
            // the last attempt consumes its draws but cannot assign an order.
            if let Some(c) = self.worm_reaction_cell(assets, pos, rng) {
                self.request_combat_order(assets, id, 11)?;
                self.assign_combat_target(assets, id, Some(Target::Cell(c)))?;
            }
        }
        Ok(false)
    }

    /// Obtain the disable owned dying target for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn disable_owned_dying_target(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        let unit = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if self.manual_owner(unit.owner) && !unit.combat.target_disabled {
            self.unit_mut(id)?.combat.target_disabled = true;
            self.detach_team(id);
            self.cancel_dead_unit_command(assets, id)?;
        }
        Ok(())
    }

    /// Obtain the worm reaction cell for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `pos` The position used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the worm reaction cell if it is available.
    fn worm_reaction_cell(
        &self,
        assets: &GameAssets,
        pos: Position,
        rng: &mut GameRandom,
    ) -> Option<Cell> {
        let center = i32::from(pos.source_cell_index());
        for attempt in 0..10 {
            let y = i32::from(rng.range(0, 15)) - 8;
            let x = i32::from(rng.range(0, 15)) - 8;
            let index = center + y * 64 + x;
            if !(1..4096).contains(&index) {
                continue;
            }
            let c = crate::mission::Cell {
                x: (index % 64) as u8,
                y: (index / 64) as u8,
            };
            if self.map.active(c) && self.map.spice_class(assets, c) == 0 {
                return (attempt < 9).then_some(c);
            }
        }
        None
    }
    /// `UNIT[33]` (04587C): chance, random direction and snapped location,
    /// then create a soldier of the same owner and request the script order.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `order` The order to assign or inspect.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn spawn_survivor(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        order: u16,
        random: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        let parent = w.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let chance = assets.world_rules.fields[parent.kind.id()].survivor_chance;
        let success = if u16::from(rng.next_byte()) >= chance {
            false
        } else {
            let heading = Heading::from_byte(rng.next_byte());
            let pos = parent.position().ok_or(LiveError::InvalidPosition)?;
            let dest = assets
                .geometry
                .random_motion(pos, 20, true, &mut rng)
                .cell()
                .ok_or(LiveError::InvalidPosition)?;
            let kind = FieldKind::from_id(4).unwrap();
            if !w.ordinary_allocation_allowed(assets, parent.owner, kind) {
                *self = w;
                *random = rng;
                return Ok(false);
            }
            if let Some(q) = w.create_positioned_ground(
                assets,
                parent.owner,
                kind,
                dest,
                heading,
                FieldPresence::Deployed,
                &mut rng,
            )? {
                // The child inherits the parent's control timer, not its original owner.
                w.unit_mut(q)?.control_timer = parent.control_timer;
                w.request_combat_order(assets, q, order)?;
                true
            } else {
                false
            }
        };
        *self = w;
        *random = rng;
        Ok(success)
    }
    /// 04900E / 04607C: every eligible contact clears incoming object
    /// links. The order dispatcher preserves an already running death
    /// context. The victim keeps its HP and cell until UNIT releases it.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `attacker` House controlling the vehicle.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn crush_unit(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        attacker: House,
    ) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.position().is_none() {
            return Ok(()); // coverage-exclude: Movement calls crush only after a positional collision check, and the intervening write affects the other actor.
        }
        if !u.combat.dying && u.health != 0 {
            self.credit_unit_kill(Some(attacker), u.owner);
        }
        self.clear_field_references(assets, id);
        self.request_combat_order(assets, id, 10)?;
        let victim = self.unit_mut(id)?;
        victim.combat.crushed = true;
        victim.combat.dying = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod aftermath_tests;
