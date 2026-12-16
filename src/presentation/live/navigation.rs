//! Logical mission navigation. Relative controller motion is expressed in
//! sixteenths of a screen pixel; absolute mouse input is a separate adapter.
//! Both use the same camera and gameplay command path.
mod relative;
pub use relative::RelativeCursor;

use super::{screen_cursor, Camera, Point, ScrollPolicy, HEIGHT, WIDTH};
use crate::{
    assets::GameAssets,
    mission::{Cell, Region},
    world::{
        camera::GridPanState,
        control::{Control, Input, InputResult, Selection},
        live::LiveError,
        scheduler::MissionSimulation,
        World,
    },
};

/// Subpixels used by navigation.
const SUBPIXELS: i32 = 16;
/// Slow pan ticks on this subsystem's clock.
const SLOW_PAN_TICKS: u8 = 60;

/// Operating modes for cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub enum CursorMode {
    /// Use the ordinary operating mode.
    Ordinary,
    /// Use the grid operating mode.
    Grid {
        /// The maximum value or count to allow.
        limit: Point,
        /// The extent stored for this grid.
        extent: Point },
}
impl CursorMode {
    /// Check the grid condition for the cursor mode.
    ///
    /// Returns whether the grid test or action succeeded.
    pub fn grid(self) -> bool {
        matches!(self, Self::Grid { .. })
    }
    /// Obtain the extent for the cursor mode.
    ///
    /// Returns the extent if it is available.
    fn extent(self) -> Option<Point> {
        match self {
            Self::Ordinary => None,
            Self::Grid { extent, .. } => Some(extent),
        }
    }
    /// Obtain the for world for the cursor mode.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `cursor` The current pointer position or cursor state.
    /// - `relative_hover` The relative hover, if supplied.
    ///
    /// Returns the constructed cursor mode.
    pub fn for_world(
        assets: &GameAssets,
        world: &World,
        control: &Control,
        camera: Camera,
        cursor: Point,
        relative_hover: Option<Cell>,
    ) -> Self {
        let Some((_, kind)) = control.ready_placement(world) else {
            return Self::Ordinary;
        };
        let b = &assets.battlefield;
        let shape =
            &b.animations.footprints[usize::from(assets.catalog.buildings[kind.id()].footprint_id)];
        let limit = (
            i32::from(shape.placement_bounds[0]),
            i32::from(shape.placement_bounds[1]),
        );
        let extent = relative_hover
            .or_else(|| camera.placement_cell(assets, world, control, cursor))
            .map(|c| world.placement(assets, world.mission.house, kind, c))
            .and_then(|p| {
                if p.score >= 0 {
                    b.sprites
                        .placement_cursors
                        .get(usize::from(p.score.min(15) as u8))
                } else {
                    b.sprites.slots[usize::from(shape.placement_selectors[usize::from(!p.valid)])]
                        .frame
                        .as_ref()
                }
            })
            .and_then(|frame| b.sprites.cursor_extent(frame.source_header))
            .unwrap_or((i32::from(shape.center_x) / 8, i32::from(shape.center_y) / 8));
        Self::Grid { limit, extent }
    }
}

/// The possible button values used by navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub enum Button {
    /// The start alternative for button.
    Start,
    /// The a alternative for button.
    A,
    /// The b alternative for button.
    B,
    /// The c alternative for button.
    C,
}

/// Native logical controller sample. Directions repeat each observation,
/// whereas action buttons are rising edges; C is repeatable in the field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct Buttons {
    /// The previous stored for this buttons.
    previous: u8,
}
impl Buttons {
    /// Obtain the sample for the buttons.
    ///
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the sample.
    pub fn sample(&mut self, held: u8) -> u8 {
        let edge = held & !(self.previous & 0xd0);
        self.previous = held;
        edge
    }
    /// Reset the buttons.
    ///
    /// - `held` The controller buttons currently held.
    pub fn reset(&mut self, held: u8) {
        self.previous = held;
    }
    /// Obtain the action for the buttons.
    ///
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the action if it is available.
    pub fn action(mask: u8) -> Option<Button> {
        if mask & 128 != 0 {
            Some(Button::Start)
        } else if mask & 64 != 0 {
            Some(Button::A)
        } else if mask & 16 != 0 {
            Some(Button::B)
        } else if mask & 32 != 0 {
            Some(Button::C)
        } else {
            None
        }
    }
}

/// Obtain the direction for the navigation.
///
/// - `mask` The bit mask used to select active bits.
///
/// Returns the direction if it is available.
fn direction(mask: u8) -> Option<Point> {
    Some(match mask & 15 {
        0 => (0, 0),
        1 => (0, -1),
        2 => (0, 1),
        4 => (-1, 0),
        5 => (-1, -1),
        6 => (-1, 1),
        8 => (1, 0),
        9 => (1, -1),
        10 => (1, 1),
        _ => return None,
    })
}

/// Source C-modified camera motion: seven pixels initially, fourteen
/// after sixty continuous modified directional observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct PanSpeed {
    /// The remaining stored for this pan speed.
    remaining: u8,
}
impl Default for PanSpeed {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed pan speed.
    fn default() -> Self {
        Self {
            remaining: SLOW_PAN_TICKS,
        }
    }
}
impl PanSpeed {
    /// Obtain the sample for the pan speed.
    ///
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the sample.
    pub fn sample(&mut self, mask: u8) -> i32 {
        if mask & 32 == 0 || mask & 15 == 0 {
            self.remaining = SLOW_PAN_TICKS;
        }
        if self.remaining == 0 {
            14
        } else {
            if mask & 32 != 0 {
                self.remaining -= 1;
            }
            7
        }
    }
    /// Read the remaining recorded in the pan speed.
    ///
    /// Returns the remaining.
    pub fn remaining(self) -> u8 {
        self.remaining
    }
}

/// The source consumes a requested displacement a component at a time,
/// with a terminal zero observation. No stock producer is assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct ScriptedDisplacement {
    /// The remaining stored for this scripted displacement.
    remaining: Point,
}
impl ScriptedDisplacement {
    /// Construct the scripted displacement with the supplied initial state.
    ///
    /// - `remaining` The remaining used by this operation.
    ///
    /// Returns the constructed scripted displacement.
    pub fn new(remaining: Point) -> Self {
        Self { remaining }
    }
    /// Read the remaining recorded in the scripted displacement.
    ///
    /// Returns the remaining.
    pub fn remaining(self) -> Point {
        self.remaining
    }
    /// Obtain the consume for the scripted displacement.
    ///
    /// Returns the consume if it is available.
    pub fn consume(&mut self) -> Option<Point> {
        if self.remaining == (0, 0) {
            return None;
        }
        let step = (
            self.remaining.0.clamp(-16, 16),
            self.remaining.1.clamp(-16, 16),
        );
        self.remaining.0 -= step.0;
        self.remaining.1 -= step.1;
        Some(step)
    }
}

/// The observation used by the navigation module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    /// The scroll stored for this observation.
    pub scroll: Point,
    /// The source hover is sampled before the ordinary scroll tail.
    pub hover: Option<Cell>,
    /// The action associated with this observation, when present.
    pub action: Option<Button>,
    /// The scripted step associated with this observation, when present.
    pub scripted_step: Option<Point>,
}


/// Host pointer arbitration. A stationary mouse cannot undo keyboard
/// motion; a changed absolute pointer or click restores mouse control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct Navigation {
    /// The current pointer position or cursor state.
    cursor: RelativeCursor,
    /// Whether relative applies to this navigation.
    relative: bool,
    /// The last mouse associated with this navigation, when present.
    last_mouse: Option<Point>,
    /// Whether mouse seen applies to this navigation.
    mouse_seen: bool,
    /// The packed controller button state.
    buttons: Buttons,
    /// The absolute pan stored for this navigation.
    absolute_pan: PanSpeed,
    /// The latched input associated with this navigation, when present.
    latched_input: Option<GameplayPress>,
    /// The mission entry input associated with this navigation, when present.
    mission_entry_input: Option<GameplayPress>,
    /// The mission entry held associated with this navigation, when present.
    mission_entry_held: Option<u8>,
    /// The grid displacement stored for this navigation.
    grid_displacement: Point,
}

/// The possible gameplay press values used by navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
enum GameplayPress {
    /// The controller alternative for gameplay press.
    Controller(Button),
    /// The pointer alternative for gameplay press.
    Pointer(Input),
}

/// The mission entry input used by the navigation module.
#[derive(Debug, Clone, Copy)]
pub struct MissionEntryInput {
    /// The button associated with this mission entry input, when present.
    pub button: Option<Button>,
    /// The controller buttons currently held.
    pub held: u8,
}

impl Navigation {
    /// Construct the navigation with the supplied initial state.
    ///
    /// - `point` The point used by this operation.
    ///
    /// Returns the constructed navigation.
    pub fn new(point: Point) -> Self {
        let mut cursor = RelativeCursor::new(point);
        // Cold startup clears both motion counters. The first unmodified
        // idle poll establishes the ordinary one-pixel speed and pan delay.
        cursor.speed = 0;
        cursor.pan.remaining = 0;
        Self {
            cursor,
            relative: true,
            last_mouse: None,
            mouse_seen: false,
            buttons: Buttons::default(),
            absolute_pan: PanSpeed::default(),
            latched_input: None,
            mission_entry_input: None,
            mission_entry_held: None,
            grid_displacement: (0, 0),
        }
    }

    /// Reload replaces the pixel coordinate without clearing the motion
    /// counters and fractional coordinates left by the last callback.
    ///
    /// - `point` The point used by this operation.
    ///
    /// Returns the constructed navigation.
    pub fn reload_mission(self, point: Point) -> Self {
        let mut next = Self::new(point);
        let (x, y) = self.cursor.fractions();
        next.cursor.position = [
            point.0 * SUBPIXELS + x,
            point.1 * SUBPIXELS + y,
        ];
        next.cursor.speed = self.cursor.speed;
        next.cursor.pan = self.cursor.pan;
        next
    }

    /// Obtain the cold after briefing for the navigation.
    ///
    /// - `point` The point used by this operation.
    /// - `input` The input to interpret or dispatch.
    ///
    /// Returns the constructed navigation.
    pub fn cold_after_briefing(point: Point, input: MissionEntryInput) -> Self {
        let mut next = Self::new(point);
        // There has never been a battlefield poll, so the retained cell
        // is the cleared initial hover, not the newly positioned cursor.
        next.retain_mission_entry_input(input, Some(Cell { x: 0, y: 0 }));
        next
    }

    /// Reload the after briefing.
    ///
    /// - `point` The point used by this operation.
    /// - `previous_camera` The previous camera for this update.
    /// - `input` The input to interpret or dispatch.
    ///
    /// Returns the constructed navigation.
    pub fn reload_after_briefing(
        self, point: Point, previous_camera: Camera, input: MissionEntryInput,
    ) -> Self {
        let mut next = self.reload_mission(point);
        // Until the first gameplay callback calculates a new hover,
        // the input tail still uses the preceding battlefield cell.
        let old_cell = if self.relative {
            self.hover()
        } else {
            let (x, y) = self.point();
            previous_camera.cell(x, y)
        };
        next.retain_mission_entry_input(input, old_cell);
        next
    }

    /// Retain the mission entry input.
    ///
    /// - `input` The input to interpret or dispatch.
    /// - `old_cell` The old cell for this update.
    fn retain_mission_entry_input(&mut self, input: MissionEntryInput, old_cell: Option<Cell>) {
        self.mission_entry_input = match input.button {
            Some(Button::A) => old_cell.map(|cell| GameplayPress::Pointer(Input::A(cell))),
            Some(Button::B) => Some(GameplayPress::Pointer(Input::B)),
            Some(Button::Start) => Some(GameplayPress::Controller(Button::Start)),
            _ => None,
        };
        self.mission_entry_held = Some(input.held);
    }

    /// Take the mission entry input.
    ///
    /// - `simulation` The simulation to update.
    ///
    /// Returns the removed mission entry input if one existed.
    pub fn take_mission_entry_input(&mut self, simulation: &mut MissionSimulation) -> Option<Input> {
        let press = self.mission_entry_input.take()?;
        // The retained command takes the input dispatch branch instead
        // of the hover that normally installs the first live callback.
        simulation.defer_first_gameplay_callback();
        match press {
            GameplayPress::Pointer(input) => Some(input),
            GameplayPress::Controller(_) => None,
        }
    }
    /// Obtain the point for the navigation.
    ///
    /// Returns the point.
    pub fn point(self) -> Point {
        self.cursor.point()
    }
    /// The input tail installs placement bounds before the FIELD pass, so
    /// a blast in that pass sees the already aligned grid coordinate.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `mode` The active mode that selects the processing rules.
    pub fn finish_input(&mut self, camera: Camera, mode: CursorMode) {
        if self.relative {
            // Installing a different callback clears the newly sampled
            // controller command, but does not release the held buttons.
            if self.cursor.mode.grid() != mode.grid()
                && matches!(self.latched_input, Some(GameplayPress::Controller(_)))
            {
                self.latched_input = None;
            }
            self.cursor.set_mode(camera, mode);
        }
    }

    /// An impact may replace the whole-pixel Y coordinate after input,
    /// leaving the last hover and the subpixel motion accumulator intact.
    ///
    /// - `y` The vertical coordinate.
    pub fn apply_battlefield_cursor_y(&mut self, y: i32) {
        self.cursor.set_pixel(1, y);
    }

    /// Obtain the battlefield grid pan for the navigation.
    ///
    /// Returns the battlefield grid pan if it is available.
    pub fn battlefield_grid_pan(self) -> Option<GridPanState> {
        self.relative.then_some(GridPanState {
            previous_direction: self.cursor.previous_direction,
            slow_remaining: self.cursor.pan.remaining,
        })
    }

    /// A FIELD impact can change what the next controller poll consumes
    /// without moving the pointer, camera, or already published geometry.
    ///
    /// - `pan` The pan used by this operation.
    pub fn restore_battlefield_grid_pan(&mut self, pan: GridPanState) {
        self.cursor.previous_direction = pan.previous_direction;
        self.cursor.pan.remaining = pan.slow_remaining;
    }

    /// Check the relative condition for the navigation.
    ///
    /// Returns whether the relative test or action succeeded.
    pub fn relative(self) -> bool {
        self.relative
    }
    /// Obtain the hover for the navigation.
    ///
    /// Returns the hover if it is available.
    pub fn hover(self) -> Option<Cell> {
        self.cursor.hover()
    }
    /// Obtain the relative grid for the navigation.
    ///
    /// Returns the relative grid if it is available.
    pub fn relative_grid(self) -> Option<Cell> {
        if self.relative && self.cursor.mode.grid() {
            self.cursor.hover()
        } else {
            None
        }
    }
    /// Apply the mouse operation to the navigation.
    ///
    /// - `mouse` The mouse position within the logical screen, if present.
    /// - `clicked` Whether clicked applies to this operation.
    pub fn mouse(&mut self, mouse: Option<Point>, clicked: bool) {
        let mouse = mouse.and_then(|(x, y)| screen_cursor(x, y));
        let changed = !self.mouse_seen || self.last_mouse != mouse || clicked;
        self.mouse_seen = true;
        self.last_mouse = mouse;
        if changed {
            if let Some(p) = mouse {
                self.relative = false;
                self.cursor.set_absolute(p);
            }
        }
    }
    /// Reset the buttons.
    ///
    /// - `held` The controller buttons currently held.
    pub fn reset_buttons(&mut self, held: u8) {
        self.sync_held_buttons(held);
        self.latched_input = None;
    }
    /// Sync the held buttons.
    ///
    /// - `held` The controller buttons currently held.
    pub fn sync_held_buttons(&mut self, held: u8) {
        self.buttons.reset(held);
    }
    /// Obtain the mode for the navigation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    ///
    /// Returns the mode.
    pub fn mode(
        &self,
        assets: &GameAssets,
        world: &World,
        control: &Control,
        camera: Camera,
    ) -> CursorMode {
        CursorMode::for_world(
            assets,
            world,
            control,
            camera,
            self.point(),
            self.relative_grid(),
        )
    }
    /// Both keyboard and mouse use the same logical A/B command.
    /// Relative input uses the source's latched pre-scroll hover.
    ///
    /// - `action` The action, if supplied.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    ///
    /// Returns the command if it is available.
    pub fn command(
        &self,
        action: Option<Button>,
        camera: Camera,
        assets: &GameAssets,
        world: &World,
        control: &Control,
    ) -> Option<Input> {
        match action {
            Some(Button::B) => Some(Input::B),
            Some(Button::A) => if self.relative {
                self.cursor.hover()
            } else {
                camera.placement_cell(assets, world, control, self.point())
            }
            .map(Input::A),
            _ => None,
        }
    }

    /// Start is dispatched from the same prior observation as A and B.
    ///
    /// Returns whether the settings requested test or action succeeded.
    pub fn settings_requested(&self) -> bool {
        self.queued_controller_button() == Some(Button::Start)
            || self.mission_entry_input == Some(GameplayPress::Controller(Button::Start))
    }

    /// Obtain the queued controller button for the navigation.
    ///
    /// Returns the queued controller button if it is available.
    pub fn queued_controller_button(&self) -> Option<Button> {
        match self.latched_input {
            Some(GameplayPress::Controller(button)) => Some(button),
            _ => None,
        }
    }

    /// Gameplay dispatch consumes the previous observation's button.
    /// The relative controller supplies the current hover; mouse clicks
    /// keep their originally sampled cell until dispatch.
    ///
    /// - `action` The action, if supplied.
    /// - `mouse` The mouse position within the logical screen, if present.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    ///
    /// Returns the gameplay input if it is available.
    pub fn observe_gameplay_input(
        &mut self,
        action: Option<Button>,
        mouse: Option<Input>,
        camera: Camera,
        assets: &GameAssets,
        world: &World,
        control: &Control,
    ) -> Option<Input> {
        let next = match action {
            Some(Button::Start) => Some(GameplayPress::Controller(Button::Start)),
            action => mouse.map(GameplayPress::Pointer).or_else(|| {
                action.filter(|button| matches!(button, Button::A | Button::B))
                    .map(GameplayPress::Controller)
            }),
        };
        match std::mem::replace(&mut self.latched_input, next)? {
            GameplayPress::Controller(button) => {
                self.command(Some(button), camera, assets, world, control)
            }
            GameplayPress::Pointer(input) => Some(input),
        }
    }

    /// Dispatch the gameplay input.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `input` The input to interpret or dispatch.
    ///
    /// Returns the logical outcome of the input action, or a live-world error if the action cannot be resolved.
    pub fn dispatch_gameplay_input(
        &mut self,
        assets: &GameAssets,
        simulation: &mut MissionSimulation,
        control: &mut Control,
        camera: Camera,
        input: Input,
    ) -> Result<InputResult, LiveError> {
        let world = simulation.world();
        let armed = match control.selection {
            Some(Selection::Building(id))
                if world.palace.targeting.is_some() && world.usable_palace_charge(id).is_some() =>
            {
                Some(id)
            }
            _ => None,
        };
        let result = simulation.apply_input_with_panel_wait(assets, control, input, camera.viewport(), true)?;
        let world = simulation.world();
        if matches!(input, Input::A(_))
            && world.palace.targeting.is_none()
            && armed.is_some_and(|id| world.building(id).is_some_and(|b| !b.construction.palace.ready))
        {
            // Confirming an aimed Palace spends its charge and discards
            // the newly queued press. The held-button sample still stands.
            self.latched_input = None;
        }
        Ok(result)
    }

    /// Grid callbacks retain their last displacement while controller
    /// sampling is suppressed. Ordinary callbacks clear it each time.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `mode` The active mode that selects the processing rules.
    /// - `displacement` The displacement, if supplied.
    pub fn move_without_poll(
        &mut self, camera: &mut Camera, mode: CursorMode, displacement: Option<Point>,
    ) {
        let (dx, dy) = displacement.unwrap_or_else(|| {
            if mode.grid() { self.grid_displacement } else { (0, 0) }
        });
        self.grid_displacement = if mode.grid() { (dx, dy) } else { (0, 0) };
        camera.displace(dx, dy);
    }
    /// The source consumes a one-shot (+16,+16) cursor offset when the
    /// ready structure is detached and placed. Absolute mouse coordinates
    /// must remain tied to the physical pointer instead.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    pub fn finish_placement(&mut self, camera: Camera) {
        self.finish_placement_with_offset((16, 16));
        self.cursor.set_mode(camera, CursorMode::Ordinary);
    }
    /// Finish the placement with offset.
    ///
    /// - `offset` The offset from the start of the relevant region or record.
    pub(super) fn finish_placement_with_offset(&mut self, offset: Point) {
        if self.relative && self.cursor.mode.grid() {
            self.cursor.position[0] += offset.0 * SUBPIXELS;
            self.cursor.position[1] += offset.1 * SUBPIXELS;
        }
    }
    /// Obtain the placement return mode for the navigation.
    ///
    /// - `extent` Length of the affected axis or range.
    ///
    /// Returns the placement return mode.
    pub(super) fn placement_return_mode(self, extent: Point) -> CursorMode {
        match self.cursor.mode {
            CursorMode::Grid { limit, .. } => CursorMode::Grid { limit, extent },
            CursorMode::Ordinary => CursorMode::Ordinary,
        }
    }
    /// Step the navigation.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `region` The region used by this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `relative_directions` The relative directions used by this operation.
    /// - `pan_directions` The pan directions used by this operation.
    /// - `held_actions` The held actions used by this operation.
    ///
    /// Returns the step.
    pub fn step(
        &mut self,
        camera: &mut Camera,
        region: Region,
        mode: CursorMode,
        relative_directions: u8,
        pan_directions: u8,
        held_actions: u8,
    ) -> Observation {
        self.step_with_pointer(
            camera, region, mode, [relative_directions, pan_directions], held_actions, self.last_mouse,
        )
    }

    /// Step the reveal.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `region` The region used by this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `directions` The directions used by this operation.
    pub(super) fn step_reveal(
        &mut self, camera: &mut Camera, region: Region, mode: CursorMode, directions: [u8; 2],
    ) {
        self.step_with_pointer(camera, region, mode, directions, 0, None);
    }

    /// A restored callback can queue a new command while the actor pass
    /// is suspended. An idle poll leaves that command pending.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `region` The region used by this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `directions` The directions used by this operation.
    /// - `held_actions` The held actions used by this operation.
    ///
    /// Returns the password battlefield if it is available.
    pub(super) fn step_password_battlefield(
        &mut self, camera: &mut Camera, region: Region, mode: CursorMode,
        directions: [u8; 2], held_actions: u8,
    ) -> Option<u8> {
        let scripted = !mode.grid() && self.cursor.scripted.is_some()
            && (self.relative || directions[0] & 15 != 0);
        if scripted {
            let previous = self.buttons;
            self.step_reveal(camera, region, mode, directions);
            self.buttons = previous;
            return None;
        }
        let observation = self.step_with_pointer(camera, region, mode, directions, held_actions, None);
        if let Some(button) = observation.action {
            self.latched_input = Some(GameplayPress::Controller(button));
        }
        let [relative, pan] = directions;
        let direction_sample = if pan & 15 != 0 { pan | 32 } else { relative };
        Some(held_actions | direction_sample)
    }

    /// Advance cursor and camera state using the sampled controller and optional mouse position.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `region` The region used by this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `held_actions` The held actions used by this operation.
    /// - `mouse` The mouse position within the logical screen, if present.
    ///
    /// - `relative_directions` Direction bits for moving the relative cursor.
    /// - `pan_directions` Direction bits for scrolling the battlefield view.
    ///
    /// Returns the resulting cursor observation and any newly sampled action.
    fn step_with_pointer(
        &mut self,
        camera: &mut Camera,
        region: Region,
        mode: CursorMode,
        [relative_directions, pan_directions]: [u8; 2],
        held_actions: u8,
        mouse: Option<Point>,
    ) -> Observation {
        if relative_directions & 15 != 0 {
            self.relative = true;
        }
        let held = held_actions | if pan_directions & 15 != 0 { 32 } else { 0 };
        if let Some(previous) = self.mission_entry_held.take() {
            self.buttons.reset(previous);
        }
        let edges = self.buttons.sample(held);
        let observation = if self.relative {
            self.cursor.set_mode(*camera, mode);
            let mask = if pan_directions & 15 != 0 {
                pan_directions | 32 | edges
            } else {
                relative_directions | edges
            };
            let result = self.cursor.step(*camera, region, mask);
            camera.displace(result.scroll.0, result.scroll.1);
            result
        } else {
            let speed = self.absolute_pan.sample(if pan_directions & 15 != 0 {
                pan_directions | 32
            } else {
                0
            });
            let keyboard =
                direction(pan_directions).map_or((0, 0), |(x, y)| (x * speed, y * speed));
            let (dx, dy) = ScrollPolicy::delta(mouse, keyboard);
            let before = *camera;
            camera.pan(region, dx, dy);
            Observation {
                scroll: (camera.x - before.x, camera.y - before.y),
                hover: camera.cell(self.point().0, self.point().1),
                action: Buttons::action(edges & !32),
                scripted_step: None,
            }
        };
        self.grid_displacement = if mode.grid() { observation.scroll } else { (0, 0) };
        observation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_scripted_displacement_and_button_edges() {
        let mut s = ScriptedDisplacement::new((35, -21));
        assert_eq!(s.consume(), Some((16, -16)));
        assert_eq!(s.consume(), Some((16, -5)));
        assert_eq!(s.consume(), Some((3, 0)));
        assert_eq!(s.consume(), None);
        let mut b = Buttons::default();
        assert_eq!(Buttons::action(b.sample(0xf8)), Some(Button::Start));
        assert_eq!(b.sample(0xf8), 0x28);
        assert_eq!(Buttons::action(b.sample(0)), None);
        assert_eq!(Buttons::action(b.sample(0x50)), Some(Button::A));
        b.reset(16);
        assert_eq!(Buttons::action(b.sample(16)), None);
        assert_eq!(Buttons::action(b.sample(0)), None);
        assert_eq!(Buttons::action(b.sample(16 | 32)), Some(Button::B));
        assert_eq!(Buttons::action(b.sample(16 | 32)), Some(Button::C));
    }

    #[test]
    fn mission_entry_preserves_the_previous_cell_and_consumes_each_press_once() {
        use crate::{mission::House, test_fixtures, world::scripts::GameRandom};

        let assets = test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
        let camera = Camera { x: 640, y: 640 };
        let point = (160, 112);
        let accept = MissionEntryInput {
            button: Some(Button::A),
            held: 64,
        };
        let mut cold = Navigation::cold_after_briefing(point, accept);
        assert_eq!(
            cold.take_mission_entry_input(&mut sim),
            Some(Input::A(Cell::new(0, 0).unwrap()))
        );
        assert_eq!(cold.take_mission_entry_input(&mut sim), None);

        let mut old = Navigation::new(point);
        old.mouse(Some((96, 96)), true);
        let mut next = old.reload_after_briefing((128, 96), camera, accept);
        assert_eq!(next.point(), (128, 96));
        assert_eq!(
            next.take_mission_entry_input(&mut sim),
            camera.cell(96, 96).map(Input::A)
        );
        let cancel = MissionEntryInput {
            button: Some(Button::B),
            held: 16,
        };
        assert_eq!(
            cold.reload_after_briefing(point, camera, cancel)
                .take_mission_entry_input(&mut sim),
            Some(Input::B)
        );
        let start = MissionEntryInput {
            button: Some(Button::Start),
            held: 128,
        };
        let mut next = cold.reload_after_briefing(point, camera, start);
        assert!(next.settings_requested());
        assert_eq!(next.take_mission_entry_input(&mut sim), None);
        assert!(!next.settings_requested());
    }

    #[test]
    fn navigation_mouse_and_relative_inputs_do_not_steal_each_other() {
        let mut n = Navigation::new((160, 112));
        let mut camera = Camera { x: 700, y: 700 };
        n.mouse(Some((160, 112)), false);
        n.step(&mut camera, Region::Full, CursorMode::Ordinary, 8, 0, 0);
        assert!(n.relative());
        assert_eq!(n.point(), (161, 112));
        n.mouse(Some((160, 112)), false);
        assert_eq!(n.point(), (161, 112));
        n.mouse(Some((319, 223)), false);
        assert!(!n.relative());
        assert_eq!(n.point(), (319, 223));
        n.mouse(Some((0, 0)), true);
        assert_eq!(n.point(), (0, 0));
        n.mouse(None, false);
        assert_eq!(
            n.step(&mut camera, Region::Full, CursorMode::Ordinary, 0, 0, 0)
                .scroll,
            (0, 0)
        );
    }

    mod keyboard_pan;

    #[test]
    fn navigation_pan_acceleration_and_relative_grid_completion() {
        let mut p = PanSpeed::default();
        for _ in 0..60 {
            assert_eq!(p.sample(32 | 8), 7);
        }
        assert_eq!(p.sample(32 | 8), 14);
        p.sample(0);
        assert_eq!(p.sample(32 | 8), 7);
        let mut c = Camera { x: 640, y: 640 };
        let mut n = RelativeCursor::new((128, 96));
        n.set_mode(
            c,
            CursorMode::Grid {
                limit: (256, 192),
                extent: (32, 16),
            },
        );
        for t in 0..100 {
            let o = n.step(c, Region::Full, if t == 0 { 8 } else { 0 });
            c.x += o.scroll.0;
            c.y += o.scroll.1;
        }
        assert_eq!(c.x + n.point().0, 800);
        assert_eq!(c.y + n.point().1, 736);
    }

}

#[cfg(test)]
mod transition_tests;
