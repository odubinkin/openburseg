//! One optional pass over resolved opaque colors. Never sample indices here.
use super::device::{footprint, shader, Surface};
use macroquad::prelude::*;
use std::cell::Cell;

/// Presentation preferences for the active display thread.
#[derive(Default, Copy, Clone)]
pub struct Settings {
    /// Filter only the final presentation texture.
    pub linear: bool,
    /// Integer drawable scale where possible.
    pub integer: bool,
    /// Index into the supported menu.
    pub mode: usize,
    /// Last failure visible in the display menu.
    pub warning: Option<&'static str>,
}
thread_local! {
    /// Sole host display on this thread, independent of all simulation state.
    pub static SETTINGS:Cell<Settings>=Cell::new(Settings::default());
}
/// One live pass with its resolved source dimensions.
struct Pass {
    /// Source width and height and selected algorithm.
    key: (u32, u32, usize),
    /// Program specialized to avoid dynamic indexing in WebGL 1.
    material: Material,
    /// Destination distinct from the unfiltered picture.
    output: Surface,
}

/// Reusable filter for one producer.
#[derive(Default)]
pub struct Chain(Option<Pass>);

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

impl Chain {
    /// Present a fresh or retained source without feeding back previous output.
    ///
    /// - `source` Unfiltered resolved texture.
    /// - `changed` Whether the producer published new pixels.
    ///
    /// Returns the picture to draw at the final destination scale.
    pub fn apply(&mut self, source: &Texture2D, changed: bool) -> Texture2D {
        let mut settings = SETTINGS.get();
        let output = if settings.mode == 0 {
            self.0 = None;
            source.clone()
        } else {
            match self.process(source, changed, settings.mode) {
                Ok(image) => image,
                Err(reason) => {
                    self.0 = None;
                    settings.warning = Some(reason);
                    settings.mode = 0;
                    settings.linear = false;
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
    /// - `mode` Active effect.
    ///
    /// Returns the target or a recoverable failure.
    fn process(
        &mut self,
        source: &Texture2D,
        changed: bool,
        mode: usize,
    ) -> Result<Texture2D, &'static str> {
        let (w, h) = (source.width() as u32, source.height() as u32);
        let key = (w, h, mode);
        let rebuild = self.0.as_ref().is_none_or(|p| p.key != key);
        if rebuild {
            self.0 = None;
            let out = extent((w, h), mode)?;
            let code = PROGRAM
                .replace("SOURCE_SIZE", &format!("vec2({w}.0,{h}.0)"))
                .replace("EFFECT", &format!("{mode}"));
            self.0 = Some(Pass {
                key,
                material: shader(&code, &[])?,
                output: Surface::new(out)?,
            });
        }
        let pass = self.0.as_ref().unwrap();
        let result = &pass.output.target.texture;
        if changed || rebuild {
            source.set_filter(FilterMode::Nearest);
            pass.output.pass(Some(&pass.material), || {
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
const vec2 size=SOURCE_SIZE;
vec3 sampleAt(vec2 p) {
 vec2 q=clamp(p,vec2(0.),size-1.);
 return floor(texture2D(Texture,(q+0.5)/size).rgb*255.+0.5);
}
void main(){
 vec2 p=floor(uv*size);
 vec3 e=sampleAt(p);
 vec3 b=sampleAt(p-vec2(0.,1.)),h=sampleAt(p+vec2(0.,1.));
 vec3 d=sampleAt(p-vec2(1.,0.)),f=sampleAt(p+vec2(1.,0.));
 vec3 v=e;
 if(EFFECT==1 || EFFECT==2){
   float scale=EFFECT==1?2.:3.;
   vec2 q=sign(floor(fract(uv*size)*scale)-(scale-1.)*0.5);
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
