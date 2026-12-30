//! Present the mouse separately from the logical game raster.

use super::{FrameView, Host};
use crate::graphics::*;
use openburseg::{
    assets::GameAssets,
    presentation::live::{
        projection::{DescriptorId, UiRole},
        view::{Pair, View},
        SpriteFrameSnapshot,
    },
};

/// Shared by the startup loop and mission screens, which may poll twice per frame.
#[derive(Default)]
struct MenuArrow {
    /// Last window sample, uninitialized until the first poll of the session.
    position: Option<Option<Vec2>>,
    /// Time in seconds when the arrow expires. Zero hides it until the next movement.
    visible_until: f64,
}

thread_local! {
    static ARROW: std::cell::RefCell<MenuArrow> = Default::default();
}

/// Tracks movement independently from the repeat rate of menu display ticks.
#[derive(Default)]
pub(crate) struct MenuPointer {
    /// Window coordinates before any scaling or letterboxing.
    position: Option<Option<Vec2>>,
    /// The newest position to apply on a logical menu tick.
    pending: Option<(i32, i32)>,
}

impl MenuPointer {
    /// Track physical motion independently of menu ticks and layout changes.
    /// - `position` Current pointer inside the window, if present.
    pub(super) fn sample(position: Option<Vec2>) {
        ARROW.with_borrow_mut(|arrow| {
            let moved = arrow
                .position
                .replace(position)
                .is_some_and(|old| old != position);
            if super::gamepad::any_pressed() {
                arrow.visible_until = 0.;
            } else if moved && position.is_some() {
                // Startup may poll input twice in a single display frame.
                arrow.visible_until = get_time() + 3.;
            }
        });
    }

    /// Returns whether the menu should show a mouse pointer.
    fn visible() -> bool {
        ARROW.with_borrow(|arrow| get_time() < arrow.visible_until)
    }

    /// Queue pointer movement or a primary press at the current menu position.
    /// - `view` The frame projection, which may retain an out-of-bounds battlefield position.
    pub(crate) fn observe(&mut self, view: FrameView) {
        let point = view.mouse.filter(|_| view.mouse_inside);
        let moved = self
            .position
            .replace(view.window_mouse)
            .is_some_and(|old| old != view.window_mouse);
        if is_mouse_button_pressed(MouseButton::Left) {
            self.pending = point;
        } else if !Self::visible() {
            self.pending = None;
        } else if moved {
            self.pending = point;
        }
    }

    /// Take the latest position, leaving a stationary pointer idle.
    /// Returns the pending position in logical screen coordinates.
    pub(crate) fn take(&mut self) -> Option<(i32, i32)> {
        self.pending.take()
    }
}

/// Check whether the retained game pointer contributes visible ink.
/// - `assets` Cursor image resources of the observation.
/// - `frame` The published sprite list.
///
/// Returns whether a cursor with a complete source bank is visible.
pub(super) fn snapshot_cursor_visible(assets: &GameAssets, frame: &SpriteFrameSnapshot) -> bool {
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

impl Host {
    /// Resolve the gameplay cursor hotspot in the Extended view.
    /// - `view` The sampled window pointer and picture bounds.
    /// - `project` The projection used to draw the current battlefield.
    ///
    /// Returns `None` when the HUD should leave room for the window pointer.
    pub(super) fn extended_cursor(&self, view: FrameView, project: View) -> Option<Vec2> {
        #[cfg(not(test))]
        let frame = self
            .renderer
            .presented
            .as_ref()
            .map(|scene| scene.sprites());
        #[cfg(test)]
        let frame = self.sprite_frames.published();
        let frame = frame?;
        if self.mouse_rectangle(view).is_some()
            || self.mouse.pad_rectangle(frame).is_some()
            || (self.mouse.active
                && (self.camera_mouse.over_portrait || view.radar_target(project, frame).is_some()))
        {
            return None;
        }
        view.scene_cursor(frame, project)
    }
}

impl FrameView {
    /// Project the scene cursor for display.
    /// - `frame` Current display and input sample.
    /// - `project` Coordinate projection.
    /// Returns the visible cursor position, if any.
    pub(super) fn scene_cursor(self, frame: &SpriteFrameSnapshot, project: View) -> Option<Vec2> {
        if let Some((x, y)) = frame.relative_cursor {
            let (x, y) = project.project((f64::from(x), f64::from(y)));
            Some(vec2(x as f32, y as f32))
        } else if frame.placement_mode {
            let cell = frame.placement.filter(|_| self.mouse_inside)?;
            let (x, y) = project.project((cell.x as f64 * 32., cell.y as f64 * 32.));
            Some(vec2(x as f32, y as f32))
        } else {
            self.window_mouse
        }
    }
}

impl FrameView {
    /// Map this pointer through the last displayed Classic fit.
    /// - `displayed` Window fit remembered when the current picture was drawn.
    ///
    /// Returns a sample for picking without changing the pending draw geometry.
    pub(super) fn with_displayed_fit(mut self, displayed: Self) -> Self {
        self.left = displayed.left;
        self.top = displayed.top;
        self.scale = displayed.scale;
        self.mouse = self.window_mouse.and_then(|p| {
            if self.scale <= 0. {
                return None;
            }
            let x = (p.x - self.left) / self.scale;
            let y = (p.y - self.top) / self.scale;
            openburseg::presentation::live::screen_cursor(x.floor() as i32, y.floor() as i32)
        });
        self.mouse_inside = self.mouse.is_some();
        self
    }

    /// Resolve the world cell on the displayed projection after HUD hit testing.
    ///
    /// - `displayed` Projection of the last displayed battlefield.
    ///
    /// Returns the projected cell, if the pointer lies on the active battlefield.
    pub(super) fn extended_cell(self, displayed: View) -> Option<openburseg::mission::Cell> {
        let p = self.window_mouse.filter(|_| self.mouse_inside)?;
        displayed.cell((p.x.into(), p.y.into()))
    }

    /// Pick the radar image in the fitted Classic picture.
    /// - `frame` Last displayed Classic battlefield observation.
    ///
    /// Returns the stable world target when a visible radar received the hit.
    pub(super) fn classic_radar_target(self, frame: &SpriteFrameSnapshot) -> Option<(i32, i32)> {
        let (view, point) = self.radar_projection(None, frame)?;
        view.radar_world(point, frame.radar_visible())
    }

    /// Resolve the pointer in the coordinate system of the displayed radar.
    /// - `extended` The displayed Extended projection, absent in Classic.
    /// - `frame` The published scene that supplied the radar geometry.
    /// Returns a projection and pointer even if the pointer is outside the radar image.
    pub(super) fn radar_projection(
        self,
        extended: Option<View>,
        frame: &SpriteFrameSnapshot,
    ) -> Option<(View, Pair)> {
        let pointer = self.window_mouse?;
        if let Some(view) = extended {
            return Some((view, (pointer.x.into(), pointer.y.into())));
        }
        if self.scale <= 0. {
            return None;
        }
        let point = (
            f64::from((pointer.x - self.left) / self.scale),
            f64::from((pointer.y - self.top) / self.scale),
        );
        Some((View::logical(frame.camera, frame.region), point))
    }

    /// Resolve a pointer hit on the published radar.
    /// - `project` The layout used to place the radar in the window.
    /// - `frame` The battlefield snapshot that determines radar visibility.
    ///
    /// Returns the world pixel represented by the radar hit, if any.
    pub(super) fn radar_target(
        self,
        project: View,
        frame: &SpriteFrameSnapshot,
    ) -> Option<(i32, i32)> {
        let (view, point) = self.radar_projection(Some(project), frame)?;
        view.radar_world(point, frame.radar_visible())
    }

    /// Present the pointer over the completed frame and wait for the next frame.
    /// - `game_cursor` Whether the picture already contains a battlefield cursor.
    pub(crate) async fn finish_frame(self, game_cursor: bool) {
        let arrow = self
            .window_mouse
            .filter(|_| !game_cursor && MenuPointer::visible());
        self.finish_with_arrow(arrow).await;
    }

    /// Draw the chosen hotspot, which can belong to either input device.
    /// - `arrow` Window position of the arrow tip, or none to hide it.
    pub(super) async fn finish_with_arrow(self, arrow: Option<Vec2>) {
        #[cfg(any(test, not(target_os = "macos")))]
        show_mouse(self.window_mouse.is_none());
        if let Some(point) = arrow {
            draw_arrow(point);
        }
        next_frame().await;
    }
}

/// Draw a white desktop-style arrow with a black outline at a window position.
/// - `point` The arrow tip and mouse hotspot in window coordinates.
pub(super) fn draw_arrow(point: Vec2) {
    let at = |x, y| point + vec2(x, y) * 1.5;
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
