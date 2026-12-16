//! Sample the AppKit pointer even when motion events stop outside the window.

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
    let view = macroquad::miniquad::window::apple_view();
    // The frame loop runs on AppKit's main thread and owns this view for
    // the duration of the call. Both selectors take no arguments.
    unsafe {
        let window_of: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as *const ());
        let window = window_of(view.cast(), sel_registerName(c"window".as_ptr()));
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
