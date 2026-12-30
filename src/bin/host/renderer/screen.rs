//! Shared GPU path for authored, fixed-aspect compositions.
use super::{
    device::*,
    display::Display,
    filter::{Chain, SETTINGS},
};
use macroquad::prelude::*;
use openburseg::{
    battlefield::color_rgb,
    presentation::{
        live::scene::Tile,
        retained::{Picture, Stamp},
        Raster,
    },
};
use std::sync::Arc;

/// Final sampling and effects for every fixed-aspect picture.
#[derive(Default)]
pub struct ScreenOutput {
    /// Reusable neighborhood filter for fixed-aspect pictures.
    filter: Chain,
}

impl ScreenOutput {
    /// Filter and present a retained screen using the current display settings.
    ///
    /// - `source` Resolved screen texture.
    /// - `changed` Whether the producer published new pixels.
    /// - `fit` Destination rectangle in window coordinates.
    /// - `window` Window width and height in logical units.
    /// - `dpi` Drawable pixels per window unit.
    /// - `display` Session display mask used when Extended effects are enabled.
    pub fn draw(
        &mut self,
        source: &Texture2D,
        changed: bool,
        fit: Rect,
        window: Vec2,
        dpi: f32,
        display: &mut Display,
    ) {
        let settings = SETTINGS.get();
        let color = if settings.extended {
            self.filter.apply_extended_screen(source, changed)
        } else {
            self.filter.apply(source, changed)
        };
        let picture = || {
            if fit.w > 0. && fit.h > 0. {
                draw_texture_ex(
                    &color,
                    fit.x,
                    fit.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(fit.size()),
                        ..Default::default()
                    },
                );
            }
        };
        display.configure(if settings.extended {
            settings.display_effect
        } else {
            0
        });
        display.prepare(window, dpi);
        if !display.draw(window, picture) {
            clear_background(BLACK);
            picture();
        }
    }
}

/// Authored screen targets. Source lists are retained across quantized fades.
pub struct Screens {
    /// Current runtime tiles.
    atlas: Atlas,
    /// Plane indices.
    planes: Surface,
    /// Ordered opaque sprite indices.
    sprites: Surface,
    /// Resolved image.
    color: Surface,
    /// Shared indexed shader.
    index: Material,
    /// Final priority shader.
    resolve: Material,
    /// Whether the latest call wrote a new resolved picture.
    pub changed: bool,
    /// Last completed content and palette revision.
    last: Option<(Arc<Picture>, u8)>,
}

impl Screens {
    /// Returns checked screen resources or a recoverable initialization error.
    pub fn new() -> Result<Self, &'static str> {
        Self::with_size((320, 224))
    }

    /// Allocate a logical target, also used for unscaled audit crops.
    ///
    /// - `size` Width and height in pixels.
    ///
    /// Returns initialized targets or a graphics error.
    pub(super) fn with_size(size: (u32, u32)) -> Result<Self, &'static str> {
        Ok(Self {
            index: shader(INDEX, &[])?,
            resolve: shader(RESOLVE, &["Sprites", "Palette"])?,
            atlas: Atlas::new([0; 64])?,
            planes: Surface::new(size)?,
            sprites: Surface::new(size)?,
            color: Surface::new(size)?,
            changed: false,
            last: None,
        })
    }

    /// Invalidate the last publication so audits can compare reuse against a full redraw.
    #[cfg(feature = "test-support")]
    pub(super) fn force_redraw(&mut self) {
        self.last = None;
    }

    /// Read the indexed Classic priority and occupancy layers for the audit.
    ///
    /// Returns priority and occupancy in pixel order.
    #[cfg(feature = "test-support")]
    pub(super) fn audit_masks(&self) -> (Vec<bool>, Vec<bool>) {
        let masks = |surface: &Surface, channel: usize| {
            surface
                .target
                .texture
                .get_texture_data()
                .bytes
                .chunks_exact(4)
                .map(|p| p[channel] != 0)
                .collect()
        };
        (masks(&self.planes, 1), masks(&self.sprites, 2))
    }

    /// Pin source versions before any drawing, so eviction cannot change a pass.
    ///
    /// - `atlas` Current pack storage.
    /// - `stamps` Source order.
    ///
    /// Returns the resident handles or an allocation failure.
    fn regions(atlas: &mut Atlas, stamps: &[Stamp]) -> Result<Vec<Region>, &'static str> {
        stamps
            .iter()
            .map(|s| {
                atlas.region(Tile {
                    attributes: s.tile,
                    pixels: &s.pixels,
                })
            })
            .collect()
    }

    /// Recompose only changed layers, resolving palette-only steps independently.
    ///
    /// - `frame` Authored screen publication and fade clock.
    ///
    /// Returns an opaque retained texture or a recovery reason.
    pub fn render(&mut self, frame: &Raster) -> Result<Texture2D, &'static str> {
        check("context lost")?;
        let list = frame.picture.as_ref().ok_or("missing screen description")?;
        let same = self
            .last
            .as_ref()
            .is_some_and(|(old, _)| Arc::ptr_eq(old, list) || old == list);
        self.changed = !same || self.last.as_ref().unwrap().1 != frame.fade;
        if !self.changed {
            return Ok(self.color.target.texture.clone());
        }
        let colors = list.colors.map(|mut word| {
            for _ in 0..frame.fade {
                word = openburseg::presentation::palette::color_step(word, 0);
            }
            word
        });
        let outline = openburseg::presentation::live::view::RadarOutline::intensity(frame.fade);
        self.atlas.recolor_with_outline(colors, outline);
        if !same {
            let planes = Self::regions(&mut self.atlas, &list.planes)?;
            let sprites = Self::regions(&mut self.atlas, &list.sprites)?;
            self.planes.pass(Some(&self.index), || {
                let backdrop = Color::from_rgba(0, 0, 3, 255);
                if list.backdrop {
                    draw_rectangle(0., 0., 320., 224., backdrop);
                }
                for &(x, y) in &list.covered {
                    draw_rectangle(x as f32, y as f32, 8., 8., backdrop);
                }
                for high in [false, true] {
                    for (stamp, region) in list.planes.iter().zip(&planes) {
                        if stamp.tile.priority() == high {
                            self.atlas.draw(region, stamp.at, false);
                        }
                    }
                }
                for &(x, y, rgb) in &list.patches {
                    let index = list
                        .colors
                        .iter()
                        .position(|&word| color_rgb(word) == rgb)
                        .unwrap_or(0);
                    draw_rectangle(
                        x as f32,
                        y as f32,
                        1.,
                        1.,
                        Color::from_rgba(index as u8, 0, 2, 255),
                    );
                }
            });
            self.sprites.pass(Some(&self.index), || {
                let mut radar = list.radar;
                for (i, (stamp, region)) in list.sprites.iter().zip(&sprites).enumerate() {
                    if radar.is_some_and(|(at, _)| at == i) {
                        indexed_outline(radar.take().unwrap().1);
                    }
                    self.atlas.draw(region, stamp.at, false);
                }
                if let Some((_, outline)) = radar {
                    indexed_outline(outline);
                }
            });
        }
        self.atlas
            .resolve(&self.resolve, &self.planes, &self.sprites, &self.color);
        self.last = Some((list.clone(), frame.fade));
        Ok(self.color.target.texture.clone())
    }
}
