//! Select the campaign branch after looking up localized names.
//!
//! At 0x016CD0 the reset helper at 0x0049BE clears RAM 0xFFE41A.
//! The low word of D3 and the value at 0xFFC274 select the branch.
//! Stop before interaction at 0x026B86 or scenario startup at 0x0264F4.

pub mod scenario;
