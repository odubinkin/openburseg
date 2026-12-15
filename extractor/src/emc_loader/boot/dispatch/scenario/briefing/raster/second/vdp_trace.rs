//! Ordered VDP port writes for the loop at 0x023FA0..0x02403C.
//!
//! Writes depend on completion of the 0x038E queue call and 0x0FE4 wait.
//! The plan records both dependencies without simulating the video chip.

/// The original briefing queue frame used by the VDP trace module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OriginalBriefingQueueFrame {
    /// The caller program counter stored for this original briefing queue frame.
    pub caller_pc: usize,
    /// The target program counter stored for this original briefing queue frame.
    pub target_pc: usize,
    /// The original d0 stored for this original briefing queue frame.
    pub original_d0: u16,
    /// Packed control value supplied to the briefing queue.
    pub original_d1: u32,
    /// The original a0 stored for this original briefing queue frame.
    pub original_a0: u32,
}

/// The original briefing wait frame used by the VDP trace module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OriginalBriefingWaitFrame {
    /// The caller program counter stored for this original briefing wait frame.
    pub caller_pc: usize,
    /// The target program counter stored for this original briefing wait frame.
    pub target_pc: usize,
}
