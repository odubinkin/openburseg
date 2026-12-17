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
    /// Coverage and relative scales retained across viewport changes.
    #[cfg(not(test))]
    display: openburseg::pause::Graphics,
    /// Projection shared by picking and the next device presentation.
    #[cfg(not(test))]
    pub(super) view: Option<openburseg::presentation::live::view::View>,
    /// Last visible hotspot while panel input is suspended.
    #[cfg(not(test))]
    cursor: Option<macroquad::prelude::Vec2>,
    /// Fractional wheel motion accumulated before the next zoom step.
    #[cfg(not(test))]
    wheel: f32,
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
        }
        if cfg!(test) || option_env!("OPENBURSEG_RENDERER") == Some("software") {
            renderer.backend = Backend::Software;
        }
        #[cfg(not(test))]
        {
            renderer.display.extended = renderer.backend == Backend::Macroquad
                && option_env!("OPENBURSEG_VIEW") != Some("classic");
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
            self.display.extended = false;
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

    /// Recompute coverage without consuming wheel input during modal transitions.
    ///
    /// - `camera` Logical camera of the displayed mission.
    /// - `region` Playable world bounds.
    /// - `delta` Zoom input, zero during transitions.
    #[cfg(not(test))]
    pub(super) fn refit(
        &mut self,
        camera: openburseg::presentation::live::Camera,
        region: openburseg::mission::Region,
        delta: f32,
    ) {
        use macroquad::prelude::*;
        self.view = projection(
            &mut self.display,
            &mut self.wheel,
            delta,
            (screen_width().into(), screen_height().into()),
            screen_dpi_scale().into(),
            camera,
            region,
        );
    }

    /// Sample wheel and keyboard zoom and map the pointer for edge scrolling.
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
        let zoom_in = is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd);
        let zoom_out = is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract);
        let keyboard_step = i8::from(zoom_in) - i8::from(zoom_out);
        let delta = if keyboard_step != 0 {
            self.wheel = 0.;
            f32::from(keyboard_step)
        } else {
            mouse_wheel().1
        };
        self.refit(camera, region, delta);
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
            gpu.configure_display(self.view, filter::SETTINGS.get())?;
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
        let source = &self.gpu.as_ref()?.color.target.texture;
        let changed = result.ok()? != 0;
        Some(if self.view.is_some() {
            self.filter.apply_world(source, changed)
        } else {
            self.filter.apply(source, changed)
        })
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

/// Apply relative preferences without changing the logical camera.
///
/// - `display` Session settings, including the last map-fit endpoint.
/// - `pending` Fractional wheel movement.
/// - `delta` Vertical scroll for this observation.
/// - `window` Window dimensions in points.
/// - `dpi` Ratio of drawable pixels to points.
/// - `camera` Published logical camera.
/// - `region` Playable map bounds.
///
/// Returns an Extended projection or no override for Classic.
fn projection(
    display: &mut openburseg::pause::Graphics,
    pending: &mut f32,
    delta: f32,
    window: (f64, f64),
    dpi: f64,
    camera: openburseg::presentation::live::Camera,
    region: openburseg::mission::Region,
) -> Option<openburseg::presentation::live::view::View> {
    use openburseg::presentation::live::view::{Mode, View};
    let classic = View::classic(window, dpi, false)?;
    let fit = View::map_fit(window, region).min(classic.scale);
    let at_fit = display.zoom == display.minimum_zoom;
    display.minimum_zoom = ((100. * fit / classic.scale).floor() as u8).min(99);
    display.zoom = if at_fit {
        display.minimum_zoom
    } else {
        display.zoom.max(display.minimum_zoom)
    };
    if !display.native || !display.extended {
        return None;
    }
    // A coarse event advances at most four percent of the Classic scale.
    if delta.is_finite() && delta != 0. {
        if delta.signum() != pending.signum() {
            *pending = 0.;
        }
        *pending += delta.clamp(-1., 1.);
        let steps = pending.trunc();
        *pending -= steps;
        display.zoom = display
            .zoom
            .saturating_add_signed(steps as i8 * 4)
            .clamp(display.minimum_zoom, 100);
    }
    let reference = classic.scale * dpi;
    let zoom = if display.zoom == display.minimum_zoom {
        fit * dpi
    } else {
        reference * (f64::from(display.zoom) / 100.)
    };
    View::new(
        window,
        dpi,
        camera,
        region,
        Mode::Extended(zoom),
        false,
        reference * (f64::from(display.ui) / 100.),
    )
}

/// Verify default fit, fractional scroll, UI bounds and resize at both zoom limits.
#[test]
fn adaptive_world_and_hud_scales() {
    use openburseg::{
        mission::Region,
        pause::Graphics,
        presentation::live::{view::View, Camera},
    };
    let camera = Camera { x: 720, y: 832 };
    for (region, side) in [(Region::Full, 1984.), (Region::Centered, 1024.)] {
        let mut display = Graphics::default();
        let mut pending = 0.;
        for (window, dpi) in [
            ((960., 672.), 1.),
            ((1440., 900.), 2.),
            ((540., 960.), 1.25),
            ((160., 112.), 1.),
            ((720., 720.), 1.),
        ] {
            let classic = View::classic(window, dpi, false).unwrap();
            let mut project = |d: &mut Graphics, delta| {
                projection(d, &mut pending, delta, window, dpi, camera, region).unwrap()
            };
            let initial = project(&mut display, 120.);
            assert!((initial.scale - classic.scale).abs() < 1e-9);
            assert_eq!(initial.scale, initial.ui);
            assert_eq!(project(&mut display, -0.5), initial);
            let zoomed = project(&mut display, -0.5);
            assert!(zoomed.scale < initial.scale);
            assert_eq!(zoomed.ui, initial.ui);
            for _ in 0..30 {
                project(&mut display, -1.);
            }
            for ui in [50, 100, 150] {
                display.ui = ui;
                let whole = project(&mut display, 0.);
                assert!((whole.ui - classic.scale * f64::from(ui) / 100.).abs() < 1e-9);
                let scale = window.0.max(window.1) / side;
                assert!((whole.scale - scale).abs() < 1e-9);
                assert!((whole.size.0 - window.0).abs() < 1e-8);
                assert!((whole.size.1 - window.1).abs() < 1e-8);
                assert_eq!(project(&mut display, -1.), whole);
                let ((x, y), (w, h)) = whole.radar_rect();
                assert!(x >= 0. && y >= 0. && x + w <= window.0 && y + h <= window.1);
                assert!(whole.radar_world((x + w / 2., y + h / 2.), true).is_some());
            }
            display.ui = 100;
            for _ in 0..30 {
                project(&mut display, 1.);
            }
            assert_eq!(project(&mut display, 0.), initial);
        }
    }
}
