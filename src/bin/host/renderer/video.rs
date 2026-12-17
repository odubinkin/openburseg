//! Apply changes from the ordinary pause controller at the observation boundary.
use super::{
    filter::{Settings, SETTINGS},
    Backend, Renderer,
};
use openburseg::pause::Graphics;
impl Renderer {
    /// Returns current session values, including any wheel changes.
    pub(in crate::host) fn graphics(&self) -> Graphics {
        let settings = SETTINGS.get();
        Graphics {
            native: self.backend == Backend::Macroquad,
            linear: settings.linear,
            effect: settings.mode,
            pixel_filter: settings.pixel_filter,
            display_effect: settings.display_effect,
            warning: settings.warning,
            ..self.display
        }
    }
    /// Apply the graphics page without changing mission or audio state.
    ///
    /// - `next` Preferences after ordinary pause input polling.
    pub(in crate::host) fn configure(&mut self, next: Graphics) {
        if next == self.graphics() {
            return;
        }
        if (next.effect, next.pixel_filter) != (self.display.effect, self.display.pixel_filter) {
            self.filter = Default::default();
        }
        self.wheel = Default::default();
        self.display = next;
        self.display.extended &= self.backend == Backend::Macroquad;
        if !self.display.extended {
            self.preferences = None;
        }
        SETTINGS.set(Settings {
            linear: next.linear,
            mode: next.effect,
            pixel_filter: next.pixel_filter,
            display_effect: next.display_effect,
            warning: next.warning,
        });
    }
}
