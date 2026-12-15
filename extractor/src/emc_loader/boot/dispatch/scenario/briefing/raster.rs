//! Briefing raster passes over ten groups of position deltas.
//!
//! At 0x023F5C, each bit of the ten-bit mask in D6 enables a group for the
//! software rasterizer at 0x02427E. The call at 0x025F7C uses a different
//! set of input registers. The passes describe changes to work RAM only.

pub mod second;
