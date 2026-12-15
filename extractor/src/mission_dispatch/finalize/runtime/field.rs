//! Source 0x043784 field pass. Work is committed per complete object.
//! A pending call never completes the pass or runs the next subsystem.
use super::*;

pub mod motion;

// Select the real effects implementation before executing it. The same
// dispatch can therefore be audited for every source-installed slot.
