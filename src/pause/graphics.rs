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

/// Session preferences, deliberately separate from saved mission state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Graphics {
    /// Whether this session supports Extended coverage.
    pub native: bool,
    /// Increase visible world coverage.
    pub extended: bool,
    /// World scale in eighths of a drawable pixel.
    pub zoom: u8,
    /// Interface scale in quarter pixels.
    pub ui: u8,
    /// Snap to whole drawable pixels where possible.
    pub integer: bool,
    /// Interpolate resolved colors.
    pub linear: bool,
    /// Active effect index.
    pub effect: usize,
    /// Device recovery detail.
    pub warning: Option<&'static str>,
}
impl Default for Graphics {
    /// Returns the initial Classic preferences.
    fn default() -> Self {
        Self {
            native: true,
            extended: false,
            zoom: 24,
            ui: 8,
            integer: false,
            linear: false,
            effect: 0,
            warning: None,
        }
    }
}

/// Adjustable rows of the Graphics page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    /// World coverage.
    View,
    /// Camera magnification.
    Zoom,
    /// Interface magnification.
    Interface,
    /// Integer fit.
    Alignment,
    /// Texture sampling.
    Sampling,
    /// Optional pass.
    Effect,
    /// Restore original fit.
    Reset,
}
use Item::Display;
use Row::*;
/// Shared focus and display order.
pub(super) const ITEMS: [Item; 8] = [
    Item::Back,
    Display(View),
    Display(Zoom),
    Display(Interface),
    Display(Alignment),
    Display(Sampling),
    Display(Effect),
    Display(Reset),
];
/// Available output controls when the world device has failed.
pub(super) const RECOVERY: [Item; 4] = [
    Item::Back,
    Display(Alignment),
    Display(Sampling),
    Display(Reset),
];
impl Graphics {
    /// Resolve the text for an option.
    ///
    /// - `row` Focusable setting.
    ///
    /// Returns a label and a value rendered with the existing settings font.
    pub(crate) fn label(self, row: Row) -> (&'static str, String) {
        let scale = |q: u8| format!("{}.{:02}X", q / 4, q % 4 * 25);
        match row {
            View => (
                "VIEW",
                if self.extended { "EXTENDED" } else { "CLASSIC" }.into(),
            ),
            Zoom => {
                let value = if self.zoom % 2 == 0 {
                    scale(self.zoom / 2)
                } else {
                    format!("{}.{:03}X", self.zoom / 8, u16::from(self.zoom % 8) * 125)
                };
                ("WORLD ZOOM", value)
            }
            Interface => ("UI SCALE", scale(self.ui)),
            Alignment => (
                "PIXEL ALIGNMENT",
                if self.integer { "INTEGER" } else { "FIT" }.into(),
            ),
            Sampling => (
                "SAMPLING",
                if self.linear { "LINEAR" } else { "NEAREST" }.into(),
            ),
            Effect => ("EFFECT", EFFECTS[self.effect].into()),
            Reset => ("RESET TO CLASSIC", String::new()),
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
            Zoom => self.zoom = self.zoom.saturating_add_signed(step * 2).clamp(8, 64),
            Interface => self.ui = self.ui.saturating_add_signed(step).clamp(4, 32),
            Alignment => self.integer = !self.integer,
            Sampling => self.linear = !self.linear,
            Effect => {
                self.effect = (self.effect as isize + step as isize)
                    .rem_euclid(EFFECTS.len() as isize) as usize;
                self.warning = None;
            }
            Reset if key == Key::Accept => {
                *self = Self {
                    native: self.native,
                    ..Self::default()
                }
            }
            Reset => {}
        }
    }
}

impl super::PauseMenu {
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
        self.graphics = current;
    }
}
