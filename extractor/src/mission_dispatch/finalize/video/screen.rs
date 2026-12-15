//! CPU-visible screen services shared by the source callers. Port writes
//! are requests, not device observations. No VDP register file is kept.
use super::*;
use crate::mission_intro::display_setup::vdp::VDP_CONTROL_PORT;

/// Obtain the control for the screen.
///
/// - `pc` The program counter at the operation.
/// - `value` The value supplied for conversion or assignment.
///
/// Returns the control.
fn control(pc: usize, value: u16) -> VdpBusWrite {
    VdpBusWrite {
        pc,
        address: VDP_CONTROL_PORT,
        width: VdpWidth::Word,
        value: u32::from(value),
    }
}

mod palette;
pub use palette::*;
mod boot_display;
pub use boot_display::*;
