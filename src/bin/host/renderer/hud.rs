//! Bounded transparent HUD surfaces in authored pixel coordinates.
use super::{
    device::{shader_with_pipeline, Atlas, Region, Surface, COPY_COLOR},
    filter::{extent, Kernel, Settings, SETTINGS},
};
use macroquad::{
    miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams},
    prelude::*,
};
use openburseg::presentation::live::{projection::UiRole, view::View};

/// An ordered HUD tile's role, indexed atlas region and authored origin.
pub(super) type Tile = (UiRole, Region, (i32, i32));

/// Graphics menu warning shown when filtered HUD rendering falls back.
const WARNING: &str = "HUD filter bypassed";
/// Side length of one authored HUD tile in pixels.
const TILE: i32 = 8;

/// Sampling and filtering choices for retained HUD groups.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Style {
    /// Whether to sample prepared HUD textures linearly.
    linear: bool,
    /// Neighborhood effect index, with zero disabling the effect.
    mode: usize,
}

/// HUD placement shared by a contiguous run of tiles.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Anchor {
    /// The main command panel.
    Panel,
    /// The credits display.
    Credits,
    /// The transient notice.
    Notice,
    /// The radar display.
    Radar,
}

impl Anchor {
    /// Assign a HUD role to its filtered placement group.
    ///
    /// - `role` Authored placement role of the tile.
    ///
    /// Returns the anchor for ordinary HUD layers, or none for unfiltered overlays.
    fn of(role: UiRole) -> Option<Self> {
        Some(match role {
            UiRole::Cursor | UiRole::Selection => return None,
            UiRole::Credits => Self::Credits,
            UiRole::Notice => Self::Notice,
            UiRole::Radar => Self::Radar,
            _ => Self::Panel,
        })
    }

    /// Resolve the representative placement role of the anchor.
    ///
    /// Returns the role used to position the prepared group.
    fn role(self) -> UiRole {
        match self {
            Self::Panel => UiRole::Primary,
            Self::Credits => UiRole::Credits,
            Self::Notice => UiRole::Notice,
            Self::Radar => UiRole::Radar,
        }
    }
}

/// Authored pixel bounds of a HUD run with a transparent border.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Bounds {
    /// Top-left corner in authored HUD coordinates.
    origin: (i32, i32),
    /// Width and height including the transparent border.
    size: (u32, u32),
}

impl Bounds {
    /// Enclose a nonempty tile run with a one-pixel margin on every edge.
    ///
    /// - `tiles` Tiles in the same placement run.
    ///
    /// Returns the padded bounds in authored HUD pixels.
    fn of(tiles: &[Tile]) -> Self {
        // A transparent pixel around the union participates in interpolation
        // and gives the reconstruction a complete edge neighborhood.
        let (left, top, right, bottom) = tiles.iter().fold(
            (i32::MAX, i32::MAX, i32::MIN, i32::MIN),
            |(left, top, right, bottom), (_, _, (x, y))| {
                (
                    left.min(*x - 1),
                    top.min(*y - 1),
                    right.max(*x + TILE + 1),
                    bottom.max(*y + TILE + 1),
                )
            },
        );
        Self {
            origin: (left, top),
            size: ((right - left) as u32, (bottom - top) as u32),
        }
    }
}

/// One retained run of HUD tiles and its render surfaces.
struct Group {
    /// Placement anchor shared by the tiles in the run.
    anchor: Anchor,
    /// Ordinal of the run among groups with the same anchor.
    run: usize,
    /// Padded authored bounds of the current content.
    bounds: Bounds,
    /// Ordered tile descriptors used to detect source changes.
    content: Vec<Tile>,
    /// Palette revision and fade step used to resolve the source.
    palette: Option<(u64, u8)>,
    /// Premultiplied color surface at authored resolution.
    source: Surface,
    /// Cached neighborhood effect index and output surface, if active.
    filtered: Option<(usize, Surface)>,
}

impl Group {
    /// Allocate the source surface for an empty HUD cache entry.
    ///
    /// - `anchor` Placement anchor for the run.
    /// - `run` Ordinal among runs with that anchor.
    /// - `bounds` Padded source bounds in authored pixels.
    ///
    /// Returns the new cache entry or an allocation error.
    fn new(anchor: Anchor, run: usize, bounds: Bounds) -> Result<Self, &'static str> {
        Ok(Self {
            anchor,
            run,
            bounds,
            content: Vec::new(),
            palette: None,
            source: Surface::new(bounds.size)?,
            filtered: None,
        })
    }

    /// Refresh cached source and filtered colors as their inputs change.
    ///
    /// - `tiles` Current ordered tile descriptors for this run.
    /// - `palette` Palette revision and fade step.
    /// - `bounds` Padded bounds for the current tiles.
    /// - `atlas` Indexed atlas that supplies the tile artwork.
    /// - `resolve` Palette-resolve material bound for drawing the atlas.
    /// - `kernel` Optional neighborhood filter for the resolved group.
    /// - `linear` Whether the final draw should use linear sampling.
    ///
    /// Returns success or a recoverable extent or allocation error.
    fn update(
        &mut self,
        tiles: &[Tile],
        palette: (u64, u8),
        bounds: Bounds,
        atlas: &Atlas,
        resolve: &Material,
        kernel: Option<&Kernel>,
        linear: bool,
    ) -> Result<(), &'static str> {
        let changed = self.palette != Some(palette) || self.content != tiles;
        if changed {
            if self.bounds.size != bounds.size {
                self.source = Surface::new(bounds.size)?;
                self.filtered = None;
            }
            self.source.pass(Some(resolve), || {
                for (_, region, (x, y)) in tiles {
                    atlas.draw(region, (x - bounds.origin.0, y - bounds.origin.1), false);
                }
            });
            self.bounds = bounds;
            self.content.clear();
            self.content.extend_from_slice(tiles);
            self.palette = Some(palette);
            #[cfg(feature = "test-support")]
            super::device::METRICS.with_borrow_mut(|stats| stats.hud_rebuilds += 1);
        }

        let mut filtered = false;
        if let Some(kernel) = kernel {
            let size = extent(bounds.size, kernel.mode)?;
            let replace = self.filtered.as_ref().is_none_or(|(_, output)| {
                output.target.texture.width() as u32 != size.0
                    || output.target.texture.height() as u32 != size.1
            });
            if replace {
                self.filtered = Some((0, Surface::new(size)?));
            }
            let (mode, output) = self.filtered.as_mut().unwrap();
            if changed || *mode != kernel.mode {
                kernel.render(&self.source.target.texture, output);
                *mode = kernel.mode;
                filtered = true;
                #[cfg(feature = "test-support")]
                super::device::METRICS.with_borrow_mut(|stats| {
                    stats.hud_filter_pixels += u64::from(size.0) * u64::from(size.1)
                });
            }
        } else {
            self.filtered = None;
        }
        self.texture().set_filter(if linear {
            FilterMode::Linear
        } else {
            FilterMode::Nearest
        });
        #[cfg(feature = "test-support")]
        super::device::METRICS.with_borrow_mut(|stats| {
            if changed || filtered {
                stats.hud_cache_misses += 1;
            } else {
                stats.hud_cache_hits += 1;
            }
        });
        let _ = filtered;
        Ok(())
    }

    /// Choose the cached texture used for composition.
    ///
    /// Returns the filtered output when available, otherwise the authored source.
    fn texture(&self) -> &Texture2D {
        &self
            .filtered
            .as_ref()
            .map_or(&self.source, |(_, output)| output)
            .target
            .texture
    }

    /// Place and scale this group in the displayed HUD.
    ///
    /// - `view` Projection providing placement and UI scale.
    fn draw(&self, view: View) {
        let (x, y) = view.hud().place(self.anchor.role(), self.bounds.origin);
        draw_texture_ex(
            self.texture(),
            x as f32,
            y as f32,
            WHITE,
            DrawTextureParams {
                dest_size: Some(
                    vec2(self.bounds.size.0 as f32, self.bounds.size.1 as f32) * view.ui as f32,
                ),
                ..Default::default()
            },
        );
        #[cfg(feature = "test-support")]
        super::device::METRICS.with_borrow_mut(|stats| stats.hud_composition_draws += 1);
    }
}

/// Group sources and results stay independent of the current HUD placement.
#[derive(Default)]
pub(super) struct Hud {
    /// Active filtering and sampling choices, if grouped rendering is enabled.
    style: Option<Style>,
    /// Prepared groups in submission order.
    groups: Vec<Group>,
    /// Previous groups available for reuse during a rebuild.
    previous: Vec<Group>,
    /// Most recently compiled HUD neighborhood effect.
    kernel: Option<Kernel>,
    /// Material that blends premultiplied HUD colors over the world.
    over: Option<Material>,
    /// Whether changed preferences require rebuilding on the next prepare.
    dirty: bool,
    /// Whether an optional resource failure forced the indexed fallback.
    failed: bool,
}

impl Hud {
    /// Update the filtered HUD style and invalidate groups when choices change.
    ///
    /// - `settings` Active renderer settings, if the filtered HUD path is applicable.
    pub fn configure(&mut self, settings: Option<Settings>) {
        let style = settings.and_then(|settings| {
            let mode = if (1..=4).contains(&settings.pixel_filter) {
                settings.pixel_filter
            } else {
                0
            };
            (settings.linear || mode != 0).then_some(Style {
                linear: settings.linear,
                mode,
            })
        });
        if style == self.style {
            return;
        }
        self.dirty = true;
        self.failed = false;
        self.style = style;
        if style.is_none() {
            self.groups.clear();
            self.previous.clear();
        }
        if SETTINGS.get().warning == Some(WARNING) {
            let mut settings = SETTINGS.get();
            settings.warning = None;
            SETTINGS.set(settings);
        }
    }

    /// Discard optional resources before retrying a required world allocation.
    pub fn bypass(&mut self) {
        self.groups.clear();
        self.previous.clear();
        self.failed = true;
        let mut settings = SETTINGS.get();
        settings.warning = Some(WARNING);
        SETTINGS.set(settings);
    }

    /// Prepare grouped HUD surfaces when the publication or style changes.
    ///
    /// - `tiles` Tiles in composition order, including independently drawn overlays.
    /// - `palette` Palette revision and fade step for the publication.
    /// - `atlas` Tile atlas and active palette.
    /// - `resolve` Material that resolves indexed colors.
    /// - `changed` Whether a new publication needs to be considered.
    pub fn prepare(
        &mut self,
        tiles: &[Tile],
        palette: (u64, u8),
        atlas: &Atlas,
        resolve: &Material,
        changed: bool,
    ) {
        let Some(style) = self.style.filter(|_| !self.failed) else {
            return;
        };
        if !changed && !self.dirty {
            #[cfg(feature = "test-support")]
            super::device::METRICS
                .with_borrow_mut(|stats| stats.hud_cache_hits += self.groups.len());
            return;
        }
        self.dirty = false;
        if self.rebuild(tiles, palette, atlas, resolve, style).is_err() {
            self.bypass();
        }
    }

    /// Rebuild the ordered groups, reusing entries with the same anchor and run.
    ///
    /// - `tiles` HUD tiles in composition order.
    /// - `palette` Palette revision and fade step used to resolve the source.
    /// - `atlas` Indexed atlas that supplies source tiles.
    /// - `resolve` Palette-resolve material for the source draw.
    /// - `style` Sampling and effect settings for the rebuilt groups.
    ///
    /// Returns success or an error initializing a material or surface.
    fn rebuild(
        &mut self,
        mut tiles: &[Tile],
        palette: (u64, u8),
        atlas: &Atlas,
        resolve: &Material,
        style: Style,
    ) -> Result<(), &'static str> {
        if self.over.is_none() {
            let blend = BlendState::new(
                Equation::Add,
                BlendFactor::One,
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            );
            self.over = Some(shader_with_pipeline(
                COPY_COLOR,
                &[],
                Vec::new(),
                PipelineParams {
                    color_blend: Some(blend),
                    alpha_blend: Some(blend),
                    ..Default::default()
                },
            )?);
        }
        if style.mode != 0
            && self
                .kernel
                .as_ref()
                .is_none_or(|kernel| kernel.mode != style.mode)
        {
            self.kernel = Some(Kernel::new(style.mode)?);
        }
        let kernel = self.kernel.as_ref().filter(|_| style.mode != 0);
        atlas.bind_palette(resolve);
        std::mem::swap(&mut self.groups, &mut self.previous);
        let mut runs = [0; 4];
        while let Some((role, ..)) = tiles.first() {
            let anchor = Anchor::of(*role);
            let len = tiles
                .iter()
                .take_while(|(role, ..)| Anchor::of(*role) == anchor)
                .count();
            let (group, remaining) = tiles.split_at(len);
            tiles = remaining;
            let Some(anchor) = anchor else { continue };
            let run = runs[anchor as usize];
            runs[anchor as usize] += 1;
            let bounds = Bounds::of(group);
            let index = self
                .previous
                .iter()
                .position(|old| old.anchor == anchor && old.run == run);
            let mut cache = match index {
                Some(index) => self.previous.swap_remove(index),
                None => Group::new(anchor, run, bounds)?,
            };
            cache.update(group, palette, bounds, atlas, resolve, kernel, style.linear)?;
            self.groups.push(cache);
        }
        self.previous.clear();
        Ok(())
    }

    /// Draw the filtered groups in the original order, independently of the pointer.
    ///
    /// - `view` Projection used to place and scale each group.
    ///
    /// Returns whether grouped rendering owns the HUD draw.
    pub fn draw(&self, view: View) -> bool {
        if self.style.is_none() || self.failed {
            return false;
        }
        if let Some(over) = &self.over {
            gl_use_material(over);
            for group in &self.groups {
                group.draw(view);
            }
            gl_use_default_material();
        }
        true
    }

    /// Discard the current grouped surfaces so the next prepare recreates them.
    #[cfg(feature = "test-support")]
    pub fn invalidate(&mut self) {
        self.groups.clear();
        self.dirty = true;
    }

    /// Check for retained HUD group surfaces.
    ///
    /// Returns whether any prepared groups are present.
    pub fn has_surfaces(&self) -> bool {
        !self.groups.is_empty()
    }
}
