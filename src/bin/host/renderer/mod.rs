//! Graphics-context state lives in the host, outside the simulation and saves.
#[cfg(not(test))]
mod battle;
#[cfg(not(test))]
mod device;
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

/// Development renderer selection, independent of view geometry.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Backend {
    /// Reference and recovery renderer.
    #[default]
    Software,
    /// Experimental device renderer.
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
    /// Preferred HUD pixel scale.
    #[cfg(not(test))]
    ui_scale: f64,
    /// Last selected zoom.
    #[cfg(not(test))]
    world_scale: f64,
    /// Snap the projection to drawable pixels.
    #[cfg(not(test))]
    integer: bool,
    /// Settings controller latch.
    #[cfg(not(test))]
    video_held: u8,
    /// Whether display settings own input.
    #[cfg(not(test))]
    video_open: bool,
    /// Focused control.
    #[cfg(not(test))]
    focus: usize,
    /// Last observed settings pointer.
    #[cfg(not(test))]
    video_pointer: Option<macroquad::prelude::Vec2>,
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
    /// Returns a renderer with experimental selection confined to development.
    pub(super) fn new() -> Self {
        let mut renderer = Self::default();
        #[cfg(not(test))]
        {
            renderer.ui_scale = 2.;
            renderer.world_scale = 3.;
        }
        if cfg!(debug_assertions) && option_env!("OPENBURSEG_RENDERER") == Some("macroquad") {
            renderer.backend = Backend::Macroquad;
            #[cfg(not(test))]
            if option_env!("OPENBURSEG_VIEW") == Some("extended") {
                renderer.zoom = Some(3.);
            }
        }
        openburseg::presentation::retained::select(renderer.backend==Backend::Macroquad);
        renderer
    }

    /// Drop retained state without changing the requested backend.
    pub(super) fn invalidate(&mut self) {
        openburseg::presentation::retained::select(self.backend==Backend::Macroquad);
        self.generation = self.generation.wrapping_add(1);
        self.software = BattlefieldPaint::default();
        #[cfg(not(test))]
        {
            self.gpu = None;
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
        let wheel = mouse_wheel().1;
        if wheel != 0. {
            *zoom = (*zoom + f64::from(wheel.signum()) * 0.25).clamp(1., 8.);
        }
        self.world_scale = *zoom;
        self.view = View::new(
            (screen_width().into(), screen_height().into()),
            screen_dpi_scale().into(),
            camera,
            region,
            Mode::Extended(*zoom),
            self.integer,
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
    /// - `frames` Current publication history.
    ///
    /// Returns a borrowed unfiltered device texture when native rendering succeeds.
    #[cfg(not(test))]
    pub(super) fn native(
        &mut self,
        assets: &GameAssets,
        frames: &MissionFrames,
    ) -> Option<&macroquad::texture::Texture2D> {
        if self.backend != Backend::Macroquad {
            return None;
        }
        let result = (|| {
            let scene = frames
                .scene(self.generation)
                .map_err(|_| "no complete publication")?;
            if self.gpu.is_none() {
                self.gpu = Some(battle::Battle::new(assets)?);
            }
            let gpu = self.gpu.as_mut().unwrap();
            gpu.configure(self.view)?;
            gpu.render(assets, &scene)
        })();
        if let Err(reason) = result {
            eprintln!("OpenBurseg: switching to Software Classic ({reason})");
            self.backend = Backend::Software;
            self.view = None;
            self.zoom = None;
            self.invalidate();
            return None;
        }
        Some(&self.gpu.as_ref()?.color.target.texture)
    }

    /// Present the retained UI after the resolved world.
    ///
    /// - `cursor` Screen hotspot for the current controller or pointer.
    #[cfg(not(test))]
    pub(super) fn overlay(&self, cursor: Option<macroquad::prelude::Vec2>) {
        if let Some(gpu) = &self.gpu {
            gpu.overlay(cursor);
        }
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
