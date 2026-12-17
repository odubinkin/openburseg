//! Ordered sprite occupancy and final indexed battlefield composition.
use super::{device::*, land::Land};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    presentation::live::{
        projection::{DescriptorId, UiRole},
        scene::Scene,
        view::{RadarOutline, View},
        HEIGHT, WIDTH,
    },
};

/// Device objects retained across publication and presentation boundaries.
pub struct Battle {
    /// Shared projection for the two indexed layers.
    view: Option<View>,
    /// Published palette steps, also applied to the procedural radar outline.
    fade: u8,
    /// Current target dimensions.
    size: (u32, u32),
    /// Runtime glyph images in HUD order.
    hud: Vec<(UiRole, Region, (i32, i32))>,
    /// Transparent glyph palette lookup.
    hud_shader: Material,
    /// One generation of decoded graphics.
    pub atlas: Atlas,
    /// Terrain and opaque priority.
    land: Land,
    /// First opaque sprite and priority.
    sprites: Surface,
    /// Unfiltered composite.
    pub color: Surface,
    /// Indexed quad program.
    index: Material,
    /// Priority resolve program.
    resolve: Material,
    /// Pinned publication represented by the targets.
    pub last: Option<Scene>,
    /// Scratch list of accepted tiles in back-to-front order.
    pieces: Vec<(Region, (i32, i32))>,
    /// Position of the procedural outline in the back-to-front tile list.
    radar: Option<(usize, RadarOutline)>,
}

impl Battle {
    /// Indexed layers read back only by the in-memory audit.
    ///
    /// Returns indexed terrain and sprite surfaces before color resolve.
    #[cfg(feature = "test-support")]
    pub fn audit_layers(&self) -> (&Texture2D, &Texture2D) {
        (&self.land.surface.target.texture, &self.sprites.target.texture)
    }

    /// Initialize the three single-sample pass targets.
    ///
    /// - `assets` Current resource pack.
    ///
    /// Returns a complete renderer or the reason to recover in software.
    pub fn new(assets: &GameAssets) -> Result<Self, &'static str> {
        let size = (WIDTH as u32, HEIGHT as u32);
        footprint(size, 3, 4096)?;
        Ok(Self {
            view: None,
            fade: 0,
            size,
            hud: Vec::new(),
            hud_shader: shader(HUD, &["Palette"])?,
            index: shader(INDEX, &[])?,
            resolve: shader(RESOLVE, &["Sprites", "Palette"])?,
            atlas: Atlas::new(assets.battlefield.atlas.palette),
            land: Land::new(size)?,
            sprites: Surface::new(size)?,
            color: Surface::new(size)?,
            last: None,
            pieces: Vec::new(),
            radar: None,
        })
    }

    /// Resize only window-dependent targets and preserve atlas pages.
    ///
    /// - `view` Extended projection or the original logical target.
    ///
    /// Returns a recovery reason if the requested surfaces exceed device limits.
    pub fn configure(&mut self, view: Option<View>) -> Result<(), &'static str> {
        self.configure_targets(
            view,
            view.map_or((WIDTH as u32, HEIGHT as u32), View::extent),
        )
    }

    /// Select the source grid for the active display preferences.
    ///
    /// - `view` World projection shared by rendering and input.
    /// - `settings` Requested effect and final sampling.
    ///
    /// Returns a recovery reason if the targets cannot be allocated.
    pub fn configure_display(
        &mut self,
        view: Option<View>,
        settings: super::filter::Settings,
    ) -> Result<(), &'static str> {
        if let Some(v) = view.filter(|_| settings.linear || settings.mode != 0) {
            return self.configure_targets(view, super::filter::world_source(v));
        }
        self.configure(view)
    }

    /// Allocate the surfaces for a projection and its sampling grid.
    ///
    /// - `view` World bounds and HUD layout.
    /// - `size` Source raster dimensions in pixels.
    ///
    /// Returns a recovery reason if the targets cannot be allocated.
    fn configure_targets(
        &mut self,
        view: Option<View>,
        size: (u32, u32),
    ) -> Result<(), &'static str> {
        if self.view == view && self.size == size {
            return Ok(());
        }
        let same_size = self.size == size;
        footprint(size, 3, 4096)?;
        if size != self.size {
            self.land = Land::new(size)?;
            self.sprites = Surface::new(size)?;
            self.color = Surface::new(size)?;
            self.size = size;
        }
        if let (Some(mut previous), Some(next)) = (self.view, view) {
            previous.ui = next.ui;
            if same_size && previous == next {
                self.view = view;
                return Ok(());
            }
        }
        self.land.invalidate();
        self.last = None;
        self.view = view;
        Ok(())
    }

    /// Resolve every tile of an accepted piece before admitting any of it.
    ///
    /// - `assets` Current resources.
    /// - `scene` Pinned display observation.
    ///
    /// Returns a capacity error if the published graphics cannot fit.
    fn collect(&mut self, assets: &GameAssets, scene: &Scene) -> Result<(), &'static str> {
        self.pieces.clear();
        self.hud.clear();
        let sprites = scene.sprites();
        let outline = self.view.is_none().then(|| sprites.radar_outline()).flatten();
        let order = sprites.radar_order();
        self.radar = None;
        for (i, item) in sprites.pieces().iter().enumerate().rev() {
            if i + 1 == order {
                self.radar = outline.map(|outline| (self.pieces.len(), outline));
            }
            let p = item.piece;
            let start = self.pieces.len();
            let ui_start = self.hud.len();
            for offset in 0..p.rows() * p.columns() {
                let Some(tile) = scene.sprite_tile(assets, i, offset) else {
                    self.pieces.truncate(start);
                    self.hud.truncate(ui_start);
                    break;
                };
                let (col, row) = (offset / p.rows(), offset % p.rows());
                let x = if p.tile.flip_x() {
                    p.columns() - 1 - col
                } else {
                    col
                };
                let y = if p.tile.flip_y() {
                    p.rows() - 1 - row
                } else {
                    row
                };
                let at = (
                    item.position.0 + 8 * x as i32,
                    item.position.1 + 8 * y as i32,
                );
                let region = self.atlas.region(tile)?;
                match (self.view, item.id) {
                    (Some(_), DescriptorId::Ui(role)) if role != UiRole::Selection => {
                        let xy = if role == UiRole::Cursor {
                            (
                                at.0 - item.position.0 + p.x as i32,
                                at.1 - item.position.1 + p.y as i32,
                            )
                        } else {
                            at
                        };
                        self.hud.push((role, region, xy));
                    }
                    _ => self.pieces.push((region, at)),
                }
            }
        }
        if order == 0 {
            self.radar = outline.map(|outline| (self.pieces.len(), outline));
        }
        Ok(())
    }

    /// Composite the HUD using the exact layout used for input.
    ///
    /// - `cursor` In-game pointer hotspot in window coordinates.
    pub fn overlay(&self, cursor: Option<Vec2>) {
        let Some(view) = self.view else {
            return;
        };
        self.atlas.bind_palette(&self.hud_shader);
        gl_use_material(&self.hud_shader);
        for (role, region, at) in &self.hud {
            if *role != UiRole::Cursor {
                let p = view.hud().place(*role, *at);
                self.atlas
                    .scaled(region, vec2(p.0 as f32, p.1 as f32), view.ui as f32, false);
            }
        }
        gl_use_default_material();
        if self.last.as_ref().is_some_and(|scene| scene.sprites().radar_visible()) {
            draw_radar_rect(view, self.fade);
        }
        if let Some(cursor) = cursor {
            gl_use_material(&self.hud_shader);
            for (_, region, at) in self.hud.iter().filter(|(role, ..)| *role == UiRole::Cursor) {
                let point = cursor + vec2(at.0 as f32, at.1 as f32) * view.scale as f32;
                self.atlas.scaled(region, point, view.scale as f32, false);
            }
            gl_use_default_material();
        }
    }

    /// Composite the highest-ranked opaque sprite before terrain occlusion.
    ///
    /// - `assets` Resources used for the pinned generation.
    /// - `scene` Retained observation, never a mutable world.
    ///
    /// Returns the number of submitted quads or a failure before presentation.
    pub fn render(&mut self, assets: &GameAssets, scene: &Scene) -> Result<usize, &'static str> {
        self.render_faded(assets, scene, 0)
    }

    /// Resolve a live battlefield through the published transition palette.
    ///
    /// - `assets` Current game resources.
    /// - `scene` Pinned world publication.
    /// - `steps` Published blackening passes, excluding pending writes.
    ///
    /// Returns submitted quads or the device recovery reason.
    pub fn render_faded(
        &mut self,
        assets: &GameAssets,
        scene: &Scene,
        steps: u8,
    ) -> Result<usize, &'static str> {
        check("context lost")?;
        self.fade = steps;
        let before = self.atlas.transfers;
        let mut palette = assets.battlefield.atlas.palette;
        for _ in 0..steps {
            palette = palette.map(|word| openburseg::presentation::palette::color_step(word, 0));
        }
        if self.view.is_none() && scene.sprites().radar_visible() {
            self.atlas.recolor_with_outline(palette, RadarOutline::intensity(steps));
        } else {
            self.atlas.recolor(palette);
        }
        let same = self.last.as_ref().is_some_and(|last| last.same(scene));
        if same && before == self.atlas.transfers {
            return Ok(0);
        }
        let mut draws = 0;
        if !same {
            let camera = scene.sprites().camera;
            let extent = self.view.map_or(vec2(WIDTH as f32, HEIGHT as f32), |v| {
                vec2((v.size.0 / v.scale) as f32, (v.size.1 / v.scale) as f32)
            });
            let center = extent * 0.5
                + self.view.map_or(Vec2::ZERO, |v| {
                    vec2(
                        v.origin.0 as f32 - camera.x as f32,
                        v.origin.1 as f32 - camera.y as f32,
                    )
                });
            self.land.surface.project(center, extent);
            self.sprites.project(center, extent);
            self.collect(assets, scene)?;
            draws += self
                .land
                .render(&mut self.atlas, &self.index, assets, scene.terrain())?;
            self.sprites.pass(Some(&self.index), || {
                let mut radar = self.radar;
                for (i, (region, at)) in self.pieces.iter().enumerate() {
                    if radar.is_some_and(|(at, _)| at == i) {
                        indexed_outline(radar.take().unwrap().1);
                    }
                    self.atlas.draw(region, *at, false);
                }
                if let Some((_, outline)) = radar {
                    indexed_outline(outline);
                }
            });
            draws += self.pieces.len() + self.radar.map_or(0, |(_, outline)| outline.spans().count());
        }
        self.atlas.resolve(
            &self.resolve,
            &self.land.surface,
            &self.sprites,
            &self.color,
        );
        self.last = Some(scene.clone());
        Ok(draws + 1)
    }
}

/// Outline the displayed world after drawing the radar and before the pointer.
///
/// - `view` Displayed projection and independent HUD scale.
/// - `steps` Published blackening passes.
pub fn draw_radar_rect(view: View, steps: u8) {
    if let Some(outline) = view.radar_outline(true) {
        let intensity = RadarOutline::intensity(steps);
        draw_outline(outline, view.dpi.recip() as f32, Color::from_rgba(intensity, intensity, intensity, 255));
    }
}
