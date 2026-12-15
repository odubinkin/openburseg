//! Briefing selection at 0x01F43A and work RAM setup at 0x025ECA.
//!
//! Each faction has nine 16-byte entries. The stage number minus one selects
//! an entry. The arguments to 0x025ECA are the stage index, the first pointer
//! in that entry and the word 1. Setup clears work RAM and initializes
//! 208 list nodes at 0x131E before the call to 0x0A8C.

pub mod raster;
