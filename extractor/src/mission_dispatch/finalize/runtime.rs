//! Bounded continuation of the 0x0124D8 runtime caller.
//! Source-ordered runtime continuations, not a complete emulated frame.
//! Explicitly supplied hardware observations are never synthesized here.
use super::*;
pub mod campaign;
pub mod control;
pub mod field;
pub mod startup;
