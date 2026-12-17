//! Graphics-context state lives in the host, outside the simulation and saves.
#[cfg(not(test))]
mod battle;
#[cfg(not(test))]
mod device;
#[cfg(not(test))]
pub(super) mod filter;
#[cfg(not(test))]
mod land;
#[cfg(not(test))]
pub(super) mod screen;
#[cfg(not(test))]
mod video;

use openburseg::{
    assets::{GameAssets, Result},
    presentation::{
        live::{BattlefieldPaint, MissionFrames},
        Raster,
    },
};

/// Disable failing device paths for this session until the user explicitly retries.
///
/// - `reason` Failure reported by the current context.
#[cfg(not(test))]
pub(super) fn recover(reason: &'static str) {
    openburseg::presentation::retained::select(false);
    filter::SETTINGS.set(filter::Settings {
        warning: Some(reason),
        ..Default::default()
    });
}

/// Context renderer selection, independent of view geometry.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Backend {
    /// Reference and recovery renderer.
    Software,
    /// Default for interactive desktop and browser sessions.
    #[default]
    Macroquad,
}

/// Host-side presentation adapter for the currently loaded resource set.
#[derive(Default)]
pub(super) struct Renderer {
    /// World zoom in drawable pixels, independent of the simulation camera.
    #[cfg(not(test))]
    zoom: Option<f64>,
    /// Projection shared by picking and the next device presentation.
    #[cfg(not(test))]
    pub(super) view: Option<openburseg::presentation::live::view::View>,
    /// Last visible hotspot while panel input is suspended.
    #[cfg(not(test))]
    cursor: Option<macroquad::prelude::Vec2>,
    /// Preferred HUD pixel scale.
    #[cfg(not(test))]
    ui_scale: f64,
    /// Fractional wheel motion accumulated before the next zoom step.
    #[cfg(not(test))]
    wheel: f32,
    /// Last selected zoom.
    #[cfg(not(test))]
    world_scale: f64,
    /// Postprocess the resolved world before presentation.
    #[cfg(not(test))]
    filter: filter::Chain,
    /// Requested backend for this graphics context.
    backend: Backend,
    /// Scratch masks and retained software publication.
    software: BattlefieldPaint,
    /// Invalidates cached publications after restoring resources.
    generation: u64,
    /// Current context resources, allocated only after an explicit selection.
    #[cfg(not(test))]
    gpu: Option<battle::Battle>,
}

impl Renderer {
    /// Returns a renderer with an explicit build override for qualification.
    pub(super) fn new() -> Self {
        let mut renderer = Self::default();
        #[cfg(not(test))]
        {
            filter::SETTINGS.set(Default::default());
            renderer.ui_scale = 2.;
            renderer.world_scale = 3.;
        }
        if cfg!(test) || option_env!("OPENBURSEG_RENDERER") == Some("software") {
            renderer.backend = Backend::Software;
        }
        #[cfg(not(test))]
        if renderer.backend == Backend::Macroquad
            && option_env!("OPENBURSEG_VIEW") == Some("extended")
        {
            renderer.zoom = Some(3.);
        }
        openburseg::presentation::retained::select(renderer.backend == Backend::Macroquad);
        renderer
    }

    /// Synchronize a deferred screen fallback before processing the next input.
    #[cfg(not(test))]
    pub(super) fn synchronize(&mut self) {
        if self.backend == Backend::Macroquad && !openburseg::presentation::retained::enabled() {
            self.backend = Backend::Software;
            self.view = None;
            self.zoom = None;
            self.invalidate();
        }
    }

    /// Drop retained state without changing the requested backend.
    pub(super) fn invalidate(&mut self) {
        openburseg::presentation::retained::select(self.backend == Backend::Macroquad);
        self.generation = self.generation.wrapping_add(1);
        self.software = BattlefieldPaint::default();
        #[cfg(not(test))]
        {
            self.gpu = None;
            self.cursor = None;
            self.filter = Default::default();
        }
    }

    /// Sample zoom once and map the pointer to a proportional edge-scroll region.
    ///
    /// - `frame` Window sample before gameplay.
    /// - `camera` Displayed logical camera.
    /// - `region` Current playable map.
    #[cfg(not(test))]
    pub(super) fn layout(
        &mut self,
        frame: &mut super::FrameView,
        camera: openburseg::presentation::live::Camera,
        region: openburseg::mission::Region,
    ) {
        use macroquad::prelude::*;
        use openburseg::presentation::live::view::{Mode, View};
        let Some(zoom) = self.zoom.as_mut() else {
            return;
        };
        *zoom = wheel_zoom(*zoom, &mut self.wheel, mouse_wheel().1);
        self.world_scale = *zoom;
        self.view = View::new(
            (screen_width().into(), screen_height().into()),
            screen_dpi_scale().into(),
            camera,
            region,
            Mode::Extended(*zoom),
            filter::SETTINGS.get().integer,
            self.ui_scale,
        );
        if let Some(view) = self.view {
            frame.mouse = frame.window_mouse.and_then(|p| {
                view.world((p.x.into(), p.y.into()))?;
                Some((
                    ((p.x as f64 - view.offset.0) / view.size.0 * 320.).floor() as i32,
                    ((p.y as f64 - view.offset.1) / view.size.1 * 224.).floor() as i32,
                ))
            });
            frame.mouse_inside = frame.mouse.is_some();
        }
    }

    /// Draw only the current publication and recover once at this same boundary.
    ///
    /// - `assets` Original generation.
    /// - `frames` Current history, or reuse the visible picture on the first fade frame.
    /// - `steps` Published palette blackening passes.
    ///
    /// Returns the processed device texture when native rendering succeeds.
    #[cfg(not(test))]
    pub(super) fn native(
        &mut self,
        assets: &GameAssets,
        frames: Option<&MissionFrames>,
        steps: u8,
    ) -> Option<macroquad::texture::Texture2D> {
        if self.backend != Backend::Macroquad {
            return None;
        }
        let result = (|| {
            let scene = match frames {
                Some(current) => current
                    .scene(self.generation)
                    .map_err(|_| "no complete publication")?,
                None => self
                    .gpu
                    .as_ref()
                    .and_then(|gpu| gpu.last.clone())
                    .ok_or("no outgoing scene")?,
            };
            if self.gpu.is_none() {
                self.gpu = Some(battle::Battle::new(assets)?);
            }
            let gpu = self.gpu.as_mut().unwrap();
            gpu.configure(self.view)?;
            if steps == 0 {
                gpu.render(assets, &scene)
            } else {
                gpu.render_faded(assets, &scene, steps)
            }
        })();
        if let Err(reason) = result {
            eprintln!("OpenBurseg: switching to Software Classic ({reason})");
            recover(reason);
            self.synchronize();
            return None;
        }
        Some(
            self.filter
                .apply(&self.gpu.as_ref()?.color.target.texture, result.ok()? != 0),
        )
    }

    /// Present the world and HUD with one projection during play and fades.
    ///
    /// - `color` Resolved world after optional filtering.
    /// - `cursor` Hotspot in window points.
    #[cfg(not(test))]
    pub(super) fn present_extended(
        &mut self,
        color: &macroquad::texture::Texture2D,
        cursor: Option<macroquad::prelude::Vec2>,
    ) {
        use macroquad::prelude::*;
        let view = self.view.expect("Extended projection");
        clear_background(BLACK);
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
        self.cursor = cursor;
        if let Some(gpu) = &self.gpu {
            gpu.overlay(cursor);
        }
    }

    /// Keep the battlefield at its current scale until the actual menu replaces it.
    ///
    /// - `assets` Active generation.
    /// - `frames` Newly observed scene, absent while holding the last picture.
    /// - `steps` Number of published palette passes.
    ///
    /// Returns true if the Extended picture was presented.
    #[cfg(not(test))]
    pub(super) fn transition(
        &mut self,
        assets: &GameAssets,
        frames: Option<&MissionFrames>,
        steps: u8,
    ) -> bool {
        if self.view.is_none()
            || (frames.is_none() && self.gpu.as_ref().and_then(|g| g.last.as_ref()).is_none())
        {
            return false;
        }
        let Some(color) = self.native(assets, frames, steps) else {
            return false;
        };
        self.present_extended(&color, self.cursor);
        true
    }

    /// Pin the outgoing tile list for the panel transition.
    ///
    /// - `assets` Resources of the outgoing picture.
    ///
    /// Returns the retained transition source if a device picture was visible.
    #[cfg(not(test))]
    pub(super) fn outgoing(&mut self, assets: &GameAssets) -> Result<Option<Raster>> {
        let Some(scene) = self.gpu.as_ref().and_then(|gpu| gpu.last.as_ref()) else {
            return Ok(None);
        };
        scene.picture(assets).map(Some)
    }

    /// Render the published pair for software play or a transition.
    ///
    /// - `assets` Current resources.
    /// - `frames` Mission publication history.
    /// - `current` Whether a modal or another screen replaced the picture.
    ///
    /// Returns a replacement raster if needed, or a projection error.
    pub(super) fn update(
        &mut self,
        assets: &GameAssets,
        frames: &MissionFrames,
        current: bool,
    ) -> Result<Option<Raster>> {
        let scene = frames.scene(self.generation)?;
        self.software.paint(assets, &scene, current)
    }
}

/// Limit coarse wheels to one eighth per sample and accumulate trackpad fractions.
///
/// - `zoom` Current drawable pixels per world pixel.
/// - `pending` Unconsumed motion from the current scroll direction.
/// - `delta` Vertical wheel motion for this frame.
///
/// Returns the bounded world scale.
fn wheel_zoom(zoom: f64, pending: &mut f32, delta: f32) -> f64 {
    if !delta.is_finite() || delta == 0. {
        return zoom;
    }
    if delta.signum() != pending.signum() {
        *pending = 0.;
    }
    *pending += delta.clamp(-1., 1.);
    let steps = pending.trunc();
    *pending -= steps;
    (zoom + f64::from(steps) / 8.).clamp(1., 8.)
}

/// Verify small scrolls, reversal, discrete wheel units and both bounds.
#[test]
fn wheel_zoom_accumulates_fractional_motion() {
    let mut pending = 0.;
    assert_eq!(wheel_zoom(3., &mut pending, 120.), 3.125);
    assert_eq!(wheel_zoom(3., &mut pending, 0.75), 3.);
    assert_eq!(wheel_zoom(3., &mut pending, 0.), 3.);
    assert_eq!(wheel_zoom(3., &mut pending, -0.5), 3.);
    assert_eq!(wheel_zoom(3., &mut pending, -0.5), 2.875);
    assert_eq!(wheel_zoom(1., &mut pending, -1.), 1.);
    assert_eq!(wheel_zoom(8., &mut pending, 1.), 8.);
}
