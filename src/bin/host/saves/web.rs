//! Platform storage for local mission saves.
use openburseg::save::MAX_BYTES;
#[link(wasm_import_module = "env")]
extern "C" {
    /// Returns the browser clock in Unix milliseconds.
    fn obs_now() -> f64;
    /// Query the size of a record or copy it into WASM memory.
    /// - `id` Creation timestamp in milliseconds.
    /// - `len` Buffer size in bytes.
    /// - `ptr` WASM buffer address.
    /// Returns the byte count or zero on failure.
    fn obs_read(id: f64, ptr: *mut u8, len: usize) -> usize;
    /// Persist one record in browser storage.
    /// - `id` Creation timestamp in milliseconds.
    /// - `len` Buffer size in bytes.
    /// - `ptr` WASM buffer address.
    /// Returns one on success and zero on failure.
    fn obs_write(id: f64, ptr: *const u8, len: usize) -> i32;
}
/// Returns milliseconds since the Unix epoch.
pub fn now() -> u64 {
    unsafe { obs_now() as u64 }
}
/// Returns the timestamps found in storage.
pub fn ids() -> Vec<u64> {
    read(0)
        .unwrap_or_default()
        .chunks_exact(8)
        .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
        .collect()
}
/// Read one bounded save record.
/// - `id` Creation timestamp in milliseconds.
/// Returns the saved bytes when readable.
pub fn read(id: u64) -> Option<Vec<u8>> {
    // Query size, then allow the bridge to copy only into the exact allocation.
    let len = unsafe { obs_read(id as f64, std::ptr::null_mut(), 0) };
    if len == 0 || len > MAX_BYTES {
        return None;
    }
    let mut bytes = vec![0; len];
    (unsafe { obs_read(id as f64, bytes.as_mut_ptr(), len) } == len).then_some(bytes)
}
/// Write a new save without replacing an existing record.
/// - `bytes` Complete encoded record.
/// - `id` Creation timestamp in milliseconds.
/// Returns whether storage succeeded.
pub fn write(id: u64, bytes: &[u8]) -> bool {
    unsafe { obs_write(id as f64, bytes.as_ptr(), bytes.len()) == 1 }
}
