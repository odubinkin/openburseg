//! The original cold-reset and boot presentation boundary. Retain
//! source bus requests and caller-supplied observations, never a
//! simulated VDP/Z80 or an invented return from a hardware wait.
use super::*;
pub mod region;
pub use region::*;
