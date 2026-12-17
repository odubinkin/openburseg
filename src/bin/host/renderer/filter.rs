//! One optional pass over resolved opaque colors. Never sample indices here.
use super::device::{footprint, remaining_backing, shader_with_uniforms, texture_limit, Surface, BUDGET};
use macroquad::miniquad::{UniformDesc, UniformType};
use macroquad::prelude::*;
use std::cell::Cell;

/// Presentation preferences for the active display thread.
#[derive(Default, Copy, Clone)]
pub struct Settings {
    /// Filter only the final presentation texture.
    pub linear: bool,
    /// Index into the supported menu.
    pub mode: usize,
    /// Last failure visible in the display menu.
    pub warning: Option<&'static str>,
}
thread_local! {
    /// Sole host display on this thread, independent of all simulation state.
    pub static SETTINGS:Cell<Settings>=Cell::new(Settings::default());
}
/// Source width, height, effect and whether to cap its output.
type EffectKey = (u32, u32, usize, bool);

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
    program: Option<(usize, Material)>,
    /// Last unsupported extent and effect, with the reason shown in Graphics.
    failure: Option<(EffectKey, &'static str)>,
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

impl Chain {
    /// Present a fresh or retained source without feeding back previous output.
    ///
    /// - `source` Unfiltered resolved texture.
    /// - `changed` Whether the producer published new pixels.
    ///
    /// Returns the picture to draw at the final destination scale.
    pub fn apply(&mut self, source: &Texture2D, changed: bool) -> Texture2D {
        self.apply_to(source, changed, false)
    }

    /// Process an Extended battlefield without reducing the source resolution.
    ///
    /// - `source` Visible world at its pixel resolution.
    /// - `changed` Whether the world picture changed.
    ///
    /// Returns the processed texture for final sampling.
    pub fn apply_world(&mut self, source: &Texture2D, changed: bool) -> Texture2D {
        self.apply_to(source, changed, true)
    }

    /// Process and sample a retained picture using the appropriate target budget.
    ///
    /// - `source` Unfiltered color texture.
    /// - `changed` Whether the producer published new pixels.
    /// - `world` Whether the output can use a capped reconstruction grid.
    ///
    /// Returns the sampled result, or the original source on device failure.
    fn apply_to(&mut self, source: &Texture2D, changed: bool, world: bool) -> Texture2D {
        let mut settings = SETTINGS.get();
        let key = (
            source.width() as u32,
            source.height() as u32,
            settings.mode,
            world,
        );
        let output = if settings.mode == 0 {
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
        let (w, h, mode, world) = key;
        let rebuild = self.pass.as_ref().is_none_or(|p| p.key != key);
        if rebuild {
            self.pass = None;
            let out = if world {
                world_effect_extent((w, h), mode)?
            } else {
                extent((w, h), mode)?
            };
            if self.program.as_ref().is_none_or(|(compiled, _)| *compiled != mode) {
                let code = PROGRAM.replace("EFFECT", &mode.to_string());
                let program = shader_with_uniforms(&code, &[], vec![UniformDesc::new("SourceSize", UniformType::Float2)])?;
                self.program = Some((mode, program));
            }
            self.pass = Some(Pass {
                key,
                output: Surface::new(out)?,
            });
        }
        let pass = self.pass.as_ref().unwrap();
        let result = &pass.output.target.texture;
        if changed || rebuild {
            #[cfg(feature = "test-support")]
            if world {
                super::device::METRICS.with_borrow_mut(|stats| {
                    stats.world_filter_draws += 1;
                    stats.world_filter_pixels += result.width() as u64 * result.height() as u64;
                });
            }
            source.set_filter(FilterMode::Nearest);
            let (_, program) = self.program.as_ref().unwrap();
            program.set_uniform("SourceSize", vec2(w as f32, h as f32));
            pass.output.pass(Some(program), || {
                draw_texture_ex(
                    source,
                    0.,
                    0.,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(result.width(), result.height())),
                        ..Default::default()
                    },
                )
            });
        }
        Ok(result.clone())
    }
}

/// Integer channel arithmetic on opaque bytes with explicit edge replication.
const PROGRAM: &str = r#"#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 SourceSize;
vec3 sampleAt(vec2 p) {
 vec2 q=clamp(p,vec2(0.),SourceSize-1.);
 return floor(texture2D(Texture,(q+0.5)/SourceSize).rgb*255.+0.5);
}
void main(){
 vec2 p=floor(uv*SourceSize);
 vec3 e=sampleAt(p);
 vec3 b=sampleAt(p-vec2(0.,1.)),h=sampleAt(p+vec2(0.,1.));
 vec3 d=sampleAt(p-vec2(1.,0.)),f=sampleAt(p+vec2(1.,0.));
 vec3 v=e;
 if(EFFECT==1 || EFFECT==2){
   float scale=EFFECT==1?2.:3.;
   vec2 q=sign(floor(fract(uv*SourceSize)*scale)-(scale-1.)*0.5);
   if(b!=h && d!=f){
     vec3 x=q.x<0.?d:f, y=q.y<0.?b:h;
     if(q.x!=0. && q.y!=0. && x==y) v=x;
     if(q.x==0. && q.y!=0. && ((y==d && e!=sampleAt(p+vec2(1.,q.y))) || (y==f && e!=sampleAt(p+vec2(-1.,q.y))))) v=y;
     if(q.y==0. && q.x!=0. && ((x==b && e!=sampleAt(p+vec2(q.x,1.))) || (x==h && e!=sampleAt(p+vec2(q.x,-1.))))) v=x;
   }
 }else if(EFFECT==3) v=clamp(5.*e-b-d-f-h,0.,255.);
 else if(EFFECT==4) v=floor((4.*e+b+d+f+h+4.)/8.);
 else{
   if(mod(p.y,2.)==1.) v=floor(0.75*v);
   if(EFFECT==6){
     float stripe=mod(p.x,3.);
     v=floor(v*(0.75+0.25*vec3(equal(vec3(stripe),vec3(0.,1.,2.)))));
   }
 }
 gl_FragColor=vec4(v/255.,1.);
}"#;
