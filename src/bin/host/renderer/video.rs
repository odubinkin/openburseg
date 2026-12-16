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
            extended: self.zoom.is_some(),
            zoom: (self.world_scale * 4.) as u8,
            ui: (self.ui_scale * 4.) as u8,
            integer: settings.integer,
            linear: settings.linear,
            effect: settings.mode,
            warning: settings.warning,
        }
    }
    /// Apply the graphics page without changing mission or audio state.
    ///
    /// - `next` Preferences after ordinary pause input polling.
    pub(in crate::host) fn configure(&mut self, next: Graphics) {
        if next == self.graphics() {
            return;
        }
        let backend = if next.native {
            Backend::Macroquad
        } else {
            Backend::Software
        };
        if self.backend != backend {
            self.backend = backend;
            self.invalidate();
        }
        self.world_scale = f64::from(next.zoom) / 4.;
        self.ui_scale = f64::from(next.ui) / 4.;
        self.zoom = next.extended.then_some(self.world_scale);
        if !next.extended {
            self.view = None;
        }
        SETTINGS.set(Settings {
            integer: next.integer,
            linear: next.linear,
            mode: next.effect,
            warning: next.warning,
        });
    }
}
