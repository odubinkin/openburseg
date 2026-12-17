//! Apply display effects to a composed picture at the drawable pixel grid.
use super::{
    device::{check, shader_with_uniforms, Surface},
    filter::SETTINGS,
};
use macroquad::{
    miniquad::{UniformDesc, UniformType},
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

/// One drawable mask for the whole graphics session.
pub(crate) type SharedDisplay = Rc<RefCell<Display>>;

const WARNING: &str = "Display effect bypassed";

/// One bounded composite surface, allocated only while a display effect is active.
#[derive(Default)]
pub(crate) struct Display {
    effect: usize,
    surface: Option<((u32, u32), Surface)>,
    program: Option<Material>,
    failed_size: Option<(u32, u32)>,
    failed_program: bool,
}

impl Display {
    pub fn configure(&mut self, effect: usize) {
        if self.effect == effect {
            return;
        }
        self.effect = effect;
        self.failed_size = None;
        self.failed_program = false;
        if effect == 0 {
            self.surface = None;
        }
        if SETTINGS.get().warning == Some(WARNING) {
            let mut settings = SETTINGS.get();
            settings.warning = None;
            SETTINGS.set(settings);
        }
    }

    /// Free the optional composite before retrying a required allocation.
    pub fn release(&mut self) -> bool {
        self.surface.take().is_some()
    }

    pub fn prepare(&mut self, window: Vec2, dpi: f32) {
        if self.effect == 0 || self.failed_program {
            return;
        }
        let pixels = (window * dpi).round();
        let size = (pixels.x as u32, pixels.y as u32);
        if self.failed_size == Some(size) {
            return;
        }
        if self.program.is_none() {
            match shader_with_uniforms(
                MASK,
                &[],
                vec![
                    UniformDesc::new("Drawable", UniformType::Float2),
                    UniformDesc::new("Crt", UniformType::Float1),
                    UniformDesc::new("Phase", UniformType::Float2),
                ],
            ) {
                Ok(program) => self.program = Some(program),
                Err(_) => {
                    self.failed_program = true;
                    self.surface = None;
                    Self::warn();
                    return;
                }
            }
        }
        if self
            .surface
            .as_ref()
            .is_none_or(|(extent, _)| extent != &size)
        {
            match Surface::new(size) {
                Ok(surface) => self.surface = Some((size, surface)),
                Err(_) => {
                    self.failed_size = Some(size);
                    self.surface = None;
                    Self::warn();
                    return;
                }
            }
        }
        if self.failed_size.take().is_some() && SETTINGS.get().warning == Some(WARNING) {
            let mut settings = SETTINGS.get();
            settings.warning = None;
            SETTINGS.set(settings);
        }
        if let Some((_, surface)) = &mut self.surface {
            surface.project(window * 0.5, window);
        }
    }

    /// Source coordinate zero is the top-left drawable pixel. The pass
    /// writes once at device resolution and leaves the caller's camera intact.
    pub fn draw(&self, window: Vec2, layers: impl FnOnce()) -> bool {
        let Some(((width, height), surface)) = &self.surface else {
            return false;
        };
        let program = self.program.as_ref().unwrap();
        surface.pass(None, || {
            clear_background(BLACK);
            layers();
        });
        program.set_uniform("Drawable", vec2(*width as f32, *height as f32));
        program.set_uniform("Crt", if self.effect == 2 { 1.0_f32 } else { 0.0_f32 });
        let phase = if check("display phase").is_err() {
            vec2(0., 1.)
        } else {
            Vec2::ZERO
        };
        program.set_uniform("Phase", phase);
        gl_use_material(program);
        draw_texture_ex(
            &surface.target.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(window),
                ..Default::default()
            },
        );
        gl_use_default_material();
        true
    }

    fn warn() {
        let mut settings = SETTINGS.get();
        settings.warning = Some(WARNING);
        SETTINGS.set(settings);
    }
}

const MASK: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
uniform vec2 Drawable;
uniform vec2 Phase;
uniform float Crt;
varying highp vec2 uv;
void main() {
 vec2 p=floor(uv*Drawable)+Phase;
 vec4 color=texture2D(Texture,uv);
 vec3 rgb=floor(color.rgb*255.+0.5);
 if(mod(p.y,2.)==1.) rgb=floor(0.75*rgb);
 if(Crt>0.5) {
   float stripe=mod(p.x,3.);
   rgb=floor(rgb*(0.75+0.25*vec3(equal(vec3(stripe),vec3(0.,1.,2.)))));
 }
 gl_FragColor=vec4(rgb/255.,color.a);
}
"#;
