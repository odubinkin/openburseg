//! Typed, platform-independent interpreter for the stock EMC scripting language.
//! Script word indices and signed 16-bit values are properties of EMC, not
//! console addresses. Host actions are explicit requests; this VM never
//! invents a gameplay callback result.
use crate::resources::EmcScript;
use std::{collections::BTreeMap, fmt};

/// The possible module values used by EMC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[derive(save_derive::Save)]
pub enum Module {
    /// The unit alternative for module.
    Unit,
    /// The team alternative for module.
    Team,
    /// The build alternative for module.
    Build,
    /// The player alternative for module.
    Player,
}
impl Module {
    /// Construct the module from the supplied name.
    ///
    /// - `name` The resource or item name to look up.
    ///
    /// Returns the name if it is available.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "UNIT.EMC" => Self::Unit,
            "TEAM.EMC" => Self::Team,
            "BUILD.EMC" => Self::Build,
            "PLAYER.EMC" => Self::Player,
            _ => return None,
        })
    }
    /// Obtain the callback count for the module.
    ///
    /// Returns the callback count if it is available.
    pub fn callback_count(self) -> Option<u8> {
        match self {
            Self::Unit => Some(64),
            Self::Team => Some(15),
            Self::Build => Some(25),
            // Extracted program, but not installed by the original runtime.
            Self::Player => None,
        }
    }
}
/// Details of the error from this operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub &'static str);
impl fmt::Display for Error {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Error {}
/// Type alias for the result used by EMC.
pub type Result<T> = std::result::Result<T, Error>;

/// The possible unary values used by EMC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unary {
    /// The logical not alternative for unary.
    LogicalNot,
    /// The negate alternative for unary.
    Negate,
    /// The complement alternative for unary.
    Complement,
}
/// The possible binary values used by EMC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Binary {
    /// The and alternative for binary.
    And,
    /// The or alternative for binary.
    Or,
    /// The equal alternative for binary.
    Equal,
    /// The not equal alternative for binary.
    NotEqual,
    /// The less alternative for binary.
    Less,
    /// The less equal alternative for binary.
    LessEqual,
    /// The greater alternative for binary.
    Greater,
    /// The greater equal alternative for binary.
    GreaterEqual,
    /// The add alternative for binary.
    Add,
    /// The subtract alternative for binary.
    Subtract,
    /// The multiply alternative for binary.
    Multiply,
    /// The divide alternative for binary.
    Divide,
    /// The shift right alternative for binary.
    ShiftRight,
    /// The shift left alternative for binary.
    ShiftLeft,
    /// The bit and alternative for binary.
    BitAnd,
    /// The bit or alternative for binary.
    BitOr,
    /// The remainder alternative for binary.
    Remainder,
    /// The xor alternative for binary.
    Xor,
}
impl Binary {
    /// Decode the binary.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the binary on success, or the error that prevented it from being created.
    fn decode(value: u16) -> Result<Self> {
        use Binary::*;
        [
            And,
            Or,
            Equal,
            NotEqual,
            Less,
            LessEqual,
            Greater,
            GreaterEqual,
            Add,
            Subtract,
            Multiply,
            Divide,
            ShiftRight,
            ShiftLeft,
            BitAnd,
            BitOr,
            Remainder,
            Xor,
        ]
        .get(usize::from(value & 31))
        .copied()
        .ok_or(Error("unsupported EMC binary operator"))
    }
    /// Obtain the apply for the binary.
    ///
    /// - `a` The first operand.
    /// - `b` The second operand.
    ///
    /// Returns the resulting signed 16-bit value, or an error if the operation cannot complete.
    fn apply(self, a: i16, b: i16) -> Result<i16> {
        use Binary::*;
        Ok(match self {
            And => i16::from(a != 0 && b != 0),
            Or => i16::from(a != 0 || b != 0),
            Equal => i16::from(a == b),
            NotEqual => i16::from(a != b),
            Less => i16::from(a < b),
            LessEqual => i16::from(a <= b),
            Greater => i16::from(a > b),
            GreaterEqual => i16::from(a >= b),
            Add => a.wrapping_add(b),
            Subtract => a.wrapping_sub(b),
            Multiply => a.wrapping_mul(b),
            Divide => {
                if b == 0 {
                    return Err(Error("EMC division by zero"));
                }
                a.checked_div(b).unwrap_or(a)
            }
            Remainder => {
                if b == 0 {
                    return Err(Error("EMC remainder by zero"));
                }
                a.checked_rem(b).unwrap_or(0)
            }
            ShiftRight => a >> (u32::from(b as u16 & 63).min(15)),
            ShiftLeft => a.checked_shl(u32::from(b as u16 & 63)).unwrap_or(0),
            BitAnd => a & b,
            BitOr => a | b,
            Xor => a ^ b,
        })
    }
}
/// The possible operation values used by EMC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    /// The jump alternative for operation.
    Jump(u16),
    /// The set result alternative for operation.
    SetResult(i16),
    /// The push result alternative for operation.
    PushResult,
    /// The enter call alternative for operation.
    EnterCall,
    /// The push alternative for operation.
    Push(i16),
    /// The load register alternative for operation.
    LoadRegister(u8),
    /// The load local alternative for operation.
    LoadLocal(u8),
    /// The load argument alternative for operation.
    LoadArgument(u8),
    /// The pop result alternative for operation.
    PopResult,
    /// The return alternative for operation.
    Return,
    /// The store register alternative for operation.
    StoreRegister(u8),
    /// The store local alternative for operation.
    StoreLocal(u8),
    /// The store argument alternative for operation.
    StoreArgument(u8),
    /// The drop alternative for operation.
    Drop(u8),
    /// The reserve alternative for operation.
    Reserve(u8),
    /// The host call alternative for operation.
    HostCall(u8),
    /// The jump if zero alternative for operation.
    JumpIfZero(u16),
    /// The unary alternative for operation.
    Unary(Unary),
    /// The binary alternative for operation.
    Binary(Binary),
}
/// The instruction used by the EMC module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    /// The operation stored for this instruction.
    pub operation: Operation,
    /// The next stored for this instruction.
    pub next: u16,
}
/// The program used by the EMC module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The module stored for this program.
    module: Module,
    /// The order to assign or inspect.
    order: Vec<u16>,
    /// The instructions stored for this program.
    instructions: BTreeMap<u16, Instruction>,
}
/// Stack capacity used to bound this operation.
const STACK_CAPACITY: usize = 15;
/// Register count used to bound this operation.
const REGISTER_COUNT: usize = 5;
/// Obtain the register for the EMC.
///
/// - `arg` The argument used by this operation.
///
/// Returns the resulting byte, or an error if the operation cannot complete.
fn register(arg: u16) -> Result<u8> {
    if usize::from(arg) < REGISTER_COUNT {
        Ok(arg as u8)
    } else {
        Err(Error("invalid EMC register"))
    }
}
/// Obtain the slot number for the EMC.
///
/// - `arg` The argument used by this operation.
///
/// Returns the resulting byte, or an error if the operation cannot complete.
fn slot_number(arg: u16) -> Result<u8> {
    if (1..=STACK_CAPACITY as u16).contains(&arg) {
        Ok(arg as u8)
    } else {
        Err(Error("invalid EMC frame slot"))
    }
}
/// Obtain the stack count for the EMC.
///
/// - `arg` The argument used by this operation.
///
/// Returns the resulting byte, or an error if the operation cannot complete.
fn stack_count(arg: u16) -> Result<u8> {
    if usize::from(arg) <= STACK_CAPACITY {
        Ok(arg as u8)
    } else {
        Err(Error("invalid EMC stack adjustment"))
    }
}
impl Program {
    /// Decode the program.
    ///
    /// - `module` The module used by this operation.
    /// - `script` The script used by this operation.
    ///
    /// Returns the program on success, or the error that prevented it from being created.
    pub fn decode(module: Module, script: &EmcScript) -> Result<Self> {
        if script.bytecode.is_empty()
            || !script.bytecode.len().is_multiple_of(2)
            || script.bytecode.len() / 2 > 32767
            || script.order.is_empty()
        {
            return Err(Error("invalid EMC program dimensions"));
        }
        let words: Vec<_> = script
            .bytecode
            .chunks_exact(2)
            .map(|b| u16::from_be_bytes([b[0], b[1]]))
            .collect();
        let mut instructions = BTreeMap::new();
        let mut cursor = 0;
        while cursor < words.len() {
            let start = cursor as u16;
            let word = words[cursor];
            cursor += 1;
            let (op, arg) = if word & 0x8000 != 0 {
                (0, word & 0x7fff)
            } else {
                let arg = if word & 0x4000 != 0 {
                    word as u8 as i8 as i16 as u16
                } else if word & 0x2000 != 0 {
                    let arg = *words.get(cursor).ok_or(Error("truncated EMC operand"))?;
                    cursor += 1;
                    arg
                } else {
                    0
                };
                ((word >> 8) & 31, arg)
            };
            use Operation::*;
            let operation = match (op, arg) {
                (0, _) => Jump(arg),
                (1, _) => SetResult(arg as i16),
                (2, 0) => PushResult,
                (2, 1) => EnterCall,
                (3 | 4, _) => Push(arg as i16),
                (5, _) => LoadRegister(register(arg)?),
                (6, _) => LoadLocal(slot_number(arg)?),
                (7, _) => LoadArgument(slot_number(arg)?),
                (8, 0) => PopResult,
                (8, 1) => Return,
                (9, _) => StoreRegister(register(arg)?),
                (10, _) => StoreLocal(slot_number(arg)?),
                (11, _) => StoreArgument(slot_number(arg)?),
                (12, _) => Drop(stack_count(arg)?),
                (13, _) => Reserve(stack_count(arg)?),
                (14, _) if module.callback_count().is_none_or(|n| (arg as u8) < n) => {
                    HostCall(arg as u8)
                }
                (15, _) => JumpIfZero(arg & 0x7fff),
                (16, 0) => Unary(crate::emc::Unary::LogicalNot),
                (16, 1) => Unary(crate::emc::Unary::Negate),
                (16, 2) => Unary(crate::emc::Unary::Complement),
                (17, _) => Binary(crate::emc::Binary::decode(arg)?),
                _ => return Err(Error("unsupported EMC instruction or operand")),
            };
            instructions.insert(
                start,
                Instruction {
                    operation,
                    next: cursor as u16,
                },
            );
        }
        let is_start = |pc: u16| instructions.contains_key(&pc);
        if script.order.iter().any(|&pc| !is_start(pc)) {
            return Err(Error("invalid EMC order target"));
        }
        for instruction in instructions.values() {
            use Operation::*;
            match instruction.operation {
                Jump(target) | JumpIfZero(target) if !is_start(target) => {
                    return Err(Error("invalid EMC jump target"))
                }
                EnterCall => {
                    let jump = instructions
                        .get(&instruction.next)
                        .ok_or(Error("missing EMC call jump"))?;
                    if !matches!(jump.operation, Jump(_))
                        || jump.next != instruction.next + 1
                        || !is_start(jump.next)
                    {
                        return Err(Error("invalid EMC compiler call sequence"));
                    }
                }
                _ => {}
            }
            if !matches!(instruction.operation, Jump(_) | Return) && !is_start(instruction.next) {
                return Err(Error("EMC fallthrough outside program"));
            }
        }
        Ok(Self {
            module,
            order: script.order.clone(),
            instructions,
        })
    }
    /// Read the module recorded in the program.
    ///
    /// Returns the module.
    pub fn module(&self) -> Module {
        self.module
    }
    /// Obtain the order for the program.
    ///
    /// Returns the order.
    pub fn order(&self) -> &[u16] {
        &self.order
    }
    /// Obtain the instructions for the program.
    ///
    /// Returns the instructions.
    pub fn instructions(&self) -> &BTreeMap<u16, Instruction> {
        &self.instructions
    }
}

/// Frame markers are typed, not aliases into object storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub enum StackValue {
    /// The word alternative for stack value.
    Word(i16),
    /// The return address alternative for stack value.
    ReturnAddress(u16),
    /// The saved frame alternative for stack value.
    SavedFrame(usize),
}
/// The callback request used by the EMC module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct CallbackRequest {
    /// The module stored for this callback request.
    pub module: Module,
    /// The slot index to inspect or use.
    pub slot: u8,
}
/// The possible step values used by EMC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The advanced alternative for step.
    Advanced,
    /// The callback alternative for step.
    Callback(CallbackRequest),
    /// The halted alternative for step.
    Halted,
}
/// The vm used by the EMC module.
#[derive(Debug, Clone, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct Vm {
    /// The module stored for this vm.
    module: Module,
    /// The program counter at the operation.
    pc: Option<u16>,
    /// The outcome to read or propagate.
    pub result: i16,
    /// The registers stored for this vm.
    pub registers: [i16; REGISTER_COUNT],
    /// The slots stored for this vm.
    slots: [StackValue; STACK_CAPACITY],
    /// The depth stored for this vm.
    depth: usize,
    /// The frame base stored for this vm.
    frame_base: usize,
    /// The pending associated with this vm, when present.
    pending: Option<(CallbackRequest, u16)>,
}
impl Vm {
    /// Obtain the inactive for the vm.
    ///
    /// - `module` The module used by this operation.
    ///
    /// Returns the constructed vm.
    pub fn inactive(module: Module) -> Self {
        Self {
            module,
            pc: None,
            result: 0,
            registers: [0; REGISTER_COUNT],
            slots: [StackValue::Word(0); STACK_CAPACITY],
            depth: 0,
            frame_base: 0,
            pending: None,
        }
    }
    /// Read the module recorded in the vm.
    ///
    /// Returns the module.
    pub fn module(&self) -> Module {
        self.module
    }
    /// Construct the vm with the supplied initial state.
    ///
    /// - `program` The script program to execute or query.
    /// - `order` The order to assign or inspect.
    ///
    /// Returns the vm on success, or the error that prevented it from being created.
    pub fn new(program: &Program, order: usize) -> Result<Self> {
        let mut vm = Self::inactive(program.module);
        vm.restart(program, order)?;
        Ok(vm)
    }
    /// Re-enter an order, retaining script registers and reusable operand slots.
    ///
    /// - `program` The script program to execute or query.
    /// - `order` The order to assign or inspect.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn restart(&mut self, program: &Program, order: usize) -> Result<()> {
        if self.module != program.module {
            return Err(Error("EMC module mismatch"));
        }
        let pc = *program.order.get(order).ok_or(Error("invalid EMC order"))?;
        self.deactivate();
        self.pc = Some(pc);
        Ok(())
    }
    /// Reset only execution control. Script variables and reusable local
    /// values belong to the entity, including while its context is inactive.
    pub fn deactivate(&mut self) {
        self.pc = None;
        self.depth = 0;
        self.frame_base = 0;
        self.pending = None;
    }
    /// Obtain the pending callback for the vm.
    ///
    /// Returns the pending callback if it is available.
    pub(crate) fn pending_callback(&self) -> Option<CallbackRequest> {
        self.pending.map(|(request, _)| request)
    }
    /// Read the program counter recorded in the vm.
    ///
    /// Returns the program counter if it is available.
    pub fn pc(&self) -> Option<u16> {
        self.pc
    }
    /// Obtain the stack for the vm.
    ///
    /// Returns the stack.
    pub fn stack(&self) -> &[StackValue] {
        &self.slots[..self.depth]
    }
    /// Read the frame base recorded in the vm.
    ///
    /// Returns the frame base.
    pub fn frame_base(&self) -> usize {
        self.frame_base
    }
    /// Callbacks read arguments in top-first order without consuming them.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns the resulting signed 16-bit value, or an error if the operation cannot complete.
    pub fn argument(&self, index: usize) -> Result<i16> {
        let offset = index
            .checked_add(1)
            .ok_or(Error("invalid EMC argument index"))?;
        let i = self
            .depth
            .checked_sub(offset)
            .ok_or(Error("missing EMC argument"))?;
        self.word(i)
    }
    /// Source callbacks may write an existing operand slot (`UNIT[12]`).
    /// Preserve the frame and reject non-scalar slots.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn replace_argument(&mut self, index: usize, value: i16) -> Result<()> {
        self.argument(index)?;
        self.slots[self.depth - index - 1] = StackValue::Word(value);
        Ok(())
    }

    /// The TEAM contact hook sets script register four, independently of
    /// the current operand stack, call frame, or execution state.
    pub(crate) fn mark_team_contact(&mut self) {
        debug_assert_eq!(self.module, Module::Team);
        self.registers[4] = 1;
    }

    /// Obtain the word for the vm.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns the resulting signed 16-bit value, or an error if the operation cannot complete.
    fn word(&self, index: usize) -> Result<i16> {
        match self.stack().get(index) {
            Some(StackValue::Word(v)) => Ok(*v),
            _ => Err(Error("EMC operand is not a scalar")),
        }
    }
    /// Obtain the reserve for the vm.
    ///
    /// - `count` The number of records or iterations to process.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn reserve(&mut self, count: usize) -> Result<()> {
        let end = self
            .depth
            .checked_add(count)
            .filter(|&n| n <= STACK_CAPACITY)
            .ok_or(Error("EMC stack overflow"))?;
        // Reserving locals retains their previous values, as EMC permits.
        self.depth = end;
        Ok(())
    }
    /// Obtain the push for the vm.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn push(&mut self, value: StackValue) -> Result<()> {
        self.reserve(1)?;
        self.slots[self.depth - 1] = value;
        Ok(())
    }
    /// Push the word.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn push_word(&mut self, value: i16) -> Result<()> {
        self.push(StackValue::Word(value))
    }
    /// Obtain the pop word for the vm.
    ///
    /// Returns the resulting signed 16-bit value, or an error if the operation cannot complete.
    fn pop_word(&mut self) -> Result<i16> {
        if self.depth <= self.frame_base {
            return Err(Error("EMC operand underflow"));
        }
        let value = self.word(self.depth - 1)?;
        self.depth -= 1;
        Ok(value)
    }
    /// Obtain the local index for the vm.
    ///
    /// - `slot` The slot index to inspect or use.
    ///
    /// Returns the computed index or count, or an error if the operation cannot complete.
    fn local_index(&self, slot: u8) -> Result<usize> {
        let i = self.frame_base + usize::from(slot) - 1;
        if i < self.depth {
            Ok(i)
        } else {
            Err(Error("EMC local outside active frame"))
        }
    }
    /// Obtain the argument index for the vm.
    ///
    /// - `slot` The slot index to inspect or use.
    ///
    /// Returns the computed index or count, or an error if the operation cannot complete.
    fn argument_index(&self, slot: u8) -> Result<usize> {
        self.frame_base
            .checked_sub(usize::from(slot) + 2)
            .ok_or(Error("EMC argument outside active frame"))
    }
    /// Complete the callback.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn complete_callback(&mut self, value: i16) -> Result<()> {
        self.complete_callback_with_retry(value, false)
    }
    /// Some stock host actions wait and execute the same EMC instruction
    /// again. This is a language-level retry, not a raw stream rewind.
    ///
    /// - `value` The value supplied for conversion or assignment.
    /// - `retry` Whether to retry.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn complete_callback_with_retry(&mut self, value: i16, retry: bool) -> Result<()> {
        let (_, next) = self
            .pending
            .take()
            .ok_or(Error("no pending EMC callback"))?;
        self.result = value;
        if !retry {
            self.pc = Some(next);
        }
        Ok(())
    }
    /// Invalid script operations are atomic. Host requests stay pending until
    /// the caller actually performs the action and supplies its return value.
    ///
    /// - `program` The script program to execute or query.
    ///
    /// Returns the resulting `Step`, or an error if the operation cannot complete.
    pub fn step(&mut self, program: &Program) -> Result<Step> {
        if self.module != program.module {
            return Err(Error("EMC module mismatch"));
        }
        let mut trial = self.clone();
        let step = trial.execute(program)?;
        *self = trial;
        Ok(step)
    }
    /// Obtain the execute for the vm.
    ///
    /// - `program` The script program to execute or query.
    ///
    /// Returns the resulting `Step`, or an error if the operation cannot complete.
    fn execute(&mut self, program: &Program) -> Result<Step> {
        if let Some((request, _)) = self.pending {
            return Ok(Step::Callback(request));
        }
        let Some(pc) = self.pc else {
            return Ok(Step::Halted);
        };
        let instruction = *program
            .instructions
            .get(&pc)
            .ok_or(Error("invalid EMC program counter"))?;
        self.pc = Some(instruction.next);
        use Operation::*;
        match instruction.operation {
            Jump(target) => self.pc = Some(target),
            SetResult(v) => self.result = v,
            PushResult => self.push_word(self.result)?,
            Push(v) => self.push_word(v)?,
            EnterCall => {
                let jump = program.instructions[&instruction.next];
                self.push(StackValue::ReturnAddress(jump.next))?;
                self.push(StackValue::SavedFrame(self.frame_base))?;
                self.frame_base = self.depth;
            }
            LoadRegister(i) => self.push_word(self.registers[usize::from(i)])?,
            LoadLocal(i) => self.push_word(self.word(self.local_index(i)?)?)?,
            LoadArgument(i) => self.push_word(self.word(self.argument_index(i)?)?)?,
            PopResult => self.result = self.pop_word()?,
            Return => {
                if self.depth == 0 {
                    self.pc = None;
                    return Ok(Step::Halted);
                }
                if self.depth != self.frame_base || self.depth < 2 {
                    return Err(Error("invalid EMC return frame"));
                }
                let (StackValue::ReturnAddress(target), StackValue::SavedFrame(base)) =
                    (self.slots[self.depth - 2], self.slots[self.depth - 1])
                else {
                    return Err(Error("invalid EMC return markers"));
                };
                self.depth -= 2;
                self.frame_base = base;
                self.pc = Some(target);
            }
            StoreRegister(i) => self.registers[usize::from(i)] = self.pop_word()?,
            StoreLocal(i) => {
                let value = self.pop_word()?;
                let index = self.local_index(i)?;
                self.slots[index] = StackValue::Word(value);
            }
            StoreArgument(i) => {
                let value = self.pop_word()?;
                let index = self.argument_index(i)?;
                self.slots[index] = StackValue::Word(value);
            }
            Drop(n) => {
                self.depth = self
                    .depth
                    .checked_sub(usize::from(n))
                    .filter(|&n| n >= self.frame_base)
                    .ok_or(Error("EMC stack adjustment crosses frame"))?;
            }
            Reserve(n) => self.reserve(usize::from(n))?,
            HostCall(slot) => {
                let request = CallbackRequest {
                    module: self.module,
                    slot,
                };
                self.pc = Some(pc);
                self.pending = Some((request, instruction.next));
                return Ok(Step::Callback(request));
            }
            JumpIfZero(target) => {
                if self.pop_word()? == 0 {
                    self.pc = Some(target);
                }
            }
            Unary(op) => {
                let value = self.pop_word()?;
                self.push_word(match op {
                    crate::emc::Unary::LogicalNot => i16::from(value == 0),
                    crate::emc::Unary::Negate => value.wrapping_neg(),
                    crate::emc::Unary::Complement => !value,
                // coverage-exclude-start: Popping the unary operand has already freed the one stack slot that push_word needs.
                })?;
                // coverage-exclude-end
            }
            Binary(op) => {
                let b = self.pop_word()?;
                let a = self.pop_word()?;
                self.push_word(op.apply(a, b)?)?;
            }
        }
        Ok(Step::Advanced)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    fn program(words: &[u16]) -> Result<Program> {
        Program::decode(
            Module::Unit,
            &EmcScript {
                order: vec![0],
                bytecode: words.iter().flat_map(|w| w.to_be_bytes()).collect(),
            },
        )
    }
    #[test]
    fn team_contact_preserves_live_operands_and_reentry() {
        let p = Program::decode(
            Module::Team,
            &EmcScript {
                order: vec![0],
                bytecode: vec![0x44, 0x2b, 0x45, 0x04, 0x48, 0x01],
            },
        ).unwrap();
        let mut vm = Vm::new(&p, 0).unwrap();
        vm.registers = [11, 22, 33, 44, 55];
        assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
        let mut expected = vm.clone();
        expected.registers[4] = 1;
        vm.mark_team_contact();
        assert_eq!(vm, expected);
        assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
        assert_eq!(vm.stack(), &[StackValue::Word(43), StackValue::Word(1)]);
        vm.deactivate();
        vm.mark_team_contact();
        vm.restart(&p, 0).unwrap();
        assert_eq!(vm.registers, [11, 22, 33, 44, 1]);
    }
    #[test]
    fn reentry_retains_logical_variables_and_reusable_locals() {
        // Keep two distinct locals so a restart must preserve both values and their order.
        // provenance: Authored script distinguishes the locals before and after reentry.
        let p = program(&[
            0x4d02, 0x442b, 0x4a01, 0x44f7, 0x4a02, 0x4601, 0x4800, 0x4c02, 0x4801,
        ])
        .unwrap();
        let mut vm = Vm::new(&p, 0).unwrap();
        for _ in 0..7 {
            assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
        }
        assert_eq!(vm.result, 43);
        vm.registers[1] = 71;
        vm.deactivate();
        assert!(vm.pc().is_none() && vm.stack().is_empty());
        assert_eq!(vm.result, 43);
        vm.restart(&p, 0).unwrap();
        vm.step(&p).unwrap();
        assert_eq!(vm.stack(), &[StackValue::Word(43), StackValue::Word(-9)]);
        assert_eq!(vm.registers[1], 71);
        assert_eq!(vm.result, 43);
    }
    #[test]
    fn callback_waits_without_consuming_arguments() {
        let p = program(&[0x4407, 0x4e03, 0x4c01, 0x4801]).unwrap();
        let mut vm = Vm::new(&p, 0).unwrap();
        assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
        let request = Step::Callback(CallbackRequest {
            module: Module::Unit,
            slot: 3,
        });
        assert_eq!(vm.step(&p).unwrap(), request);
        assert_eq!(vm.argument(0).unwrap(), 7);
        assert_eq!(vm.step(&p).unwrap(), request);
        assert_eq!(vm.pc(), Some(1));
        vm.complete_callback(99).unwrap();
        assert_eq!(vm.result, 99);
        assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
        assert_eq!(vm.step(&p).unwrap(), Step::Halted);
        assert!(vm.complete_callback(0).is_err());
    }
    #[test]
    fn rejects_invalid_targets_and_atomic_underflow() {
        assert!(program(&[0x8002, 0x2300, 0, 0x4801]).is_err());
        assert!(program(&[0x4e40, 0x4801]).is_err());
        let p = program(&[0x4c01, 0x4801]).unwrap();
        let mut vm = Vm::new(&p, 0).unwrap();
        let before = vm.clone();
        assert!(vm.step(&p).is_err());
        assert_eq!(vm, before);
    }
    #[test]
    fn call_frames_and_locals() {
        // The callee stores its argument in the second local, loads it as
        // the result and releases both slots before returning to the caller.
        // provenance: Authored script stores an argument, calls and returns through the test stack.
        let p = program(&[
            0x4407, 0x4201, 0x8005, 0x4c01, 0x4801, 0x4d02, 0x4701, 0x4a02, 0x4602, 0x4800, 0x4c02,
            0x4801,
        ])
        .unwrap();
        let mut vm = Vm::new(&p, 0).unwrap();
        for _ in 0..11 {
            assert_eq!(vm.step(&p).unwrap(), Step::Advanced);
        }
        assert_eq!(vm.step(&p).unwrap(), Step::Halted);
        assert_eq!(vm.result, 7);
        assert!(vm.stack().is_empty());
    }

    pub(crate) mod edge_tests;
}
