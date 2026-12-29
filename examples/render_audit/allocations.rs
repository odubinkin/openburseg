//! Test-only allocation counter. Do not instrument the shipped allocator.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

/// Total successful allocation requests from the process.
static COUNT: AtomicUsize = AtomicUsize::new(0);
/// Sum of allocation and reallocation requests in bytes.
static BYTES: AtomicUsize = AtomicUsize::new(0);

/// Returns the monotonically increasing request count.
pub fn count() -> usize {
    COUNT.load(Relaxed)
}

/// Returns the cumulative byte size of successful allocation requests.
pub fn bytes() -> usize {
    BYTES.load(Relaxed)
}

/// Transparent delegate to the platform allocator.
struct Meter;
/// Use only in the standalone audit binary.
#[global_allocator]
static METER: Meter = Meter;

#[allow(unsafe_code, reason = "Audit allocator delegate")]
// SAFETY: All pointers, sizes and alignments pass unchanged to System.
// Counting uses no memory allocation and cannot reenter the allocator.
unsafe impl GlobalAlloc for Meter {
    /// Allocate a block through the platform.
    ///
    /// - `layout` Original request.
    ///
    /// Returns the unmodified system result.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Forward the validated layout unchanged.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(layout.size(), Relaxed);
        }
        p
    }

    /// Release a system allocation.
    ///
    /// - `ptr` Block owned by the caller.
    /// - `layout` Original size and alignment.
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: The caller returns a System block with its original layout.
        unsafe { System.dealloc(ptr, layout) }
    }

    /// Resize a block without changing the allocator's growth behavior.
    ///
    /// - `ptr` Original system block.
    /// - `layout` Original layout.
    /// - `new_size` Requested bytes.
    ///
    /// Returns the system result including possible failure.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: Preserve the original block, layout and requested size, including failure semantics.
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(new_size, Relaxed);
        }
        p
    }
}
