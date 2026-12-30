//! Dispatch of unit and structure EMC operations to the world.

use super::*;

impl World {
    /// Execute only implemented native host operations. Returning None
    /// means the instruction is still pending and must not advance.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `request` The request used by this operation.
    /// - `vm` The vm used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the unit callback if available, or an error if the operation fails.
    pub fn unit_callback(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        request: CallbackRequest,
        vm: &Vm,
        random: &mut GameRandom,
    ) -> Result<Option<HostReply>, HostError> {
        self.unit_callback_with_words::<true>(assets, id, request, vm, random, OperandWords::Entity)
    }

    /// Obtain the unit callback with words for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `request` The request used by this operation.
    /// - `vm` The vm used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `words` The words used by this operation.
    ///
    /// Returns the unit callback with words if available, or an error if the operation fails.
    pub(super) fn unit_callback_with_words<const SAVE_ROUTE: bool>(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        request: CallbackRequest,
        vm: &Vm,
        random: &mut GameRandom,
        words: OperandWords,
    ) -> Result<Option<HostReply>, HostError> {
        if request.module != Module::Unit || vm.module() != Module::Unit {
            return Err(HostError::WrongModule);
        }
        if self.unit(id).is_none() {
            return Err(LiveError::MissingUnit.into());
        }
        if let Some(reply) = common_callback(request, vm, random)? {
            return Ok(Some(HostReply {
                reply,
                retry: false,
                argument0: None,
            }));
        }
        let arg = || vm.argument(0);
        let value = match request.slot {
            0 => match self.query_unit_with_words(assets, id, arg()?, words)? {
                Some(v) => v,
                None => return Ok(None), // coverage-exclude: The UNIT query returns a value for every selector, using zero for unknown selectors.
            },
            1 => {
                let command = arg()? as u16;
                let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
                if !(self.manual_owner(u.owner) && command == 5 && u.combat.queued_order.is_some())
                {
                    self.request_combat_order(assets, id, command)?;
                }
                0
            }
            4 => {
                self.death_animation(assets, id)?;
                1
            }
            8 => {
                let fired = self.fire_unit(assets, id, random)?;
                return Ok(Some(HostReply {
                    reply: CallbackReply {
                        value: i16::from(fired.is_some()),
                        delay: fired.and_then(|result| result.script_delay()),
                    },
                    retry: false,
                    argument0: None,
                }));
            }
            9 => i16::from(self.deploy_yard_callback(assets, id)?),
            10 => {
                let k = self.unit(id).ok_or(LiveError::MissingUnit)?.kind.id();
                self.request_combat_order(assets, id, assets.world_rules.fields[k].player_order)?;
                0
            }
            15 => {
                self.finish_unit_death(assets, id, random)?;
                0
            }
            18 => {
                self.explosion_chain(assets, id, random)?;
                0
            }
            5 => {
                self.assign_script_destination(assets, id, words.decode(self, arg()? as u16))?;
                0
            }
            6 => {
                let operand = arg()? as u16;
                let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
                let target = words
                    .decode(self, operand)
                    .filter(|t| self.script_target_exists(*t))
                    .and_then(|t| self.script_target_position(assets, t));
                target.map_or_else(
                    || i16::from(u.heading().units()),
                    |to| i16::from(assets.geometry.bearing(u.script_position(), to).units()),
                )
            }
            7 => {
                let desired = arg()? as u16;
                let u = self.unit_mut(id)?;
                u.motion.primary.request_word(
                    desired,
                    false,
                    assets.catalog.fields[u.kind.id()].turn_rate_base,
                );
                i16::from(u.motion.primary.current.units())
            }
            // UNIT[13] uses allocated identity; UNIT[17] also gates
            // suspended units before inverting the owner comparison.
            13 | 17 => i16::from(self.script_owner_predicate(
                id,
                words.decode(self, arg()? as u16),
                request.slot == 17,
            )?), // coverage-exclude: The ownership predicate only errors for a missing actor, which the callback already rejected.
            12 => {
                let target = words.decode(self, arg()? as u16);
                let outcome = if SAVE_ROUTE {
                    self.route_unit(assets, id, target, random)?
                } else {
                    self.route_inner(assets, id, target, random)?
                };
                return Ok(Some(HostReply {
                    reply: CallbackReply {
                        value: outcome.script_result(),
                        delay: outcome.delay,
                    },
                    retry: false,
                    argument0: outcome.clear_argument.then_some(0),
                }));
            }
            19 => {
                self.unit_mut(id)?.animation_frame = (0i16.wrapping_sub(arg()?)) as u8;
                self.refresh_field_visibility(assets, id)?;
                0
            }
            3 => {
                // An actor entering a facility can still execute the UNIT
                // suffix of that visit. Both geometry callbacks read the
                // retained script coordinate after its map marker clears.
                let from = self
                    .unit(id)
                    .ok_or(LiveError::MissingUnit)?
                    .script_position();
                let target = words
                    .decode(self, arg()? as u16)
                    .filter(|t| self.script_target_exists(*t));
                target
                    .and_then(|t| self.script_target_position(assets, t))
                    .map_or(-1, |to| from.source_word_distance(to) as i16)
            }
            20 => i16::from(self.unload_carrier_for_unit(assets, id, Some(random))?),
            11 | 14 | 21 | 38 | 43 | 52 | 53 | 57 | 63 => 0,
            // Source bare return retains the opcode-dispatch result in UNIT[39].
            39 => 0x0288,
            22 => return Ok(Some(self.approach_target(assets, id)?)),
            24 => {
                let owner = self.unit(id).ok_or(LiveError::MissingUnit)?.owner;
                let operand = arg()? as u16;
                match words.decode(self, operand) {
                    Some(Target::Building(b)) => {
                        i16::from(self.building_operand_record(b).is_some_and(|b| {
                            b.owner == owner
                                && b.cargo_status == super::super::refinery::CargoStatus::Empty
                        }))
                    }
                    None if operand_class(operand) == OperandClass::None => words.encode(
                        self.available_facility(owner, operand, false)
                            .map(Target::Building),
                        self,
                    ),
                    _ => 0,
                }
            }
            25 => {
                self.track_target(assets, id, words.decode(self, arg()? as u16))?;
                0
            }
            26 => {
                self.unit_mut(id)?.motion.speed = Speed::default();
                self.refresh_field_visibility(assets, id)?;
                0
            }
            27 => i16::from(self.set_script_speed(assets, id, arg()?)?),
            28 => words.encode(self.choose_combat_target(assets, id, arg()? as u16)?, self),
            29 => words
                .decode(self, arg()? as u16)
                .map_or(0, |target| self.target_score(assets, id, target) as i16),
            30 => words.encode(
                self.reserve_cargo_facility(assets, id, arg()? as u16)?
                    .map(Target::Building),
                self,
            ),
            31 => {
                let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
                i16::from(u.spice.has_load || !u.transport.cargo.is_empty())
            }
            32 => {
                let u = self
                    .field_chain_record(Target::Unit(id))
                    .or_else(|| self.unit(id))
                    .ok_or(LiveError::MissingUnit)?;
                let resource = if u.kind.id() == 25 {
                    u.combat.worm_meals_remaining
                } else {
                    u.spice.load
                };
                i16::from(resource as i8)
            }
            33 => i16::from(self.spawn_survivor(assets, id, arg()? as u16, random)?),
            34 => i16::from(self.load_carrier(assets, id)?),
            35 => words.encode(self.request_pickup(assets, id, arg()? as u16)?, self),
            36 => {
                self.cancel_pickup(assets, id)?;
                0
            }
            37 => {
                let owner = self.unit(id).ok_or(LiveError::MissingUnit)?.owner;
                words.encode(
                    self.available_facility(owner, arg()? as u16, true)
                        .map(Target::Building),
                    self,
                )
            }
            40 => {
                self.reveal_unit(assets, id)?;
                0
            }
            41 => words.encode(self.find_unit_spice(assets, id)?.map(Target::Cell), self),
            42 => i16::from(self.harvest(assets, id, random)?),
            44 => self
                .field_chain_record(Target::Unit(id))
                .map_or(-1, |u| u.kind.id() as i16),
            45 | 46 => {
                let operand = arg()? as u16;
                match words.decode(self, operand) {
                    Some(t) if self.script_target_exists(t) => {
                        if request.slot == 45 {
                            operand_class(operand) as i16
                        } else {
                            operand_index(operand) as i16
                        }
                    }
                    _ => -1,
                }
            }
            47 => i16::from(self.cargo_destination_rejected(
                assets,
                id,
                words.decode(self, arg()? as u16),
            )?), // coverage-exclude: The cargo destination check only errors for a missing actor, which the callback already rejected.
            48 => words.encode(
                self.random_script_destination(assets, id, arg()? as u16, random)?,
                self,
            ),
            49 => {
                self.random_idle(assets, id, random)?;
                0
            }
            50 => {
                let owner = self.unit(id).ok_or(LiveError::MissingUnit)?.owner;
                self.count_deployed(owner, arg()? as u16) as i16
            }
            51 => i16::from(self.route_to_idle_facility(assets, id, arg()? as u16)?),
            54 => words.encode(self.ranked_combat_target(assets, id), self),
            55 => i16::from(self.validate_transport_link(assets, id)?),
            56 => match words.decode(self, arg()? as u16) {
                // 0111E6 reads the admission's retained heading without
                // a target-status check, including after reuse.
                Some(Target::Unit(q)) => self
                    .field_operand_record(q)
                    .map_or(128, |u| i16::from(u.heading().units())),
                _ => 128,
            },
            62 => {
                let from = self.unit(id).map(|u| u.script_position());
                let target = words
                    .decode(self, arg()? as u16)
                    .filter(|t| self.script_target_exists(*t));
                match (from, target) {
                    (Some(from), Some(t)) => self
                        .attack_distance(assets, from, t)
                        .map_or(-1, |d| d as i16),
                    _ => -1,
                }
            }
            58 => {
                let target =
                    self.set_script_attack_target(assets, id, words.decode(self, arg()? as u16))?;
                words.encode(target, self)
            }
            // 01118A: the class-2 comparison cannot match (zero-extended
            // constructed word versus sign-extended operand). The remaining
            // test is pointer presence, not liveness or map occupancy.
            // Native issued identities retain tombstones after release.
            59 => {
                let operand = arg()? as u16;
                let missing = match (words, operand_class(operand)) {
                    (OperandWords::Admission, OperandClass::Unit) => !self
                        .field_allocations
                        .has_admission_index(usize::from(operand_index(operand))),
                    _ => match words.decode(self, operand) {
                        Some(Target::Unit(q)) => self.issued_unit(q).is_none(),
                        Some(Target::Building(q)) => {
                            q.dormant_admission_rank().is_none()
                                && self.buildings.get(q.0).is_none()
                        }
                        _ => true,
                    },
                };
                i16::from(missing)
            }
            61 => self.aim_ready(assets, id)?,
            _ => return Ok(None),
        };
        Ok(Some(HostReply::value(value)))
    }

    /// Obtain the building callback with words for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `request` The request used by this operation.
    /// - `vm` The vm used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `words` The words used by this operation.
    /// - `sight_at_visit` The sight at visit, if supplied.
    ///
    /// Returns the building callback with words if available, or an error if the operation fails.
    pub(in crate::world) fn building_callback_with_words(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        request: CallbackRequest,
        vm: &Vm,
        random: &mut GameRandom,
        words: OperandWords,
        sight_at_visit: Option<u8>,
    ) -> Result<Option<HostReply>, HostError> {
        use super::super::refinery::CargoStatus;
        if request.module != Module::Build || vm.module() != Module::Build {
            return Err(HostError::WrongModule);
        }
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if let Some(reply) = common_callback(request, vm, random)? {
            return Ok(Some(HostReply {
                reply,
                retry: false,
                argument0: None,
            }));
        }
        let value = match request.slot {
            1 | 12 | 16..=20 | 24 => 0,
            2 => {
                let target = b.access.reserved_for;
                if target.is_some_and(|u| self.linked_target(u) == Some(Target::Building(id))) {
                    words.encode(target.map(Target::Unit), self)
                } else {
                    if let Some(u) = target {
                        self.unlink_transport(assets, u);
                    }
                    self.unlink_object(assets, Target::Building(id));
                    0
                }
            }
            3 => words.encode(
                self.request_building_transport(assets, id, vm.argument(0)? as u16, random)?
                    .map(Target::Unit),
                self,
            ),
            4 => {
                let arg = vm.argument(0)? as u16;
                let status = if arg == 0xfffe {
                    if let Some(p) = b.construction.production {
                        if p.remaining != 0 {
                            CargoStatus::Reserved
                        } else {
                            CargoStatus::Ready
                        }
                    } else if b.access.occupant.is_some() {
                        if b.construction.repair_remaining != 0 {
                            CargoStatus::Reserved
                        } else {
                            CargoStatus::Ready
                        }
                    } else {
                        CargoStatus::Empty
                    }
                } else if let Some(status) = CargoStatus::from_word(arg) {
                    status
                } else {
                    return Ok(None);
                };
                self.set_building_cargo_status(id, status);
                0
            }
            7 if b.kind.id() == 12 => {
                if let Some(exit) = self.deliver_refinery(assets, id, random)? {
                    if let Some(sound) = exit.sound {
                        self.owner_voice(b.owner, sound as i16);
                    }
                    1
                } else {
                    0
                }
            }
            7 => i16::from(self.deliver_produced(assets, id, random)?.is_some()),
            6 => {
                if let Some(Target::Unit(q)) = words.decode(self, vm.argument(0)? as u16) {
                    if self.script_target_exists(Target::Unit(q)) {
                        self.unlink_transport(assets, q);
                        self.unit_mut(q)?.movement_target = None;
                    }
                }
                0
            }
            8 => words.encode(
                self.defensive_target(
                    assets,
                    id,
                    words.decode(self, vm.registers[2] as u16),
                    vm.argument(0)?,
                )?, // coverage-exclude: The defensive search only errors for a missing building, which the callback already rejected.
                self,
            ),
            9 => i16::from(self.turret_turn(
                assets,
                id,
                words.decode(self, vm.argument(0)? as u16),
            )?),
            10 => self.turret_direction(assets, id, words.decode(self, vm.argument(0)? as u16))?
                as i16,
            11 => {
                self.turret_fire(
                    assets,
                    id,
                    words.decode(self, vm.registers[2] as u16),
                    vm.argument(0)?,
                    random,
                )?
                .0 as i16
            }
            13 => b.cargo_status as i16,
            14 => {
                if self.manual_owner(b.owner) {
                    self.sound_cues
                        .push(crate::audio::dispatch::Cue::Effect(vm.argument(0)? as u16));
                }
                0
            }
            15 => {
                self.reveal_building_sight(assets, b.owner, b.kind, b.origin, sight_at_visit)?;
                0
            }
            22 => {
                self.destruction_effects(assets, id, random)?;
                0
            }
            23 => {
                self.finish_demolition(assets, id, random)?;
                0
            }
            21 if b.kind.id() == 12 => {
                let batch = self.refine_spice(assets, id, random)?;
                return Ok(Some(HostReply {
                    reply: CallbackReply {
                        value: i16::from(batch.is_some()),
                        delay: batch.map(|_| 6),
                    },
                    retry: false,
                    argument0: None,
                }));
            }
            _ => return Ok(None),
        };
        Ok(Some(HostReply::value(value)))
    }
}
