//! Logical (non-rendering) modal presentation adapter. Only caller-observed
//! controller samples and VBlank waits advance this CPU state machine.
//! Settings/card resources, modal descriptor allocation and CPU sprite
//! projection are modeled; screen DMA and physical fades remain boundaries.
//! No device readback is fabricated.
use super::*;

pub mod cards;

pub mod product_view;
