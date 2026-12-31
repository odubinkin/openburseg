//! Source EMC movement host operations. Script words carry logical handles
//! for entities; native identities and coordinates remain typed in World.
mod callbacks;
mod orders;

use super::{
    geometry::{Displacement, Position},
    live::{LiveError, PendingEffect},
    motion::Speed,
    scripts::{
        common_callback, CallbackReply, GameRandom, PassEnd, PassPolicy, PassStep, ScriptPass,
        ScriptState, Viewport,
    },
    traversal::Target,
    BuildingId, UnitId, UnitLocation, World,
};
use crate::{
    assets::GameAssets,
    emc::{CallbackRequest, Error, Module, Vm},
    mission::{BuildingKind, Cell, Heading, HealthRatio, House},
};
use std::fmt;

/// The host reply used by the host module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostReply {
    /// The reply stored for this host reply.
    pub reply: CallbackReply,
    /// Whether retry applies to this host reply.
    pub retry: bool,
    /// The argument0 associated with this host reply, when present.
    pub argument0: Option<i16>,
}
impl HostReply {
    /// Obtain the value for the host reply.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed host reply.
    fn value(value: i16) -> Self {
        Self {
            reply: CallbackReply::value(value),
            retry: false,
            argument0: None,
        }
    }
}

/// The possible host error values used by host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostError {
    /// Failure caused by live.
    Live(LiveError),
    /// Failure caused by script.
    Script(Error),
    /// Failure caused by wrong module.
    WrongModule,
    /// Failure caused by missing context.
    MissingContext,
}
impl fmt::Display for HostError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "field script host: {self:?}")
    }
}
impl std::error::Error for HostError {}
impl From<LiveError> for HostError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed host error.
    fn from(e: LiveError) -> Self {
        Self::Live(e)
    }
}
impl From<Error> for HostError {
    /// Convert the supplied value into this type.
    ///
    /// - `e` The source error to convert or report.
    ///
    /// Returns the constructed host error.
    fn from(e: Error) -> Self {
        Self::Script(e)
    }
}

/// The four semantic classes of an EMC operand. Entity handles use
/// native identities, not original pool addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OperandClass {
    /// No value has been selected.
    None = 0,
    /// The unit alternative for operand class.
    Unit = 1,
    /// The building alternative for operand class.
    Building = 2,
    /// The inline alternative for operand class.
    Inline = 3,
}

/// Obtain the operand class for the host.
///
/// - `word` The encoded 16-bit word.
///
/// Returns the operand class.
pub fn operand_class(word: u16) -> OperandClass {
    match word / 0x4000 {
        0 => OperandClass::None,
        1 => OperandClass::Unit,
        2 => OperandClass::Building,
        _ => OperandClass::Inline,
    }
}

/// Source 02E3B2: extract the logical entity index or the containing
/// cell index. This does not resolve an entity or test its allocation.
///
/// - `word` The encoded 16-bit word.
///
/// Returns the operand index.
pub fn operand_index(word: u16) -> u16 {
    match operand_class(word) {
        OperandClass::Inline => decode_word(word)
            .and_then(Target::inline_cell)
            .expect("inline words always describe a battlefield cell")
            .index() as u16,
        _ => word % 0x4000,
    }
}

// Direct callback callers encode stable entities in the original public
// format. Running stock scripts instead exchange admission words.
/// Build entity word limit used to bound this operation.
const BUILD_ENTITY_WORD_LIMIT: usize = 0x4000 - super::allocation::BUILD_ADMISSION_COUNT;

/// Encode a stable target for direct callback callers.
///
/// - `target` The selected entity, cell, or other target.
///
/// Returns the word if it is available.
pub fn target_word(target: Target) -> Option<u16> {
    Some(match target {
        Target::Unit(id) => 0x4000 | u16::try_from(id.0).ok().filter(|n| *n < 0x4000)?,
        Target::Building(id) => {
            let index = if let Some(rank) = id.dormant_admission_rank() {
                BUILD_ENTITY_WORD_LIMIT + rank
            } else if id.0 < BUILD_ENTITY_WORD_LIMIT {
                id.0
            } else {
                return None;
            };
            0x8000 | index as u16
        }
        Target::Cell(_) | Target::Point(_) => {
            let p = target.inline_position()?;
            0xc000 | p.y as u16 | (p.x / 128) as u16
        }
    })
}
/// Decode the word.
///
/// - `word` The encoded 16-bit word.
///
/// Returns the word if it is available.
pub fn decode_word(word: u16) -> Option<Target> {
    match operand_class(word) {
        OperandClass::Unit => Some(Target::Unit(UnitId(usize::from(word % 0x4000)))),
        OperandClass::Building => {
            let index = usize::from(word % 0x4000);
            let id = match index.checked_sub(BUILD_ENTITY_WORD_LIMIT) {
                Some(rank) => BuildingId::dormant_admission(rank),
                None => BuildingId(index),
            };
            Some(Target::Building(id))
        }
        OperandClass::Inline => {
            let index = i32::from(word % 0x4000);
            Target::from_inline_position(Position {
                x: (index % 128) * 128,
                y: (index / 128) * 128,
            })
        }
        OperandClass::None => None,
    }
}
/// Obtain the word for the host.
///
/// - `target` The selected entity, cell, or other target.
///
/// Returns the word.
fn word(target: Option<Target>) -> i16 {
    target.and_then(target_word).unwrap_or(0) as i16
}

/// The possible operand words values used by host.
#[derive(Clone, Copy)]
pub(super) enum OperandWords {
    /// The entity alternative for operand words.
    Entity,
    /// The admission alternative for operand words.
    Admission,
}

impl OperandWords {
    /// Obtain the encode for the operand words.
    ///
    /// - `target` The selected entity, cell, or other target.
    /// - `world` The mission world with the current entity and terrain state.
    ///
    /// Returns the encode.
    fn encode(self, target: Option<Target>, world: &World) -> i16 {
        match self {
            Self::Entity => word(target),
            Self::Admission => target
                .and_then(|target| world.script_target_word(target))
                .unwrap_or(0) as i16,
        }
    }

    /// Decode the operand words.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `operand` The operand used by this operation.
    ///
    /// Returns the operand words if it is available.
    fn decode(self, world: &World, operand: u16) -> Option<Target> {
        match self {
            Self::Entity => decode_word(operand),
            Self::Admission => world.script_target_from_word(operand),
        }
    }
}

/// The possible script run values used by host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptRun {
    /// The finished alternative for script run.
    Finished {
        /// The executed stored for this finished.
        executed: u8,
        /// The reason stored for this finished.
        reason: PassEnd,
    },
    /// The operation is waiting to complete.
    Pending {
        /// The request stored for this pending.
        request: CallbackRequest,
        /// The pass stored for this pending.
        pass: ScriptPass,
        /// The effect associated with this pending, when present.
        effect: Option<PendingEffect>,
    },
}

impl World {
    /// An EMC object word names the admission that issued it. Its low
    /// ordinal is stable while the admission is empty or occupied again.
    ///
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the script target word if it is available.
    pub fn script_target_word(&self, target: Target) -> Option<u16> {
        match target {
            Target::Unit(id) => {
                Some(0x4000 | self.field_allocations.issued_global_rank(id)? as u16)
            }
            Target::Building(id) => Some(0x8000 | self.building_operand_rank(id)? as u16),
            Target::Cell(_) | Target::Point(_) => target_word(target),
        }
    }

    /// Decode against the current admission history. A formerly issued
    /// word can read the retired record without making that actor live.
    ///
    /// - `word` The encoded 16-bit word.
    ///
    /// Returns the script target from word if it is available.
    pub fn script_target_from_word(&self, word: u16) -> Option<Target> {
        let rank = usize::from(word & 0x3fff);
        match operand_class(word) {
            OperandClass::Unit => self
                .field_allocations
                .retained_field_at_index(rank)
                .map(Target::Unit),
            OperandClass::Building => self.building_operand_at_rank(rank).map(Target::Building),
            OperandClass::Inline => decode_word(word),
            OperandClass::None => None,
        }
    }

    /// Check the valid target condition for the mission world.
    ///
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns whether the valid target test or action succeeded.
    pub fn valid_target(&self, target: Target) -> bool {
        self.script_target_exists(target) && self.target_cell(target).is_some()
    }

    /// Script status is independent of position. A suspended payload
    /// remains targetable; the selected-house death gate clears status
    /// before its physical allocation is released.
    ///
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns whether the script target exists test or action succeeded.
    pub fn script_target_exists(&self, target: Target) -> bool {
        match target {
            Target::Unit(id) => self.unit(id).is_some_and(|u| !u.combat.target_disabled),
            Target::Building(id) => self.allocated_building(id).is_some(),
            _ => target.inline_cell().is_some(),
        }
    }

    /// Ownership is an identity query, not a position query. The
    /// same-owner callback additionally requires a deployed target.
    ///
    /// - `actor` The actor used by this operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `same_owner` Whether same owner applies to this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn script_owner_predicate(
        &self,
        actor: UnitId,
        target: Option<Target>,
        same_owner: bool,
    ) -> Result<bool, LiveError> {
        let owner = self.unit(actor).ok_or(LiveError::MissingUnit)?.owner;
        let active = match target {
            Some(Target::Unit(id)) => self.unit(id).filter(|u| u.position().is_some()).is_some(),
            Some(Target::Building(id)) => self.building(id).is_some(),
            _ => false,
        };
        let target_owner = match target.filter(|t| self.script_target_exists(*t)) {
            Some(Target::Unit(id)) => self.unit(id).map(|u| u.owner),
            Some(Target::Building(id)) => self.allocated_building(id).map(|b| b.owner),
            _ => None,
        };
        let hostile = target_owner.is_some_and(|h| h != owner);
        Ok(if same_owner {
            active && !hostile
        } else {
            hostile
        })
    }

    /// A released terrain admission can still be visited through a second
    /// queue entry. Run its BUILD context at the unpositioned origin without
    /// making the retired handle selectable or attaching a footprint.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    /// - `owner` The house that owns or controls the entity.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the EMC run result and any suspended callback, or a host error if the script operation cannot complete.
    pub(super) fn run_retained_terrain_script(
        &mut self,
        assets: &GameAssets,
        kind: BuildingKind,
        owner: House,
        random: &mut GameRandom,
    ) -> Result<ScriptRun, HostError> {
        use super::refinery::CargoStatus;

        let program = assets
            .programs
            .get(&Module::Build)
            .ok_or(HostError::MissingContext)?;
        let mut state = self
            .terrain_admission_mut(kind)
            .script
            .take()
            .unwrap_or_else(|| ScriptState {
                vm: Vm::inactive(Module::Build),
                delay: 0,
            });
        let origin = Cell { x: 0, y: 0 };
        let mut pass = state.begin_pass(
            program,
            PassPolicy::Building {
                entry: kind.id(),
                turret: false,
            },
        )?;
        loop {
            match pass.advance(&mut state, program)? {
                PassStep::Finished { executed, reason } => {
                    self.terrain_admission_mut(kind).script = Some(state);
                    return Ok(ScriptRun::Finished { executed, reason });
                }
                PassStep::Callback(request) => {
                    // Teardown can release this admission, and damage
                    // inside a wave can restart the same retained context.
                    self.terrain_admission_mut(kind).script = Some(state.clone());
                    let reply = match request.slot {
                        0 => common_callback(request, &state.vm, random)?.expect("BUILD delay"),
                        4 => {
                            let requested = state.vm.argument(0)? as u16;
                            let status = if requested == 0xfffe {
                                // The retired terrain record has no cargo.
                                Some(CargoStatus::Empty)
                            } else {
                                CargoStatus::from_word(requested)
                            };
                            let Some(status) = status else {
                                return Ok(ScriptRun::Pending {
                                    request,
                                    pass,
                                    effect: None,
                                });
                            };
                            self.terrain_admission_mut(kind).cargo_status = status;
                            CallbackReply::value(0)
                        }
                        13 => CallbackReply::value(
                            self.terrain_admission_mut(kind).cargo_status as i16,
                        ),
                        15 => {
                            self.reveal_building_sight(assets, owner, kind, origin, None)?;
                            CallbackReply::value(0)
                        }
                        22 => {
                            self.building_destruction_waves(assets, kind, origin, None, random)?;
                            CallbackReply::value(0)
                        }
                        23 => {
                            self.finish_retained_terrain_demolition(assets, owner, kind, random)?;
                            CallbackReply::value(0)
                        }
                        _ => {
                            return Ok(ScriptRun::Pending {
                                request,
                                pass,
                                effect: None,
                            })
                        }
                    };
                    if let Some(live) = self.terrain_admission_mut(kind).script.take() {
                        state = live;
                    }
                    pass.reply_live(&mut state, reply, false, None)?;
                }
            }
        }
    }

    /// Run the building script.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `resume` The resume, if supplied.
    ///
    /// Returns the EMC run result and any suspended callback, or a host error if the script operation cannot complete.
    pub fn run_building_script(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        random: &mut GameRandom,
        resume: Option<ScriptPass>,
    ) -> Result<ScriptRun, HostError> {
        self.run_building_script_for_visit(assets, id, random, resume, None)
    }

    /// Run the building script for visit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `resume` The resume, if supplied.
    /// - `sight_at_visit` The sight at visit, if supplied.
    ///
    /// Returns the EMC run result and any suspended callback, or a host error if the script operation cannot complete.
    pub(super) fn run_building_script_for_visit(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        random: &mut GameRandom,
        resume: Option<ScriptPass>,
        sight_at_visit: Option<u8>,
    ) -> Result<ScriptRun, HostError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        let program = assets
            .programs
            .get(&Module::Build)
            .ok_or(HostError::MissingContext)?;
        let policy = PassPolicy::building(&b);
        let mut state = self
            .scripts
            .buildings
            .remove(&id)
            .ok_or(HostError::MissingContext)?;
        let words = OperandWords::Admission;
        let result = (|| {
            let mut pass = match resume {
                Some(pass) => pass,
                None => state.begin_pass(program, policy)?,
            };
            loop {
                let link = words.encode(self.facility_link(id).map(Target::Unit), self);
                state.vm.registers[4] = link;
                let aim = words.encode(self.buildings[id.0].construction.turret_target, self);
                let turret = matches!(b.kind.id(), 15 | 16);
                if turret {
                    state.vm.registers[2] = aim;
                }
                let step = pass.advance(&mut state, program)?;
                if turret && state.vm.registers[2] != aim {
                    self.buildings[id.0].construction.turret_target =
                        words.decode(self, state.vm.registers[2] as u16);
                }
                if state.vm.registers[4] != link {
                    // BUILD register 4 is the facility reservation word.
                    self.buildings[id.0].access.reserved_for =
                        match words.decode(self, state.vm.registers[4] as u16) {
                            Some(Target::Unit(q)) => Some(q),
                            _ => None,
                        };
                }
                match step {
                    PassStep::Finished { executed, reason } => {
                        return Ok(ScriptRun::Finished { executed, reason })
                    }
                    PassStep::Callback(request) => {
                        // Nested gameplay actions can re-enter or deactivate this
                        // very context. Publish the current variables before the
                        // call, then take back its actual post-call state.
                        self.scripts.buildings.insert(id, state.clone());
                        let response = self.building_callback_with_words(
                            assets,
                            id,
                            request,
                            &state.vm,
                            random,
                            words,
                            sight_at_visit,
                        );
                        if let Some(live) = self.scripts.buildings.remove(&id) {
                            state = live;
                        }
                        let response = match response {
                            Ok(Some(reply)) => reply,
                            Ok(None) => {
                                return Ok(ScriptRun::Pending {
                                    request,
                                    pass,
                                    effect: None,
                                })
                            }
                            Err(HostError::Live(LiveError::Pending(effect))) => {
                                return Ok(ScriptRun::Pending {
                                    request,
                                    pass,
                                    effect: Some(effect),
                                })
                            }
                            Err(error) => return Err(error),
                        };
                        pass.reply_live(
                            &mut state,
                            response.reply,
                            response.retry,
                            response.argument0,
                        )?;
                        if self.building(id).is_none() {
                            // The completed callback still consumes one instruction.
                            // If another call is due, the released context is empty.
                            state.vm.deactivate();
                            let PassStep::Finished { executed, reason } =
                                pass.advance(&mut state, program)?
                            else {
                                unreachable!("released context cannot request another callback")
                                // coverage-exclude: Reply consumed the pending request and deactivation cleared the instruction pointer.
                            };
                            return Ok(ScriptRun::Finished { executed, reason });
                        }
                    }
                }
            }
        })();
        if self.building(id).is_some() {
            self.scripts.buildings.entry(id).or_insert(state);
        }
        result
    }

    /// Execute/resume a per-object script pass. A pending host action
    /// retains its exact VM and instruction budget, including on an
    /// explicit unsupported movement effect.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    /// - `resume` The resume, if supplied.
    ///
    /// Returns the EMC run result and any suspended callback, or a host error if the script operation cannot complete.
    pub fn run_unit_script(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        viewport: Viewport,
        random: &mut GameRandom,
        resume: Option<ScriptPass>,
    ) -> Result<ScriptRun, HostError> {
        self.run_unit_script_inner::<true>(assets, id, viewport, random, resume)
    }

    /// Only the scheduled pass converts every pending callback into rollback.
    /// Public callers can resume a pending pass and need independent routes.
    ///
    /// - `assets` Game rules and entity definitions.
    /// - `id` Actor to advance.
    /// - `random` Simulation random stream.
    /// - `viewport` Map region visible to scripts.
    /// - `resume` Suspended pass to continue, if any.
    ///
    /// Returns the script outcome or a host error.
    pub(super) fn run_unit_script_inner<const SAVE_ROUTE: bool>(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        viewport: Viewport,
        random: &mut GameRandom,
        resume: Option<ScriptPass>,
    ) -> Result<ScriptRun, HostError> {
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let program = assets
            .programs
            .get(&Module::Unit)
            .ok_or(HostError::MissingContext)?;
        let policy = PassPolicy::Unit {
            selected: self.unit_controller(actor.owner),
            long_budget: self.skirmish.is_some()
                || PassPolicy::long_unit_budget(actor, &assets.catalog, viewport),
        };
        let mut state = self
            .scripts
            .units
            .remove(&id)
            .ok_or(HostError::MissingContext)?;
        let words = OperandWords::Admission;
        let result = (|| {
            let mut pass = match resume {
                Some(pass) => pass,
                None => state.begin_pass(program, policy)?,
            };
            loop {
                let link = words.encode(self.linked_target(id), self);
                state.vm.registers[4] = link;
                let step = pass.advance(&mut state, program)?;
                if state.vm.registers[4] != link {
                    // UNIT register 4 and the object's transport link are
                    // one logical field, including ordinary EMC stores.
                    self.unit_mut(id)?.transport.link =
                        words.decode(self, state.vm.registers[4] as u16);
                }
                match step {
                    PassStep::Finished { executed, reason } => {
                        return Ok(ScriptRun::Finished { executed, reason })
                    }
                    PassStep::Callback(request) => {
                        // Nested gameplay actions can re-enter or deactivate this
                        // very context. Publish the current variables before the
                        // call, then take back its actual post-call state.
                        self.scripts.units.insert(id, state.clone());
                        let response = self.unit_callback_with_words::<SAVE_ROUTE>(
                            assets, id, request, &state.vm, random, words,
                        );
                        if let Some(live) = self.scripts.units.remove(&id) {
                            state = live;
                        }
                        let response = match response {
                            Ok(Some(reply)) => reply,
                            Ok(None) => {
                                return Ok(ScriptRun::Pending {
                                    request,
                                    pass,
                                    effect: None,
                                })
                            }
                            Err(HostError::Live(LiveError::Pending(effect))) => {
                                return Ok(ScriptRun::Pending {
                                    request,
                                    pass,
                                    effect: Some(effect),
                                })
                            }
                            Err(error) => return Err(error),
                        };
                        pass.reply_live(
                            &mut state,
                            response.reply,
                            response.retry,
                            response.argument0,
                        )?;
                        if self.unit(id).is_none() {
                            // The completed callback still consumes one instruction.
                            // If another call is due, the released context is empty.
                            state.vm.deactivate();
                            let PassStep::Finished { executed, reason } =
                                pass.advance(&mut state, program)?
                            else {
                                unreachable!("released context cannot request another callback")
                                // coverage-exclude: Reply consumed the pending request and deactivation cleared the instruction pointer.
                            };
                            return Ok(ScriptRun::Finished { executed, reason });
                        }
                    }
                }
            }
        })();
        if self.unit(id).is_some() {
            self.scripts.units.entry(id).or_insert(state);
        }
        result
    }
}

#[cfg(test)]
mod tests;
