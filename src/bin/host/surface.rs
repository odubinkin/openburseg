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
    /// Software fallback storage only.
    software: RefCell<Option<Texture2D>>,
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

    /// Replace the displayed revision, preserving the previous one on failure.
    ///
    /// - `frame` Authored screen description or software image.
    pub(super) fn update(&self, frame: &Raster) {
        use openburseg::presentation::retained;
        if frame.picture.is_some() && retained::enabled() {
            let mut cache = self.screens.borrow_mut();
            let result = (|| {
                if cache.is_none() {
                    *cache = Some(Screens::new()?);
                }
                cache.as_mut().unwrap().render(frame)
            })();
            match result {
                Ok(texture) => {
                    let swapped = self
                        .current
                        .borrow()
                        .as_ref()
                        .is_none_or(|old| old != &texture);
                    self.changed
                        .set(self.changed.get() || swapped || cache.as_ref().unwrap().changed);
                    self.software.replace(None);
                    self.current.replace(Some(texture));
                    return;
                }
                Err(reason) => {
                    eprintln!("OpenBurseg screen recovery: {reason}");
                    super::renderer::recover(reason);
                    *cache = None;
                }
            }
        }
        self.screens.replace(None);
        let recovered;
        let frame = if frame.picture.is_some() {
            recovered = frame.recover();
            &recovered
        } else {
            frame
        };
        self.changed.set(true);
        let mut software = self.software.borrow_mut();
        if let Some(texture) = software.as_ref() {
            texture.update_from_bytes(frame.width.into(), frame.height.into(), &frame.rgba);
        } else {
            let texture = Texture2D::from_rgba8(frame.width, frame.height, &frame.rgba);
            texture.set_filter(FilterMode::Nearest);
            *software = Some(texture);
        }
        self.current.replace(software.clone());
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
        }
    }
}
