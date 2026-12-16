use openburseg::save::MAX_BYTES;
#[link(wasm_import_module = "env")]
extern "C" {
    fn obs_now() -> f64;
    fn obs_read(id: f64, ptr: *mut u8, len: usize) -> usize;
    fn obs_write(id: f64, ptr: *const u8, len: usize) -> i32;
}
pub fn now() -> u64 {
    unsafe { obs_now() as u64 }
}
pub fn ids() -> Vec<u64> {
    read(0)
        .unwrap_or_default()
        .chunks_exact(8)
        .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
        .collect()
}
pub fn read(id: u64) -> Option<Vec<u8>> {
    // Query size, then allow the bridge to copy only into the exact allocation.
    let len = unsafe { obs_read(id as f64, std::ptr::null_mut(), 0) };
    if len == 0 || len > MAX_BYTES {
        return None;
    }
    let mut bytes = vec![0; len];
    (unsafe { obs_read(id as f64, bytes.as_mut_ptr(), len) } == len).then_some(bytes)
}
pub fn write(id: u64, bytes: &[u8]) -> bool {
    unsafe { obs_write(id as f64, bytes.as_ptr(), bytes.len()) == 1 }
}
