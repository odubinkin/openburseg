//! Transactional initialization of three EMC resources.
//!
//! Callers supply the fourth stack longword for each call to 0x016D7E.
//! This step assumes RAM has already been initialized.

pub mod dispatch;
