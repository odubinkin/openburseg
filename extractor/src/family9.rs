//! Process family-9 mission records according to their type.
//!
//! The dispatch range 0x016856..0x016986 distinguishes two record layouts.
//! Record 0x0947 has three big-endian words and selects 0x00E580 directly.
//! Record 0x0949 has five words and selects 0x00E580 only if the lookup at
//! 0x01A96E returns a null pointer. Both paths apply the region adjustment
//! using wrapping 16-bit arithmetic.

pub mod dynamic;
