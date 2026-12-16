//! Present the mouse separately from the logical game raster.

use super::FrameView;
use crate::graphics::*;
use openburseg::{
    assets::GameAssets,
    presentation::live::{
        projection::{DescriptorId, UiRole},
        MissionFrames,
    },
};

/// Tracks movement independently from the repeat rate of menu display ticks.
#[derive(Default)]
pub(crate) struct MenuPointer {
    /// The last reported position inside the game picture.
    position: Option<(i32, i32)>,
    /// The newest position to apply on a logical menu tick.
    pending: Option<(i32, i32)>,
}

impl MenuPointer {
    /// Queue pointer movement or a primary press at the current menu position.
    /// - `view` The frame projection, which may retain an out-of-bounds battlefield position.
    pub(crate) fn observe(&mut self, view: FrameView) {
        let point = view.mouse.filter(|_| view.mouse_inside);
        if point != self.position || is_mouse_button_pressed(MouseButton::Left) {
            self.pending = point;
        }
        self.position = point;
    }

    /// Take the latest position, leaving a stationary pointer idle.
    /// Returns the pending position in logical screen coordinates.
    pub(crate) fn take(&mut self) -> Option<(i32, i32)> {
        self.pending.take()
    }
}

/// Check for cursor artwork in the published battlefield frame.
/// - `assets` The tiles used by the battlefield renderer.
/// - `frames` The retained battlefield frames.
/// Returns whether the published picture contains gameplay pointer artwork.
pub(super) fn battlefield_cursor_visible(assets: &GameAssets, frames: &MissionFrames) -> bool {
    let Some(frame) = frames.published() else {
        return false;
    };
    let Some(banks) = frame.cursor_banks() else {
        return false;
    };
    frame
        .pieces()
        .iter()
        .filter(|item| item.id == DescriptorId::Ui(UiRole::Cursor))
        .any(|item| {
            let piece = item.piece;
            let first = piece.tile.id();
            let count = (piece.columns() * piece.rows()) as u16;
            // The renderer skips the piece when any tile is missing. A
            // tile with only color index zero contributes no visible pixels.
            (first..first + count)
                .try_fold(false, |has_pixels, id| {
                    let tile = banks.tile(assets, id)?;
                    Some(has_pixels || tile.iter().any(|&byte| byte != 0))
                })
                .unwrap_or(false)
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
