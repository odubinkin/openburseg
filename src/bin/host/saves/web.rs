//! Platform storage for local mission saves.
use openburseg::save::MAX_BYTES;
#[link(wasm_import_module = "env")]
#[allow(unsafe_code, reason = "Browser env ABI")]
// SAFETY: the env clock is scalar. Buffer operations remain unsafe.
unsafe extern "C" {
    /// Returns the browser clock in Unix milliseconds.
    safe fn obs_now() -> f64;
    /// Read local calendar fields.
    /// - `millis` Unix milliseconds.
    /// Returns the local time encoded as DDMMYYHHmm.
    safe fn obs_local_time(millis: f64) -> f64;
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
    obs_now() as u64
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
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
pub fn read(id: u64) -> Option<Vec<u8>> {
    // SAFETY: zero capacity requests only the size, without dereferencing null.
    let len = unsafe { obs_read(id as f64, std::ptr::null_mut(), 0) };
    crate::web_transfer::receive(len, MAX_BYTES, |bytes| {
        // SAFETY: JS checks the exact length and copies before returning.
        unsafe { obs_read(id as f64, bytes.as_mut_ptr(), bytes.len()) == bytes.len() }
    })
}
/// Write a new save without replacing an existing record.
/// - `bytes` Complete encoded record.
/// - `id` Creation timestamp in milliseconds.
/// Returns whether storage succeeded.
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
pub fn write(id: u64, bytes: &[u8]) -> bool {
    // SAFETY: the plugin encodes the slice synchronously without retaining it.
    unsafe { obs_write(id as f64, bytes.as_ptr(), bytes.len()) == 1 }
}

/// Decode the browser's compact decimal calendar fields.
/// - `millis` Unix milliseconds.
/// Returns the local calendar, with invalid JS dates mapped to zero.
pub(crate) fn local_time(millis: u64) -> super::LocalTime {
    let value = obs_local_time(millis as f64) as u64;
    super::LocalTime {
        day: (value / 100_000_000) as u8,
        month: (value / 1_000_000 % 100) as u8,
        year: (value / 10_000 % 100) as u8,
        hour: (value / 100 % 100) as u8,
        minute: (value % 100) as u8,
    }
}
