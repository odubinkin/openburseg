//! Context-local fixed-aspect screen cache, including the startup route.
use super::{
    renderer::{
        display::Display,
        screen::{ScreenOutput, Screens},
    },
    Raster, HEIGHT, WIDTH,
};
use macroquad::prelude::*;
use std::cell::RefCell;

/// Own the current screen without allocating a startup framebuffer eagerly.
#[derive(Default)]
pub(crate) struct ScreenTexture {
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
        self.draw_authored(left, top, scale, None);
    }

    /// Present the current screen, using the Extended effects on the Graphics page.
    pub(super) fn draw_authored(
        &self,
        left: f32,
        top: f32,
        scale: f32,
        preview: Option<&mut Display>,
    ) {
        if let Some(texture) = self.current.borrow().as_ref() {
            self.output.borrow_mut().draw(
                texture,
                self.changed.replace(false),
                Rect::new(left, top, WIDTH as f32 * scale, HEIGHT as f32 * scale),
                vec2(screen_width(), screen_height()),
                screen_dpi_scale(),
                preview.filter(|_| self.screens.borrow().is_some()),
            );
        } else {
            clear_background(BLACK);
        }
    }
}
