//! Record VDP port writes in issue order.
//!
//! 0x000FA2 issues four 32-bit writes. The loop at 0x005B06..0x005B4A
//! sends two control longwords and 2,048 zero data words per iteration.
//! The host handles device state and rendering separately.

/// VDP control port used by VDP.
pub const VDP_CONTROL_PORT: u32 = 0x00c0_0004;

/// The possible VDP width values used by VDP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VdpWidth {
    /// The word alternative for VDP width.
    Word,
}

/// The VDP bus write used by the VDP module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VdpBusWrite {
    /// The program counter at the operation.
    pub pc: usize,
    /// The memory address to read, write, or resolve.
    pub address: u32,
    /// The width of the requested area.
    pub width: VdpWidth,
    /// The value supplied for conversion or assignment.
    pub value: u32,
}

/// A run groups consecutive identical VDP writes. The counter includes
/// zero, so an initial value of 0x07FF represents 0x800 writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VdpWriteRun {
    /// The write stored for this VDP write run.
    pub write: VdpBusWrite,
    /// The repeat stored for this VDP write run.
    pub repeat: usize,
}

pub mod queue_submit;
