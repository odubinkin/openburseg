//! Read the window icon PNG from the Windows executable resources.

use std::{ffi::c_void, ptr, slice};

#[link(name = "kernel32")]
extern "system" {
    /// Find the resource with the supplied identifiers.
    /// - `module` Executable module handle, or null for this executable.
    /// - `name` Numeric resource identifier encoded as a pointer.
    /// - `kind` Numeric resource type encoded as a pointer.
    /// Returns the resource handle, or null on failure.
    fn FindResourceW(module: *mut c_void, name: *const u16, kind: *const u16) -> *mut c_void;

    /// Load the indicated resource by handle.
    /// - `module` Executable module handle, or null for this executable.
    /// - `resource` Handle returned by the resource lookup.
    /// Returns the loaded resource or null on failure.
    fn LoadResource(module: *mut c_void, resource: *mut c_void) -> *mut c_void;

    /// Borrow the loaded resource bytes from the process image.
    /// - `loaded` Handle returned when loading the resource.
    /// Returns the address of the first byte or null on failure.
    fn LockResource(loaded: *mut c_void) -> *const c_void;

    /// Measure the resource data.
    /// - `module` Executable module handle, or null for this executable.
    /// - `resource` Handle returned by the resource lookup.
    /// Returns the size in bytes or zero on failure.
    fn SizeofResource(module: *mut c_void, resource: *mut c_void) -> u32;
}

/// Decode the current executable's resource while its mapping is live.
/// Returns an owned icon or none for a missing or malformed resource.
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
pub(super) fn icon() -> Option<super::Icon> {
    /// Identifier assigned to the PNG by the build script.
    const PNG_ID: *const u16 = 2usize as *const u16;
    /// Win32 raw resource type identifier.
    const RCDATA: *const u16 = 10usize as *const u16;

    // SAFETY: null selects this executable, which cannot unload during decoding.
    // LockResource and SizeofResource refer to the same immutable RCDATA.
    // The checked range never escapes this call.
    unsafe {
        let module = ptr::null_mut();
        let resource = FindResourceW(module, PNG_ID, RCDATA);
        if resource.is_null() {
            return None;
        }
        let loaded = LoadResource(module, resource);
        if loaded.is_null() {
            return None;
        }
        let data = LockResource(loaded).cast::<u8>();
        let size = SizeofResource(module, resource) as usize;
        if data.is_null() || size == 0 || size > isize::MAX as usize {
            return None;
        }
        super::decode_png(slice::from_raw_parts(data, size))
    }
}
