//! Logical Mentat presentation, independent of the VDP.
//! Retains the CPU text, portrait, territory and input state. Device
//! drawing/readback is deliberately not treated as an observed return.
use super::*;
pub mod territory;

pub mod text;

pub use territory::Territory;
pub use territory::TerritoryBackdrop;
