//! Entity-local script contexts and scheduling, independent of the UI clock.
//! Passes can suspend at a gameplay request and resume without resetting
//! their instruction budget. Unimplemented host calls cannot advance a VM.
use super::{Building, BuildingId, Unit, UnitId, UnitLocation};
use crate::{
    catalog::TypeCatalog,
    emc::{CallbackRequest, Error, Module, Program, Result, Step, Vm},
    mission::{Cell, House, Order, TeamSpawn},
};
use std::collections::BTreeMap;

/// The script state maintained across observations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptState {
    /// The vm stored for this script state.
    pub vm: Vm,
    /// The delay stored for this script state.
    pub delay: u16,
}
impl ScriptState {
    /// The dynamic field constructor starts in area guard with an inactive
    /// context. A positioned actor enters the metadata-selected order;
    /// the disabled AI command leaves the constructor state untouched.
    ///
    /// - `program` The script program to execute or query.
    /// - `entry` The record to process.
    /// - `command` The command to execute or queue.
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
    pub(super) fn dynamic_field(
        program: &Program,
        entry: usize,
        command: Option<u16>,
        owner: House,
    ) -> Result<(Order, Self)> {
        let command = command.filter(|&command| command != u16::MAX);
        let order = match command {
            None => Order::AreaGuard,
            Some(3) if owner == House::Fremen => Order::Deploy,
            Some(command) => Order::from_id(command).map_err(|_| Error("invalid field order"))?,
        };
        let mut state = Self::new(program, entry, command.is_some())?;
        if command.is_some() {
            state.vm.registers[0] = order as i16;
        }
        Ok((order, state))
    }

    /// Construct the script state with the supplied initial state.
    ///
    /// - `program` The script program to execute or query.
    /// - `entry` The record to process.
    /// - `active` Whether active applies to this operation.
    ///
    /// Returns the script state on success, or the error that prevented it from being created.
    fn new(program: &Program, entry: usize, active: bool) -> Result<Self> {
        Ok(Self {
            vm: if active {
                Vm::new(program, entry)?
            } else {
                Vm::inactive(program.module())
            },
            delay: 0,
        })
    }
    /// Begin the pass.
    ///
    /// - `program` The script program to execute or query.
    /// - `policy` The policy used by this operation.
    ///
    /// Returns the resulting `ScriptPass`, or an error if the operation cannot complete.
    pub fn begin_pass(&mut self, program: &Program, policy: PassPolicy) -> Result<ScriptPass> {
        if policy.module() != program.module() || self.vm.module() != program.module() {
            return Err(Error("script pass module mismatch"));
        }
        if self.vm.pending_callback().is_some() {
            return Err(Error("pending EMC callback requires its original pass"));
        }
        let mut pass = ScriptPass {
            policy,
            remaining: policy.budget(),
            executed: 0,
            finished: None,
            pending: None,
        };
        if self.delay != 0 {
            self.delay -= 1;
            pass.finished = Some(PassEnd::Countdown);
        } else if self.vm.pc().is_none() {
            if let PassPolicy::Building { entry, .. } = policy {
                self.vm.restart(program, entry)?;
                pass.finished = Some(PassEnd::Restarted);
            } else {
                pass.finished = Some(PassEnd::Inactive);
            }
        } else if let PassPolicy::Unit { selected, .. } = policy {
            self.vm.registers[3] = selected.id() as i16;
        }
        Ok(pass)
    }
}

/// The possible pass policy values used by scripts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassPolicy {
    /// The unit alternative for pass policy.
    Unit {
        /// The selected stored for this unit.
        selected: House,
        /// Whether long budget applies to this unit.
        long_budget: bool },
    /// The building alternative for pass policy.
    Building {
        /// The record to process.
        entry: usize,
        /// Whether turret applies to this building.
        turret: bool },
    /// The team alternative for pass policy.
    Team,
}
impl PassPolicy {
    /// Obtain the unit for the pass policy.
    ///
    /// - `unit` The field unit to inspect or update.
    /// - `catalog` The catalog of field and structure types.
    /// - `selected` The selected used by this operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns the constructed pass policy.
    pub fn unit(unit: &Unit, catalog: &TypeCatalog, selected: House, viewport: Viewport) -> Self {
        let visible = unit.cell().is_some_and(|cell| viewport.contains(cell));
        Self::Unit {
            selected,
            long_budget: visible || catalog.fields[unit.kind.id()].stats.flags & 0x800 != 0,
        }
    }
    /// Obtain the building for the pass policy.
    ///
    /// - `building` The structure to inspect or update.
    ///
    /// Returns the constructed pass policy.
    pub fn building(building: &Building) -> Self {
        let entry = building.kind.id();
        Self::Building {
            entry,
            turret: matches!(entry, 15 | 16),
        }
    }
    /// Obtain the module for the pass policy.
    ///
    /// Returns the module.
    fn module(self) -> Module {
        match self {
            Self::Unit { .. } => Module::Unit,
            Self::Building { .. } => Module::Build,
            Self::Team => Module::Team,
        }
    }
    /// Obtain the budget for the pass policy.
    ///
    /// Returns the budget.
    pub fn budget(self) -> u8 {
        match self {
            Self::Unit {
                long_budget: true, ..
            } => 49,
            Self::Unit { .. } => 17,
            Self::Building { .. } => 3,
            Self::Team => 1,
        }
    }
}
/// The possible pass end values used by scripts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassEnd {
    /// The countdown alternative for pass end.
    Countdown,
    /// The inactive alternative for pass end.
    Inactive,
    /// The restarted alternative for pass end.
    Restarted,
    /// The budget alternative for pass end.
    Budget,
    /// The operation is waiting for its next observation.
    Waiting,
    /// The halted alternative for pass end.
    Halted,
}
/// The possible pass step values used by scripts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassStep {
    /// The callback alternative for pass step.
    Callback(CallbackRequest),
    /// The finished alternative for pass step.
    Finished {
        /// The executed stored for this finished.
        executed: u8,
        /// The reason stored for this finished.
        reason: PassEnd },
}
/// The callback reply used by the scripts module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallbackReply {
    /// The value supplied for conversion or assignment.
    pub value: i16,
    /// The delay associated with this callback reply, when present.
    pub delay: Option<u16>,
}
impl CallbackReply {
    /// Obtain the value for the callback reply.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed callback reply.
    pub fn value(value: i16) -> Self {
        Self { value, delay: None }
    }
}
/// The script pass used by the scripts module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptPass {
    /// The policy stored for this script pass.
    policy: PassPolicy,
    /// The remaining stored for this script pass.
    remaining: u8,
    /// The executed stored for this script pass.
    executed: u8,
    /// The finished associated with this script pass, when present.
    finished: Option<PassEnd>,
    /// The pending associated with this script pass, when present.
    pending: Option<CallbackRequest>,
}
impl ScriptPass {
    /// Complete the instruction.
    fn complete_instruction(&mut self) {
        self.remaining -= 1;
        self.executed += 1;
    }
    /// Obtain the finish for the script pass.
    ///
    /// - `state` The state to update.
    /// - `reason` Cause recorded in the error or status report.
    ///
    /// Returns the finish.
    fn finish(&mut self, state: &mut ScriptState, reason: PassEnd) -> PassStep {
        if self.finished.is_none() {
            // BUILD continues executing after a delay callback; turret
            // delays are halved on the normal (non-halt) return path.
            if matches!(self.policy, PassPolicy::Building { turret: true, .. })
                && reason == PassEnd::Budget
            {
                state.delay = ((state.delay as i16) >> 1) as u16;
            }
            self.finished = Some(reason);
        } // coverage-exclude: Advance returns an already finished pass before reaching this helper.
        PassStep::Finished {
            executed: self.executed,
            reason,
        }
    }
    /// Advance the script pass.
    ///
    /// - `state` The state to update.
    /// - `program` The script program to execute or query.
    ///
    /// Returns the resulting `PassStep`, or an error if the operation cannot complete.
    pub fn advance(&mut self, state: &mut ScriptState, program: &Program) -> Result<PassStep> {
        if let Some(reason) = self.finished {
            return Ok(PassStep::Finished {
                executed: self.executed,
                reason,
            });
        }
        if program.module() != self.policy.module() || state.vm.module() != program.module() {
            return Err(Error("script pass module mismatch"));
        }
        if self.pending != state.vm.pending_callback() {
            return Err(Error("EMC pass no longer owns the pending callback"));
        }
        if let Some(request) = self.pending {
            return Ok(PassStep::Callback(request));
        }
        loop {
            if matches!(self.policy, PassPolicy::Unit { .. }) && state.delay != 0 {
                return Ok(self.finish(state, PassEnd::Waiting));
            }
            if self.remaining == 0 {
                return Ok(self.finish(state, PassEnd::Budget));
            }
            // A callback can clear the context. The next interpreter call
            // returns zero without executing an EMC instruction.
            if state.vm.pc().is_none() {
                return Ok(self.finish(state, PassEnd::Halted));
            }
            match state.vm.step(program)? {
                Step::Advanced => self.complete_instruction(),
                Step::Callback(request) => {
                    self.pending = Some(request);
                    return Ok(PassStep::Callback(request));
                }
                Step::Halted => {
                    self.complete_instruction();
                    return Ok(self.finish(state, PassEnd::Halted));
                }
            }
        }
    }
    /// Obtain the reply for the script pass.
    ///
    /// - `state` The state to update.
    /// - `response` Response received from the associated subsystem.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn reply(&mut self, state: &mut ScriptState, response: CallbackReply) -> Result<()> {
        self.reply_with_retry(state, response, false)
    }
    /// Obtain the reply with retry for the script pass.
    ///
    /// - `state` The state to update.
    /// - `response` Response received from the associated subsystem.
    /// - `retry` Whether to retry.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn reply_with_retry(
        &mut self,
        state: &mut ScriptState,
        response: CallbackReply,
        retry: bool,
    ) -> Result<()> {
        if self.finished.is_some()
            || self.remaining == 0
            || state.vm.module() != self.policy.module()
            || self.pending.is_none()
            || self.pending != state.vm.pending_callback()
        {
            return Err(Error("callback outside active script pass"));
        }
        state
            .vm
            .complete_callback_with_retry(response.value, retry)?;
        if let Some(delay) = response.delay {
            state.delay = delay;
        }
        self.pending = None;
        self.complete_instruction();
        Ok(())
    }

    /// Opcode 14 publishes its return value to the live context, even
    /// when the callback reset that context or made it inactive. In that
    /// case do not restore the old continuation or restart the pass budget.
    ///
    /// - `state` The state to update.
    /// - `response` Response received from the associated subsystem.
    /// - `retry` Whether to retry.
    /// - `argument0` The argument0, if supplied.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn reply_live(
        &mut self,
        state: &mut ScriptState,
        response: CallbackReply,
        retry: bool,
        argument0: Option<i16>,
    ) -> Result<()> {
        if self.pending.is_none() {
            return Err(Error("no pending EMC callback in this pass"));
        }
        if state.vm.pending_callback().is_some() {
            if let Some(value) = argument0 {
                state.vm.replace_argument(0, value)?;
            }
            return self.reply_with_retry(state, response, retry);
        }
        if self.finished.is_some()
            || self.remaining == 0
            || state.vm.module() != self.policy.module()
        {
            return Err(Error("callback outside active script pass"));
        }
        state.vm.result = response.value;
        if let Some(delay) = response.delay {
            state.delay = delay;
        }
        self.pending = None;
        self.complete_instruction();
        Ok(())
    }
}

/// The viewport used by the scripts module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    /// The origin relative to which coordinates are interpreted.
    pub origin: Cell,
}
impl Viewport {
    /// Check the contains condition for the viewport.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns whether the contains test or action succeeded.
    pub fn contains(self, cell: Cell) -> bool {
        u16::from(cell.x) >= u16::from(self.origin.x)
            && u16::from(cell.x) < u16::from(self.origin.x) + 11
            && u16::from(cell.y) >= u16::from(self.origin.y)
            && u16::from(cell.y) < u16::from(self.origin.y) + 8
    }
}

/// The script contexts used by the scripts module.
#[derive(Debug, Default, Clone)]
pub struct ScriptContexts {
    /// The units stored for this script contexts.
    pub units: BTreeMap<UnitId, ScriptState>,
    /// The buildings stored for this script contexts.
    pub buildings: BTreeMap<BuildingId, ScriptState>,
    /// The teams stored for this script contexts.
    pub teams: Vec<ScriptState>,
}
impl ScriptContexts {
    /// Initialize the script contexts.
    ///
    /// - `units` The units used by this operation.
    /// - `buildings` The buildings used by this operation.
    /// - `teams` The teams used by this operation.
    /// - `programs` The programs used by this operation.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub(super) fn initialize<'a>(
        units: impl IntoIterator<Item = &'a Unit>,
        buildings: impl IntoIterator<Item = &'a Building>,
        teams: &[TeamSpawn],
        programs: &BTreeMap<Module, Program>,
    ) -> Result<Self> {
        let program = |m| {
            programs
                .get(&m)
                .ok_or(Error("missing entity script program"))
        };
        let mut contexts = Self::default();
        for unit in units {
            let active = matches!(unit.location, UnitLocation::Deployed(_))
                && !matches!(unit.order, Order::Hunt | Order::ScriptOnly);
            let mut state = ScriptState::new(program(Module::Unit)?, unit.kind.id(), active)?;
            if active {
                state.vm.registers[0] = unit.order as i16;
            }
            contexts.units.insert(unit.id, state);
        }
        for building in buildings {
            contexts.buildings.insert(
                building.id,
                ScriptState::new(program(Module::Build)?, building.kind.id(), true)?,
            );
        }
        for team in teams {
            contexts.teams.push(ScriptState::new(
                program(Module::Team)?,
                usize::from(team.script_entry),
                true,
            )?);
        }
        Ok(contexts)
    }
}

/// Deterministic game random stream, expressed as a 24-bit feedback state.
/// Seed injection is explicit; no dependence on operating system randomness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameRandom {
    /// The state stored for this game random.
    state: [u8; 3],
    /// Authored byte source for search and rollback tests.
    #[cfg(test)]
    controlled: Option<ControlledBytes>,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ControlledBytes {
    first: u8,
    first_count: u32,
    other: u8,
    period: Option<std::num::NonZeroU32>,
    consumed: u32,
}

impl GameRandom {
    /// Logical feedback seed established by the original cold startup.
    ///
    /// Returns the constructed game random.
    pub fn cold_start() -> Self {
        Self::new([0x9f, 0x28, 0x5a])
    }

    /// Construct the game random with the supplied initial state.
    ///
    /// - `seed` The seed used by this operation.
    ///
    /// Returns the constructed game random.
    pub fn new(seed: [u8; 3]) -> Self {
        Self {
            state: seed,
            #[cfg(test)]
            controlled: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn controlled(first: u8, first_count: u32, other: u8) -> Self {
        Self {
            controlled: Some(ControlledBytes { first, first_count, other, period: None, consumed: 0 }),
            ..Self::new([0; 3])
        }
    }

    #[cfg(test)]
    pub(crate) fn controlled_period(first: u8, first_count: u32, other: u8, other_count: u32) -> Self {
        let mut random = Self::controlled(first, first_count, other);
        random.controlled.as_mut().unwrap().period = std::num::NonZeroU32::new(first_count + other_count);
        random
    }

    #[cfg(test)]
    pub(crate) fn controlled_draws(self) -> u32 {
        self.controlled.expect("authored byte source").consumed
    }
    /// Read the state recorded in the game random.
    ///
    /// Returns the state values in the order shown by the signature.
    pub fn state(self) -> [u8; 3] {
        self.state
    }
    /// Obtain the next byte for the game random.
    ///
    /// Returns the next byte.
    pub fn next_byte(&mut self) -> u8 {
        #[cfg(test)]
        if let Some(controlled) = &mut self.controlled {
            let draw = controlled.period.map_or(controlled.consumed, |period| controlled.consumed % period.get());
            controlled.consumed = controlled.consumed.saturating_add(1);
            return if draw < controlled.first_count { controlled.first } else { controlled.other };
        }
        let [a, b, c] = self.state;
        let feedback = ((c >> 2) ^ c ^ (b >> 7) ^ 1) & 1;
        self.state = [
            (a << 1) | ((c >> 1) & 1),
            (b << 1) | (a >> 7),
            (c >> 1) | (feedback << 7),
        ];
        self.state[1] ^ self.state[2]
    }
    /// Select a value in an inclusive byte range using one draw from [`Self::next_byte`].
    ///
    /// Clear successive high bits of the same byte until the offset fits the range.
    /// Keep this nonuniform mapping when replacing the generator because it materially
    /// affects gameplay. For example, with uniform input bytes, `range(0, 26)` selects
    /// each starport stock index from 11 through 15 twice as often as each other index.
    /// Uniform sampling would also change how often idle units turn.
    ///
    /// - `lower` Inclusive start of the wrapping range.
    /// - `upper` Inclusive end of the wrapping range.
    ///
    /// Returns `lower` plus the masked offset. A span of 256 wraps to zero in
    /// byte arithmetic, so `range(0, 255)` always returns zero and still consumes a byte.
    pub fn range(&mut self, lower: u8, upper: u8) -> u8 {
        range_from_byte(self.next_byte(), lower, upper)
    }
    /// Next team scheduling deadline; the time base is provided by the game.
    ///
    /// - `now` The current tick on this operation's clock.
    ///
    /// Returns the team deadline.
    pub fn team_deadline(&mut self, now: u64) -> u64 {
        u64::from((now as u32).wrapping_add(u32::from(self.next_byte() & 7) + 5))
    }
}

/// Apply the inclusive wrapping range mapping to an already drawn byte.
///
/// - `value` One sampled byte.
/// - `lower` The inclusive start bound.
/// - `upper` The inclusive end bound.
///
/// Returns the masked offset added to the lower bound.
fn range_from_byte(mut value: u8, lower: u8, upper: u8) -> u8 {
    let size = upper.wrapping_sub(lower).wrapping_add(1);
    let mut mask = u8::MAX;
    while value >= size && value != 0 {
        mask >>= 1;
        value &= mask;
    }
    lower.wrapping_add(value)
}

/// The team clock maintained across observations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TeamClock {
    /// The deadline stored for this team clock.
    pub deadline: u64,
}
impl TeamClock {
    /// A not-due pass must consume no random sample.
    ///
    /// - `now` The current tick on this operation's clock.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the begin test or action succeeded.
    pub fn begin(&mut self, now: u64, random: &mut GameRandom) -> bool {
        if (now as i32) < self.deadline as i32 {
            return false;
        }
        self.deadline = random.team_deadline(now);
        true
    }
}

/// Shared delay and random-range callbacks. Return None for
/// all other gameplay requests: the caller must implement their effects.
///
/// - `request` The request used by this operation.
/// - `vm` The vm used by this operation.
/// - `random` The mission random number stream, advanced when a draw is needed.
///
/// Returns the common callback if available, or an error if the operation fails.
pub fn common_callback(
    request: CallbackRequest,
    vm: &Vm,
    random: &mut GameRandom,
) -> Result<Option<CallbackReply>> {
    if request.module != vm.module() {
        return Err(Error("callback module mismatch"));
    }
    use Module::*;
    let response = match (request.module, request.slot) {
        (Unit, 16) | (Team, 0) | (Build, 0) => {
            let ticks = vm.argument(0)? / 5;
            CallbackReply {
                value: ticks,
                delay: Some(ticks as u16),
            }
        }
        (Unit, 60) | (Team, 10) => {
            let duration = u32::from(vm.argument(0)? as u16);
            let scaled = ((duration * u32::from(random.next_byte()) + 80) / 256).min(65535) as u16;
            let ticks = scaled / 5;
            CallbackReply {
                value: ticks as i16,
                delay: Some(ticks),
            }
        }
        (Unit, 23) => {
            let lower = vm.argument(0)? as u8;
            let upper = vm.argument(1)? as u8;
            CallbackReply::value(i16::from(random.range(lower, upper)))
        }
        _ => return Ok(None),
    };
    Ok(Some(response))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::EmcScript;

    #[test]
    fn byte_range_mapping_matches_all_bounds_and_samples() {
        for lower in 0..=u8::MAX {
            for upper in 0..=u8::MAX {
                let span = (256 + u16::from(upper) - u16::from(lower) + 1) % 256;
                for byte in 0..=u8::MAX {
                    let mut period = 256;
                    let byte_word = u16::from(byte);
                    while period > 1 && byte_word % period >= span {
                        period /= 2;
                    }
                    let expected = lower.wrapping_add((byte_word % period) as u8);
                    assert_eq!(range_from_byte(byte, lower, upper), expected, "{lower}, {upper}, {byte}");
                }
            }
        }
    }

    #[test]
    fn logical_range_consumes_exactly_one_byte_even_for_degenerate_bounds() {
        let mut random = GameRandom::new([58, 174, 109]);
        let mut expected = random;
        assert_eq!(random.range(86, 86), 86);
        expected.next_byte();
        assert_eq!(random, expected);
        assert_eq!(random.range(0, 255), 0);
        expected.next_byte();
        assert_eq!(random, expected);
        assert_eq!(random.range(1, 0), 1);
        expected.next_byte();
        assert_eq!(random, expected);
        for (start, end) in [(250, 7), (0, 26), (9, 127), (231, 252)] {
            let byte = expected.next_byte();
            assert_eq!(random.range(start, end), range_from_byte(byte, start, end));
            assert_eq!(random, expected);
        }
    }

    #[test]
    fn callback_context_clear_does_not_consume_an_empty_instruction() {
        for (module, policy, budget) in [
            (
                Module::Unit,
                PassPolicy::Unit {
                    selected: House::Atreides,
                    long_budget: false,
                },
                17,
            ),
            (
                Module::Build,
                PassPolicy::Building {
                    entry: 0,
                    turret: true,
                },
                3,
            ),
            (Module::Team, PassPolicy::Team, 1),
        ] {
            for prefix in [0usize, usize::from(budget - 1)] {
                let mut words = vec![0x4101u16; prefix];
                words.extend([0x4e01, 0x8000 | (prefix as u16 + 1)]);
                let p = Program::decode(
                    module,
                    &EmcScript {
                        order: vec![0],
                        bytecode: words.iter().flat_map(|w| w.to_be_bytes()).collect(),
                    },
                )
                .unwrap();
                let mut state = ScriptState::new(&p, 0, true).unwrap();
                state.vm.registers[1] = 71;
                let mut pass = state.begin_pass(&p, policy).unwrap();
                assert!(matches!(
                    pass.advance(&mut state, &p).unwrap(),
                    PassStep::Callback(_)
                ));
                state.vm.deactivate();
                assert!(pass.advance(&mut state, &p).is_err());
                let delay = (module != Module::Unit).then_some(46);
                pass.reply_live(&mut state, CallbackReply { value: 42, delay }, false, None)
                    .unwrap();
                assert!(pass
                    .reply_live(&mut state, CallbackReply::value(99), false, None)
                    .is_err());
                assert_eq!(
                    pass.advance(&mut state, &p).unwrap(),
                    PassStep::Finished {
                        executed: prefix as u8 + 1,
                        reason: if prefix as u8 + 1 == budget {
                            PassEnd::Budget
                        } else {
                            PassEnd::Halted
                        },
                    }
                );
                assert_eq!(state.vm.result, 42);
                assert_eq!(state.vm.registers[1], 71);
                assert_eq!(
                    state.delay,
                    if module == Module::Build && prefix == usize::from(budget - 1) {
                        23
                    } else {
                        delay.unwrap_or(0)
                    }
                );
                assert!(state.vm.pc().is_none());
            }
        }
    }

    #[test]
    fn mismatched_modules_leave_script_passes_and_callbacks_unchanged() {
        let script = EmcScript {
            order: vec![0],
            bytecode: [0x4e01u16, 0x8000]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        };
        let team = Program::decode(Module::Team, &script).unwrap();
        let unit = Program::decode(Module::Unit, &script).unwrap();
        let mut team_state = ScriptState::new(&team, 0, true).unwrap();
        let mut unit_state = ScriptState::new(&unit, 0, true).unwrap();
        let saved = unit_state.clone();
        assert_eq!(
            unit_state.begin_pass(&unit, PassPolicy::Team).unwrap_err(),
            Error("script pass module mismatch")
        );
        let mut pass = team_state.begin_pass(&team, PassPolicy::Team).unwrap();
        assert_eq!(
            pass.advance(&mut unit_state, &unit),
            Err(Error("script pass module mismatch"))
        );
        let request = CallbackRequest {
            module: Module::Team,
            slot: 1,
        };
        assert_eq!(
            pass.advance(&mut team_state, &team).unwrap(),
            PassStep::Callback(request)
        );
        let mut random = GameRandom::new([23, 42, 67]);
        let seed = random;
        assert_eq!(
            common_callback(request, &unit_state.vm, &mut random),
            Err(Error("callback module mismatch"))
        );
        assert_eq!(
            pass.reply_live(&mut unit_state, CallbackReply::value(81), false, None),
            Err(Error("callback outside active script pass"))
        );
        assert_eq!(unit_state, saved);
        assert_eq!(random, seed);
        assert_eq!(
            pass.advance(&mut team_state, &team).unwrap(),
            PassStep::Callback(request)
        );
        pass.reply(&mut team_state, CallbackReply::value(32))
            .unwrap();
        let end = PassStep::Finished {
            executed: 1,
            reason: PassEnd::Budget,
        };
        assert_eq!(pass.advance(&mut team_state, &team).unwrap(), end);
        assert_eq!(pass.advance(&mut team_state, &team).unwrap(), end);
    }

    #[test]
    fn script_context_initialization_rejects_a_missing_team_entry() {
        let program = Program::decode(
            Module::Team,
            &EmcScript {
                order: vec![0],
                bytecode: 0x8000u16.to_be_bytes().to_vec(),
            },
        )
        .unwrap();
        let programs = BTreeMap::from([(Module::Team, program)]);
        let spawn = TeamSpawn {
            owner: House::Atreides,
            script_entry: 1,
            movement_class: 1,
            min_members: 1,
            max_members: 5,
        };
        assert_eq!(
            ScriptContexts::initialize(&[], &[], &[spawn], &programs).unwrap_err(),
            Error("invalid EMC order")
        );
    }
    #[test]
    fn suspended_pass_keeps_budget_and_requires_real_host_reply() {
        let words = [0x4e01u16, 0x8000];
        let p = Program::decode(
            Module::Unit,
            &EmcScript {
                order: vec![0],
                bytecode: words.into_iter().flat_map(u16::to_be_bytes).collect(),
            },
        )
        .unwrap();
        let mut state = ScriptState::new(&p, 0, true).unwrap();
        let mut random = GameRandom::new([0; 3]);
        let mut pass = state
            .begin_pass(
                &p,
                PassPolicy::Unit {
                    selected: House::Atreides,
                    long_budget: false,
                },
            )
            .unwrap();
        let mut calls = 0;
        loop {
            match pass.advance(&mut state, &p).unwrap() {
                PassStep::Callback(request) => {
                    let saved = state.clone();
                    let rng = random;
                    assert_eq!(
                        common_callback(request, &state.vm, &mut random).unwrap(),
                        None
                    );
                    assert_eq!(random, rng);
                    assert_eq!(state, saved);
                    assert_eq!(
                        pass.advance(&mut state, &p).unwrap(),
                        PassStep::Callback(request)
                    );
                    assert_eq!(state, saved);
                    pass.reply(&mut state, CallbackReply::value(11)).unwrap();
                    calls += 1;
                }
                PassStep::Finished { executed, reason } => {
                    assert_eq!((executed, reason), (17, PassEnd::Budget));
                    break;
                }
            }
        }
        assert_eq!(calls, 9);
        assert_eq!(state.vm.result, 11);
        assert!(pass.reply(&mut state, CallbackReply::value(0)).is_err());
    }
}
