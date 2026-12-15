//! Dispatch mission entry at 0x0264F4 using two big-endian words.
//!
//! The scenario goes in D3 and the stage in D4. Stages 0 through 9 select
//! 0x01F3E6 followed by 0x02653C. Higher stages select 0x012730 followed
//! by 0x004A00. A token retains the caller's stack state.

pub mod briefing;

pub mod sound;
