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
    use std::ffi::c_void;
    #[allow(
        unsafe_code,
        reason = "AppKit view borrowed from miniquad on the main thread"
    )]
    unsafe extern "C" {
        /// Update the game window presentation.
        /// - `view` Borrowed AppKit content view.
        /// - `point` Destination for the current location.
        /// Returns whether the pointer is inside the active content view.
        fn obs_game_pointer(view: *mut c_void, point: *mut Point) -> bool;
        /// Read the attached window style.
        /// - `view` Borrowed AppKit content view.
        /// Returns the style mask or -1 if detached.
        fn obs_window_style(view: *mut c_void) -> isize;
    }

    /// Returns the current pointer over the active game.
    #[allow(unsafe_code, reason = "Synchronous native view query")]
    pub(super) fn pointer() -> Option<Point> {
        let mut point = Point { x: 0., y: 0. };
        // SAFETY: miniquad owns the view and the bridge only writes a pair of doubles.
        unsafe { obs_game_pointer(macroquad::miniquad::window::apple_view().cast(), &mut point) }
            .then_some(point)
    }

    /// Returns the current style of the attached window.
    #[allow(unsafe_code, reason = "Synchronous native view query")]
    pub(super) fn style() -> Option<usize> {
        // SAFETY: the view is borrowed on the main thread for the duration of the call.
        unsafe { obs_window_style(macroquad::miniquad::window::apple_view().cast()) }
            .try_into()
            .ok()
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
