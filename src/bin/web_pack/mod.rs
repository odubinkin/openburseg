//! Load a user-selected local resource pack through the browser bridge.

use macroquad::prelude::next_frame;
use openburseg::assets::{bundle, GameAssets};

#[link(wasm_import_module = "env")]
extern "C" {
    /// Enable file selection with the decoder's size limit.
    /// - `maximum_bytes` Largest file the bridge may read.
    fn openburseg_pack_prepare(maximum_bytes: u32);

    /// Read the size of the selected file waiting to be copied.
    /// Returns zero when a file is unavailable.
    fn openburseg_pack_pending_bytes() -> u32;

    /// Copy the pending file into the supplied WASM allocation once.
    /// - `destination` Pointer to an allocation of at least `length` bytes.
    /// - `length` Expected length of the selected file.
    /// Returns one when the selected bytes were copied.
    fn openburseg_pack_copy(destination: *mut u8, length: u32) -> i32;

    /// Hide the picker after success or let the user choose again.
    /// - `accepted` One if the game assets loaded successfully.
    fn openburseg_pack_complete(accepted: i32);
}

/// Declare the file picker plugin version to the miniquad loader.
/// Returns the version of the browser bridge.
#[no_mangle]
pub extern "C" fn openburseg_pack_crate_version() -> u32 {
    1
}

/// Wait for a locally selected pack to decode and pass resource validation.
/// Returns the loaded game assets.
pub(super) async fn select() -> GameAssets {
    // SAFETY: the browser registers these imports before instantiating WASM.
    unsafe { openburseg_pack_prepare(bundle::MAX_BUNDLE_BYTES as u32) };
    loop {
        let length = unsafe { openburseg_pack_pending_bytes() };
        if length != 0 {
            if length as usize <= bundle::MAX_BUNDLE_BYTES {
                let mut bytes = vec![0; length as usize];
                // The import copies synchronously and does not retain the pointer.
                if unsafe { openburseg_pack_copy(bytes.as_mut_ptr(), length) } == 1 {
                    let assets = bundle::index(&bytes)
                        .and_then(|resources| GameAssets::load_from(&resources));
                    if let Ok(assets) = assets {
                        unsafe { openburseg_pack_complete(1) };
                        return assets;
                    }
                }
            }
            unsafe { openburseg_pack_complete(0) };
        }
        next_frame().await;
    }
}
