//! Context-local indexed tile storage and explicit single-sample passes.
use macroquad::prelude::*;
use openburseg::{
    battlefield::{color_rgb, TileRef},
    presentation::live::scene::Tile,
};
use std::{cell::Cell, collections::HashMap, rc::Rc};

/// Counts native work in the standalone graphics audit.
#[cfg(feature = "test-support")]
#[derive(Default)]
pub(super) struct DrawMetrics {
    /// Ground tiles visited by terrain preparation.
    pub ground_cells: usize,
    /// Requests made to the indexed atlas.
    pub lookups: usize,
    /// Indexed tile requests satisfied by the atlas cache.
    pub atlas_hits: usize,
    /// Indexed tile requests requiring new atlas content.
    pub atlas_misses: usize,
    /// Completed battlefield composition calls.
    pub compositions: usize,
    /// Collections of HUD tiles for a publication.
    pub hud_collections: usize,
    /// HUD group sources rebuilt from indexed tiles.
    pub hud_rebuilds: usize,
    /// Output pixels written by HUD neighborhood filters.
    pub hud_filter_pixels: u64,
    /// Filtered HUD group draws submitted for composition.
    pub hud_composition_draws: usize,
    /// HUD group lookups that reused the cached picture.
    pub hud_cache_hits: usize,
    /// HUD group lookups that redrew the source or filtered picture.
    pub hud_cache_misses: usize,
    /// Neighborhood filter draws submitted for the world.
    pub world_filter_draws: usize,
    /// Output pixels written by world neighborhood filters.
    pub world_filter_pixels: u64,
    /// Indexed terrain, sprite and palette-resolve submissions.
    pub indexed: [usize; 3],
    /// Extended HUD and pointer submissions.
    pub overlay: [usize; 2],
    /// Number of target allocations.
    pub targets: usize,
    /// CPU time in render target allocation calls.
    pub target_seconds: f64,
    /// Shader compile attempts that reached the graphics API.
    pub shaders: usize,
    /// CPU time in shader compilation calls.
    pub shader_seconds: f64,
    /// Owned target, page and palette bytes.
    pub bytes: usize,
    /// Peak owned bytes including overlap during reconfiguration.
    pub peak: usize,
}

#[cfg(feature = "test-support")]
thread_local! {
    /// Fail one named device operation before calling the graphics API.
    pub static FAIL:std::cell::Cell<Option<&'static str>>=const{std::cell::Cell::new(None)};
    /// Current counters on the graphics thread.
    pub(super) static METRICS: std::cell::RefCell<DrawMetrics> = Default::default();
}

/// Apply a change to the currently measured backing memory.
/// - `delta` Bytes added or released by one resource owner.
#[cfg(feature = "test-support")]
fn track_bytes(delta: isize) {
    METRICS.with_borrow_mut(|stats| {
        stats.bytes = stats
            .bytes
            .checked_add_signed(delta)
            .expect("balanced backing memory");
        stats.peak = stats.peak.max(stats.bytes);
    });
}

/// Check for a requested one-shot device fault in diagnostic builds.
///
/// - `operation` Current graphics operation.
///
/// Returns an error at the selected boundary without touching a lost object.
pub fn check(operation: &'static str) -> Result<(), &'static str> {
    #[cfg(feature = "test-support")]
    if FAIL.get() == Some(operation) {
        FAIL.set(None);
        return Err(operation);
    }
    let _ = operation;
    Ok(())
}

/// One-pixel gutter on each side of an eight-pixel tile.
const PITCH: usize = 10;
/// Portable power-of-two page extent.
const SIDE: usize = 512;
/// Number of whole tile slots along either axis.
const ROW: usize = SIDE / PITCH;
/// Maximum resident tile pages per pack.
pub(super) const PAGES: usize = 8;
/// Maximum owned RGBA8 texture storage, including replacement overlap.
pub(super) const BUDGET: u64 = 128 * 1024 * 1024;

thread_local! {
    /// Reserved texture bytes in the current renderer thread.
    static RESERVED: Cell<u64> = const { Cell::new(0) };
    /// Maximum drawable texture side reported by the active graphics API.
    static TEXTURE_LIMIT: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Replace the cached texture side limit for an audit trial.
///
/// - `limit` Override in pixels, or none to query the device again.
///
/// Returns the previous cached value.
#[cfg(feature = "test-support")]
pub(super) fn audit_texture_limit(limit: Option<u32>) -> Option<u32> {
    TEXTURE_LIMIT.replace(limit)
}

/// Returns the device side limit capped at the renderer's supported extent.
pub(super) fn texture_limit() -> u32 {
    cached_limit(device_limit)
}

/// Query the current draw thread after context initialization.
/// Returns the GL limit or the established non-GL fallback.
#[allow(unsafe_code, reason = "Reviewed platform boundary")]
fn device_limit() -> i32 {
    use macroquad::miniquad::{gl, Backend};
    let mut maximum = 4096;
    // SAFETY: this synchronous draw-thread query holds the current context.
    // GL_MAX_TEXTURE_SIZE writes exactly one integer to the local variable.
    unsafe {
        if get_internal_gl().quad_context.info().backend == Backend::OpenGl {
            gl::glGetIntegerv(gl::GL_MAX_TEXTURE_SIZE, &mut maximum);
        }
    }
    maximum
}

/// Resolve and cap the texture limit once per render thread.
/// - `query` Capability lookup for the active context.
/// Returns the cached maximum texture side.
fn cached_limit(query: impl FnOnce() -> i32) -> u32 {
    if let Some(limit) = TEXTURE_LIMIT.get() {
        return limit;
    }
    let limit = query().clamp(0, 4096) as u32;
    TEXTURE_LIMIT.set(Some(limit));
    limit
}

#[test]
fn texture_limit_is_cached_even_for_unsupported_extents() {
    for (reported, expected) in [(-1, 0), (0, 0), (512, 512), (4096, 4096), (8192, 4096)] {
        TEXTURE_LIMIT.set(None);
        assert_eq!(cached_limit(|| reported), expected);
        assert_eq!(cached_limit(|| panic!()), expected);
        assert!(Backing::reserve((expected + 1, 1)).is_err());
        assert_eq!(Backing::reserve((expected, 1)).is_ok(), expected != 0);
        assert_eq!(remaining_backing(), BUDGET);
    }
    TEXTURE_LIMIT.set(None);
}

/// Returns bytes that can still be reserved by native textures on this thread.
pub(super) fn remaining_backing() -> u64 {
    BUDGET - RESERVED.get()
}

/// Budget reservation tied to the lifetime of a native texture owner.
struct Backing(u64);

impl Backing {
    /// Reserve texture bytes before allocating or changing a device object.
    /// - `size` Width and height of an RGBA8 texture.
    /// Returns a budget reservation or the reason allocation must be bypassed.
    fn reserve(size: (u32, u32)) -> Result<Self, &'static str> {
        let bytes = footprint(size, 1, texture_limit())?;
        if bytes > remaining_backing() {
            return Err("live texture budget exceeded");
        }
        RESERVED.set(RESERVED.get() + bytes);
        #[cfg(feature = "test-support")]
        track_bytes(bytes as isize);
        Ok(Self(bytes))
    }
}

impl Drop for Backing {
    /// Return the texture owner's reservation to the current renderer budget.
    fn drop(&mut self) {
        RESERVED.set(RESERVED.get() - self.0);
        #[cfg(feature = "test-support")]
        track_bytes(-(self.0 as isize));
    }
}

#[test]
fn texture_budget_counts_replacement_overlap_and_releases_capacity() {
    TEXTURE_LIMIT.set(Some(4096));
    let old = Backing::reserve((4096, 4096)).unwrap();
    let replacement = Backing::reserve((4096, 4096)).unwrap();
    assert_eq!(
        Backing::reserve((1, 1)).err(),
        Some("live texture budget exceeded")
    );
    drop(old);
    let extra = Backing::reserve((4096, 4096)).unwrap();
    drop((replacement, extra));
    assert_eq!(remaining_backing(), BUDGET);
    TEXTURE_LIMIT.set(None);
}

/// Validate dimensions before making any graphics calls.
///
/// - `size` Drawable pixel dimensions.
/// - `count` Number of simultaneous RGBA8 surfaces.
/// - `limit` Maximum supported side.
///
/// Returns the total allocation size or a recovery reason.
pub fn footprint(size: (u32, u32), count: u32, limit: u32) -> Result<u64, &'static str> {
    let (w, h) = size;
    if w == 0 || h == 0 || w.max(h) > limit || count == 0 {
        return Err("unsupported target extent");
    }
    u64::from(w)
        .checked_mul(h.into())
        .and_then(|n| n.checked_mul(4 * count as u64))
        .filter(|&bytes| bytes <= BUDGET)
        .ok_or("target budget exceeded")
}

/// A texture allocation and its matching camera.
pub struct Surface {
    /// Destination of this pass.
    pub target: RenderTarget,
    /// Projection with top row stored at texture coordinate zero.
    camera: Camera2D,
    /// Backing bytes reserved while this target is owned.
    _backing: Backing,
}

impl Surface {
    /// Allocate a checked nearest-sampled RGBA target.
    ///
    /// - `size` Pixel size after layout.
    ///
    /// Returns an initialized destination or the reason it cannot be created.
    pub fn new(size: (u32, u32)) -> Result<Self, &'static str> {
        let backing = Backing::reserve(size)?;
        let (w, h) = size;
        check("allocation failed")?;
        #[cfg(feature = "test-support")]
        let start = get_time();
        let target = render_target(w, h);
        #[cfg(feature = "test-support")]
        METRICS.with_borrow_mut(|stats| {
            stats.targets += 1;
            stats.target_seconds += get_time() - start;
        });
        target.texture.set_filter(FilterMode::Nearest);
        let camera = Camera2D {
            target: vec2(w as f32, h as f32) * 0.5,
            zoom: vec2(2. / w as f32, 2. / h as f32),
            render_target: Some(target.clone()),
            ..Default::default()
        };
        let surface = Self {
            target,
            camera,
            _backing: backing,
        };
        surface.pass(None, || {});
        Ok(surface)
    }
    /// Read the backing texture extent.
    ///
    /// Returns the render target width and height in pixels.
    pub fn size(&self) -> (u32, u32) {
        (
            self.target.texture.width() as u32,
            self.target.texture.height() as u32,
        )
    }

    /// Apply the same projection to indexed world layers.
    ///
    /// - `center` Center relative to the logical camera.
    /// - `extent` Visible world dimensions.
    pub fn project(&mut self, center: Vec2, extent: Vec2) {
        self.camera.target = center;
        self.camera.zoom = vec2(2., 2.) / extent;
    }

    /// Bind, clear, submit and restore the caller's camera.
    ///
    /// - `shader` Optional replacement shader with blending disabled.
    /// - `draw` Commands sampling other textures only.
    pub fn pass(&self, shader: Option<&Material>, draw: impl FnOnce()) {
        self.update(shader, true, draw);
    }

    /// Preserve already painted indexed pixels during a partial terrain update.
    ///
    /// - `shader` Optional material for the pass.
    /// - `clear` Clear the target before drawing when set.
    /// - `draw` Commands to issue with the surface camera active.
    pub(super) fn update(&self, shader: Option<&Material>, clear: bool, draw: impl FnOnce()) {
        push_camera_state();
        set_camera(&self.camera);
        if clear {
            clear_background(BLANK);
        }
        if let Some(shader) = shader {
            gl_use_material(shader);
        }
        draw();
        gl_use_default_material();
        pop_camera_state();
    }
}

/// Vertex attributes carry palette bank and priority as unnormalized bytes.
const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Projection;
uniform mat4 Model;
varying highp vec2 uv;
varying mediump vec4 flags;
void main() {
 gl_Position=Projection*Model*vec4(position,1.0);
 uv=texcoord;
 flags=color0;
}"#;

/// Compile a portable replacement pipeline.
///
/// - `fragment` GLSL source for the pass.
/// - `textures` Additional sampler names.
///
/// Returns a material or an initialization failure.
pub fn shader(fragment: &str, textures: &[&str]) -> Result<Material, &'static str> {
    shader_with_uniforms(fragment, textures, Vec::new())
}

/// Compile a portable replacement pipeline with explicit dimension uniforms.
/// - `fragment` GLSL source for the pass.
/// - `textures` Additional sampler names.
/// - `uniforms` Per-draw values supplied by the effect.
/// Returns a material or an initialization failure.
pub(super) fn shader_with_uniforms(
    fragment: &str,
    textures: &[&str],
    uniforms: Vec<macroquad::miniquad::UniformDesc>,
) -> Result<Material, &'static str> {
    shader_with_pipeline(fragment, textures, uniforms, Default::default())
}

/// Compile a renderer material with explicit pipeline state.
///
/// - `fragment` Fragment shader source paired with the shared vertex shader.
/// - `textures` Additional texture sampler names.
/// - `uniforms` Effect-specific uniforms for the material.
/// - `pipeline_params` Pipeline state including blending and depth settings.
///
/// Returns the compiled material or a recoverable shader initialization error.
pub(super) fn shader_with_pipeline(
    fragment: &str,
    textures: &[&str],
    uniforms: Vec<macroquad::miniquad::UniformDesc>,
    pipeline_params: macroquad::miniquad::PipelineParams,
) -> Result<Material, &'static str> {
    check("shader unavailable")?;
    #[cfg(feature = "test-support")]
    let start = get_time();
    let result = load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment,
        },
        MaterialParams {
            textures: textures.iter().map(|s| s.to_string()).collect(),
            uniforms,
            pipeline_params,
        },
    )
    .map_err(|_| "render shader unavailable");
    #[cfg(feature = "test-support")]
    METRICS.with_borrow_mut(|stats| {
        stats.shaders += 1;
        stats.shader_seconds += get_time() - start;
    });
    result
}

/// Store index, priority and occupancy separately. Mode one paints the opaque
/// backdrop of a covered cell even when both tile layers contain holes.
pub const INDEX: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
varying mediump vec4 flags;
uniform sampler2D Texture;
void main(){
 float ink=floor(texture2D(Texture,uv).r*255.0+0.5);
 if(flags.b>3.5){gl_FragColor=vec4(64.0/255.0,1.,1.,1.);return;}
 if(flags.b>2.5){gl_FragColor=vec4(0.,0.,1.,1.);return;}
 if(flags.b>1.5){gl_FragColor=vec4(flags.r/255.,0.,1.,1.);return;}
 if(flags.b>0.5 && ink<0.5){gl_FragColor=vec4(0.,0.,1.,1.);return;}
 if(ink<0.5) discard;
 gl_FragColor=vec4((flags.r*16.0+ink)/255.0,flags.g,1.,1.);
}"#;

/// Sample resolved color with enough coordinate precision for a 4096-pixel grid.
pub(super) const COPY_COLOR: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
void main(){gl_FragColor=texture2D(Texture,uv);}
"#;

/// Snap Nearest to the intended texel center before the device sampler.
///
/// Returns the world sampling material or an error if shader creation fails.
pub(super) fn world_color() -> Result<Material, &'static str> {
    use macroquad::miniquad::{UniformDesc, UniformType};
    shader_with_uniforms(
        WORLD_COLOR,
        &[],
        vec![
            UniformDesc::new("SourceSize", UniformType::Float2),
            UniformDesc::new("Nearest", UniformType::Float1),
        ],
    )
}

/// Bind world sampling uniforms and activate the color material.
///
/// - `program` World copy material receiving the uniforms.
/// - `source` Texture whose extent defines the texel grid.
/// - `linear` Whether to keep the original sampling coordinates for linear interpolation.
pub(super) fn bind_world_color(program: &Material, source: &Texture2D, linear: bool) {
    program.set_uniform("SourceSize", vec2(source.width(), source.height()));
    program.set_uniform("Nearest", if linear { 0_f32 } else { 1_f32 });
    gl_use_material(program);
}

/// World fragment shader with explicit nearest texel alignment.
const WORLD_COLOR: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 SourceSize;
uniform float Nearest;
void main(){
 vec2 point=uv;
 if(Nearest>0.5) {
   point=(clamp(floor(uv*SourceSize),vec2(0.),SourceSize-1.)+0.5)/SourceSize;
 }
 gl_FragColor=texture2D(Texture,point);
}
"#;

/// Compile terrain addressing only for the battlefield.
///
/// Returns the compiled material or the shader error.
pub(super) fn battlefield_resolve() -> Result<Material, &'static str> {
    use macroquad::miniquad::{UniformDesc, UniformType};
    let source = RESOLVE.replacen(
        "precision highp float;",
        "precision highp float;\n#define TERRAIN_RING",
        1,
    );
    shader_with_uniforms(
        &source,
        &["Sprites", "Palette"],
        vec![UniformDesc::new("TerrainUv", UniformType::Float4)],
    )
}

/// Resolve first-opaque sprite priority before fetching the final palette color.
pub const RESOLVE: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform sampler2D Sprites;
uniform sampler2D Palette;
#ifdef TERRAIN_RING
uniform vec4 TerrainUv;
#endif
void main(){
#ifdef TERRAIN_RING
 vec4 land=texture2D(Texture,fract(uv*TerrainUv.xy+TerrainUv.zw));
#else
 vec4 land=texture2D(Texture,uv);
#endif
 vec4 piece=texture2D(Sprites,uv);
 vec4 winner=(piece.b>0.5 && piece.g>=land.g)?piece:land;
 float index=floor(winner.r*255.0+0.5);
 gl_FragColor=winner.b<0.5?vec4(0.,0.,0.,1.):texture2D(Palette,vec2((index+0.5)/65.0,0.5));
}"#;

/// A stable region in the current pack's indexed pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    /// Flat slot number across pages.
    slot: Rc<usize>,
    /// Palette and sampling flags for this instance.
    pub attributes: TileRef,
}

impl Region {
    /// Synthetic handle for cache tests that do not create a graphics context.
    #[cfg(test)]
    pub(super) fn for_test(attributes: TileRef) -> Self {
        Self {
            slot: Rc::new(0),
            attributes,
        }
    }

    /// Returns the texture page used to batch independent tile draws.
    pub(super) fn page(&self) -> usize {
        *self.slot / (ROW * ROW)
    }

    /// Returns the unpadded texel rectangle for this tile.
    fn rect(&self) -> Rect {
        let slot = *self.slot % (ROW * ROW);
        Rect::new(
            (slot % ROW * PITCH + 1) as f32,
            (slot / ROW * PITCH + 1) as f32,
            8.,
            8.,
        )
    }
}

/// Cumulative transfer counts, independent of window refresh.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transfers {
    /// Upload operations including initial storage.
    pub updates: usize,
    /// Total bytes sent by the renderer.
    pub bytes: usize,
}

/// One pack and context. Exact packed content identifies a tile revision.
/// No slot is overwritten while a retained draw can reference it.
pub struct Atlas {
    /// Resident nearest-sampled pages.
    pages: Vec<(Texture2D, Backing)>,
    /// Runtime-only deduplication of packed source tiles.
    slots: HashMap<[u8; 32], Rc<usize>>,
    /// Slots released by the last retained draw under cache pressure.
    free: Vec<usize>,
    /// Palette lookup texture.
    palette: Texture2D,
    /// Backing bytes reserved by the lookup texture.
    _palette_backing: Backing,
    /// Last observed palette.
    colors: [u16; 64],
    /// Dedicated procedural ink, independent of the four source banks.
    outline: u8,
    /// Actual uploads, including initial allocations.
    pub transfers: Transfers,
}

/// Expand source colors only on palette changes.
///
/// - `colors` Runtime palette banks.
///
/// Returns a packed row of opaque RGBA texels.
///
/// - `outline` Independent procedural ink intensity.
fn palette_bytes(colors: &[u16; 64], outline: u8) -> [u8; 260] {
    let mut bytes = [255; 260];
    for (pixel, &word) in bytes.chunks_exact_mut(4).zip(colors) {
        pixel[..3].copy_from_slice(&color_rgb(word));
    }
    bytes[256..259].fill(outline);
    bytes
}

impl Atlas {
    /// Create a new pack generation with no tile pages.
    ///
    /// - `colors` Initial palette.
    ///
    /// Returns a context-local resource owner or an allocation limit.
    pub fn new(colors: [u16; 64]) -> Result<Self, &'static str> {
        let backing = Backing::reserve((65, 1))?;
        let palette = Texture2D::from_rgba8(65, 1, &palette_bytes(&colors, 255));
        palette.set_filter(FilterMode::Nearest);
        Ok(Self {
            pages: Vec::new(),
            slots: HashMap::new(),
            free: Vec::new(),
            palette,
            _palette_backing: backing,
            colors,
            outline: 255,
            transfers: Transfers {
                updates: 1,
                bytes: 260,
            },
        })
    }
    /// Upload only a changed color row.
    ///
    /// - `colors` Current presentation palette.
    pub fn recolor(&mut self, colors: [u16; 64]) {
        self.recolor_with_outline(colors, 255);
    }

    /// Upload the source banks and the independently faded procedural ink.
    ///
    /// - `colors` Current source palette banks.
    /// - `outline` Procedural white after blackening.
    pub fn recolor_with_outline(&mut self, colors: [u16; 64], outline: u8) {
        if colors != self.colors || outline != self.outline {
            self.palette
                .update_from_bytes(65, 1, &palette_bytes(&colors, outline));
            self.colors = colors;
            self.outline = outline;
            self.transfers.updates += 1;
            self.transfers.bytes += 260;
        }
    }
    /// Resolve packed source content, decoding only on first use.
    ///
    /// - `tile` Borrowed published image.
    ///
    /// Returns a stable tile handle or a capacity error.
    pub fn region(&mut self, tile: Tile<'_>) -> Result<Region, &'static str> {
        #[cfg(feature = "test-support")]
        METRICS.with_borrow_mut(|stats| stats.lookups += 1);
        let attributes = tile.attributes;
        if let Some(slot) = self.slots.get(tile.pixels) {
            #[cfg(feature = "test-support")]
            METRICS.with_borrow_mut(|stats| stats.atlas_hits += 1);
            return Ok(Region {
                slot: slot.clone(),
                attributes,
            });
        }
        #[cfg(feature = "test-support")]
        METRICS.with_borrow_mut(|stats| stats.atlas_misses += 1);
        if self.free.is_empty() && self.slots.len() == PAGES * ROW * ROW {
            self.slots.retain(|_, slot| {
                if Rc::strong_count(slot) > 1 {
                    return true;
                }
                self.free.push(**slot);
                false
            });
        }
        let slot = self.free.pop().unwrap_or(self.slots.len());
        let page = slot / (ROW * ROW);
        if page >= PAGES {
            return Err("atlas budget exceeded");
        }
        if page == self.pages.len() {
            let backing = Backing::reserve((SIDE as u32, SIDE as u32))?;
            let bytes = SIDE * SIDE * 4;
            let texture = Texture2D::from_rgba8(SIDE as u16, SIDE as u16, &vec![0; bytes]);
            texture.set_filter(FilterMode::Nearest);
            self.pages.push((texture, backing));
            self.transfers.bytes += bytes;
            self.transfers.updates += 1;
        }
        let region = Region {
            slot: Rc::new(slot),
            attributes,
        };
        let rect = region.rect();
        // At fractional scales a raster sample can land exactly on a tile
        // boundary. Extend the nearest ink through the gutter on all sides.
        let mut image = Image::gen_image_color(PITCH as u16, PITCH as u16, BLACK);
        for (i, pixel) in image.bytes.chunks_exact_mut(4).enumerate() {
            let x = (i % PITCH).clamp(1, 8) - 1;
            let y = (i / PITCH).clamp(1, 8) - 1;
            let byte = tile.pixels[y * 4 + x / 2];
            pixel[0] = if x % 2 == 0 { byte >> 4 } else { byte & 15 };
        }
        self.pages[page].0.update_part(
            &image,
            rect.x as i32 - 1,
            rect.y as i32 - 1,
            PITCH as i32,
            PITCH as i32,
        );
        self.transfers.bytes += image.bytes.len();
        self.transfers.updates += 1;
        self.slots.insert(*tile.pixels, region.slot.clone());
        Ok(region)
    }

    /// Submit one indexed quad with no reordering.
    ///
    /// - `region` Resident source and attributes.
    /// - `at` Upper left destination in logical space.
    /// - `backdrop` Paint the opaque background of covered terrain.
    pub fn draw(&self, region: &Region, at: (i32, i32), backdrop: bool) {
        self.scaled(region, vec2(at.0 as f32, at.1 as f32), 1., backdrop)
    }
    /// Bind the color row for a separate interface pass.
    ///
    /// - `material` Indexed HUD material.
    pub fn bind_palette(&self, material: &Material) {
        material.set_texture("Palette", self.palette.clone());
    }
    /// Draw one nearest-sampled glyph or tile.
    ///
    /// - `region` Published image.
    /// - `at` Destination corner.
    /// - `scale` Points per tile pixel.
    /// - `backdrop` Whether this is the opaque ground backdrop.
    pub fn scaled(&self, region: &Region, at: Vec2, scale: f32, backdrop: bool) {
        let tile = region.attributes;
        let reflection = u8::from(tile.flip_x()) + 2 * u8::from(tile.flip_y());
        let flags = Color::from_rgba(
            tile.palette(),
            tile.priority() as u8,
            backdrop as u8,
            reflection,
        );
        draw_texture_ex(
            &self.pages[region.page()].0,
            at.x,
            at.y,
            flags,
            DrawTextureParams {
                source: Some(region.rect()),
                dest_size: Some(Vec2::splat(8. * scale)),
                flip_x: tile.flip_x(),
                flip_y: tile.flip_y(),
                ..Default::default()
            },
        );
    }

    /// Resolve two indexed layers into an opaque color target.
    ///
    /// - `material` Priority and palette shader.
    /// - `ground` Terrain index surface.
    /// - `sprites` Sprite index surface.
    /// - `output` Distinct destination.
    pub fn resolve(
        &self,
        material: &Material,
        ground: &Surface,
        sprites: &Surface,
        output: &Surface,
    ) {
        material.set_texture("Sprites", sprites.target.texture.clone());
        material.set_texture("Palette", self.palette.clone());
        output.pass(Some(material), || {
            draw_texture(&ground.target.texture, 0., 0., WHITE)
        });
    }
}

/// Resolve individual HUD glyphs after the world has been presented.
pub const HUD: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
varying mediump vec4 flags;
uniform sampler2D Texture;
uniform sampler2D Palette;
void main(){
 float reflection=floor(flags.a+0.5);
 vec2 direction=vec2(1.0-2.0*mod(reflection,2.0),1.0-2.0*floor(reflection/2.0));
 // At a texel boundary choose the next source sample in drawable order.
 // The offset is one source texel divided by 16384 on a 512-pixel page.
 float ink=floor(texture2D(Texture,uv+direction/8388608.0).r*255.0+0.5);
 if(ink<0.5) discard;
 gl_FragColor=texture2D(Palette,vec2((flags.r*16.0+ink+0.5)/65.0,0.5));
}"#;

/// Fill the shared geometry using the requested draw coordinate system.
///
/// - `outline` Rounded drawable spans.
/// - `scale` Draw coordinates per drawable pixel.
/// - `color` Procedural ink for the active pass.
pub fn draw_outline(
    outline: openburseg::presentation::live::view::RadarOutline,
    scale: f32,
    color: Color,
) {
    for r in outline.spans() {
        draw_rectangle(
            r.x as f32 * scale,
            r.y as f32 * scale,
            r.width as f32 * scale,
            r.height as f32 * scale,
            color,
        );
    }
}

/// Draw into an indexed sprite pass using the procedural palette entry.
///
/// - `outline` Rounded spans in the logical Classic grid.
pub fn indexed_outline(outline: openburseg::presentation::live::view::RadarOutline) {
    draw_outline(outline, 1., Color::from_rgba(0, 0, 4, 255));
}
