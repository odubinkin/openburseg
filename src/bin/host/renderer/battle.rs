//! Ordered sprite occupancy and final indexed battlefield composition.
use super::{
    device::*,
    display::SharedDisplay,
    hud::Hud,
    land::{Land, Ring},
};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    presentation::live::{
        projection::{DescriptorId, UiRole},
        scene::Scene,
        view::{Capture, RadarOutline, View},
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
    hud: Vec<super::hud::Tile>,
    /// Retained transparent HUD groups for optional filtering.
    hud_groups: Hud,
    /// Drawable mask shared with the session's fixed-aspect screens.
    display: SharedDisplay,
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
    /// Material used for the final world color draw.
    world_copy: Material,
    /// Whether world color uses linear sampling.
    linear_world: bool,
    /// Pinned publication represented by the targets.
    pub last: Option<Scene>,
    /// Accepted world tiles in back-to-front order, retained for layer comparison.
    pieces: Vec<(Region, (i32, i32))>,
    /// Scratch space for the next accepted world tiles.
    pending: Vec<(Region, (i32, i32))>,
    /// Position of the procedural outline in the back-to-front tile list.
    radar: Option<(usize, RadarOutline)>,
}

impl Battle {
    /// Indexed layers read back only by the in-memory audit.
    ///
    /// Returns indexed terrain and sprite surfaces before color resolve.
    #[cfg(feature = "test-support")]
    pub fn audit_layers(&self) -> (Image, Image) {
        (
            self.land.pixels(),
            self.sprites.target.texture.get_texture_data(),
        )
    }

    /// Initialize the three single-sample pass targets.
    ///
    /// - `assets` Current resource pack.
    ///
    /// Returns a complete renderer or the device initialization error.
    #[cfg(feature = "test-support")]
    pub fn new(assets: &GameAssets) -> Result<Self, &'static str> {
        Self::with_display(assets, SharedDisplay::default())
    }

    /// Create the battlefield renderer with a shared display effect.
    ///
    /// - `assets` Graphics used to initialize the indexed atlas.
    /// - `display` Session-wide drawable mask state.
    ///
    /// Returns the renderer or an error allocating or compiling required resources.
    pub(super) fn with_display(
        assets: &GameAssets,
        display: SharedDisplay,
    ) -> Result<Self, &'static str> {
        let size = (WIDTH as u32, HEIGHT as u32);
        footprint(size, 3, 4096)?;
        Ok(Self {
            view: None,
            fade: 0,
            size,
            hud: Vec::new(),
            hud_groups: Hud::default(),
            display,
            hud_shader: shader(HUD, &["Palette"])?,
            index: shader(INDEX, &[])?,
            resolve: battlefield_resolve()?,
            world_copy: world_color()?,
            linear_world: false,
            atlas: Atlas::new(assets.battlefield.atlas.palette)?,
            land: Land::new(size)?,
            sprites: Surface::new(size)?,
            color: Surface::new(size)?,
            last: None,
            pieces: Vec::new(),
            pending: Vec::new(),
            radar: None,
        })
    }

    /// Resize only window-dependent targets and preserve atlas pages.
    ///
    /// - `view` Extended projection or the original logical target.
    ///
    /// Returns a recovery reason if the requested surfaces exceed device limits.
    #[cfg(feature = "test-support")]
    pub fn configure(&mut self, view: Option<View>) -> Result<(), &'static str> {
        self.hud_groups.configure(None);
        self.display.borrow_mut().configure(0);
        self.linear_world = false;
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
        self.hud_groups.configure(view.map(|_| settings));
        self.display
            .borrow_mut()
            .configure(view.map_or(0, |_| settings.display_effect));
        self.linear_world = settings.linear;
        let size = view.map_or((WIDTH as u32, HEIGHT as u32), |v| {
            if settings.linear || settings.pixel_filter != 0 {
                super::filter::world_source(v)
            } else {
                v.extent()
            }
        });
        let result = self.configure_targets(view, size);
        if result == Err("live texture budget exceeded") {
            let mut released = self.display.borrow_mut().release();
            if self.hud_groups.has_surfaces() {
                self.hud_groups.bypass();
                released = true;
            }
            if released {
                return self.configure_targets(view, size);
            }
        }
        result
    }

    /// Rebuild all indexed targets on the next draw for the audit's reference.
    #[cfg(feature = "test-support")]
    pub fn force_redraw(&mut self) {
        self.land.reset();
        self.hud_groups.invalidate();
        self.last = None;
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
        if !same_size {
            // After an optional resource is released, resume any partial
            // resize with the remaining targets only.
            if self.land.surface.size() != size {
                self.land.resize(size)?;
            }
            if self.sprites.size() != size {
                self.sprites = Surface::new(size)?;
            }
            if self.color.size() != size {
                self.color = Surface::new(size)?;
            }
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
        self.pending.clear();
        self.hud.clear();
        #[cfg(feature = "test-support")]
        if self.view.is_some() {
            METRICS.with_borrow_mut(|stats| stats.hud_collections += 1);
        }
        let sprites = scene.sprites();
        let outline = self
            .view
            .is_none()
            .then(|| sprites.radar_outline())
            .flatten();
        let order = sprites.radar_order();
        let placement = self.view.is_some() && sprites.placement_mode;
        self.radar = None;
        for (i, item) in sprites.pieces().iter().enumerate().rev() {
            if i + 1 == order {
                self.radar = outline.map(|outline| (self.pending.len(), outline));
            }
            if placement
                && item.id == DescriptorId::Ui(UiRole::Cursor)
                && !sprites.world_placement_visible()
            {
                continue;
            }
            let p = item.piece;
            let start = self.pending.len();
            let ui_start = self.hud.len();
            for offset in 0..p.rows() * p.columns() {
                let Some(tile) = scene.sprite_tile(assets, i, offset) else {
                    self.pending.truncate(start);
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
                    (Some(_), DescriptorId::Ui(role))
                        if role != UiRole::Selection && !(placement && role == UiRole::Cursor) =>
                    {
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
                    _ => self.pending.push((region, at)),
                }
            }
        }
        if order == 0 {
            self.radar = outline.map(|outline| (self.pending.len(), outline));
        }
        Ok(())
    }

    /// Draw the Extended picture in the host's current drawable coordinate system.
    ///
    /// - `color` Resolved world texture, after any world filtering.
    /// - `cursor` Optional free pointer hotspot in window coordinates.
    /// - `window` Current window extent in logical units.
    /// - `dpi` Drawable pixels per window unit.
    pub fn compose(&mut self, color: &Texture2D, cursor: Option<Vec2>, window: Vec2, dpi: f32) {
        let Some(view) = self.view else { return };
        let mut display = self.display.borrow_mut();
        display.prepare(window, dpi);
        let layers = || {
            self.draw_world(color, view);
            self.draw_hud(view);
        };
        if !display.draw(window, layers) {
            clear_background(BLACK);
            layers();
        }
        self.draw_cursor(view, cursor);
        #[cfg(feature = "test-support")]
        METRICS.with_borrow_mut(|stats| stats.compositions += 1);
    }

    /// Present the world layer without the interactive mission HUD.
    /// - `color` Rendered world texture.
    /// - `view` Destination offset and size in the window.
    pub(super) fn draw_world(&self, color: &Texture2D, view: View) {
        bind_world_color(&self.world_copy, color, self.linear_world);
        draw_texture_ex(
            color,
            view.offset.0 as f32,
            view.offset.1 as f32,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(view.size.0 as f32, view.size.1 as f32)),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }

    /// Composite the HUD using the exact layout used for input.
    ///
    /// - `cursor` In-game pointer hotspot in window coordinates.
    #[cfg(feature = "test-support")]
    pub fn overlay(&self, cursor: Option<Vec2>) {
        let Some(view) = self.view else {
            return;
        };
        self.draw_hud(view);
        self.draw_cursor(view, cursor);
    }

    /// Paint the filtered or indexed HUD, followed by the radar outline.
    ///
    /// - `view` Projection of the displayed battlefield and its HUD anchors.
    fn draw_hud(&self, view: View) {
        self.atlas.bind_palette(&self.hud_shader);
        if !self.hud_groups.draw(view) {
            gl_use_material(&self.hud_shader);
            for (role, region, at) in &self.hud {
                if *role != UiRole::Cursor {
                    #[cfg(feature = "test-support")]
                    METRICS.with_borrow_mut(|stats| stats.overlay[0] += 1);
                    let p = view.hud().place(*role, *at);
                    self.atlas
                        .scaled(region, vec2(p.0 as f32, p.1 as f32), view.ui as f32, false);
                }
            }
            gl_use_default_material();
        }
        if self
            .last
            .as_ref()
            .is_some_and(|scene| scene.sprites().radar_visible())
        {
            draw_radar_rect(view, self.fade);
        }
    }

    /// Draw the free pointer after the drawable mask has been applied.
    ///
    /// - `view` Projection supplying the sprite scale.
    /// - `cursor` Optional pointer hotspot in window coordinates.
    fn draw_cursor(&self, view: View, cursor: Option<Vec2>) {
        if let Some(cursor) = cursor {
            self.atlas.bind_palette(&self.hud_shader);
            gl_use_material(&self.hud_shader);
            for (_, region, at) in self.hud.iter().filter(|(role, ..)| *role == UiRole::Cursor) {
                #[cfg(feature = "test-support")]
                METRICS.with_borrow_mut(|stats| stats.overlay[1] += 1);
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
        let fade_changed = self.fade != steps;
        self.fade = steps;
        let before = self.atlas.transfers;
        let mut palette = assets.battlefield.atlas.palette;
        for _ in 0..steps {
            palette = palette.map(|word| openburseg::presentation::palette::color_step(word, 0));
        }
        if self.view.is_none() && scene.sprites().radar_visible() {
            self.atlas
                .recolor_with_outline(palette, RadarOutline::intensity(steps));
        } else {
            self.atlas.recolor(palette);
        }
        let palette_changed = before != self.atlas.transfers;
        let same = self.last.as_ref().is_some_and(|last| last.same(scene));
        if same && !palette_changed {
            self.hud_groups.prepare(
                &self.hud,
                (scene.generation, steps),
                &self.atlas,
                &self.hud_shader,
                fade_changed,
            );
            return Ok(0);
        }
        let mut draws = 0;
        let mut world_changed = false;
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
            self.land.select_generation(scene.generation);
            self.land.surface.project(center, extent);
            self.sprites.project(center, extent);
            let projection_changed = self.last.as_ref().is_none_or(|last| {
                last.generation != scene.generation || last.sprites().camera != camera
            });
            // configure_targets forgets the previous scene on a view change.
            // Near an edge, the Classic camera can move inside a fixed wider view.
            let fixed_ground = projection_changed
                && self.view.is_some()
                && self.last.as_ref().is_some_and(|last| {
                    last.generation == scene.generation
                        && scene.terrain().same_ground(last.terrain())
                });
            if projection_changed {
                if !fixed_ground {
                    self.land.invalidate();
                }
                self.pieces.clear();
            }
            let previous_outline = self.radar;
            self.collect(assets, scene)?;
            let bounds = self
                .view
                .map_or_else(|| Capture::logical(camera), View::capture);
            let clip = (scene.capture() != bounds).then_some(Capture {
                start: (bounds.start.0 - camera.x, bounds.start.1 - camera.y),
                end: (bounds.end.0 - camera.x, bounds.end.1 - camera.y),
            });
            if let Some(terrain) = if fixed_ground {
                None
            } else {
                self.land.render(
                    &mut self.atlas,
                    &self.index,
                    assets,
                    scene.terrain(),
                    clip,
                    self.view.and_then(|v| Ring::new(v, self.size)),
                )?
            } {
                world_changed = true;
                draws += terrain;
            }
            if projection_changed || previous_outline != self.radar || self.pieces != self.pending {
                world_changed = true;
                std::mem::swap(&mut self.pieces, &mut self.pending);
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
                let sprites = self.pieces.len()
                    + self.radar.map_or(0, |(_, outline)| outline.spans().count());
                #[cfg(feature = "test-support")]
                METRICS.with_borrow_mut(|stats| stats.indexed[1] += sprites);
                draws += sprites;
            }
            self.pending.clear();
        }
        self.last = Some(scene.clone());
        self.hud_groups.prepare(
            &self.hud,
            (scene.generation, steps),
            &self.atlas,
            &self.hud_shader,
            !same || fade_changed,
        );
        if !world_changed && !palette_changed {
            return Ok(0);
        }
        self.resolve.set_uniform("TerrainUv", self.land.uv());
        self.atlas.resolve(
            &self.resolve,
            &self.land.surface,
            &self.sprites,
            &self.color,
        );
        #[cfg(feature = "test-support")]
        METRICS.with_borrow_mut(|stats| stats.indexed[2] += 1);
        Ok(draws + 1)
    }
}

/// Outline the displayed world after drawing the radar and before the pointer.
///
/// - `view` Displayed projection and independent HUD scale.
/// - `steps` Published blackening passes.
pub fn draw_radar_rect(view: View, steps: u8) {
    if let Some(outline) = view.radar_outline(true) {
        #[cfg(feature = "test-support")]
        METRICS.with_borrow_mut(|stats| stats.overlay[0] += outline.spans().count());
        let intensity = RadarOutline::intensity(steps);
        draw_outline(
            outline,
            view.dpi.recip() as f32,
            Color::from_rgba(intensity, intensity, intensity, 255),
        );
    }
}
