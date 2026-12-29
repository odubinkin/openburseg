//! Read the game's AppKit window state.

/// The AppKit point layout on supported macOS targets.
#[repr(C)]
struct Point {
    /// Horizontal position in window points.
    x: f64,
    /// Vertical position measured upward from the bottom of the content.
    y: f64,
}

/// Convert a live AppKit point without clamping outside-window motion.
/// - `height` Content height in points.
/// - `point` Current position, absent for a detached view.
/// Returns top-left coordinates or the detached sentinel.
fn coordinates(height: f32, point: Option<Point>) -> (f32, f32) {
    point.map_or((-1.0, -1.0), |p| (p.x as f32, height - p.y as f32))
}

/// Interpret NSWindowStyleMaskFullScreen after an asynchronous transition.
/// - `style` Current style bits if attached.
/// Returns the observed mode or none for a detached view.
fn mode(style: Option<usize>) -> Option<bool> {
    style.map(|bits| bits & (1 << 14) != 0)
}

/// Query the live pointer on the AppKit main thread.
/// - `height` Current content height in points.
/// Returns top-left coordinates or the detached sentinel.
#[cfg(not(test))]
pub(super) fn position(height: f32) -> (f32, f32) {
    coordinates(height, live::pointer())
}

/// Returns the live fullscreen state on the AppKit main thread, if attached.
#[cfg(not(test))]
pub(super) fn fullscreen() -> Option<bool> {
    mode(live::style())
}

/// Main-thread AppKit queries. No native reference escapes a single query.
#[cfg(not(test))]
mod live {
    use super::*;
    use std::ffi::{c_char, c_void};
    #[link(name = "objc")]
    extern "C" {
        /// Look up an Objective-C selector.
        /// - `name` The null-terminated selector name.
        /// Returns the registered selector.
        fn sel_registerName(name: *const c_char) -> *const c_void;

        /// Dispatch Objective-C messages using the signature of the selected method.
        fn objc_msgSend();
    }

    /// Returns a copied point from the currently attached window.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    pub(super) fn pointer() -> Option<Point> {
        let window = game_window()?;
        // SAFETY: the attached NSWindow remains live during this synchronous
        // main-thread send. NSPoint is a pair of doubles on supported Macs.
        unsafe {
            let send: unsafe extern "C" fn(*mut c_void, *const c_void) -> Point =
                std::mem::transmute(objc_msgSend as *const ());
            Some(send(
                window.as_ptr(),
                sel_registerName(c"mouseLocationOutsideOfEventStream".as_ptr()),
            ))
        }
    }

    /// Returns a copied style mask from the currently attached window.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    pub(super) fn style() -> Option<usize> {
        let window = game_window()?;
        // SAFETY: this immediate main-thread selector returns NSUInteger.
        unsafe {
            let send: unsafe extern "C" fn(*mut c_void, *const c_void) -> usize =
                std::mem::transmute(objc_msgSend as *const ());
            Some(send(
                window.as_ptr(),
                sel_registerName(c"styleMask".as_ptr()),
            ))
        }
    }

    /// Returns a window for immediate use before yielding to the event loop.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    fn game_window() -> Option<std::ptr::NonNull<c_void>> {
        // SAFETY: miniquad owns the live view on the main thread. The window
        // selector returns an unretained NSWindow or nil while detached.
        unsafe {
            let view = macroquad::miniquad::window::apple_view();
            let send: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
                std::mem::transmute(objc_msgSend as *const ());
            std::ptr::NonNull::new(send(view.cast(), sel_registerName(c"window".as_ptr())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_coordinates_and_style_follow_attachment() {
        for (x, y, expected) in [
            (0., 100., (0., 0.)),
            (200., 0., (200., 100.)),
            (-1.25, 100.5, (-1.25, -0.5)),
            (201.5, -3., (201.5, 103.)),
        ] {
            assert_eq!(coordinates(100., Some(Point { x, y })), expected);
        }
        assert_eq!(coordinates(100., None), (-1., -1.));
        assert_eq!(
            [Some(1), None, Some(16385), Some(1)].map(mode),
            [Some(false), None, Some(true), Some(false)]
        );
    }
}
