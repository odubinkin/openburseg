//! The Graphics subpage uses the same cursor, keys and feedback as Sound.
use super::{Item, Key};

/// Effect order shared with the device and the comparison harness.
pub const EFFECTS: [&str; 7] = [
    "OFF",
    "SCALE2X",
    "SCALE3X",
    "SHARPEN",
    "SMOOTH",
    "SCANLINES",
    "CRT",
];

/// Extended neighborhood filters, in GPU kernel order.
pub const PIXEL_FILTERS: [&str; 5] = ["OFF", "SCALE2X", "SCALE3X", "SHARPEN", "SMOOTH"];

/// Extended drawable masks, independently selectable from the pixel filters.
pub const DISPLAY_EFFECTS: [&str; 3] = ["OFF", "SCANLINES", "CRT"];

/// Session preferences, deliberately separate from saved mission state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphics {
    /// Whether this session supports Extended coverage.
    pub native: bool,
    /// Increase visible world coverage.
    pub extended: bool,
    /// World magnification as a percentage of the current Classic fit.
    pub zoom: u8,
    /// Lower wheel zoom limit relative to the current Classic fit.
    pub minimum_zoom: u8,
    /// HUD size as a percentage of the current Classic fit.
    pub ui: u8,
    /// Interpolate resolved colors.
    pub linear: bool,
    /// Single effect for all Classic output.
    pub effect: usize,
    /// Neighborhood filter shared by the Extended world and HUD.
    pub pixel_filter: usize,
    /// Display mask drawn over the composed Extended picture.
    pub display_effect: usize,
    /// Device recovery detail.
    pub warning: Option<&'static str>,
}
impl Default for Graphics {
    /// Returns the initial Classic preferences.
    fn default() -> Self {
        Self {
            native: true,
            extended: true,
            zoom: 100,
            minimum_zoom: 0,
            ui: 100,
            linear: false,
            effect: 0,
            pixel_filter: 0,
            display_effect: 0,
            warning: None,
        }
    }
}

/// Adjustable rows of the Graphics page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    /// World coverage.
    View,
    /// Interface magnification.
    Interface,
    /// Texture sampling.
    Sampling,
    /// Single effect for Classic output.
    Effect,
    /// Extended world and HUD filter.
    PixelFilter,
    /// Extended screen-space attenuation.
    DisplayEffect,
    /// Restore original fit.
    Reset,
}
use Item::Display;
use Row::*;
/// Shared focus and display order.
pub(super) const CLASSIC: [Item; 7] = [
    Item::Back,
    Display(View),
    Display(Interface),
    Display(Sampling),
    Display(Effect),
    Item::Radar,
    Display(Reset),
];
/// Extended graphics focus order.
pub(super) const EXTENDED: [Item; 8] = [
    Item::Back,
    Display(View),
    Display(Interface),
    Display(Sampling),
    Display(PixelFilter),
    Display(DisplayEffect),
    Item::Radar,
    Display(Reset),
];
/// Available output controls when the world device has failed.
pub(super) const RECOVERY: [Item; 4] = [Item::Back, Display(Sampling), Item::Radar, Display(Reset)];
impl Graphics {
    /// Resolve the text for an option.
    ///
    /// - `row` Focusable setting.
    ///
    /// Returns a label and a value rendered with the existing settings font.
    pub(crate) fn label(self, row: Row) -> (&'static str, String) {
        match row {
            View => (
                "VIEW",
                if self.extended { "EXTENDED" } else { "CLASSIC" }.into(),
            ),
            Interface => ("UI SCALE", format!("{}%", self.ui)),
            Sampling => (
                "SAMPLING",
                if self.linear { "LINEAR" } else { "NEAREST" }.into(),
            ),
            Effect => ("EFFECT", EFFECTS[self.effect].into()),
            PixelFilter => ("PIXEL FILTER", PIXEL_FILTERS[self.pixel_filter].into()),
            DisplayEffect => (
                "DISPLAY EFFECT",
                DISPLAY_EFFECTS[self.display_effect].into(),
            ),
            Reset => ("RESET DEFAULTS", String::new()),
        }
    }
    /// Change only the focused setting or its required dependencies.
    ///
    /// - `row` Selected control.
    /// - `key` Accepted menu event.
    pub(super) fn adjust(&mut self, row: Row, key: Key) {
        let step = if key == Key::Left { -1 } else { 1 };
        match row {
            View if self.native => self.extended = !self.extended,
            View => {}
            Interface => self.ui = self.ui.saturating_add_signed(step * 5).clamp(50, 150),
            Sampling => self.linear = !self.linear,
            Effect | PixelFilter | DisplayEffect => {
                let (selection, count) = match row {
                    PixelFilter => (&mut self.pixel_filter, PIXEL_FILTERS.len()),
                    DisplayEffect => (&mut self.display_effect, DISPLAY_EFFECTS.len()),
                    _ => (&mut self.effect, EFFECTS.len()),
                };
                *selection =
                    (*selection as isize + step as isize).rem_euclid(count as isize) as usize;
                self.warning = None;
            }
            Reset if key == Key::Accept => {
                *self = Self {
                    native: self.native,
                    extended: self.native,
                    minimum_zoom: self.minimum_zoom,
                    ..Self::default()
                }
            }
            Reset => {}
        }
    }
}

impl super::PauseMenu {
    /// Expose display fallback feedback while the Graphics menu is open.
    ///
    /// Returns the active renderer warning, if present.
    pub(crate) fn graphics_hint(&self) -> Option<&'static str> {
        self.graphics_menu
            .then_some(self.graphics.warning)
            .flatten()
    }

    /// Refresh session preferences and discard a focus invalidated by device loss.
    ///
    /// - `assets` Shared row layout.
    /// - `current` Actual capabilities and settings on this observation.
    pub fn sync_graphics(&mut self, assets: &crate::assets::GameAssets, current: Graphics) {
        if self.graphics_menu && current.native != self.graphics.native {
            self.option = Self::DEFAULT_OPTION;
            self.highlighted = self.option;
            self.cursor_y = Self::option_rows(assets)[usize::from(self.option)];
            self.option_motion = 0;
        }
        self.graphics = Graphics {
            extended: current.native && current.extended,
            ..current
        };
    }
}
