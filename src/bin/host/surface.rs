//! Context-local fixed-aspect screen cache, including the startup route.
use super::{
    renderer::{
        display::SharedDisplay,
        screen::{ScreenOutput, Screens},
    },
    Raster, HEIGHT, WIDTH,
};
use macroquad::prelude::*;
use std::cell::RefCell;

/// Own the current screen without allocating a startup framebuffer eagerly.
#[derive(Default)]
pub(crate) struct ScreenTexture {
    /// Shared drawable mask used after composition.
    display: SharedDisplay,
    /// Output stages cached separately from the original screen.
    output: RefCell<ScreenOutput>,
    /// Changed source since the last draw.
    changed: std::cell::Cell<bool>,
    /// Optional device composition targets.
    screens: RefCell<Option<Screens>>,
    /// Device failure for the current publication, cleared by a successful retry.
    failure: std::cell::Cell<Option<&'static str>>,
    /// Most recently published color texture.
    current: RefCell<Option<Texture2D>>,
}

impl ScreenTexture {
    /// Create a fixed-aspect presenter with the session's shared display effect.
    ///
    /// - `display` Drawable mask state shared with the battlefield renderer.
    ///
    /// Returns the initialized presenter.
    pub(super) fn with_display(display: SharedDisplay) -> Self {
        Self {
            display,
            ..Self::default()
        }
    }

    /// Replace the displayed revision, discarding invalid context targets on failure.
    ///
    /// - `frame` Authored screen description.
    pub(super) fn update(&self, frame: &Raster) {
        let mut cache = self.screens.borrow_mut();
        let result = (|| {
            if cache.is_none() {
                *cache = Some(Screens::new()?);
            }
            cache.as_mut().unwrap().render(frame)
        })();
        match result {
            Ok(texture) => {
                self.failure.set(None);
                let swapped = self
                    .current
                    .borrow()
                    .as_ref()
                    .is_none_or(|old| old != &texture);
                self.changed
                    .set(self.changed.get() || swapped || cache.as_ref().unwrap().changed);
                self.current.replace(Some(texture));
            }
            Err(reason) => {
                if self.failure.replace(Some(reason)) != Some(reason) {
                    eprintln!("OpenBurseg screen: {reason}");
                }
                *cache = None;
                self.current.replace(None);
            }
        }
    }

    /// Present the retained target.
    ///
    /// - `left` Horizontal offset.
    /// - `top` Vertical offset.
    /// - `scale` Authored pixel scale.
    pub(super) fn draw(&self, left: f32, top: f32, scale: f32) {
        if let Some(texture) = self.current.borrow().as_ref() {
            self.output.borrow_mut().draw(
                texture,
                self.changed.replace(false),
                Rect::new(left, top, WIDTH as f32 * scale, HEIGHT as f32 * scale),
                vec2(screen_width(), screen_height()),
                screen_dpi_scale(),
                &mut self.display.borrow_mut(),
            );
        } else {
            clear_background(BLACK);
            if let Some(reason) = self.failure.get() {
                draw_text("Graphics error", 16., 32., 22., WHITE);
                draw_text(reason, 16., 60., 18., WHITE);
            }
        }
    }
}
