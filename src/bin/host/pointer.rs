//! Present the mouse separately from the logical game raster.

use super::FrameView;
use crate::graphics::*;
use openburseg::presentation::live::{
    cursor::CursorImage,
    projection::{DescriptorId, UiRole},
    MissionFrames,
};

/// Check for a targeting or placement cursor in the published battlefield frame.
/// - `frames` The retained battlefield frames.
/// Returns whether the published picture contains gameplay pointer artwork.
pub(super) fn battlefield_cursor_visible(frames: &MissionFrames) -> bool {
    frames.published().is_some_and(|frame| {
        frame
            .cursor_banks()
            .is_some_and(|banks| !matches!(banks.0[0], CursorImage::Blank | CursorImage::Slot(0)))
            && frame
                .pieces()
                .iter()
                .any(|piece| piece.id == DescriptorId::Ui(UiRole::Cursor))
    })
}

impl FrameView {
    /// Present the pointer over the completed frame and wait for the next frame.
    /// - `game_cursor` Whether the picture already contains a battlefield cursor.
    pub(crate) async fn finish_frame(self, game_cursor: bool) {
        show_mouse(self.window_mouse.is_none());
        if let Some(point) = self.window_mouse.filter(|_| !game_cursor) {
            draw_arrow(point);
        }
        next_frame().await;
    }
}

/// Draw a white desktop-style arrow with a black outline at a window position.
/// - `point` The arrow tip and mouse hotspot in window coordinates.
fn draw_arrow(point: Vec2) {
    let at = |x, y| point + vec2(x, y);
    // The outline and fill each join a head and a stem.
    draw_triangle(point, at(0.0, 18.0), at(7.0, 11.0), BLACK);
    draw_triangle(point, at(7.0, 11.0), at(15.0, 11.0), BLACK);
    draw_triangle(at(3.0, 11.0), at(8.0, 22.0), at(12.0, 20.0), BLACK);
    draw_triangle(at(3.0, 11.0), at(12.0, 20.0), at(7.0, 9.0), BLACK);
    draw_triangle(at(4.5, 11.5), at(8.5, 20.5), at(10.5, 19.5), WHITE);
    draw_triangle(at(4.5, 11.5), at(10.5, 19.5), at(6.0, 10.0), WHITE);
    draw_triangle(at(1.0, 2.0), at(1.0, 15.5), at(6.5, 10.0), WHITE);
    draw_triangle(at(1.0, 2.0), at(6.5, 10.0), at(12.0, 10.0), WHITE);
}
