//! Read the game's AppKit window state.

use std::ffi::{c_char, c_void};

/// The AppKit point layout on supported macOS targets.
#[repr(C)]
struct Point {
    /// Horizontal position in window points.
    x: f64,
    /// Vertical position measured upward from the bottom of the content.
    y: f64,
}

#[link(name = "objc")]
extern "C" {
    /// Look up an Objective-C selector.
    /// - `name` The null-terminated selector name.
    /// Returns the registered selector.
    fn sel_registerName(name: *const c_char) -> *const c_void;

    /// Dispatch Objective-C messages using the signature of the selected method.
    fn objc_msgSend();
}

/// Read the pointer relative to the game window's content.
/// - `height` The content height in window points.
/// Returns the position measured from the top left, or a point outside a detached window.
pub(super) fn position(height: f32) -> (f32, f32) {
    unsafe {
        let window = game_window();
        if window.is_null() {
            return (-1.0, -1.0);
        }
        let mouse_location: unsafe extern "C" fn(*mut c_void, *const c_void) -> Point =
            std::mem::transmute(objc_msgSend as *const ());
        let point = mouse_location(
            window,
            sel_registerName(c"mouseLocationOutsideOfEventStream".as_ptr()),
        );
        (point.x as f32, height - point.y as f32)
    }
}

/// Read the AppKit window style on the main thread.
/// Returns whether the attached game window is fullscreen, or none if it is detached.
pub(super) fn fullscreen() -> Option<bool> {
    /// AppKit's NSWindowStyleMaskFullScreen bit.
    const FULLSCREEN_STYLE: usize = 1 << 14;
    unsafe {
        let window = game_window();
        if window.is_null() {
            return None;
        }
        let style_mask: unsafe extern "C" fn(*mut c_void, *const c_void) -> usize =
            std::mem::transmute(objc_msgSend as *const ());
        Some(style_mask(window, sel_registerName(c"styleMask".as_ptr())) & FULLSCREEN_STYLE != 0)
    }
}

/// Obtain the window from the live view on the AppKit main thread.
/// Returns the window pointer, which can be null if the view is detached.
unsafe fn game_window() -> *mut c_void {
    let view = macroquad::miniquad::window::apple_view();
    let window_of: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
        std::mem::transmute(objc_msgSend as *const ());
    window_of(view.cast(), sel_registerName(c"window".as_ptr()))
}
