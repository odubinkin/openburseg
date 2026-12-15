//! Initialize the linked queue at 0x00131E.
//!
//! At startup, 0x0017D2 supplies the bounds 0xFFFFE6A8 and 0xFFFFF3A8
//! for a doubly linked free list of 208 nodes of 16 bytes each.
//! The list is independent of the mission data.
//!
//! The head at 0xFFFFF3AA initially holds 0xE6A8. The empty-list case
//! at 0x001000 can be exercised separately with synthetic data.

/// Queue first node used by queue pool.
pub const QUEUE_FIRST_NODE: u32 = 0x00ff_e6a8;
/// Queue head used by queue pool.
pub const QUEUE_HEAD: u32 = 0x00ff_f3a8;

/// The mission queue geometry used for sprite extraction.
#[derive(Clone, Copy)]
pub(crate) enum QueueGeometry {
    /// The mission alternative for queue geometry.
    Mission,
}
impl QueueGeometry {
    /// Obtain the first for the queue geometry.
    ///
    /// Returns the first.
    pub(crate) fn first(self) -> u32 {
        match self {
            Self::Mission => QUEUE_FIRST_NODE,
        }
    }
    /// Obtain the head for the queue geometry.
    ///
    /// Returns the head.
    pub(crate) fn head(self) -> u32 {
        match self {
            Self::Mission => QUEUE_HEAD,
        }
    }

    /// Obtain the address for the queue geometry.
    ///
    /// - `w` The w used by this operation.
    ///
    /// Returns the address if it is available.
    pub(crate) fn address(self, w: u16) -> Option<u32> {
        let p = 0xff0000 | u32::from(w);
        ((self.first()..self.head()).contains(&p) && (p - self.first()).is_multiple_of(16))
            .then_some(p)
    }
}
