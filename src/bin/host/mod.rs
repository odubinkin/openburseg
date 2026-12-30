//! Native and browser host state and the ordered phases of a rendered frame.

use super::graphics::*;
use openburseg::{
    assets::GameAssets,
    campaign::{
        briefing::{BriefingFlow, Outcome as BriefingOutcome},
        finale::{Finale, Origin, Phase as FinalePhase},
        BannerState, BannerTransition, CampaignEnding, ResultPhase, StatisticsProgress, Transition,
    },
    pause::{HouseChooser, Key, Outcome as PauseOutcome, PauseMenu, PauseOpening},
    presentation::{
        live::{
            self,
            navigation::{Button, Navigation},
            Camera, HEIGHT, WIDTH,
        },
        palette::{FadeDirection, MissionEntry, ModalWindow, RasterFade},
        Raster,
    },
    world::{
        control::{product::ProductModal, Control, Input, InputResult},
        scheduler::{MissionSimulation, Progress},
        BuildingId,
    },
};
use std::time::Duration;

use super::{audio_output::HostAudio, frame_clock::FrameClock, startup_host};

mod entry;
mod renderer;
#[cfg(not(test))]
mod surface;
#[cfg(not(test))]
pub(super) use surface::ScreenTexture;
/// The mock host keeps its inspectable software texture.
#[cfg(test)]
pub(super) type ScreenTexture = Texture2D;
mod gamepad;

/// Sample controller edges before drawing menus or a multiplayer seat.
/// Returns the sampled menu button mask.
#[cfg(not(test))]
pub(super) fn menu_pad() -> u8 {
    gamepad::poll();
    gamepad::buttons(true)
}
mod gameplay;
mod mouse;
pub(super) mod saves;
#[cfg(not(test))]
pub(super) mod seat;
pub(super) mod settings;
use gameplay::GameplayTexture;
#[cfg(target_os = "macos")]
mod macos_pointer;
mod panel_transition;
mod pointer;
/// Logical center of the visible battlefield at mission entry.
const FIELD_CENTER: (i32, i32) = (WIDTH as i32 / 2, HEIGHT as i32 / 2);
pub(super) use pointer::MenuPointer;

/// Draw the same software pointer over multiplayer menus as in the campaign.
/// - `arrow` Whether the current screen needs a menu arrow.
#[cfg(all(target_os = "macos", not(test)))]
pub(super) fn multiplayer_pointer(arrow: bool) {
    let (x, y) = macos_pointer::position(screen_height());
    if arrow && x >= 0. && y >= 0. {
        pointer::draw_arrow(vec2(x, y));
    }
}
mod results;
mod screens;

/// State retained across rendered frames. Fields follow the original local drop order.
struct Host {
    /// Accumulator for palette fades and return loading.
    fade_clock: FrameClock,
    /// Whether the first panel observation still needs to show its palette.
    panel_palette_pending: bool,
    /// Active palette transition between the battlefield and structure panel.
    panel_fade: Option<panel_transition::PanelFade>,
    /// Producer whose panel is currently visible.
    shown_panel: Option<BuildingId>,
    /// The visible gameplay surface stored in the host texture.
    gameplay_texture: GameplayTexture,
    /// Accumulator for mission entry observations.
    entry_clock: FrameClock,
    /// Pending mission entry and palette reveal.
    mission_entry: Option<MissionEntry>,
    /// Whether the session is entering a mission from a cold startup.
    cold_entry: bool,
    /// Palette accompanying the last published picture.
    last_palette: [u16; 64],
    /// Most recently published logical picture used by transitions.
    last_live: Raster,
    /// Host texture updated with the rendered logical picture.
    texture: ScreenTexture,
    /// Cached publication and reusable buffers for ordinary battlefield drawing.
    renderer: renderer::Renderer,
    /// Controller edges latched for settings or campaign selection.
    pause_edges: u8,
    /// Movement queued for the next settings or campaign observation.
    menu_pointer: MenuPointer,
    /// Accumulator for settings and campaign selection observations.
    pause_clock: FrameClock,
    /// Active briefing or deployment flow.
    briefing_flow: Option<BriefingFlow>,
    /// Retained horizontal cursor position for the house chooser.
    house_cursor_x: i16,
    /// Active campaign house selection screen.
    house_chooser: Option<HouseChooser>,
    /// Settings hardware-observation sequence before the menu starts.
    settings_opening: Option<PauseOpening>,
    /// Pending settings fade, activation buttons, and remaining asset observations.
    settings_fade: Option<(RasterFade, u8, usize)>,
    /// Active settings or password menu.
    pause_menu: Option<PauseMenu>,
    /// User preferences shared by the campaign and the title options.
    settings: settings::Settings,
    /// Retained modal sprite projection for the current producer.
    modal_projection: Option<live::ModalProjection>,
    /// Most recent pointer position observed by the structure panel.
    ordinary_mouse: Option<Vec2>,
    /// Product slot selected by a pending pointer action.
    ordinary_pointer: Option<usize>,
    /// Queued action bits for the open structure panel.
    ordinary_edges: u8,
    /// Product or Starport panel state for the selected structure.
    ordinary_panel: Option<ProductModal>,
    /// Accumulator for logical production panel observations.
    panel_clock: FrameClock,
    /// Whether the preceding gameplay observation was inside a structure panel.
    panel_was_open: bool,
    /// Queued controller edges for the finale.
    finale_edges: u8,
    /// Accumulator for finale observations.
    finale_clock: FrameClock,
    /// Active campaign finale, when a result or startup transition selected it.
    finale: Option<Finale>,
    /// Controller state sampled when the statistics screen accepted its exit.
    statistics_exit_buttons: u8,
    /// Controller edges reserved for the active result screen.
    result_edges: u8,
    /// Accumulator for mission result observations.
    result_clock: FrameClock,
    /// Active mission result flow, including its report and transition.
    ending: Option<CampaignEnding>,
    /// Whether the scheduler stopped advancing the current mission.
    halted: bool,
    /// Accumulator for ordinary battlefield observations.
    clock: FrameClock,
    /// Number of completed host input passes supplied to the mission scheduler.
    tick: u64,
    /// Selected product slot in the open structure panel.
    selection: usize,
    /// Mouse command latched until a logical input pass can consume it.
    pending_mouse: Option<Input>,
    /// In-progress gesture and session-local group selection.
    mouse: mouse::BattleMouse,
    /// Pointer-driven camera gestures and latched navigation.
    camera_mouse: mouse::CameraMouse,
    /// Controller action bits queued for the next gameplay observation.
    gameplay_edges: u8,
    /// Retained and pending picture state for the battlefield.
    sprite_frames: live::MissionFrames,
    /// Pointer position, controller edges, and relative cursor motion.
    navigation: Navigation,
    /// Last logical position observed inside the game picture.
    last_mouse: Option<(i32, i32)>,
    /// Battlefield viewport in the game's logical pixel coordinates.
    camera: Camera,
    /// Current selection, input mode, and active structure panel.
    control: Control,
    /// Platform audio output receiving logical sound commands.
    audio: HostAudio,
    /// Mission state and its logical actor scheduler.
    simulation: MissionSimulation,
    /// Loaded game art, audio, catalog, rules, and mission data.
    assets: GameAssets,
}

/// Projection of the logical picture and pointer into one host frame.
#[derive(Clone, Copy)]
pub(super) struct FrameView {
    /// The left stored for this frame view.
    left: f32,
    /// The top stored for this frame view.
    top: f32,
    /// The scale stored for this frame view.
    scale: f32,
    /// The last mouse position within the logical screen, if present.
    mouse: Option<(i32, i32)>,
    /// The live pointer over the host window, including letterbox margins.
    window_mouse: Option<Vec2>,
    /// Whether the mouse is currently over the picture.
    pub(super) mouse_inside: bool,
}

impl FrameView {
    /// Sample the game picture's projection and the current mouse position.
    /// Returns the view before restoring any retained mouse position.
    pub(super) fn sample() -> Self {
        gamepad::poll();
        Self::from_sampled_pad()
    }

    /// Multiplayer menus and the seat share one controller sample per frame.
    /// Returns a frame using the current controller sample.
    pub(super) fn from_sampled_pad() -> Self {
        let width = screen_width();
        let height = screen_height();
        #[cfg(all(target_os = "macos", not(test)))]
        let (mx, my) = macos_pointer::position(height);
        #[cfg(not(all(target_os = "macos", not(test))))]
        let (mx, my) = mouse_position();
        let view = Self::from_window(width, height, mx, my);
        MenuPointer::sample(view.window_mouse);
        view
    }

    /// Fit the logical viewport and map a host pointer into it.
    ///
    /// - `width` The host surface width.
    /// - `height` The host surface height.
    /// - `mx` The pointer's horizontal window coordinate.
    /// - `my` The pointer's vertical window coordinate.
    ///
    /// Returns the letterboxed viewport and its pointer coordinates.
    fn from_window(width: f32, height: f32, mx: f32, my: f32) -> Self {
        #[cfg(test)]
        let dpi = 1.;
        #[cfg(not(test))]
        let dpi = screen_dpi_scale().into();
        let fit = live::view::View::classic((width.into(), height.into()), dpi, false);
        let (left, top, scale) = fit.map_or((0., 0., 0.), |v| {
            (v.offset.0 as f32, v.offset.1 as f32, v.scale as f32)
        });
        let window_mouse =
            ((0.0..width).contains(&mx) && (0.0..height).contains(&my)).then_some(vec2(mx, my));
        let mouse = window_mouse.and_then(|position| {
            let (x, y) = fit?.world((position.x.into(), position.y.into()))?;
            live::screen_cursor(x.floor() as i32, y.floor() as i32)
        });
        Self {
            left,
            top,
            scale,
            mouse,
            window_mouse,
            mouse_inside: mouse.is_some(),
        }
    }

    /// Upload and present a logical raster using this window transform.
    ///
    /// - `texture` The host texture receiving the logical raster.
    /// - `raster` The picture to present.
    pub(super) fn present(self, texture: &ScreenTexture, raster: &Raster) {
        present_live(texture, raster, self.left, self.top, self.scale);
    }
}

/// Control decision returned by a host frame phase.
enum FrameFlow {
    /// Continue through the remaining phases of this host frame.
    Proceed,
    /// Start a new host frame after the current phase has handled presentation.
    Next,
    /// Leave the frame loop through the normal audio and pointer cleanup.
    Stop,
    /// Return immediately after a phase reports a fatal error.
    Abort,
}

/// Prepare the initial picture and follow startup if requested.
///
/// - `assets` Loaded game resources owned for the duration of the session.
/// - `simulation` Initial mission simulation and campaign state.
/// - `audio` Initialized platform audio output.
/// - `direct` Whether to skip boot and enter the selected mission directly.
/// - `settings` Preferences loaded before the graphical window opened.
///
/// Returns the initialized frame state, or no state if startup failed.
async fn start(
    mut assets: GameAssets,
    mut simulation: MissionSimulation,
    mut audio: HostAudio,
    direct: bool,
    mut settings: settings::Settings,
) -> Option<Host> {
    let old_mode = simulation.sound_preferences().mode;
    settings.apply_mission(&mut simulation);
    let mode = simulation.sound_preferences().mode;
    if direct && mode != old_mode {
        audio.accept(openburseg::audio::dispatch::Command::SetMode(mode));
    }
    let control = Control::for_mission(simulation.world());
    let camera = Camera::new(simulation.world());
    let navigation = Navigation::new(FIELD_CENTER);
    let mut sprite_frames = live::MissionFrames::default();
    let gameplay_edges = 0u8;
    let pending_mouse = None;
    let selection = 0usize;
    let tick = 0u64;
    let clock = FrameClock::default();
    let halted = false;
    let ending: Option<CampaignEnding> = None;
    let result_clock = FrameClock::default();
    let result_edges = 0;
    let statistics_exit_buttons = 0;
    let finale: Option<Finale> = None;
    let finale_clock = FrameClock::default();
    let finale_edges = 0u8;
    let panel_was_open = false;
    let panel_clock = FrameClock::default();
    let ordinary_panel: Option<ProductModal> = None;
    let ordinary_edges = 0u8;
    let ordinary_pointer = None;
    let ordinary_mouse = None;
    let modal_projection: Option<live::ModalProjection> = None;
    let pause_menu: Option<PauseMenu> = None;
    let settings_fade: Option<(RasterFade, u8, usize)> = None;
    let settings_opening: Option<PauseOpening> = None;
    let mut house_chooser: Option<HouseChooser> = None;
    let house_cursor_x = HouseChooser::FIRST_X;
    let mut briefing_flow: Option<BriefingFlow> = None;
    let pause_clock = FrameClock::default();
    let pause_edges = 0u8;
    let renderer = renderer::Renderer::new();
    #[cfg(not(test))]
    let renderer = {
        let mut renderer = renderer;
        renderer.configure(settings.graphics(renderer.graphics()));
        renderer.refit(
            simulation.world().map.region,
            renderer::zoom::ZoomDelta::Wheel(0.),
        );
        sprite_frames.request_view(renderer.preferences);
        renderer
    };
    sprite_frames.seed_mission_entry(
        &assets,
        simulation.world(),
        camera,
        &navigation,
        simulation.credit().glyphs(),
        simulation.display_tick(),
    );
    #[cfg(test)]
    let initial = match sprite_frames.raster(&assets) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("OpenBurseg: {e}");
            return None;
        }
    };
    #[cfg(not(test))]
    let texture = renderer.screen_texture();
    #[cfg(test)]
    let texture = Texture2D::from_rgba8(initial.width, initial.height, &initial.rgba);
    #[cfg(test)]
    let last_live = initial;
    #[cfg(not(test))]
    let last_live = Raster {
        width: WIDTH as u16,
        height: HEIGHT as u16,
        rgba: Vec::new(),
        picture: None,
        fade: 0,
    };
    let last_palette = assets.battlefield.atlas.palette;
    let cold_entry = true;
    let mission_entry = direct.then(|| MissionEntry::new(last_palette, true));
    let entry_clock = FrameClock::default();
    let shown_panel = None;
    let panel_fade = None;
    let panel_palette_pending = false;
    let fade_clock = FrameClock::default();
    let mut restore = None;
    if !direct {
        match startup_host::run(
            &mut assets,
            &mut simulation,
            &mut audio,
            &texture,
            &mut settings,
        )
        .await
        {
            Ok(openburseg::startup::Destination::Exit) => {
                exit_game();
                return None;
            }
            Ok(openburseg::startup::Destination::Load(id)) => {
                restore = Some(saves::load(&assets, id)?)
            }
            Ok(destination) => {
                match openburseg::startup::route_destination(&assets, &mut simulation, destination)
                {
                    Ok((chooser, flow)) => {
                        house_chooser = chooser;
                        briefing_flow = flow;
                    }
                    // coverage-exclude-start: Startup returns a chooser or a validated password destination with complete loaded briefing records.
                    Err(e) => {
                        eprintln!("OpenBurseg startup campaign: {e}");
                        return None;
                    } // coverage-exclude-end
                }
            }
            Err(e) => {
                eprintln!("OpenBurseg startup: {e}");
                return None;
            }
        }
    }
    #[cfg(not(test))]
    let renderer = {
        let mut renderer = renderer;
        renderer.configure(settings.graphics(renderer.graphics()));
        renderer
    };
    let mut host = Host {
        assets,
        simulation,
        audio,
        control,
        camera,
        navigation,
        last_mouse: None,
        sprite_frames,
        gameplay_edges,
        pending_mouse,
        mouse: Default::default(),
        camera_mouse: Default::default(),
        selection,
        tick,
        clock,
        halted,
        ending,
        result_clock,
        result_edges,
        statistics_exit_buttons,
        finale,
        finale_clock,
        finale_edges,
        panel_was_open,
        panel_clock,
        ordinary_panel,
        ordinary_edges,
        ordinary_pointer,
        ordinary_mouse,
        modal_projection,
        pause_menu,
        settings,
        settings_fade,
        settings_opening,
        house_chooser,
        house_cursor_x,
        briefing_flow,
        pause_clock,
        pause_edges,
        menu_pointer: MenuPointer::default(),
        texture,
        renderer,
        gameplay_texture: GameplayTexture::Unavailable,
        last_live,
        last_palette,
        cold_entry,
        mission_entry,
        entry_clock,
        shown_panel,
        panel_fade,
        panel_palette_pending,
        fade_clock,
    };
    if let Some(snapshot) = restore {
        if !host.restore(snapshot) {
            return None;
        }
    }
    Some(host)
}

/// Start a session and run its graphical frame loop.
///
/// - `assets` Loaded game resources owned for the duration of the session.
/// - `simulation` Initial mission simulation and campaign state.
/// - `audio` Initialized platform audio output.
/// - `direct` Whether to skip boot and enter the selected mission directly.
/// - `settings` Preferences loaded before the graphical window opened.
pub(super) async fn run(
    assets: GameAssets,
    simulation: MissionSimulation,
    audio: HostAudio,
    direct: bool,
    settings: settings::Settings,
) {
    if let Some(mut host) = start(assets, simulation, audio, direct, settings).await {
        host.run().await;
    }
}

impl Host {
    /// Observe host frames and dispatch the ordered entry, results, screens, and gameplay phases.
    async fn run(&mut self) {
        loop {
            match self.step_frame().await {
                FrameFlow::Proceed | FrameFlow::Next => {}
                FrameFlow::Stop => break,
                FrameFlow::Abort => {
                    show_mouse(true);
                    return;
                }
            }
        }
        self.audio.reset();
        show_mouse(true);
    }

    /// Dispatch a single frame in host phase order.
    ///
    /// Returns the decision to continue, advance to the next frame, or leave the loop.
    async fn step_frame(&mut self) -> FrameFlow {
        self.settings.refresh_window_mode();
        // Audio runs through modal screens and result screens even when
        // the mission simulation is suspended.
        let frame_time = get_frame_time();
        let restarting = self.simulation.restart_requested()
            || self
                .finale
                .as_ref()
                .is_some_and(|scene| scene.phase == FinalePhase::ResetRequested);
        if !restarting {
            self.audio
                .advance(Duration::from_secs_f32(frame_time.max(0.0)));
        }
        #[cfg(not(test))]
        self.renderer.synchronize();
        let mut view = FrameView::sample();
        self.last_mouse = view.mouse.or(self.last_mouse);
        view.mouse = self.last_mouse;
        let mut flow = self.step_entry(frame_time, view, restarting).await;
        if matches!(flow, FrameFlow::Proceed) {
            flow = self.step_results(frame_time, view).await;
        }
        if matches!(flow, FrameFlow::Proceed) {
            let held = modal_buttons(false, view.mouse_inside);
            flow = self.step_screens(frame_time, view, held).await;
            if matches!(flow, FrameFlow::Proceed) {
                return self.step_gameplay(frame_time, view, held).await;
            }
        }
        self.gameplay_texture = GameplayTexture::Unavailable;
        flow
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

/// Upload the logical pixel buffer and draw it inside the letterboxed host view.
///
/// - `texture` The texture used by this operation.
/// - `raster` The destination or source pixel buffer.
/// - `left` The left used by this operation.
/// - `top` The top used by this operation.
/// - `scale` Output coordinate or value multiplier.
pub(super) fn present_live(
    texture: &ScreenTexture,
    raster: &Raster,
    left: f32,
    top: f32,
    scale: f32,
) {
    update_screen(texture, raster);
    draw_screen(texture, left, top, scale);
}

/// Publish a fixed-aspect picture through the selected backend.
///
/// - `texture` Current session's destination.
/// - `raster` Software pixels or immutable source description.
fn update_screen(texture: &ScreenTexture, raster: &Raster) {
    #[cfg(test)]
    texture.update_from_bytes(raster.width.into(), raster.height.into(), &raster.rgba);
    #[cfg(not(test))]
    texture.update(raster);
}

/// Draw the current retained screen.
///
/// - `texture` Session cache.
/// - `left` Horizontal fit.
/// - `top` Vertical fit.
/// - `scale` Logical scale.
fn draw_screen(texture: &ScreenTexture, left: f32, top: f32, scale: f32) {
    #[cfg(test)]
    draw_live(texture, left, top, scale);
    #[cfg(not(test))]
    texture.draw(left, top, scale);
}

/// Draw the picture already uploaded to the texture.
///
/// - `texture` The current logical picture.
/// - `left` The left edge of the picture.
/// - `top` The top edge of the picture.
/// - `scale` The scale from logical pixels to host coordinates.
fn draw_live(texture: &Texture2D, left: f32, top: f32, scale: f32) {
    clear_background(BLACK);
    if scale == 0.0 {
        return;
    }
    draw_texture_ex(
        texture,
        left,
        top,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(WIDTH as f32 * scale, HEIGHT as f32 * scale)),
            ..Default::default()
        },
    );
}

// Both ordinary input and a returned panel finish the same input tail
// before entering FIELD. A modal return must not sample another input or
// observe another gameplay callback to get here.
/// Finish input and HUD updates before advancing or resuming the field actor pass.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `simulation` The simulation to update.
/// - `control` The player's selection and input state.
/// - `frames` The frames to process.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `navigation` The current cursor and navigation state.
/// - `tick` The logical tick at which to perform the operation.
/// - `resumed` Whether resumed applies to this operation.
///
/// Returns true if the mission ended, requested restart, or could not finish the pass.
fn finish_input_pass(
    assets: &GameAssets,
    simulation: &mut MissionSimulation,
    control: &mut Control,
    frames: &mut live::MissionFrames,
    camera: Camera,
    navigation: &mut Navigation,
    tick: &mut u64,
    resumed: bool,
) -> bool {
    if !resumed {
        control.refresh_production_gate(assets, simulation.world());
    }
    frames.finish_input_hud(assets, simulation.world(), control);
    simulation.observe_selected_hud(control);
    let mode = frames.navigation_mode(assets, simulation.world(), control, camera, navigation);
    navigation.finish_input(camera, mode);
    simulation.observe_battlefield_cursor_y(navigation.point().1);
    simulation.observe_battlefield_grid_pan(navigation.battlefield_grid_pan());
    *tick += 1;
    let progress = if resumed {
        simulation.resume_panel_pass(assets)
    } else {
        simulation.advance(assets, *tick, camera.viewport())
    };
    let halted = match progress {
        Progress::Blocked { report, at } => {
            eprintln!(
                "OpenBurseg simulation stopped at source boundary: tick {}, {:?}: {:?}",
                report.tick, at.actor, at.reason
            );
            true
        }
        Progress::Completed(report) => {
            debug_assert_eq!(report.tick, *tick);
            if let Some(result) = report
                .outcome
                .filter(|result| *result != openburseg::world::economy::MissionOutcome::Running)
            {
                eprintln!("OpenBurseg mission outcome: {result:?}");
                true
            } else {
                false
            }
        }
        Progress::Ended(result) => {
            eprintln!("OpenBurseg mission outcome: {result:?}");
            true
        }
        Progress::RestartRequested => return true,
        Progress::Waiting => {
            if resumed {
                // coverage-exclude-start: Only a successful restore calls this tail in resumed mode, and that restore guarantees the saved pass consumed by resume_panel_pass.
                eprintln!("OpenBurseg: missing saved panel input pass");
            } // coverage-exclude-end
            resumed
        }
    };
    if let Some(y) = simulation
        .battlefield_cursor_y()
        .filter(|&y| y != navigation.point().1)
    {
        navigation.apply_battlefield_cursor_y(y);
    }
    if let Some(pan) = simulation.world().battlefield_grid_pan() {
        navigation.restore_battlefield_grid_pan(pan);
    }
    frames.apply_field_selection_loss(assets, simulation.world(), control);
    halted
}

// Keyboard and mouse are mapped to the original controller actions.
/// Map keyboard and mouse controls to the original modal controller buttons.
///
/// - `pressed` The newly pressed buttons or the flag selecting input edges.
/// - `mouse_inside` Whether mouse buttons can act on the game picture.
///
/// Returns the packed controller bits.
pub(super) fn modal_buttons(pressed: bool, mouse_inside: bool) -> u8 {
    menu_buttons(pressed, mouse_inside, None)
}

/// Sample menu buttons, giving the password editor exclusive use of P.
/// - `pressed` Whether to sample edges instead of held buttons.
/// - `mouse_inside` Whether the pointer is over the game picture.
/// - `screen` Active settings screen, if any.
/// Returns the button mask for the menu controller.
pub(super) fn menu_buttons(
    pressed: bool,
    mouse_inside: bool,
    screen: Option<openburseg::pause::Screen>,
) -> u8 {
    let password = screen == Some(openburseg::pause::Screen::Password);
    // The original menus accept all three face buttons. Only settings has
    // a Back action (Start), so never let gamepad B confirm a choice.
    let pad = gamepad::buttons(pressed);
    let back = screen.is_some() && pad & 16 != 0;
    let key = |k| {
        if pressed {
            is_key_pressed(k)
        } else {
            is_key_down(k)
        }
    };
    let mouse = |b| {
        mouse_inside
            && if pressed {
                is_mouse_button_pressed(b)
            } else {
                is_mouse_button_down(b)
            }
    };
    (pad & !16)
        | u8::from(key(KeyCode::Up))
        | u8::from(key(KeyCode::Down)) << 1
        | u8::from(key(KeyCode::Left)) << 2
        | u8::from(key(KeyCode::Right)) << 3
        | u8::from(mouse(MouseButton::Right)) << 4
        | if password && key(KeyCode::Enter) {
            openburseg::pause::PASSWORD_ENTER
        } else {
            0
        }
        | u8::from(
            (!password && key(KeyCode::Enter)) || key(KeyCode::Space) || mouse(MouseButton::Left),
        ) << 6
        | u8::from(back || key(KeyCode::Escape) || (!password && key(KeyCode::P))) << 7
}

/// Route the current window's text events to the active password menu.
///
/// - `assets` Loaded resources for the editing sound.
/// - `simulation` Paused mission receiving the editing sound.
/// - `menu` The settings menu that owns the password editor.
pub(super) fn password_text(
    assets: &GameAssets,
    simulation: &mut MissionSimulation,
    menu: &mut PauseMenu,
) {
    menu.type_password(
        assets,
        simulation,
        std::iter::from_fn(get_char_pressed),
        is_key_pressed(KeyCode::Backspace),
    );
}

/// Returns relative cursor directions, leaving direct camera pan to the arrow keys.
fn cursor_directions() -> u8 {
    gameplay_directions([KeyCode::W, KeyCode::S, KeyCode::A, KeyCode::D])
        | (gamepad::buttons(false) & 15)
}

/// Pack the four direction keys into the controller direction bits.
///
/// - `keys` The keys used by this operation.
///
/// Returns the packed controller bits.
fn gameplay_directions(keys: [KeyCode; 4]) -> u8 {
    keys.into_iter()
        .enumerate()
        .fold(0, |mask, (i, key)| mask | (u8::from(is_key_down(key)) << i))
}

/// Pack gameplay action keys into the controller action bits.
///
/// - `pressed` The newly pressed buttons or the flag selecting input edges.
///
/// Returns the packed controller bits.
fn gameplay_actions(pressed: bool) -> u8 {
    (gamepad::buttons(pressed) & 0x50) | keyboard_actions(pressed)
}

/// Returns keyboard actions when Modern gestures handle the gamepad separately.
/// - `pressed` Select new presses instead of held keys.
fn keyboard_actions(pressed: bool) -> u8 {
    let key = |k| {
        if pressed {
            is_key_pressed(k)
        } else {
            is_key_down(k)
        }
    };
    (u8::from(key(KeyCode::Enter) || key(KeyCode::Space)) << 6)
        | (u8::from(key(KeyCode::Backspace)) << 4)
}

/// Return control to the embedding page when the player ends a browser session.
/// Desktop hosts leave their normal frame loop and close the window.
fn exit_game() {
    #[cfg(target_arch = "wasm32")]
    {
        #[link(wasm_import_module = "env")]
        #[allow(unsafe_code, reason = "Browser env ABI")]
        // SAFETY: the bundled plugin exchanges only scalar values and takes no pointers.
        unsafe extern "C" {
            /// Hide the game canvas and offer a page restart.
            safe fn obs_exit();
        }
        obs_exit()
    }
}
