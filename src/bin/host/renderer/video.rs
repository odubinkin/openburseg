//! Session-only video controls. Display changes never enter a mission save.
use super::{Backend, Renderer};
use macroquad::prelude::*;

/// One layout for pointer hits, focus and drawing.
struct Menu {
    /// Origin of the logical menu.
    origin: Vec2,
    /// Uniform fit for small or portrait windows.
    scale: f32,
}

impl Menu {
    /// Returns the current centered display panel fit.
    fn fit() -> Self {
        let screen = vec2(screen_width(), screen_height());
        let scale = (screen.x / 440.).min(screen.y / 340.).min(2.).max(0.01);
        Self {
            origin: (screen - vec2(440., 340.) * scale) * 0.5,
            scale,
        }
    }
    /// Resolve the visible focus row.
    ///
    /// - `row` Zero-based setting.
    ///
    /// Returns its half-open pointer rectangle.
    fn row(&self, row: usize) -> Rect {
        let s = self.scale;
        Rect::new(
            self.origin.x + 18. * s,
            self.origin.y + (50. + row as f32 * 34.) * s,
            404. * s,
            31. * s,
        )
    }
}

impl Renderer {
    /// Draw an accessible entry button and intercept activation before pause input.
    ///
    /// - `pointer` Live window position.
    /// - `held` Controller mapping used by the pause menu.
    ///
    /// Returns whether this refresh belongs exclusively to display settings.
    pub(in crate::host) fn settings(&mut self, pointer: Option<Vec2>, held: u8) -> bool {
        let menu = Menu::fit();
        let s = menu.scale;
        let button = Rect::new(4. * s, 4. * s, 108. * s, 22. * s);
        let click = is_mouse_button_pressed(MouseButton::Left);
        let hovered = pointer.is_some_and(|p| button.contains(p));
        let toggle = is_key_pressed(KeyCode::F2);
        if !self.video_open {
            if !(toggle || click && hovered) {
                return false;
            }
            self.video_open = true;
            self.video_held = held;
            return true;
        }
        let edge = held & !self.video_held;
        self.video_held = held;
        let count = 7;
        if toggle || edge & 128 != 0 {
            self.video_open = false;
            return true;
        }
        if edge & 1 != 0 {
            self.focus = (self.focus + count - 1) % count;
        }
        if edge & 2 != 0 {
            self.focus = (self.focus + 1) % count;
        }
        let row = (0..count).find(|&i| pointer.is_some_and(|p| menu.row(i).contains(p)));
        if self.video_pointer != pointer || click {
            if let Some(i) = row {
                self.focus = i;
            }
            self.video_pointer = pointer;
        }
        let delta = if edge & 4 != 0 { -1. } else { 1. };
        if (click && row.is_some()) || (!click && edge & (4 | 8 | 64) != 0) {
            match self.focus {
                0 => {
                    self.backend = if self.backend == Backend::Software {
                        Backend::Macroquad
                    } else {
                        Backend::Software
                    };
                    self.zoom = None;
                    self.view = None;
                    self.invalidate();
                }
                1 => {
                    self.backend = Backend::Macroquad;
                    openburseg::presentation::retained::select(true);
                    self.zoom = if self.zoom.is_some() {
                        None
                    } else {
                        Some(self.world_scale)
                    };
                    self.view = None;
                }
                2 => {
                    self.world_scale = (self.world_scale + delta * 0.25).clamp(1., 8.);
                    if self.zoom.is_some() {
                        self.zoom = Some(self.world_scale);
                    }
                }
                3 => self.ui_scale = (self.ui_scale + delta * 0.25).clamp(1., 8.),
                4 => self.integer = !self.integer,
                5 => {
                    self.zoom = None;
                    self.view = None;
                    self.world_scale = 3.;
                    self.ui_scale = 2.;
                    self.integer = false;
                    self.invalidate();
                }
                _ => self.video_open = false,
            }
        }
        clear_background(Color::from_rgba(12, 19, 27, 255));
        let labels = [
            format!(
                "Renderer          {}",
                if self.backend == Backend::Software {
                    "Software"
                } else {
                    "Macroquad"
                }
            ),
            format!(
                "View              {}",
                if self.zoom.is_some() {
                    "Extended"
                } else {
                    "Classic"
                }
            ),
            format!("World zoom        {:.2}x", self.world_scale),
            format!("UI scale          {:.2}x", self.ui_scale),
            format!(
                "Pixel alignment   {}",
                if self.integer { "Integer" } else { "Fit" }
            ),
            "Reset to Classic".into(),
            "Back".into(),
        ];
        draw_text(
            "DISPLAY",
            menu.origin.x + 23. * s,
            menu.origin.y + 32. * s,
            26. * s,
            WHITE,
        );
        for (i, label) in labels.iter().enumerate() {
            let rect = menu.row(i);
            if self.focus == i {
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    Color::from_rgba(43, 87, 97, 255),
                );
            }
            draw_text(label, rect.x + 8. * s, rect.y + 22. * s, 19. * s, WHITE);
        }
        draw_text(
            "Extended can show arrivals outside Classic.",
            menu.origin.x + 22. * s,
            menu.origin.y + 306. * s,
            15. * s,
            LIGHTGRAY,
        );
        draw_text(
            "Arrows to adjust    Enter to select    Esc to return",
            menu.origin.x + 22. * s,
            menu.origin.y + 326. * s,
            14. * s,
            LIGHTGRAY,
        );
        true
    }

    /// Show the settings shortcut only on the pause options screen.
    pub(in crate::host) fn shortcut(&self) {
        let s = Menu::fit().scale;
        draw_rectangle(
            4. * s,
            4. * s,
            108. * s,
            22. * s,
            Color::from_rgba(12, 19, 27, 255),
        );
        draw_text("F2  Display", 10. * s, 20. * s, 16. * s, WHITE);
    }
}
