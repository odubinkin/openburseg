//! Optional neighborhood passes over resolved colors. Atlas indices stay at Nearest.
use super::device::{
    footprint, remaining_backing, shader_with_uniforms, texture_limit, Surface, BUDGET,
};
use macroquad::miniquad::{UniformDesc, UniformType};
use macroquad::prelude::*;
use openburseg::presentation::live::view::View;
use std::cell::Cell;

/// Presentation preferences for the active display thread.
#[derive(Default, Copy, Clone)]
pub struct Settings {
    /// Use Extended effects for the session's fixed-aspect pictures.
    pub extended: bool,
    /// Filter only the final presentation texture.
    pub linear: bool,
    /// Index into the supported menu.
    pub mode: usize,
    /// Extended neighborhood filter index.
    pub pixel_filter: usize,
    /// Extended drawable mask index.
    pub display_effect: usize,
    /// Last failure visible in the display menu.
    pub warning: Option<&'static str>,
}
impl From<openburseg::pause::Graphics> for Settings {
    /// Translate pause-menu choices to the renderer's active preferences.
    ///
    /// - `graphics` Graphics state from the pause menu.
    ///
    /// Returns the settings used to configure presentation.
    fn from(graphics: openburseg::pause::Graphics) -> Self {
        Self {
            extended: graphics.native && graphics.extended,
            linear: graphics.linear,
            mode: graphics.effect,
            pixel_filter: graphics.pixel_filter,
            display_effect: graphics.display_effect,
            warning: graphics.warning,
        }
    }
}

thread_local! {
    /// Sole host display on this thread, independent of all simulation state.
    pub static SETTINGS:Cell<Settings>=Cell::new(Settings::default());
}
/// Output grid selection for a retained neighborhood filter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Grid {
    /// Full effect extent for a fixed-aspect picture.
    Fixed,
    /// World effect extent constrained by texture limits and available backing.
    Bounded,
    /// Direct sampling grid at the supplied drawable pixel extent.
    Drawable((u32, u32)),
}

/// Source dimensions, selected filter and consumed output grid.
type EffectKey = ((u32, u32), usize, Grid);

/// One live pass with its resolved source dimensions.
struct Pass {
    /// Source width and height and selected algorithm.
    key: EffectKey,
    /// Destination distinct from the unfiltered picture.
    output: Surface,
}

/// Reusable filter for one producer.
#[derive(Default)]
pub struct Chain {
    /// Effect resources for the most recent supported source.
    pass: Option<Pass>,
    /// Current effect program, independent of the source and target dimensions.
    program: Option<Kernel>,
    /// Last unsupported extent and effect, with the reason shown in Graphics.
    failure: Option<(EffectKey, &'static str)>,
    /// If this drawable grid fails, keep the existing bounded pass for it.
    drawable_failure: Option<(usize, (u32, u32))>,
}

/// Determine the output extent before allocating.
///
/// - `size` Source width and height.
/// - `mode` Requested algorithm.
///
/// Returns the validated size or a reason to bypass the effect.
pub fn extent(size: (u32, u32), mode: usize) -> Result<(u32, u32), &'static str> {
    let factor = match mode {
        1 => 2,
        2 => 3,
        3..=6 => 1,
        _ => return Err("Unknown effect"),
    };
    footprint(size, 3 + factor * factor, 4096)?;
    let out = (size.0 * factor, size.1 * factor);
    footprint(out, 1, 4096)?;
    Ok(out)
}

/// Choose a grid that retains the pixels covered by the visible world.
///
/// - `view` Displayed world rectangle.
///
/// Returns source dimensions covering the same rectangle as the display.
pub fn world_source(view: openburseg::presentation::live::view::View) -> (u32, u32) {
    let pixels = |side: f64| (side / view.scale).ceil().max(1.) as u32;
    (pixels(view.size.0), pixels(view.size.1))
}

/// Limit the effect output while retaining the full source pixel grid.
///
/// - `size` Source width and height.
/// - `mode` Selected effect.
///
/// Returns a bounded output extent or an error for an unsupported mode or source.
fn world_effect_extent(size: (u32, u32), mode: usize) -> Result<(u32, u32), &'static str> {
    if !matches!(mode, 1 | 2) {
        return extent(size, mode);
    }
    let source_bytes = footprint(size, 3, 4096)?;
    let factor: f64 = if mode == 1 { 2. } else { 3. };
    let (width, height) = (f64::from(size.0), f64::from(size.1));
    let bytes = remaining_backing().min(BUDGET - source_bytes);
    let max_scale = (f64::from(texture_limit()) / width.max(height))
        .min((bytes as f64 / (4. * width * height)).sqrt())
        .min(factor);
    let output = (
        (width * max_scale).floor() as u32,
        (height * max_scale).floor() as u32,
    );
    footprint(output, 1, 4096)?;
    Ok(output)
}

/// Check whether nearest sampling can render directly to the drawable grid.
///
/// - `source` Resolved world texture width and height.
/// - `view` Destination projection and drawable alignment.
/// - `mode` Neighborhood filter index.
///
/// Returns the aligned drawable extent when direct sampling is supported.
fn direct_extent(source: (u32, u32), view: View, mode: usize) -> Option<(u32, u32)> {
    let factor = match mode {
        1 => 2,
        2 => 3,
        _ => return None,
    };
    let target = view.extent();
    let aligned = |p: f64| {
        let p = p * view.dpi;
        (p - p.round()).abs() < 1e-6
    };
    let fits = target.0 <= source.0 * factor && target.1 <= source.1 * factor;
    let smaller = target != (source.0 * factor, source.1 * factor);
    (fits
        && smaller
        && aligned(view.offset.0)
        && aligned(view.offset.1)
        && aligned(view.size.0)
        && aligned(view.size.1))
    .then_some(target)
}

impl Chain {
    /// Present a fresh or retained source without feeding back previous output.
    ///
    /// - `source` Unfiltered resolved texture.
    /// - `changed` Whether the producer published new pixels.
    ///
    /// Returns the picture to draw at the final destination scale.
    pub fn apply(&mut self, source: &Texture2D, changed: bool) -> Texture2D {
        self.apply_to(source, changed, SETTINGS.get().mode, Grid::Fixed)
    }

    /// Apply the Extended pixel filter on the authored picture's fixed grid.
    ///
    /// - `source` Resolved fixed-aspect picture at authored resolution.
    /// - `changed` Whether the producer wrote new source pixels.
    ///
    /// Returns the texture to sample for presentation.
    pub fn apply_extended_screen(&mut self, source: &Texture2D, changed: bool) -> Texture2D {
        self.apply_to(source, changed, SETTINGS.get().pixel_filter, Grid::Fixed)
    }

    /// Process an Extended battlefield without reducing the source resolution.
    ///
    /// - `source` Visible world at its pixel resolution.
    /// - `changed` Whether the world picture changed.
    ///
    /// Returns the processed texture for final sampling.
    pub fn apply_world(&mut self, source: &Texture2D, changed: bool) -> Texture2D {
        self.apply_to(source, changed, SETTINGS.get().pixel_filter, Grid::Bounded)
    }

    /// Reconstruct ideal subpixels directly at aligned Nearest drawable centers.
    /// The small result is retained, so a HUD-only change submits no world filter.
    ///
    /// - `source` Resolved world texture at world-pixel resolution.
    /// - `changed` Whether the source texture contains a new picture.
    /// - `view` Displayed projection used to choose the drawable grid.
    ///
    /// Returns the direct drawable, bounded world or unfiltered texture selected for final sampling.
    pub fn apply_world_for(&mut self, source: &Texture2D, changed: bool, view: View) -> Texture2D {
        let settings = SETTINGS.get();
        let mode = settings.pixel_filter;
        let source_size = (source.width() as u32, source.height() as u32);
        if !settings.linear {
            if let Some(out) = direct_extent(source_size, view, mode)
                .filter(|size| self.drawable_failure != Some((mode, *size)))
            {
                let grid = Grid::Drawable(out);
                let image = self.apply_to(source, changed, mode, grid);
                if self.failure.is_none_or(|(key, _)| key.2 != grid) {
                    return image;
                }
                self.drawable_failure = Some((mode, out));
            }
        }
        self.apply_world(source, changed)
    }

    /// Process and sample a retained picture, bypassing unsupported stages.
    ///
    /// - `source` Unfiltered resolved color texture.
    /// - `changed` Whether the source must be rendered again.
    /// - `mode` Effect index, with zero disabling the pass.
    /// - `grid` Policy for choosing the output extent.
    ///
    /// Returns the selected texture with its final sampling mode applied.
    fn apply_to(
        &mut self,
        source: &Texture2D,
        changed: bool,
        mode: usize,
        grid: Grid,
    ) -> Texture2D {
        let mut settings = SETTINGS.get();
        let key = ((source.width() as u32, source.height() as u32), mode, grid);
        let output = if mode == 0 {
            *self = Self::default();
            source.clone()
        } else if self.failure.is_some_and(|(failed, _)| failed == key) {
            source.clone()
        } else {
            let previous_failure = self.failure.take();
            match self.process(source, changed, key) {
                Ok(image) => {
                    if previous_failure.is_some_and(|(_, reason)| settings.warning == Some(reason))
                    {
                        settings.warning = None;
                        SETTINGS.set(settings);
                    }
                    image
                }
                Err(reason) => {
                    self.pass = None;
                    self.failure = Some((key, reason));
                    settings.warning = Some(reason);
                    SETTINGS.set(settings);
                    source.clone()
                }
            }
        };
        output.set_filter(if settings.linear {
            FilterMode::Linear
        } else {
            FilterMode::Nearest
        });
        output
    }

    /// Execute the selected effect before final sampling.
    ///
    /// - `source` Input color.
    /// - `changed` Publication invalidation.
    /// - `key` Source width, height and selected effect.
    ///
    /// Returns the target or a recoverable failure.
    fn process(
        &mut self,
        source: &Texture2D,
        changed: bool,
        key: EffectKey,
    ) -> Result<Texture2D, &'static str> {
        let (source_size, mode, grid) = key;
        let rebuild = self.pass.as_ref().is_none_or(|p| p.key != key);
        if rebuild {
            if self
                .program
                .as_ref()
                .is_none_or(|program| program.mode != mode)
            {
                self.program = Some(Kernel::new(mode)?);
            }
            if let Some(pass) = self
                .pass
                .as_mut()
                .filter(|pass| matches!(grid, Grid::Drawable(_)) && pass.key.2 == grid)
            {
                pass.key = key;
            } else {
                self.pass = None;
                let out = match grid {
                    Grid::Fixed => extent(source_size, mode)?,
                    Grid::Bounded => world_effect_extent(source_size, mode)?,
                    Grid::Drawable(size) => size,
                };
                self.pass = Some(Pass {
                    key,
                    output: Surface::new(out)?,
                });
            }
        }
        let pass = self.pass.as_ref().unwrap();
        let result = &pass.output.target.texture;
        if changed || rebuild {
            #[cfg(feature = "test-support")]
            if grid != Grid::Fixed {
                super::device::METRICS.with_borrow_mut(|stats| {
                    stats.world_filter_draws += 1;
                    stats.world_filter_pixels += result.width() as u64 * result.height() as u64;
                });
            }
            self.program.as_ref().unwrap().render(source, &pass.output);
        }
        Ok(result.clone())
    }
}

/// One neighborhood program reusable across source and destination sizes.
pub(super) struct Kernel {
    /// Effect index specialized into the fragment program.
    pub mode: usize,
    /// Compiled material reused for different texture extents.
    material: Material,
}

impl Kernel {
    /// Compile the program for one neighborhood effect.
    ///
    /// - `mode` Effect index substituted into the fragment shader.
    ///
    /// Returns the reusable kernel or a shader initialization error.
    pub fn new(mode: usize) -> Result<Self, &'static str> {
        let code = PROGRAM.replace("EFFECT", &mode.to_string());
        let material = shader_with_uniforms(
            &code,
            &[],
            vec![UniformDesc::new("SourceSize", UniformType::Float2)],
        )?;
        Ok(Self { mode, material })
    }

    /// Render filtered source colors across the full output surface.
    ///
    /// - `source` Resolved color texture to process.
    /// - `output` Distinct destination surface.
    pub fn render(&self, source: &Texture2D, output: &Surface) {
        let texture = &output.target.texture;
        self.render_region(source, output, vec2(texture.width(), texture.height()));
    }

    /// Write filtered colors into the active region of the output surface.
    ///
    /// - `source` Resolved color texture to process.
    /// - `output` Surface receiving filtered pixels.
    /// - `active` Width and height of the destination quad in surface pixels.
    pub(super) fn render_region(&self, source: &Texture2D, output: &Surface, active: Vec2) {
        source.set_filter(FilterMode::Nearest);
        self.material
            .set_uniform("SourceSize", vec2(source.width(), source.height()));
        output.pass(Some(&self.material), || {
            draw_texture_ex(
                source,
                0.,
                0.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(active),
                    ..Default::default()
                },
            );
        });
    }
}

/// Byte-valued premultiplied colors with explicit edge replication.
/// Neighborhood replacements carry coverage. Convolution keeps center coverage.
const PROGRAM: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 SourceSize;
vec4 sampleAt(vec2 p) {
 vec2 q=clamp(p,vec2(0.),SourceSize-1.);
 vec4 c=floor(texture2D(Texture,(q+0.5)/SourceSize)*255.+0.5);
 return c.a==0.?vec4(0.):c;
}
void main(){
 vec2 p=floor(uv*SourceSize);
 vec4 e=sampleAt(p);
 vec4 b=sampleAt(p-vec2(0.,1.)),h=sampleAt(p+vec2(0.,1.));
 vec4 d=sampleAt(p-vec2(1.,0.)),f=sampleAt(p+vec2(1.,0.));
 vec4 v=e;
 if(EFFECT==1 || EFFECT==2){
   float scale=EFFECT==1?2.:3.;
   vec2 q=sign(floor(fract(uv*SourceSize)*scale)-(scale-1.)*0.5);
   if(b!=h && d!=f){
     vec4 x=q.x<0.?d:f, y=q.y<0.?b:h;
     if(q.x!=0. && q.y!=0. && x==y) v=x;
     if(q.x==0. && q.y!=0. && ((y==d && e!=sampleAt(p+vec2(1.,q.y))) || (y==f && e!=sampleAt(p+vec2(-1.,q.y))))) v=y;
     if(q.y==0. && q.x!=0. && ((x==b && e!=sampleAt(p+vec2(q.x,1.))) || (x==h && e!=sampleAt(p+vec2(q.x,-1.))))) v=x;
   }
 }else if(EFFECT==3 || EFFECT==4){
   vec3 n=(b.a==0.?e.rgb:b.rgb)+(d.a==0.?e.rgb:d.rgb)
         +(f.a==0.?e.rgb:f.rgb)+(h.a==0.?e.rgb:h.rgb);
   if(e.a!=0.) {
     if(EFFECT==3) v.rgb=clamp(5.*e.rgb-n,0.,e.a);
     else v.rgb=min(floor((4.*e.rgb+n+4.)/8.),vec3(e.a));
   }
 }else{
   if(mod(p.y,2.)==1.) v.rgb=floor(0.75*v.rgb);
   if(EFFECT==6){
     float stripe=mod(p.x,3.);
     v.rgb=floor(v.rgb*(0.75+0.25*vec3(equal(vec3(stripe),vec3(0.,1.,2.)))));
   }
 }
 gl_FragColor=v/255.;
}"#;
