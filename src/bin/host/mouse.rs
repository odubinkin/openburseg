//! Sample pointer gestures in the displayed view and consume them on simulation ticks.
use super::*;
use live::{
    projection::UiRole,
    view::{Pair, View},
};
use openburseg::{
    mission::Cell,
    world::control::{panel_kind, MouseGroup, PanelKind, Selection},
};
use std::collections::VecDeque;

impl FrameView {
    /// Keep an existing battlefield drag attached to the pointer across the minimap.
    /// - `blocked` Whether the HUD or inactive input blocks normal battlefield actions.
    /// - `radar` Whether the minimap owns the pointer.
    /// - `selecting` Whether a battlefield selection is in progress.
    /// Returns separate samples for normal input and selection gestures.
    pub(super) fn battlefield_input(
        self,
        blocked: bool,
        radar: bool,
        selecting: bool,
    ) -> (Self, Self) {
        let mut field = self;
        if blocked || radar {
            field.mouse_inside = false;
            field.mouse = None;
        }
        let selection = if selecting && radar {
            Self {
                mouse_inside: self.window_mouse.is_some(),
                ..self
            }
        } else {
            field
        };
        (field, selection)
    }
}

/// A point in battlefield pixels.
type Point = (i32, i32);

/// A completed mouse gesture waiting for a simulation tick.
pub(super) enum Gesture {
    /// Select or issue a contextual order at the primary press cell.
    Click(Cell),
    /// Select units between the press and release points.
    Box(Point, Point),
    /// Cancel the current action or selection.
    Cancel,
}

/// A mouse press keeps its order target even if the pointer drifts across a tile.
#[derive(Clone, Copy)]
struct MousePress {
    /// World position when the primary button went down.
    start: Point,
    /// Original pointer position in window coordinates.
    pointer: Vec2,
    /// Whether the press can issue orders to selected units.
    ordering: bool,
}

impl MousePress {
    /// Check the same drag threshold for drawing and committing a selection.
    /// - `end` Pointer position in window coordinates.
    /// Returns true once the user has drawn a selection rectangle.
    fn rectangle(self, end: Vec2) -> bool {
        if self.ordering {
            self.pointer.x != end.x && self.pointer.y != end.y && self.pointer.distance(end) >= 8.
        } else {
            self.pointer.distance(end) >= 4.
        }
    }
}

/// Track the order target separately from the movement that can start a box.
#[derive(Clone, Copy)]
struct PadPress {
    /// World position when A went down.
    target: Point,
    /// Keep zero-area drags from replacing a selected squad.
    ordering: bool,
    /// Time left to ignore residual movement, in seconds.
    grace: f32,
    /// First position of intentional movement after the grace period.
    anchor: Option<Point>,
}

impl PadPress {
    /// Resolve the same rectangle for preview and release.
    /// - `end` Current game cursor in world pixels.
    /// Returns the rectangle origin once the cursor has moved far enough.
    fn rectangle(self, end: Point) -> Option<Point> {
        self.anchor.filter(|start| {
            let dx = start.0.abs_diff(end.0);
            let dy = start.1.abs_diff(end.1);
            dx.max(dy) >= 4 && (!self.ordering || (dx != 0 && dy != 0))
        })
    }
}

/// Host-side mouse input for Modern battlefield controls.
#[derive(Default)]
pub(super) struct BattleMouse {
    /// Initial window sample establishes a baseline without moving the game cursor.
    position: Option<Option<Vec2>>,
    /// The radar uses the physical pointer even before the next sprite publication.
    pub(super) active: bool,
    /// Press origin in battlefield pixels and window coordinates.
    drag: Option<MousePress>,
    /// Gamepad press position in battlefield pixels, independent of the OS pointer.
    pad_press: Option<PadPress>,
    /// Completed gestures in the order they were sampled.
    pub(super) pending: VecDeque<Gesture>,
    /// Unit selection used for contextual orders.
    pub(super) group: MouseGroup,
}

impl BattleMouse {
    /// Track mouse ownership separately from logical coordinates masked by the HUD.
    /// - `position` Physical pointer within the window, if present.
    /// - `click` Whether a mouse action was pressed on the field.
    /// Returns whether navigation should consume the absolute sample.
    pub(super) fn observe_position(&mut self, position: Option<Vec2>, click: bool) -> bool {
        let previous = self.position.replace(position);
        let moved = position.is_some() && previous.is_some_and(|last| last != position);
        if moved || click {
            self.active = true;
        } else if cursor_directions() != 0 {
            self.active = false;
        }
        moved || click
    }

    /// Keep the physical hotspot even when HUD input masks battlefield coordinates.
    /// - `frame` Current display and input sample.
    /// - `portrait` Portrait hit area.
    /// - `radar` Radar hit area.
    /// Returns the arrow location when visible.
    pub(super) fn hud_arrow(&self, frame: FrameView, radar: bool, portrait: bool) -> Option<Vec2> {
        frame
            .window_mouse
            .filter(|_| self.active && (radar || portrait))
    }

    /// Use the displayed game cursor for both the box and its arrow.
    /// - `frame` Battlefield snapshot being drawn.
    /// Returns the anchor and moving corner in world pixels for a visible drag.
    pub(super) fn pad_rectangle(
        &self,
        frame: &live::SpriteFrameSnapshot,
    ) -> Option<(Point, Point)> {
        let press = self.pad_press?;
        let end = frame.relative_cursor?;
        Some((press.rectangle(end)?, end))
    }

    /// Returns whether a primary press already belongs to the battlefield.
    pub(super) fn selecting(&self) -> bool {
        self.drag.is_some()
    }

    /// Clear any unfinished drag and queued gestures.
    pub(super) fn cancel(&mut self) {
        self.drag = None;
        self.pad_press = None;
        self.pending.clear();
    }

    /// Track a press or queue the completed gesture.
    ///
    /// - `hit` Optional pointer hit in battlefield and window coordinates.
    /// - `primary` Whether the primary button was just pressed.
    /// - `secondary` Whether the secondary button was just pressed.
    /// - `held` Whether the primary button remains down.
    /// - `ordering` Whether a unit is selected at the time of the press.
    pub(super) fn sample(
        &mut self,
        hit: Option<(Point, Vec2)>,
        primary: bool,
        secondary: bool,
        held: bool,
        ordering: bool,
    ) {
        if secondary {
            let dragging = self.drag.is_some() || self.pad_press.is_some();
            self.cancel();
            if !dragging {
                self.pending.push_back(Gesture::Cancel);
            }
            return;
        }
        if primary {
            self.pad_press = None;
            self.drag = hit.map(|(start, pointer)| MousePress {
                start,
                pointer,
                ordering,
            });
        }
        if !held {
            if let (Some(press), Some((end, release))) = (self.drag.take(), hit) {
                self.pending.push_back(if press.rectangle(release) {
                    Gesture::Box(press.start, end)
                } else {
                    Gesture::Click(cell(press.start))
                });
            }
        }
    }
}

/// A radar grab keeps the same point of the displayed rectangle under the mouse.
struct RadarGrab {
    /// The latest continuous radar position in world pixels.
    last: Pair,
    /// The offset from the grabbed point to the center of the visible region.
    offset: Pair,
    /// The ordinary radar click to deliver if the button is released without movement.
    click: Option<Point>,
}

/// A short camera move in logical world pixels, independent of render rate.
pub(super) struct BasePan {
    /// Camera origin when the shortcut was pressed.
    start: Camera,
    /// Clamped destination centered on the target.
    end: Camera,
    /// Elapsed 20 ms gameplay ticks.
    tick: u8,
}

impl BasePan {
    /// Find the oldest placed, surviving construction yard owned by the player.
    /// - `world` Active mission.
    /// - `start` Current camera origin.
    /// Returns no move if the player has no yard or is already there.
    pub(super) fn new(world: &openburseg::world::World, start: Camera) -> Option<Self> {
        let yard = world.buildings().iter().find(|b| {
            b.owner == world.mission.house
                && b.kind.id() == 8
                && b.placed()
                && b.health > 0
                && !b.destroying
        })?;
        Self::focus(world, start, Selection::Building(yard.id))
    }

    /// Center a smooth camera move on a footprint or deployed unit.
    /// - `world` Active mission.
    /// - `start` Current camera origin.
    /// - `target` Selected actor.
    /// Returns a move when the clamped destination differs from the current view.
    pub(super) fn focus(
        world: &openburseg::world::World,
        start: Camera,
        target: Selection,
    ) -> Option<Self> {
        let (x, y) = match target {
            Selection::Unit(id) => {
                let p = world.unit(id)?.position()?;
                (p.x / 8, p.y / 8)
            }
            Selection::Building(id) => {
                let cells = &world.building(id)?.footprint;
                let count = cells.len() as i32;
                let (mut x, mut y) = (0, 0);
                for cell in cells {
                    x += i32::from(cell.x) * 32 + 16;
                    y += i32::from(cell.y) * 32 + 16;
                }
                (x.checked_div(count)?, y.checked_div(count)?)
            }
        };
        let mut end = start;
        end.pan(
            world.map.region,
            x - WIDTH as i32 / 2 - start.x,
            y - HEIGHT as i32 / 2 - start.y,
        );
        (start != end).then_some(Self {
            start,
            end,
            tick: 0,
        })
    }

    /// Ease in and out over 320 ms, interpolating from fixed endpoints.
    /// - `camera` Logical battlefield camera to position.
    /// Returns true at the destination.
    pub(super) fn advance(&mut self, camera: &mut Camera) -> bool {
        /// Number of simulation ticks in a complete return to base.
        const TICKS: u8 = 16;
        self.tick += 1;
        let t = f32::from(self.tick) / f32::from(TICKS);
        let weight = t * t * (3.0 - 2.0 * t);
        let lerp = |a: i32, b: i32| a + ((b - a) as f32 * weight).round() as i32;
        camera.x = lerp(self.start.x, self.end.x);
        camera.y = lerp(self.start.y, self.end.y);
        self.tick == TICKS
    }
}

/// Camera requests cleared together at mission and panel boundaries.
#[derive(Default)]
pub(super) struct CameraMouse {
    /// Use the menu arrow while the map cursor is masked by a portrait.
    pub(super) over_portrait: bool,
    /// Press on the published HUD, retained across render-only frames in either mouse mode.
    pub(super) portrait: Option<(Selection, UiRole)>,
    /// Shoulder presses waiting for a gameplay tick in either mouse mode.
    pub(super) cycles: VecDeque<bool>,
    /// X or R waiting for a gameplay tick.
    pub(super) recall: bool,
    /// An active return to base or focus change.
    pub(super) base_pan: Option<BasePan>,
    /// Primary press captured by the radar rectangle until release.
    grab: Option<RadarGrab>,
    /// Latest requested camera center, latched until a gameplay tick.
    pub(super) center: Option<Point>,
}

impl CameraMouse {
    /// Sample the radar before dispatching battlefield mouse actions.
    /// - `radar` Visible radar projection and unmasked pointer, when available.
    /// - `pressed` Whether an unclaimed primary press occurred.
    /// - `held` Whether the primary button remains down.
    /// Returns whether the radar owns the pointer for this sample.
    pub(super) fn radar(&mut self, radar: Option<(View, Pair)>, pressed: bool, held: bool) -> bool {
        let Some((view, point)) = radar else {
            self.grab = None;
            return false;
        };
        let hit = view.radar_world(point, true);
        let position = view.radar_position(point);
        if let Some(grab) = &mut self.grab {
            if grab.last != position {
                grab.last = position;
                grab.click = None;
                self.center = Some((
                    (position.0 + grab.offset.0).round() as i32,
                    (position.1 + grab.offset.1).round() as i32,
                ));
            }
            if !held {
                self.center = grab.click.or(self.center);
                self.grab = None;
            }
            return true;
        }
        if let Some(target) = hit.filter(|_| pressed) {
            let ((x, y), (w, h)) = view.radar_rect();
            if (x..x + w).contains(&point.0) && (y..y + h).contains(&point.1) && held {
                let center = view.radar_position((x + w / 2., y + h / 2.));
                self.grab = Some(RadarGrab {
                    last: position,
                    offset: (center.0 - position.0, center.1 - position.1),
                    click: Some(target),
                });
            } else {
                self.center = Some(target);
            }
        }
        hit.is_some()
    }
}

/// Convert a battlefield pixel to its map cell.
///
/// - `x` Horizontal battlefield pixel.
/// - `y` Vertical battlefield pixel.
///
/// Returns the cell containing the point.
fn cell((x, y): Point) -> Cell {
    Cell {
        x: (x / 32) as u8,
        y: (y / 32) as u8,
    }
}

/// Read the primary and secondary mouse bindings for either battlefield.
/// - `settings` Local handedness preference.
/// Returns the confirm and cancel bindings in that order.
pub(super) fn action_buttons(settings: &super::settings::Settings) -> (MouseButton, MouseButton) {
    if settings.left_hand() {
        (MouseButton::Right, MouseButton::Left)
    } else {
        (MouseButton::Left, MouseButton::Right)
    }
}

impl Host {
    /// Resolve the physical buttons from the current handedness setting.
    ///
    /// Returns the primary and secondary buttons in that order.
    pub(super) fn action_buttons(&self) -> (MouseButton, MouseButton) {
        action_buttons(&self.settings)
    }

    /// Determine whether Modern mouse gestures own battlefield input.
    ///
    /// Returns whether Modern controls are enabled and no placement, palace targeting or panel has focus.
    pub(super) fn modern_field(&self) -> bool {
        self.settings.modern_mouse() && self.control.allows_gestures(self.simulation.world())
    }

    /// Project the sampled mouse into the battlefield and update gesture state.
    ///
    /// - `view` Window hit and the current Classic picture mapping.
    /// - `camera` Camera used for Classic battlefield hits.
    /// - `primary` Whether the primary action was just pressed.
    /// - `secondary` Whether the secondary action was just pressed.
    pub(super) fn sample_mouse(
        &mut self,
        view: FrameView,
        camera: Camera,
        primary: bool,
        secondary: bool,
    ) {
        let hit = self.mouse.hit(view, camera, self.renderer.view);
        let held = is_mouse_button_down(self.action_buttons().0);
        let ordering = matches!(self.control.selection, Some(Selection::Unit(_)));
        self.mouse.sample(hit, primary, secondary, held, ordering);
    }

    /// Returns controller actions without duplicating Modern gamepad gestures.
    /// - `pressed` Select new presses instead of held buttons.
    pub(super) fn field_actions(&self, pressed: bool) -> u8 {
        if self.modern_field() {
            keyboard_actions(pressed)
        } else {
            gameplay_actions(pressed)
        }
    }

    /// Update pointer actions from the sampled controller state.
    /// - `camera` Current battlefield camera.
    /// - `elapsed` Time since the previous sample.
    /// - `view` Current display projection.
    pub(super) fn sample_gamepad_actions(&mut self, view: FrameView, camera: Camera, elapsed: f32) {
        self.mouse.sample_pad(
            &self.renderer,
            &self.navigation,
            matches!(self.control.selection, Some(Selection::Unit(_))),
            view,
            camera,
            elapsed,
        );
    }
    /// Apply one queued shoulder press without activating the selected actor.
    pub(super) fn cycle_focus(&mut self) {
        let Some(forward) = self.camera_mouse.cycles.pop_front() else {
            return;
        };
        let Some(world) = self.simulation.world_mut() else {
            return;
        };
        if self.control.ready_placement(world).is_some() || world.palace.targeting.is_some() {
            return;
        }
        let previous = self.control.selection;
        if let Some(target) = self.mouse.group.cycle(world, &mut self.control, forward) {
            self.camera_mouse.base_pan = BasePan::focus(world, self.camera, target);
            self.sprite_frames
                .observe_cursor_action(previous, self.control.selection);
        }
    }

    /// Restore field selection without consuming a placement or palace target.
    pub(super) fn recall_focus(&mut self) {
        let Some(world) = self.simulation.world_mut() else {
            return;
        };
        if self.control.ready_placement(world).is_some() || world.palace.targeting.is_some() {
            return;
        }
        let previous = self.control.selection;
        if let Err(error) = self
            .mouse
            .group
            .recall(&self.assets, world, &mut self.control)
        {
            eprintln!("OpenBurseg selection recall: {error}");
        }
        self.sprite_frames
            .observe_cursor_action(previous, self.control.selection);
    }

    /// Resolve the clicked portrait against live focus at the command tick.
    /// Returns the pending portrait action, if any.
    pub(super) fn dispatch_portrait(&mut self) -> Option<Input> {
        let (focus, role) = self.camera_mouse.portrait.take()?;
        let input = portrait_input(self.simulation.world(), &self.control, focus, role)?;
        if let (Selection::Unit(_), Input::A(cell)) = (focus, input) {
            if self.modern_field() {
                self.mouse.pending.push_front(Gesture::Click(cell));
                return self.dispatch_mouse();
            }
        }
        Some(input)
    }

    /// Consume the next Modern gesture at a gameplay tick.
    ///
    /// Returns an input to forward for building interactions or special action cancellation.
    pub(super) fn dispatch_mouse(&mut self) -> Option<Input> {
        let world = self.simulation.world_mut()?;
        let gesture = self.mouse.pending.pop_front()?;
        let previous = self.control.selection;
        match gesture {
            Gesture::Click(c) => {
                match self.mouse.group.click(
                    &self.assets,
                    world,
                    &mut self.control,
                    self.settings.attack_own_base(),
                    c,
                ) {
                    Ok(Some(input)) => return Some(input),
                    Ok(None) => {}
                    Err(error) => eprintln!("OpenBurseg mouse action: {error}"),
                }
            }
            Gesture::Box(a, b) => self.mouse.group.rectangle(world, &mut self.control, a, b),
            Gesture::Cancel => {
                if let Some(input) = self.mouse.group.cancel(world, &mut self.control) {
                    return Some(input);
                }
            }
        }
        self.sprite_frames
            .observe_cursor_action(previous, self.control.selection);
        None
    }

    /// Use the same mouse drag threshold for the outline and the arrow.
    /// - `view` Current window pointer sample.
    /// Returns the battlefield anchor and window endpoint of a visible mouse box.
    pub(super) fn mouse_rectangle(&self, view: FrameView) -> Option<(Point, Vec2)> {
        self.modern_field()
            .then(|| self.mouse.rectangle(view))
            .flatten()
    }

    /// Paint the selection box.
    /// Returns the arrow tip in window coordinates for a visible box.
    ///
    /// - `view` Current pointer and Classic picture mapping.
    pub(super) fn draw_mouse_selection(&self, view: FrameView) -> Option<Vec2> {
        if !self.modern_field() {
            return None;
        }
        self.mouse.draw_selection(view, &self.renderer)
    }
}

impl BattleMouse {
    /// Locate a pointer hit in the current battlefield view.
    /// - `camera` Current battlefield camera.
    /// - `extended` Whether the expanded view is active.
    /// - `view` Current display projection.
    /// Returns the logical and screen positions of a hit.
    pub(super) fn hit(
        &self,
        view: FrameView,
        camera: Camera,
        extended: Option<View>,
    ) -> Option<(Point, Vec2)> {
        view.window_mouse
            .filter(|_| view.mouse_inside)
            .and_then(|p| {
                if let Some(project) = extended {
                    let point = (p.x.into(), p.y.into());
                    let (x, y) = if self.selecting() {
                        project.world_clamped(point)
                    } else {
                        project.world(point)?
                    };
                    if !(0.0..2048.).contains(&x) || !(0.0..2048.).contains(&y) {
                        return None;
                    }
                    return Some(((x as i32, y as i32), p));
                }
                let (x, y) = view.mouse?;
                camera.cell(x, y)?;
                Some(((camera.x + x, camera.y + y), p))
            })
    }
    /// Resolve the game cursor in world pixels for both ends of a gamepad drag.
    /// - `view` Displayed pointer projection before relative movement starts.
    /// - `camera` Camera used to draw the current battlefield.
    /// - `nav` Controller navigation state.
    /// - `renderer` Active battlefield renderer.
    ///
    /// Returns the displayed cursor position or its logical fallback.
    fn gamepad_point(
        &self,
        renderer: &renderer::Renderer,
        nav: &Navigation,
        view: FrameView,
        camera: Camera,
    ) -> Point {
        if nav.relative() {
            if let Some(point) = renderer
                .presented
                .as_ref()
                .and_then(|scene| scene.sprites().relative_cursor)
            {
                return point;
            }
        } else if let (Some(project), Some(p)) = (renderer.view, view.window_mouse) {
            if let Some((x, y)) = project.world((p.x.into(), p.y.into())) {
                return (x as i32, y as i32);
            }
        }
        let (x, y) = nav.point();
        (camera.x + x, camera.y + y)
    }

    /// Resolve A on release so starting a rectangle never issues an order.
    /// - `view` Current window and pointer sample.
    /// - `camera` Last displayed camera.
    /// - `elapsed` Seconds since the preceding sample.
    /// - `nav` Controller navigation state.
    /// - `ordering` Whether order input is enabled.
    /// - `renderer` Active battlefield renderer.
    pub(super) fn sample_pad(
        &mut self,
        renderer: &renderer::Renderer,
        nav: &Navigation,
        ordering: bool,
        view: FrameView,
        camera: Camera,
        elapsed: f32,
    ) {
        let pressed = gamepad::buttons(true);
        if pressed & 16 != 0 {
            let dragging = self.pad_press.is_some() || self.selecting();
            self.cancel();
            if !dragging {
                self.pending.push_back(Gesture::Cancel);
            }
            return;
        }
        let held = gamepad::buttons(false);
        let moving = held & 15 != 0 || gamepad::pan() != 0;
        if pressed & 64 != 0 {
            self.drag = None;
            let target = self.gamepad_point(renderer, nav, view, camera);

            let protect = moving && ordering;
            self.pad_press = Some(PadPress {
                target,
                ordering,
                grace: if protect { 0.150 } else { 0. },
                anchor: (!protect).then_some(target),
            });
        } else if let Some(mut press) = self.pad_press.take() {
            let end = self.gamepad_point(renderer, nav, view, camera);
            if held & 64 == 0 {
                self.pending.push_back(match press.rectangle(end) {
                    Some(start) => Gesture::Box(start, end),
                    None => Gesture::Click(cell(press.target)),
                });
            } else {
                // Never count distance already travelled while the stick was settling.
                press.grace -= elapsed;
                if press.anchor.is_none() && press.grace <= 0. && moving {
                    press.anchor = Some(end);
                }
                self.pad_press = Some(press);
            }
        }
    }

    /// Project the selection rectangle into the frame.
    /// - `view` Current display projection.
    /// Returns the drag bounds when a selection is active.
    pub(super) fn rectangle(&self, view: FrameView) -> Option<(Point, Vec2)> {
        let press = self.drag?;
        let end = view.window_mouse?;
        press.rectangle(end).then_some((press.start, end))
    }
    /// Paint the active drag selection.
    /// - `renderer` Active battlefield renderer.
    /// - `view` Current display projection.
    /// Returns the pointer position when drawing a selection.
    pub(super) fn draw_selection(
        &self,
        view: FrameView,
        renderer: &renderer::Renderer,
    ) -> Option<Vec2> {
        let scene = renderer.presented.as_ref()?;
        let camera = scene.sprites().camera;
        let project = |point: Point| -> Pair {
            if let Some(v) = renderer.view {
                v.project((point.0.into(), point.1.into()))
            } else {
                let x = view.left + (point.0 - camera.x) as f32 * view.scale;
                let y = view.top + (point.1 - camera.y) as f32 * view.scale;
                (x.into(), y.into())
            }
        };
        let (anchor, end) = if let Some((start, end)) = self.pad_rectangle(scene.sprites()) {
            (project(start), project(end))
        } else if let Some((start, p)) = self.rectangle(view) {
            (project(start), (p.x.into(), p.y.into()))
        } else {
            return None;
        };
        let (ui, dpi) = if let Some(v) = renderer.view {
            (v.ui, v.dpi)
        } else {
            #[cfg(not(test))]
            let dpi = f64::from(screen_dpi_scale());
            #[cfg(test)]
            let dpi = 1.;
            (view.scale.into(), dpi)
        };
        let outline = live::view::RadarOutline::drag(anchor, end, ui, dpi);
        let ink = live::view::RadarOutline::intensity(0);
        for span in outline.spans() {
            draw_rectangle(
                span.x as f32 / dpi as f32,
                span.y as f32 / dpi as f32,
                span.width as f32 / dpi as f32,
                span.height as f32 / dpi as f32,
                Color::from_rgba(ink, ink, ink, 255),
            );
        }
        Some(vec2(end.0 as f32, end.1 as f32))
    }
}

/// Check the displayed focus before routing a shortcut to local or network input.
/// - `control` Local selection and input state.
/// - `focus` Currently focused input.
/// - `role` Interface element under the pointer.
/// - `world` Current battlefield state.
/// Returns the input associated with the portrait action.
pub(super) fn portrait_input(
    world: &openburseg::world::World,
    control: &Control,
    focus: Selection,
    role: UiRole,
) -> Option<Input> {
    if control.selection != Some(focus) || world.palace.missile_countdown != 0 {
        return None;
    }
    match (focus, role) {
        (Selection::Building(id), UiRole::Primary) => Some(Input::A(world.building(id)?.origin)),
        (Selection::Building(id), UiRole::Secondary) => {
            let b = world.building(id)?;
            let state = &b.construction;
            (b.owner == world.mission.house
                && matches!(
                    panel_kind(b.kind.id()),
                    Some(PanelKind::Yard | PanelKind::Factory)
                )
                && state.production.is_none()
                && state.upgrade.is_none()
                && !state.repairing
                && world.palace.targeting.is_none())
            .then_some(Input::B)
        }
        (Selection::Unit(id), UiRole::Primary) => {
            let cell = world.unit(id)?.position()?.cell()?;
            Some(Input::A(cell))
        }
        _ => None,
    }
}

#[test]
fn pointer_over_radar_only_completes_an_existing_battlefield_drag() {
    let mut mouse = BattleMouse::default();
    let camera = Camera { x: 624, y: 752 };
    let start = FrameView::from_window(320., 224., 48., 70.);
    let end = FrameView::from_window(320., 224., 275., 188.);

    // A fresh minimap press must never start a battlefield gesture.
    let (_, press) = end.battlefield_input(false, true, mouse.selecting());
    mouse.sample(mouse.hit(press, camera, None), true, false, true, false);
    assert!(!mouse.selecting());

    mouse.sample(mouse.hit(start, camera, None), true, false, true, false);
    let (field, release) = end.battlefield_input(true, true, mouse.selecting());
    assert!(mouse.hit(field, camera, None).is_none());
    mouse.sample(mouse.hit(release, camera, None), false, false, false, false);
    assert!(matches!(
        mouse.pending.pop_front(),
        Some(Gesture::Box((672, 822), (899, 940)))
    ));
    assert!(!mouse.selecting());
}

/// Resolve absolute confirmation on the displayed map, including empty margins.
/// - `action` Button observed this tick.
/// - `relative` Whether the controller cursor owns the target.
/// - `extended` Whether the map uses the extended viewport.
/// Returns whether the pointer cell replaces the logical cursor.
pub(super) fn absolute_confirm(action: Option<Button>, relative: bool, extended: bool) -> bool {
    action == Some(Button::A) && extended && !relative
}

/// Route a production pointer without overriding controller navigation.
/// - `previous` Previous physical pointer sample.
/// - `pending` Card waiting for a panel tick.
/// - `position` Current physical pointer.
/// - `hit` Card under the pointer.
/// - `clicked` Primary press over the picture.
/// - `moving` Whether the card cursor is animating.
/// - `pad` Whether the controller was pressed.
pub(super) fn panel_pointer(
    previous: &mut Option<Vec2>,
    pending: &mut Option<usize>,
    position: Option<Vec2>,
    hit: Option<usize>,
    clicked: bool,
    moving: bool,
    pad: bool,
) {
    if pad {
        *pending = None;
    } else if !moving && (*previous != position || clicked) {
        *pending = hit;
    }
    *previous = position;
}

/// Map production navigation and confirmation for both game modes.
/// - `pressed` Whether to sample edges instead of held buttons.
/// - `inside` Whether the mouse is over the picture.
/// - `primary` Player's primary button.
/// - `clicked` Primary press in the picture.
/// - `hit` Whether a card is under the pointer.
/// Returns the button mask for the panel controller.
pub(super) fn panel_buttons(
    pressed: bool,
    inside: bool,
    primary: MouseButton,
    clicked: bool,
    hit: bool,
) -> u8 {
    let left = if pressed {
        clicked
    } else {
        inside && is_mouse_button_down(primary)
    };
    (modal_buttons(pressed, inside) & 0x8f)
        | (gameplay_actions(pressed) & 64)
        | (u8::from(left && hit) << 6)
}

/// Suppress held confirmations from the battlefield while accepting fresh presses.
/// - `tick` Current display tick.
/// - `held` Current buttons.
/// - `pressed` New presses since the panel opened.
/// - `origin` Initial card position.
/// Returns the panel controller at the entry boundary.
pub(super) fn open_panel(tick: u32, held: u8, pressed: u8, origin: (i32, i32)) -> ProductModal {
    ProductModal::new(tick, held & !pressed, origin)
}

#[test]
fn pointer_confirmation_uses_the_extended_map_only_for_absolute_primary_input() {
    use openburseg::{mission::Region, presentation::live::view::Mode};
    let camera = Camera { x: 880, y: 928 };
    let frame = FrameView::from_window(960., 672., 350., 300.);
    let view = View::new(
        (960., 672.),
        1.,
        camera,
        Region::Full,
        Mode::Extended(1.5),
        false,
        3.,
    )
    .unwrap();
    let (x, y) = frame.mouse.unwrap();
    let target = frame.extended_cell(view).unwrap();
    assert_ne!(Some(target), camera.cell(x, y));
    let mouse = BattleMouse::default();
    let (point, _) = mouse.hit(frame, camera, Some(view)).unwrap();
    assert_eq!(target, cell(point));
    assert!(absolute_confirm(Some(Button::A), false, true));
    assert!(!absolute_confirm(Some(Button::A), true, true));
    assert!(!absolute_confirm(Some(Button::A), false, false));
    assert!(!absolute_confirm(Some(Button::B), false, true));
}

#[test]
fn pointer_panel_respects_held_confirmation_and_pad_navigation() {
    use openburseg::world::{control::product::Action, scripts::GameRandom};
    let mut rng = GameRandom::new([1, 2, 3]);
    let slots = [(20, 32), (39, 32)];
    for pressed in [0, 64] {
        let mut panel = open_panel(1, 64, pressed, slots[0]);
        let result = panel.step(64, &[-1, 2], &slots, &mut rng);
        assert_eq!(matches!(result.action, Action::Confirm(_)), pressed == 64);
    }
    let mut position = Some(vec2(10., 20.));
    let mut card = None;
    let moved = Some(vec2(20., 20.));
    panel_pointer(
        &mut position,
        &mut card,
        moved,
        Some(1),
        false,
        false,
        false,
    );
    assert_eq!(card, Some(1));
    panel_pointer(&mut position, &mut card, moved, Some(1), false, false, true);
    assert_eq!(card, None);
    panel_pointer(
        &mut position,
        &mut card,
        moved,
        Some(1),
        false,
        false,
        false,
    );
    assert_eq!(card, None);
}
