//! Graphics-context state lives in the host, outside the simulation and saves.
#[cfg(not(test))]
mod battle;
#[cfg(not(test))]
mod device;
#[cfg(not(test))]
pub(super) mod display;
#[cfg(not(test))]
pub(super) mod filter;
#[cfg(not(test))]
mod hud;
#[cfg(not(test))]
mod land;
#[cfg(not(test))]
pub(super) mod screen;
#[cfg(not(test))]
mod video;
pub(super) mod zoom;

#[cfg(not(test))]
use zoom::inward_zoom_center;
use zoom::{complete_observation, projection, WheelInput, ZoomDelta};

#[cfg(not(test))]
use openburseg::assets::GameAssets;

use openburseg::{
    assets::Result,
    presentation::live::{scene::Scene, BattlefieldPaint},
};

/// Disable failing device paths for this session until the user explicitly retries.
///
/// - `reason` Failure reported by the current context.
#[cfg(not(test))]
pub(super) fn recover(reason: &'static str) {
    openburseg::presentation::retained::select(false);
    filter::SETTINGS.set(filter::Settings {
        extended: false,
        warning: Some(reason),
        ..filter::SETTINGS.get()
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
    /// Projection of the last complete battlefield drawn to the window.
    pub(super) view: Option<openburseg::presentation::live::view::View>,
    /// Display settings requested for the next complete scene.
    #[cfg(not(test))]
    pub(super) preferences: Option<openburseg::presentation::live::view::ViewPreferences>,
    /// The pinned publication seen by the user.
    pub(super) presented: Option<Scene>,
    /// Last displayed palette step of that publication.
    #[cfg(not(test))]
    presented_steps: u8,
    /// Last Classic window fit, including the letterbox seen by the player.
    #[cfg(not(test))]
    pub(super) classic_fit: Option<super::FrameView>,
    /// Last visible hotspot while panel input is suspended.
    #[cfg(not(test))]
    cursor: Option<macroquad::prelude::Vec2>,
    /// Fractional wheel motion accumulated before the next zoom step.
    #[cfg(not(test))]
    wheel: WheelInput,
    /// Hold the last complete view while the anchored camera is being published.
    #[cfg(not(test))]
    awaiting_zoom_anchor: bool,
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
    /// Drawable mask shared by gameplay and every fixed-aspect picture.
    #[cfg(not(test))]
    drawable: display::SharedDisplay,
}

impl Renderer {
    /// Create the fixed-aspect screen cache with the session's drawable mask.
    ///
    /// Returns a screen cache that allocates its render targets on demand.
    #[cfg(not(test))]
    pub(super) fn screen_texture(&self) -> super::ScreenTexture {
        super::ScreenTexture::with_display(self.drawable.clone())
    }

    /// Returns a renderer with an explicit build override for qualification.
    pub(super) fn new() -> Self {
        let mut renderer = Self::default();
        if cfg!(test) || option_env!("OPENBURSEG_RENDERER") == Some("software") {
            renderer.backend = Backend::Software;
        }
        #[cfg(not(test))]
        {
            renderer.display.extended = renderer.backend == Backend::Macroquad
                && option_env!("OPENBURSEG_VIEW") != Some("classic");
            filter::SETTINGS.set(filter::Settings::from(renderer.display));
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
        self.presented = None;
        self.view = None;
        #[cfg(not(test))]
        {
            self.gpu = None;
            self.drawable.replace(Default::default());
            self.classic_fit = None;
            self.cursor = None;
            self.preferences = None;
            self.wheel = WheelInput::default();
            self.awaiting_zoom_anchor = false;
            self.presented_steps = 0;
            self.filter = Default::default();
        }
    }

    /// Recompute coverage without consuming wheel input during modal transitions.
    ///
    /// - `region` Playable world bounds.
    /// - `delta` Zoom input, zero during transitions.
    #[cfg(not(test))]
    pub(super) fn refit(&mut self, region: openburseg::mission::Region, delta: ZoomDelta) {
        use macroquad::prelude::*;
        if screen_width() <= 0. || screen_height() <= 0. {
            return;
        }
        self.preferences = projection(
            &mut self.display,
            &mut self.wheel,
            delta,
            (screen_width().into(), screen_height().into()),
            screen_dpi_scale().into(),
            region,
            self.view,
        );
    }

    /// Sample wheel and keyboard zoom and map the pointer for edge scrolling.
    ///
    /// - `frame` Window sample before gameplay.
    /// - `region` Current playable map.
    /// - `camera` Current logical camera used to resolve the requested view.
    /// Returns a camera center when an inward step can anchor to the mouse.
    #[cfg(not(test))]
    pub(super) fn layout(
        &mut self,
        frame: &mut super::FrameView,
        region: openburseg::mission::Region,
        camera: openburseg::presentation::live::Camera,
    ) -> Option<(i32, i32)> {
        use macroquad::prelude::*;
        let zoom_in = is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd);
        let zoom_out = is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract);
        let trigger = super::gamepad::zoom();
        let keyboard_step = i8::from(zoom_in) - i8::from(zoom_out);
        let delta = if keyboard_step != 0 {
            self.wheel.remainder = 0.;
            f32::from(keyboard_step)
        } else {
            mouse_wheel().1
        };
        let previous = self.preferences;
        let zoom = self.display.zoom;
        let input = if trigger != 0. {
            ZoomDelta::Trigger(trigger)
        } else {
            ZoomDelta::Wheel(delta)
        };
        self.refit(region, input);
        let mut center = None;
        if let Some(view) = self.view {
            if trigger == 0. && delta > 0. && self.display.zoom > zoom {
                center = self
                    .preferences
                    .zip(frame.window_mouse)
                    .and_then(|(requested, p)| {
                        inward_zoom_center(
                            view,
                            requested,
                            camera,
                            region,
                            (p.x.into(), p.y.into()),
                        )
                    });
            }
            frame.mouse = frame.window_mouse.and_then(|p| {
                view.world((p.x.into(), p.y.into()))?;
                Some((
                    ((p.x as f64 - view.offset.0) / view.size.0 * 320.).floor() as i32,
                    ((p.y as f64 - view.offset.1) / view.size.1 * 224.).floor() as i32,
                ))
            });
            frame.mouse_inside = frame.mouse.is_some();
        }
        if self.preferences != previous {
            self.awaiting_zoom_anchor = center.is_some();
        }
        center
    }

    /// Pick against the last displayed Classic picture.
    /// - `frame` Current window sample.
    /// Returns the input projection for battlefield and radar hits.
    #[cfg(not(test))]
    pub(super) fn displayed_pointer(&self, frame: super::FrameView) -> super::FrameView {
        match (self.view, self.classic_fit) {
            (None, Some(fit)) => frame.with_displayed_fit(fit),
            _ => frame,
        }
    }

    /// Prepare enough terrain for a continuous gamepad zoom out.
    /// Returns the viewport coverage needed by the next publication.
    #[cfg(not(test))]
    pub(super) fn battlefield_coverage(
        &self,
    ) -> Option<openburseg::presentation::live::view::ViewPreferences> {
        if super::gamepad::zoom() < 0. {
            self.preferences.map(zoom::outward_coverage)
        } else {
            self.preferences
        }
    }

    /// Draw the selected publication using the device.
    /// - `assets` Resources of the captured generation.
    /// - `scene` The pinned battlefield observation.
    /// - `view` The matching Extended projection, absent in Classic.
    /// - `steps` Published palette blackening passes.
    ///
    /// Returns a resolved device texture or a reason to recover the same scene in software.
    #[cfg(not(test))]
    fn native(
        &mut self,
        assets: &GameAssets,
        scene: &Scene,
        view: Option<openburseg::presentation::live::view::View>,
        steps: u8,
    ) -> std::result::Result<macroquad::texture::Texture2D, &'static str> {
        if self.gpu.is_none() {
            self.gpu = Some(battle::Battle::with_display(assets, self.drawable.clone())?);
        }
        let gpu = self.gpu.as_mut().unwrap();
        gpu.configure_display(view, filter::SETTINGS.get())?;
        let changed = if steps == 0 {
            gpu.render(assets, scene)?
        } else {
            gpu.render_faded(assets, scene, steps)?
        } != 0;
        let source = &gpu.color.target.texture;
        Ok(if let Some(view) = view {
            self.filter.apply_world_for(source, changed, view)
        } else {
            self.filter.apply(source, changed)
        })
    }

    /// Compose only the projected map, leaving room for the replay transport.
    /// - `a` Loaded battlefield assets.
    /// - `frames` Current replay publication.
    /// - `view` Camera and viewport used for playback.
    /// Returns success or a rendering error.
    #[cfg(not(test))]
    pub(super) fn present_replay(
        &mut self,
        a: &GameAssets,
        frames: &openburseg::presentation::live::MissionFrames,
        view: openburseg::presentation::live::view::View,
    ) -> Result<()> {
        use macroquad::prelude::*;
        let scene = frames.scene(self.generation)?;
        clear_background(BLACK);
        if self.backend == Backend::Macroquad {
            match self.native(a, &scene, Some(view), 0) {
                Ok(color) => {
                    self.gpu.as_ref().unwrap().draw_world(&color, view);
                    return Ok(());
                }
                Err(reason) => {
                    recover(reason);
                    self.synchronize();
                }
            }
        }
        let raster = scene.world_reference_crop(a, view.capture())?.raster;
        let texture = Texture2D::from_rgba8(raster.width, raster.height, &raster.rgba);
        texture.set_filter(FilterMode::Nearest);
        draw_texture_ex(
            &texture,
            view.offset.0 as f32,
            view.offset.1 as f32,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(view.size.0 as f32, view.size.1 as f32)),
                ..Default::default()
            },
        );
        Ok(())
    }

    /// Present the campaign scene built from a filtered seat, with the same GPU and software paths.
    /// - `a` Loaded game assets.
    /// - `frame` Current display and input sample.
    /// - `frames` Retained mission frames.
    /// - `hide` Whether to suppress display.
    /// - `texture` Destination texture.
    /// Returns success or a rendering error.
    #[cfg(not(test))]
    pub(super) fn present_seat(
        &mut self,
        a: &GameAssets,
        frames: &openburseg::presentation::live::MissionFrames,
        frame: super::FrameView,
        texture: &super::ScreenTexture,
        hide: bool,
    ) -> Result<()> {
        let mut scene = frames.scene(self.generation)?;
        let view = self
            .preferences
            .and_then(|p| p.project(scene.sprites().camera, scene.sprites().region));
        if hide && view.is_none() {
            scene = scene.without_cursor();
        }
        if self.backend == Backend::Macroquad {
            match self.native(a, &scene, view, 0) {
                Ok(color) => {
                    if let Some(project) = view {
                        let cursor = if hide {
                            None
                        } else {
                            frame.scene_cursor(scene.sprites(), project)
                        };
                        self.present_extended(&color, cursor);
                    } else {
                        super::draw_live(&color, frame.left, frame.top, frame.scale);
                    }
                    self.classic_fit = view.is_none().then_some(frame);
                    self.view = view;
                    self.presented = Some(scene);
                    self.awaiting_zoom_anchor = false;
                    return Ok(());
                }
                Err(reason) => {
                    recover(reason);
                    self.synchronize();
                }
            }
        }
        self.view = None;
        frame.present(texture, &scene.picture(a)?);
        self.classic_fit = Some(frame);
        self.presented = Some(scene);
        Ok(())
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
        self.cursor = cursor;
        if let Some(gpu) = &mut self.gpu {
            use macroquad::prelude::{screen_dpi_scale, screen_height, screen_width, vec2};
            gpu.compose(
                color,
                cursor,
                vec2(screen_width(), screen_height()),
                screen_dpi_scale(),
            );
        }
    }
}

/// Which observation may replace the displayed battlefield.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BattlefieldSource {
    /// Current publication with a live window pointer.
    Playing,
    /// Latest publication during an animation or an observed fade callback.
    Published,
    /// Hold the observation the player saw before the transition.
    Retained,
}

impl super::Host {
    /// Present one battlefield observation in the active backend.
    ///
    /// - `frame` Window fit and free pointer.
    /// - `source` Whether an observation is available to replace the visible scene.
    /// - `steps` Blackening already published by the transition clock.
    /// - `texture_current` Whether the shared texture still contains the last software picture.
    ///
    /// Returns whether a game cursor is visible, or a projection error.
    pub(super) fn present_battlefield(
        &mut self,
        frame: super::FrameView,
        source: BattlefieldSource,
        steps: u8,
        texture_current: bool,
    ) -> Result<bool> {
        // Classic draws its cursor into the picture. Apply the current gesture
        // even on render-only frames that reuse the same simulation snapshot.
        let playing = source == BattlefieldSource::Playing;
        let selecting = playing && self.mouse_rectangle(frame).is_some();
        let hud_pointer = |scene: &Scene| {
            self.mouse.active
                && (self.camera_mouse.over_portrait
                    || frame.classic_radar_target(scene.sprites()).is_some())
        };
        let classic_cursor = |scene: Scene| {
            let pad_box = playing && self.mouse.pad_rectangle(scene.sprites()).is_some();
            let hud = playing && !scene.sprites().placement_mode && hud_pointer(&scene);
            if selecting || pad_box || hud {
                scene.without_cursor()
            } else {
                scene
            }
        };
        let pending = if source == BattlefieldSource::Retained {
            self.renderer.presented.clone()
        } else {
            None
        };
        let scene = match pending {
            Some(scene) => scene,
            None => self.sprite_frames.scene(self.renderer.generation)?,
        };
        #[cfg(not(test))]
        let (scene, steps) = if self.renderer.backend == Backend::Macroquad {
            let previous = self
                .renderer
                .presented
                .as_ref()
                .map(|last| (last, self.renderer.view));
            let latest = (source == BattlefieldSource::Published).then(|| scene.clone());
            let awaiting_anchor = source == BattlefieldSource::Playing
                && !self.halted
                && self.renderer.awaiting_zoom_anchor;
            let Some((shown, view)) = complete_observation(
                scene,
                self.renderer.preferences,
                previous,
                self.renderer.wheel.direction,
                awaiting_anchor,
            ) else {
                macroquad::prelude::clear_background(macroquad::prelude::BLACK);
                return Ok(false);
            };
            let steps = if latest.is_some_and(|latest| !shown.same(&latest)) {
                self.renderer.presented_steps
            } else {
                steps
            };
            let scene = if view.is_none() {
                classic_cursor(shown)
            } else {
                shown
            };
            match self.renderer.native(&self.assets, &scene, view, steps) {
                Ok(color) => {
                    if scene.coverage_view() == self.renderer.preferences {
                        self.renderer.awaiting_zoom_anchor = false;
                    }
                    self.renderer.view = view;
                    self.renderer.presented = Some(scene.clone());
                    self.renderer.presented_steps = steps;
                    let sprites = scene.sprites();
                    let cursor_visible = if let Some(project) = view {
                        let cursor = if source == BattlefieldSource::Playing
                            || sprites.relative_cursor.is_some()
                            || sprites.placement_mode
                        {
                            self.extended_cursor(frame, project)
                        } else {
                            self.renderer.cursor
                        };
                        self.renderer.present_extended(&color, cursor);
                        cursor.is_some()
                    } else {
                        super::draw_live(&color, frame.left, frame.top, frame.scale);
                        self.renderer.classic_fit = Some(frame);
                        !hud_pointer(&scene)
                    };
                    self.last_palette = self.assets.battlefield.atlas.palette;
                    if source == BattlefieldSource::Playing {
                        self.gameplay_texture = super::gameplay::GameplayTexture::Battlefield;
                    }
                    return Ok(steps < 7
                        && cursor_visible
                        && super::pointer::snapshot_cursor_visible(&self.assets, sprites));
                }
                Err(reason) => {
                    eprintln!("OpenBurseg: switching to Software Classic ({reason})");
                    recover(reason);
                    self.renderer.synchronize();
                    (scene, steps)
                }
            }
        } else {
            (scene, steps)
        };
        let scene = classic_cursor(scene);
        let raster =
            self.renderer
                .software
                .paint_faded(&self.assets, &scene, texture_current, steps)?;
        if let Some(raster) = raster {
            frame.present(&self.texture, &raster);
            if steps == 0 {
                self.last_live = raster;
            }
        } else {
            super::draw_screen(&self.texture, frame.left, frame.top, frame.scale);
        }
        #[cfg(not(test))]
        {
            self.renderer.view = None;
            self.renderer.classic_fit = Some(frame);
            self.renderer.presented_steps = steps;
        }
        self.last_palette = self.assets.battlefield.atlas.palette;
        if source == BattlefieldSource::Playing {
            self.gameplay_texture = super::gameplay::GameplayTexture::Battlefield;
        }
        let cursor = steps < 7
            && !hud_pointer(&scene)
            && super::pointer::snapshot_cursor_visible(&self.assets, scene.sprites());
        self.renderer.presented = Some(scene);
        Ok(cursor)
    }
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
        let mut pending = WheelInput::default();
        for (window, dpi) in [
            ((960., 672.), 1.),
            ((1440., 900.), 2.),
            ((540., 960.), 1.25),
            ((160., 112.), 1.),
            ((720., 720.), 1.),
        ] {
            let classic = View::classic(window, dpi, false).unwrap();
            let mut project = |d: &mut Graphics, delta| {
                projection(
                    d,
                    &mut pending,
                    ZoomDelta::Wheel(delta),
                    window,
                    dpi,
                    region,
                    None,
                )
                .unwrap()
                .project(camera, region)
                .unwrap()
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

#[test]
fn a_resize_holds_the_previous_complete_projection_until_publication() {
    use openburseg::{
        mission::{House, Region},
        presentation::live::{
            navigation::Navigation,
            view::{Mode, ViewPreferences},
            Camera, MissionFrames,
        },
        world::{control::Control, World},
    };
    let assets = openburseg::authored_host_assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new((50, 60));
    let control = Control::default();
    let mut frames = MissionFrames::default();
    let narrow = ViewPreferences {
        window: (512., 352.),
        dpi: 1.,
        mode: Mode::Extended(1.4),
        integer: false,
        ui: 1.,
    };
    let wide = ViewPreferences {
        window: (960., 672.),
        mode: Mode::Extended(1.),
        ..narrow
    };
    let mut classic = MissionFrames::default();
    classic.seed_battlefield(&assets, &world, camera, &control, &nav, 0, 0);
    let classic = classic.scene(1).unwrap();
    let shown = complete_observation(
        classic.clone(),
        Some(wide),
        Some((&classic, None)),
        0,
        false,
    )
    .unwrap();
    assert!(
        shown.0.same(&classic) && shown.1.is_none(),
        "hold Classic during unsupported mode switch"
    );
    frames.request_view(Some(narrow));
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 0, 0);
    let first = frames.scene(1).unwrap();
    let view = narrow.project(camera, world.map.region).unwrap();
    assert!(first.supports(view));
    let held = complete_observation(
        first.clone(),
        Some(wide),
        Some((&first, Some(view))),
        0,
        false,
    )
    .unwrap();
    assert!(held.0.same(&first));
    assert_eq!(held.1, Some(view));

    frames.request_view(Some(wide));
    let mut moved = camera;
    moved.pan(world.map.region, 36, -10);
    frames.prepare_observed_battlefield(&assets, &mut world, moved, &control, &nav, 0, 1);
    assert!(frames.scene(1).unwrap().same(&first));
    frames.observe_battlefield(&assets, &mut world, 0);
    let second = frames.scene(1).unwrap();
    let shown = complete_observation(
        second.clone(),
        Some(wide),
        Some((&first, Some(view))),
        0,
        false,
    )
    .unwrap();
    let next = shown.1.unwrap();
    assert_eq!(next, wide.project(moved, world.map.region).unwrap());
    assert!(shown.0.same(&second) && shown.0.supports(next));
    let p = super::FrameView::from_window(960., 672., 256., 176.);
    let sampled = p.extended_cell(held.1.unwrap());
    assert_eq!(sampled, view.cell((256., 176.)));
    assert!(sampled.is_some() && sampled != p.extended_cell(next));
    assert!(!second.supports(wide.project(moved, Region::Centered).unwrap()));

    let inward = ViewPreferences {
        mode: Mode::Extended(1.5),
        ..wide
    };
    assert!(second.supports(inward.project(moved, world.map.region).unwrap()));
    let held = complete_observation(
        second.clone(),
        Some(inward),
        Some((&second, Some(next))),
        1,
        true,
    )
    .unwrap();
    assert!(held.0.same(&second));
    assert_eq!(held.1, Some(next));

    let mut restored = frames.reload_mission();
    world.map.region = Region::Centered;
    let center = Camera { x: 720, y: 760 };
    restored.seed_mission_entry(&assets, &world, center, &nav, 0, 0);
    let first_restored = restored.scene(2).unwrap();
    assert!(first_restored.supports(wide.project(center, Region::Centered).unwrap()));
    assert!(!first_restored.same(&second));
}
