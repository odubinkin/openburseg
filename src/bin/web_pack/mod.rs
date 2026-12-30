//! Load a hosted resource pack or local ROM through the browser bridge.

use macroquad::prelude::next_frame;
use openburseg::assets::{bundle, GameAssets};

#[link(wasm_import_module = "env")]
#[allow(unsafe_code, reason = "Browser env ABI")]
// SAFETY: scalar picker operations never access Rust memory.
unsafe extern "C" {
    /// Enable file selection with the decoder's size limit.
    /// - `maximum_bytes` Largest file the bridge may read.
    safe fn openburseg_pack_prepare(maximum_bytes: u32);

    /// Read the size of the selected file waiting to be copied.
    /// Positive lengths denote hosted packs, negative lengths local ROMs, zero means idle.
    safe fn openburseg_pack_pending_bytes() -> i32;

    /// Copy the pending file into the supplied WASM allocation once.
    /// - `destination` Pointer to an allocation of at least `length` bytes.
    /// - `length` Expected length of the selected file.
    /// Returns one when the selected bytes were copied.
    fn openburseg_pack_copy(destination: *mut u8, length: u32) -> i32;

    /// Hide the picker after success or let the user choose again.
    /// - `accepted` One if the game assets loaded successfully.
    safe fn openburseg_pack_complete(accepted: i32);
}

/// Declare the file picker plugin version to the miniquad loader.
/// Returns the version of the browser bridge.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn openburseg_pack_crate_version() -> u32 {
    1
}

/// Wait for the selected input to decode and pass resource validation.
/// Returns the loaded game assets.
pub(super) async fn select() -> GameAssets {
    openburseg_pack_prepare(bundle::MAX_BUNDLE_BYTES as u32);
    loop {
        let pending = openburseg_pack_pending_bytes();
        let length = pending.unsigned_abs() as usize;
        if length != 0 {
            let assets = crate::web_transfer::receive(length, bundle::MAX_BUNDLE_BYTES, copy)
                .and_then(|bytes| {
                    if pending < 0 {
                        return crate::asset_export::load_rom(bytes).ok();
                    }
                    bundle::index(&bytes)
                        .and_then(|resources| GameAssets::load_from(&resources))
                        .ok()
                });
            openburseg_pack_complete(i32::from(assets.is_some()));
            if let Some(assets) = assets {
                return assets;
            }
        }
        next_frame().await;
    }
}

/// Copy the selected pack into an exact-sized allocation.
/// - `bytes` Writable destination for the synchronous import.
/// Returns whether the bridge accepted this length.
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
fn copy(bytes: &mut [u8]) -> bool {
    // SAFETY: JS checks both lengths before copying and retains no pointer.
    unsafe { openburseg_pack_copy(bytes.as_mut_ptr(), bytes.len() as u32) == 1 }
}
