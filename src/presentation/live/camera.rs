//! Battlefield camera coordinates, clamped scrolling, and pointer projection.

use super::*;

/// Accept a native pointer position only inside the logical game picture.
///
/// - `x` Horizontal pixel coordinate relative to the picture.
/// - `y` Vertical pixel coordinate relative to the picture.
///
/// Returns the unchanged coordinates inside the viewport or `None` in the letterbox.
pub fn screen_cursor(x: i32, y: i32) -> Option<Point> {
    ((0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y)).then_some((x, y))
}

/// Native mouse adaptation of the ordinary (006D0C) and grid (00608E)
/// auto-scroll tails. Unlike the relative controller, the absolute pointer
/// stays fixed on screen as the camera moves underneath it.
pub struct ScrollPolicy;

impl ScrollPolicy {
    /// Width in pixels of the pointer-sensitive region at each screen edge.
    const EDGE: i32 = 24;
    // Match the existing keyboard pan's maximum step per 50 Hz tick.
    /// Maximum edge-scroll displacement per logical tick.
    const MAX_STEP: i32 = 7;

    /// Compute the signed edge scroll from one projected pointer coordinate.
    ///
    /// - `position` Pointer coordinate along the selected axis.
    /// - `extent` Viewport width or height along that axis.
    ///
    /// Returns the displacement in pixels per tick, or zero outside the edge zones.
    fn axis(position: i32, extent: i32) -> i32 {
        let depth = if position < Self::EDGE {
            position - Self::EDGE
        } else if position >= extent - Self::EDGE {
            position - (extent - Self::EDGE) + 1
        } else {
            0
        };
        depth.signum() * ((depth.abs() * Self::MAX_STEP + Self::EDGE - 1) / Self::EDGE)
    }

    /// Combine keyboard panning and pointer edge scroll independently per axis.
    ///
    /// - `mouse` Pointer position within the game picture, if present.
    /// - `keyboard` Keyboard displacement in pixels for each axis.
    ///
    /// Returns the horizontal and vertical displacement for the current tick.
    pub fn delta(mouse: Option<Point>, keyboard: Point) -> Point {
        let edge = mouse
            .and_then(|(x, y)| screen_cursor(x, y))
            .map_or((0, 0), |(x, y)| {
                (Self::axis(x, WIDTH as i32), Self::axis(y, HEIGHT as i32))
            });
        (
            if keyboard.0 != 0 { keyboard.0 } else { edge.0 },
            if keyboard.1 != 0 { keyboard.1 } else { edge.1 },
        )
    }
}

/// Top-left viewport origin in logical battlefield pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct Camera {
    /// The horizontal coordinate.
    pub x: i32,
    /// The vertical coordinate.
    pub y: i32,
}
impl Camera {
    /// Initialize and clamp the camera from the mission's map origin.
    ///
    /// - `world` Loaded scenario with its initial map origin and playable region.
    ///
    /// Returns the initial viewport origin in battlefield pixels.
    pub fn new(world: &World) -> Self {
        // 01655A..016570 derives the scroll coordinate from key five;
        // 0059DA adds seven pixels and applies the region bounds.
        let (x, y) = world.mission.initial_map_origin();
        let mut camera = Self {
            x: x * 32 + 7,
            y: y * 32 + 7,
        };
        camera.pan(world.map.region, 0, 0);
        camera
    }
    /// Apply an already admitted logical displacement. Relative navigation
    /// and temporary camera effects determine their own bounds. The frame
    /// is composed from the resulting origin, independent of device strips.
    ///
    /// - `dx` The horizontal displacement.
    /// - `dy` The vertical displacement.
    pub fn displace(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }
    /// Move the viewport while keeping it within the playable map region.
    ///
    /// - `region` Full or centered map region used to bound the viewport.
    /// - `dx` Requested horizontal movement in pixels.
    /// - `dy` Requested vertical movement in pixels.
    pub fn pan(&mut self, region: Region, dx: i32, dy: i32) {
        let (first, cells) = match region {
            Region::Full => (1, 62),
            Region::Centered => (16, 32),
        };
        let min = first * 32;
        let max = min + cells * 32;
        self.x = (self.x + dx).clamp(min, max - WIDTH as i32);
        self.y = (self.y + dy).clamp(min, max - HEIGHT as i32);
    }
    /// Obtain the initial cursor for the camera.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    ///
    /// Returns the initial cursor.
    pub fn initial_cursor(self, world: &World) -> Point {
        let c = world.mission.initial_focus();
        (i32::from(c.x) * 32 - self.x, i32::from(c.y) * 32 - self.y)
    }
    /// Source minimap cursor follows the continuous world-space pointer,
    /// with its own full/compact projection rather than the hover cell.
    ///
    /// - `region` The region used by this operation.
    /// - `cursor` The current pointer position or cursor state.
    ///
    /// Returns the radar cursor if it is available.
    pub fn radar_cursor(self, region: Region, cursor: Point) -> Option<Point> {
        screen_cursor(cursor.0, cursor.1).map(|(x, y)| {
            let (x, y) =
                crate::world::radar::RadarAssets::cursor_offset(region, (self.x + x, self.y + y));
            (240 + x, 144 + y)
        })
    }
    /// Obtain the viewport for the camera.
    ///
    /// Returns the viewport.
    pub fn viewport(self) -> Viewport {
        Viewport {
            origin: Cell {
                x: (self.x / 32) as u8,
                y: (self.y / 32) as u8,
            },
        }
    }
    /// Obtain the cell for the camera.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    ///
    /// Returns the cell if it is available.
    pub fn cell(self, x: i32, y: i32) -> Option<Cell> {
        if !(0..WIDTH as i32).contains(&x) || !(0..HEIGHT as i32).contains(&y) {
            return None;
        }
        Cell::new(((self.x + x) / 32) as u8, ((self.y + y) / 32) as u8).ok()
    }
    /// Placement uses the source footprint-specific grid bounds and the
    /// same snapped world cell for rendering and mouse confirmation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    /// - `cursor` The current pointer position or cursor state.
    ///
    /// Returns the placement cell if it is available.
    pub fn placement_cell(
        self,
        assets: &GameAssets,
        world: &World,
        control: &Control,
        cursor: Point,
    ) -> Option<Cell> {
        let Some((_, kind)) = control.ready_placement(world) else {
            return self.cell(cursor.0, cursor.1);
        };
        let shape = &assets.battlefield.animations.footprints
            [usize::from(assets.catalog.buildings[kind.id()].footprint_id)];
        self.cell(
            cursor.0.clamp(0, i32::from(shape.placement_bounds[0])),
            cursor.1.clamp(0, i32::from(shape.placement_bounds[1])),
        )
    }
    /// Obtain the screen for the camera.
    ///
    /// - `p` The position in world coordinates.
    ///
    /// Returns the screen.
    pub fn screen(self, p: Position) -> Point {
        (p.x.div_euclid(8) - self.x, p.y.div_euclid(8) - self.y)
    }
}
