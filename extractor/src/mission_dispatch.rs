//! Process mission records sequentially from 0x0161F0.
//!
//! The caller must complete the map call at 0x0153, including both 0x0FE4
//! waits, and supply an initialized 70-byte object pool.
//! Record families 1 through 6 cover counted pointers, Q/C/B/M quartets
//! and single-word stores. The dynamic entry point also handles selected
//! records in families 7 through 10. Processing stops at the first
//! unsupported handler.

pub mod finalize;
