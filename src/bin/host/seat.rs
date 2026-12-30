//! Campaign display and input for one filtered multiplayer seat.
use super::*;
use mouse::{BasePan, BattleMouse, CameraMouse, Gesture};
use openburseg::{
    assets::Result,
    network::{orders::Intent, Handle, PlayerWorldView},
    world::{
        control::{product::Action, SeatScene, Selection},
        scripts::GameRandom,
    },
};
/// Optional subjects and intent for the host.
type Order = Option<(Vec<Handle>, Intent)>;

/// Local presentation and controls for one network player.
pub(crate) struct Seat {
    /// Battlefield rendering resources.
    renderer: renderer::Renderer,
    /// Retained screen texture.
    texture: ScreenTexture,
    /// Local reconstruction of visible actors and terrain.
    pub(crate) scene: SeatScene,
    /// Prepared and published mission frames.
    frames: live::MissionFrames,
    /// Camera shake state.
    shake: openburseg::world::camera::CameraEffects,
    /// Last simulation tick applied to camera shake.
    shake_tick: u64,
    /// Current displacement in pixels.
    shake_offset: (i32, i32),
    /// Local battlefield viewport.
    camera: Camera,
    /// Camera motion independent of the playback clock.
    replay_pan: crate::multiplayer_input::ReplayPan,
    /// Controller navigation state.
    nav: Navigation,
    /// Battlefield pointer gestures.
    mouse: BattleMouse,
    /// Pointer-driven camera scrolling.
    pan: CameraMouse,
    /// Display timing for local input.
    clock: FrameClock,
    /// Active production dialog.
    modal: Option<ProductModal>,
    /// Local presentation random stream.
    rng: GameRandom,
    /// Button transitions retained between samples.
    edges: u8,
    /// Last pointer position.
    pointer: Option<Vec2>,
    /// Card under the last pointer movement awaiting a panel tick.
    pending_card: Option<usize>,
}
impl Seat {
    /// Initialize local state for this session.
    /// - `a` Loaded game assets.
    /// - `settings` Local user preferences.
    /// - `tick` Logical simulation tick.
    /// - `v` Filtered player view.
    /// Returns the initialized state.
    pub(crate) fn new(
        settings: &settings::Settings,
        a: &GameAssets,
        v: &PlayerWorldView,
        tick: u64,
    ) -> Result<Self> {
        let scene = SeatScene::new(a, v, tick)?;
        let mut camera = Camera::new(scene.world());
        if let Some(mut pan) = BasePan::new(scene.world(), camera) {
            while !pan.advance(&mut camera) {}
        }
        let nav = Navigation::new(camera.initial_cursor(scene.world()));
        let mut renderer = renderer::Renderer::new();
        renderer.configure(settings.graphics(renderer.graphics()));
        Ok(Self {
            texture: renderer.screen_texture(),
            renderer,
            scene,
            frames: Default::default(),
            shake: Default::default(),
            shake_tick: tick,
            shake_offset: (0, 0),
            camera,
            replay_pan: Default::default(),
            nav,
            mouse: Default::default(),
            pan: Default::default(),
            clock: Default::default(),
            modal: None,
            rng: GameRandom::new([3, 5, 7]),
            edges: 0,
            pointer: None,
            pending_card: None,
        })
    }

    /// Apply local preferences and expose renderer capabilities.
    /// - `next` Optional replacement graphics preferences.
    /// Returns the active renderer settings.
    pub(crate) fn graphics(
        &mut self,
        next: Option<openburseg::pause::Graphics>,
    ) -> openburseg::pause::Graphics {
        if let Some(next) = next {
            self.renderer.configure(next);
        }
        self.renderer.graphics()
    }

    /// Drain pending seat sounds.
    /// Returns the cues pending playback.
    pub(crate) fn sounds(&mut self) -> Vec<openburseg::audio::dispatch::Cue> {
        self.scene.take_sounds()
    }

    /// Schedule a visible impact shake.
    /// - `n` Duration of the shake.
    pub(crate) fn request_shake(&mut self, n: u16) {
        self.shake.request_shake(n);
    }

    /// Check whether the production dialog is open.
    /// Returns whether a panel is open.
    pub(crate) fn panel(&self) -> bool {
        self.scene.control.panel.is_some()
    }

    /// Pan and zoom the recorded seat without enabling any gameplay actions.
    /// - `a` Loaded game assets.
    /// - `v` Recorded world observation.
    /// - `tick` Playback tick.
    /// - `height` Available viewport height in pixels.
    /// - `zoom` Current zoom relative to the classic scale.
    /// - `drag` Pointer displacement in screen coordinates.
    /// Returns success or a scene synchronization or rendering error.
    pub(crate) fn replay(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        tick: u64,
        height: f32,
        zoom: &mut f64,
        drag: Vec2,
    ) -> Result<()> {
        use live::view::{Mode, View, ViewPreferences};
        self.scene.sync(a, v, tick)?;
        self.renderer.synchronize();
        let region = self.scene.world().map.region;
        let window = (f64::from(screen_width().max(1.)), f64::from(height.max(1.)));
        let dpi = f64::from(screen_dpi_scale());
        let Some(classic) = View::classic(window, dpi, false) else {
            return Ok(());
        };
        let top = classic.scale;
        let bottom = View::map_fit(window, region).min(top);
        *zoom = (*zoom + gamepad::zoom() / 100.).clamp(bottom / top, 1.);
        let scale = top * *zoom;
        let prefs = ViewPreferences {
            window,
            dpi,
            mode: Mode::Extended(scale * dpi),
            integer: false,
            ui: dpi,
        };
        let Some(view) = prefs.project(self.camera, region) else {
            return Ok(());
        };
        let pad = gamepad::pan();
        let axis = |k, l, mask| i32::from(is_key_down(k) || is_key_down(l) || pad & mask != 0);
        let dx = axis(KeyCode::Right, KeyCode::D, 8) - axis(KeyCode::Left, KeyCode::A, 4);
        let dy = axis(KeyCode::Down, KeyCode::S, 2) - axis(KeyCode::Up, KeyCode::W, 1);
        let hover = (!is_mouse_button_down(MouseButton::Left)
            && !is_mouse_button_pressed(MouseButton::Left))
        .then(mouse_position);
        let (dx, dy) = self.replay_pan.delta(
            view,
            hover,
            drag,
            (dx, dy),
            f64::from(get_frame_time().min(0.1)),
        );
        let center = |origin: f64, extent: f64, classic: usize| {
            (origin + (extent / view.scale - classic as f64) * 0.5).round() as i32
        };
        self.camera = Camera {
            x: center(view.origin.0, view.size.0, WIDTH) + dx,
            y: center(view.origin.1, view.size.1, HEIGHT) + dy,
        };
        self.camera.pan(region, 0, 0);
        let Some(view) = prefs.project(self.camera, region) else {
            return Ok(());
        };
        self.frames = self.frames.next_seat_frame(tick as u32);
        self.frames.request_view(Some(prefs));
        if !self
            .scene
            .prepare_match_ceremony(a, v, &mut self.frames, self.camera, 0)?
        {
            self.frames.seed_battlefield(
                a,
                self.scene.world(),
                self.camera,
                &self.scene.control,
                &self.nav,
                0,
                tick as u32,
            );
        }
        self.renderer.present_replay(a, &self.frames, view)
    }

    /// Synchronize and present the current seat.
    /// - `settings` Local display and input preferences.
    /// - `a` Loaded game assets.
    /// - `active` Whether local orders are enabled.
    /// - `tick` Logical simulation tick.
    /// - `v` Filtered player view.
    /// Returns the requested order, if any, or a presentation error.
    pub(crate) fn draw(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        tick: u64,
        active: bool,
        settings: &settings::Settings,
    ) -> Result<Order> {
        if let Some(enabled) = settings.radar() {
            if self.scene.world().radar_enabled != enabled {
                self.scene.set_radar_enabled(enabled);
            }
        }
        let placing = self
            .scene
            .control
            .ready_placement(self.scene.world())
            .is_some();
        self.scene.sync(a, v, tick)?;
        if placing && self.scene.ready_placement(v).is_none() {
            // The host has removed the ready product. Leave grid mode once.
            self.nav.finish_placement(self.camera);
        }
        self.renderer.synchronize();
        let mut frame = FrameView::from_sampled_pad();
        let (primary, secondary) = mouse::action_buttons(settings);
        let left = active && is_mouse_button_pressed(primary);
        let right = active && is_mouse_button_pressed(secondary);
        let credits = v.economy.credits.max(0) as u32;
        if !active {
            self.mouse.cancel();
            self.pan = Default::default();
            self.pending_card = None;
            self.edges = 0;
            self.clock.clear();
        } else {
            self.clock.add_frame(get_frame_time());
        }
        if v.status.ending.is_some() {
            self.scene.control.panel = None;
        }
        if let Some(id) = self.scene.control.panel {
            return self.draw_panel(
                a,
                v,
                id,
                frame,
                tick,
                (
                    active,
                    primary,
                    left && frame.mouse_inside,
                    right && frame.mouse_inside,
                ),
            );
        }
        if self.modal.take().is_some() {
            self.nav.reset_buttons(gameplay_actions(false));
            self.edges = 0;
            self.clock.clear();
        }
        let region = self.scene.world().map.region;
        if active {
            if let Some(center) = self.renderer.layout(&mut frame, region, self.camera) {
                self.pan.center = Some(center);
            }
        }
        let extended = self.renderer.view;
        let previous = self.renderer.presented.as_ref().map(|p| p.sprites());
        let clicked_camera = previous.map_or(self.camera, |s| s.camera);
        let picking = self.renderer.displayed_pointer(frame);
        frame.mouse = picking.mouse;
        frame.mouse_inside = picking.mouse_inside;
        let projection = previous.and_then(|s| picking.radar_projection(extended, s));
        let radar = active
            && self.pan.radar(
                projection.filter(|_| previous.is_some_and(|s| s.radar_visible())),
                left && !self.mouse.selecting(),
                is_mouse_button_down(primary),
            );
        let hud = projection
            .zip(previous)
            .and_then(|((view, p), s)| gameplay::hud_hit(s, view, p, extended.is_some()));
        let portrait = hud.filter(|role| {
            matches!(
                role,
                live::projection::UiRole::Primary | live::projection::UiRole::Secondary
            )
        });
        let modern =
            settings.modern_mouse() && self.scene.control.allows_gestures(self.scene.world());
        let (frame, selection) = frame.battlefield_input(
            !active || hud.is_some(),
            radar,
            modern && self.mouse.selecting(),
        );
        let mut order = None;
        if active {
            if left && !radar && !self.mouse.selecting() {
                if let Some((role, focus)) = portrait.zip(previous.and_then(|s| s.hud_selection)) {
                    let input =
                        mouse::portrait_input(self.scene.world(), &self.scene.control, focus, role);
                    order = match input {
                        Some(Input::A(cell)) => {
                            self.scene
                                .primary_input(a, v, cell, settings.attack_own_base(), modern)
                        }
                        Some(Input::B) => self.scene.secondary(a, false),
                        _ => None,
                    };
                }
            }
            let left = left && frame.mouse_inside;
            let right = right && frame.mouse_inside;
            if self
                .mouse
                .observe_position(frame.window_mouse, left || right)
            {
                self.nav.mouse(frame.mouse, left || right);
            }
            let actions = if modern {
                keyboard_actions
            } else {
                gameplay_actions
            };
            if modern {
                let ordering = matches!(self.scene.control.selection, Some(Selection::Unit(_)));
                self.mouse.sample(
                    self.mouse.hit(selection, clicked_camera, extended),
                    left,
                    right && !radar,
                    is_mouse_button_down(primary),
                    ordering,
                );
                self.mouse.sample_pad(
                    &self.renderer,
                    &self.nav,
                    ordering,
                    selection,
                    clicked_camera,
                    get_frame_time(),
                );
            } else {
                self.mouse.cancel();
                if right {
                    order = self.scene.secondary(a, modern);
                } else if left {
                    let target = match extended {
                        Some(view) => frame.extended_cell(view),
                        None => clicked_camera.placement_cell(
                            a,
                            self.scene.world(),
                            &self.scene.control,
                            self.nav.point(),
                        ),
                    };
                    if let Some(cell) = target {
                        order = self.scene.primary_input(
                            a,
                            v,
                            cell,
                            settings.attack_own_base(),
                            modern,
                        );
                    }
                }
            }
            self.edges |= actions(true);
            if is_key_pressed(KeyCode::H) || gamepad::return_to_base() {
                self.pan.base_pan = BasePan::new(self.scene.world(), self.camera);
            }
            self.pan.cycles.extend(gamepad::cycle_forward());
            self.pan.recall |= is_key_pressed(KeyCode::R) || gamepad::recall_selection();
            while order.is_none() && !self.panel() && self.clock.take_tick() {
                if let Some((x, y)) = self.pan.center.take() {
                    self.camera = Camera {
                        x: x - 160,
                        y: y - 112,
                    };
                    self.camera.pan(region, 0, 0);
                    self.pan.base_pan = None;
                }
                let pan = gamepad::pan()
                    | gameplay_directions([
                        KeyCode::Up,
                        KeyCode::Down,
                        KeyCode::Left,
                        KeyCode::Right,
                    ]);
                self.shake.observe_manual_pan(pan != 0);
                let relative = cursor_directions();
                if pan != 0
                    || relative != 0
                    || self
                        .pan
                        .base_pan
                        .as_mut()
                        .is_some_and(|p| p.advance(&mut self.camera))
                {
                    self.pan.base_pan = None;
                }
                let mode = self
                    .nav
                    .mode(a, self.scene.world(), &self.scene.control, self.camera);
                let obs = self.nav.step(
                    &mut self.camera,
                    region,
                    mode,
                    relative,
                    pan,
                    actions(false) | std::mem::take(&mut self.edges),
                );
                let input =
                    if mouse::absolute_confirm(obs.action, self.nav.relative(), extended.is_some())
                    {
                        extended
                            .and_then(|view| frame.extended_cell(view))
                            .map(Input::A)
                    } else {
                        self.nav.command(
                            obs.action,
                            self.camera,
                            a,
                            self.scene.world(),
                            &self.scene.control,
                        )
                    };
                let gesture = match input {
                    Some(Input::A(c)) => Some(Gesture::Click(c)),
                    Some(Input::B) => Some(Gesture::Cancel),
                    _ if self.pan.recall || !self.pan.cycles.is_empty() => {
                        let recall = std::mem::take(&mut self.pan.recall);
                        let cycle = if recall {
                            None
                        } else {
                            self.pan.cycles.pop_front()
                        };
                        if let Some(focus) = self.scene.focus(a, cycle, recall) {
                            self.pan.base_pan =
                                BasePan::focus(self.scene.world(), self.camera, focus);
                        }
                        None
                    }
                    _ => self.mouse.pending.pop_front(),
                };
                match gesture {
                    Some(Gesture::Click(c)) => {
                        order =
                            self.scene
                                .primary_input(a, v, c, settings.attack_own_base(), modern)
                    }
                    Some(Gesture::Cancel) => order = self.scene.secondary(a, modern),
                    Some(Gesture::Box(a, b)) => self.scene.rectangle(a, b),
                    None => {}
                }
                self.nav.finish_input(
                    self.camera,
                    self.nav
                        .mode(a, self.scene.world(), &self.scene.control, self.camera),
                );
            }
        }
        self.scene.refresh_indicators(a);
        self.frames = self.frames.next_seat_frame(tick as u32);
        let frames = &mut self.frames;
        frames.modern_mouse = modern;
        // SeatScene always switches friendly units and protects friendly buildings.
        frames.adaptive_cursor = settings
            .adaptive_cursor()
            .then_some(settings.attack_own_base());
        frames.request_group(self.scene.group.members());
        frames.request_pointer(extended.and_then(|v| frame.extended_cell(v)));
        frames.request_view(self.renderer.battlefield_coverage());
        if tick < self.shake_tick {
            self.shake = Default::default();
            self.shake_offset = (0, 0);
        }
        for _ in 0..tick.saturating_sub(self.shake_tick).min(61) {
            let Some((dx, dy)) = self.shake.step(self.shake_offset, false, &mut self.rng) else {
                break;
            };
            self.shake_offset.0 += dx;
            self.shake_offset.1 += dy;
        }
        self.shake_tick = tick;
        let mut picture = self.camera;
        if self.shake_offset != (0, 0) {
            picture.pan(region, self.shake_offset.0, self.shake_offset.1);
        }
        if !self
            .scene
            .prepare_match_ceremony(a, v, frames, picture, credits)?
        {
            frames.seed_battlefield(
                a,
                self.scene.world(),
                picture,
                &self.scene.control,
                &self.nav,
                credits,
                tick as u32,
            );
        }
        let arrow = self.mouse.hud_arrow(frame, radar, portrait.is_some());
        self.renderer.present_seat(
            a,
            frames,
            frame,
            &self.texture,
            arrow.is_some()
                || self.mouse.rectangle(frame).is_some()
                || frames
                    .published()
                    .is_some_and(|f| self.mouse.pad_rectangle(f).is_some())
                || !active,
        )?;
        let selection = self.mouse.draw_selection(frame, &self.renderer);
        if active {
            if let Some(point) = selection.or(arrow) {
                pointer::draw_arrow(point);
            }
        }
        Ok(order)
    }

    /// The panel remains local while the host continues to advance the match.
    /// - `a` Loaded game assets.
    /// - `active` Whether local orders are enabled.
    /// - `frame` Current display and input sample.
    /// - `id` Local actor identifier.
    /// - `primary` Primary mouse binding.
    /// - `left` Primary button state.
    /// - `right` Secondary button state.
    /// - `tick` Logical simulation tick.
    /// - `v` Filtered player view.
    /// Returns the submitted order, if any, or a panel error.
    fn draw_panel(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        id: BuildingId,
        frame: FrameView,
        tick: u64,
        (active, primary, left, right): (bool, MouseButton, bool, bool),
    ) -> Result<Order> {
        let credits = v.economy.credits.max(0) as u32;
        let Some((starport, grid)) = self.scene.panel_cards(a, v, id) else {
            self.modal = None;
            self.scene.control.panel = None;
            return Ok(None);
        };
        let slots = a.live.modal_positions(starport);
        let hit = frame
            .mouse
            .and_then(|(x, y)| a.live.panel_hit_kind(x, y, grid.len(), starport));
        let buttons = |pressed| {
            mouse::panel_buttons(pressed, frame.mouse_inside, primary, left, hit.is_some())
        };
        if self
            .modal
            .as_ref()
            .is_none_or(|m| m.selection >= grid.len())
        {
            self.pointer = frame.window_mouse;
            self.pending_card = None;
            self.edges = 0;
            self.mouse.cancel();
            self.pan = Default::default();
            self.modal = Some(mouse::open_panel(
                tick as u32,
                buttons(false),
                buttons(true),
                slots[0],
            ));
        }
        let modal = self.modal.as_mut().unwrap();
        if active {
            if right || gamepad::buttons(true) & 16 != 0 || is_key_pressed(KeyCode::Escape) {
                modal.request_exit();
            }
            mouse::panel_pointer(
                &mut self.pointer,
                &mut self.pending_card,
                frame.window_mouse,
                hit,
                left,
                modal.moving(),
                gamepad::any_pressed(),
            );
            self.edges |= buttons(true);
        }
        let mut confirmed = None;
        while active && self.clock.take_tick() {
            let buttons = buttons(false) | std::mem::take(&mut self.edges);
            if let Some(slot) = self.pending_card.take() {
                modal.pointer_select(slot, &slots, &grid);
            }
            let obs = self
                .scene
                .step_panel(modal, buttons, &grid, &slots, &mut self.rng, starport);
            if let Action::Confirm(choice) = obs.action {
                confirmed = Some(choice);
                break;
            }
        }
        let (image, _) = live::production_panel_frame_observed(
            a,
            self.scene.world(),
            id,
            modal.selection,
            credits,
            Some(modal.cursor),
            Some(modal),
            None,
        )?;
        frame.present(&self.texture, &image);
        Ok(confirmed.and_then(|k| self.scene.product(v, k)))
    }
}
