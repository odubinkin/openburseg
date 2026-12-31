//! Subpixel cursor coordinates and edge scrolling in relative input modes.

use super::*;

/// The relative cursor maintained across observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct RelativeCursor {
    /// The position at which to perform the operation.
    pub(super) position: [i32; 2],
    /// The speed stored for this relative cursor.
    pub(super) speed: i32,
    /// The pan stored for this relative cursor.
    pub(super) pan: PanSpeed,
    /// The previous direction stored for this relative cursor.
    pub(super) previous_direction: u8,
    /// The active mode that selects the processing rules.
    pub(super) mode: CursorMode,
    /// The hover associated with this relative cursor, when present.
    hover: Option<Cell>,
    /// The scripted associated with this relative cursor, when present.
    pub(super) scripted: Option<ScriptedDisplacement>,
}
impl RelativeCursor {
    /// Construct the relative cursor with the supplied initial state.
    ///
    /// - `point` The point used by this operation.
    ///
    /// Returns the constructed relative cursor.
    pub fn new(point: Point) -> Self {
        Self {
            position: [point.0 * SUBPIXELS, point.1 * SUBPIXELS],
            speed: SUBPIXELS,
            pan: PanSpeed::default(),
            previous_direction: 0,
            mode: CursorMode::Ordinary,
            hover: None,
            scripted: None,
        }
    }
    /// Obtain the point for the relative cursor.
    ///
    /// Returns the point.
    pub fn point(self) -> Point {
        (
            self.position[0].div_euclid(SUBPIXELS),
            self.position[1].div_euclid(SUBPIXELS),
        )
    }
    /// Obtain the fractions for the relative cursor.
    ///
    /// Returns the fractions.
    pub fn fractions(self) -> Point {
        (
            self.position[0].rem_euclid(SUBPIXELS),
            self.position[1].rem_euclid(SUBPIXELS),
        )
    }
    /// Read the speed recorded in the relative cursor.
    ///
    /// Returns the speed.
    pub fn speed(self) -> i32 {
        self.speed
    }
    /// Pan the remaining.
    ///
    /// Returns the remaining.
    pub fn pan_remaining(self) -> u8 {
        self.pan.remaining()
    }
    /// Read the previous direction recorded in the relative cursor.
    ///
    /// Returns the previous direction.
    pub fn previous_direction(self) -> u8 {
        self.previous_direction
    }
    /// Read the hover recorded in the relative cursor.
    ///
    /// Returns the hover if it is available.
    pub fn hover(self) -> Option<Cell> {
        self.hover
    }
    /// Set the absolute.
    ///
    /// - `point` The point used by this operation.
    pub fn set_absolute(&mut self, point: Point) {
        *self = Self::new(point);
    }
    /// Set the mode.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `mode` The active mode that selects the processing rules.
    pub fn set_mode(&mut self, camera: Camera, mode: CursorMode) {
        if mode.grid() != self.mode.grid() {
            if mode.grid() {
                // Grid entry aligns the pointer and retains pan direction and delay.
                for (i, origin) in [camera.x, camera.y].into_iter().enumerate() {
                    let pixel = self.position[i].div_euclid(SUBPIXELS);
                    let aligned = (pixel + origin).div_euclid(32) * 32 - origin;
                    self.set_pixel(i, aligned);
                }
            }
            self.scripted = None;
        }
        self.mode = mode;
    }
    /// Queue the displacement.
    ///
    /// - `remaining` The remaining used by this operation.
    pub fn queue_displacement(&mut self, remaining: Point) {
        self.scripted = Some(ScriptedDisplacement::new(remaining));
    }
    /// Set the pixel.
    ///
    /// - `axis` The axis used by this operation.
    /// - `value` The value supplied for conversion or assignment.
    pub(super) fn set_pixel(&mut self, axis: usize, value: i32) {
        self.position[axis] = value * SUBPIXELS + self.position[axis].rem_euclid(SUBPIXELS);
    }
    /// Calculate the hover.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    fn calculate_hover(&mut self, camera: Camera) {
        let (x, y) = self.point();
        let bias = if self.mode.grid() { 16 } else { 0 };
        let x = (camera.x + x + bias).div_euclid(32);
        let y = (camera.y + y + bias).div_euclid(32);
        self.hover = if (0..64).contains(&x) && (0..64).contains(&y) {
            Cell::new(x as u8, y as u8).ok()
        } else {
            None
        };
    }
    /// Obtain the speed for for the relative cursor.
    ///
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the speed for.
    fn speed_for(&mut self, mask: u8) -> i32 {
        self.speed = (self.speed + 1).min(3 * SUBPIXELS);
        let pan = self.pan.sample(mask);
        if mask & 32 != 0 {
            pan * SUBPIXELS
        } else {
            self.speed
        }
    }
    /// Obtain the auto scroll for the relative cursor.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `region` The region used by this operation.
    ///
    /// Returns the auto scroll.
    fn auto_scroll(&mut self, camera: Camera, region: Region) -> Point {
        let mut scroll = [0; 2];
        let extent = self.mode.extent();
        for (i, (origin, min, max, screen)) in [
            (camera.x, 120, 200, WIDTH as i32 - 1),
            (camera.y, 82, 142, HEIGHT as i32 - 1),
        ]
        .into_iter()
        .enumerate()
        {
            let e = extent.map_or(0, |(x, y)| if i == 0 { x } else { y });
            let low_band = min - e;
            let high_band = max - e;
            let old = self.position[i].div_euclid(SUBPIXELS);
            let delta = old - old.clamp(low_band, high_band);
            let mut step = delta;
            if delta != 0 {
                // One sixteenth pixel per pixel outside the central
                // band, minimum one pixel; source rounds >2.75 to 3.
                step = if delta.abs() < 16 {
                    delta.signum() * 16
                } else if delta.abs() > 44 {
                    delta.signum() * 48
                } else {
                    delta
                };
                self.position[i] -= step;
                step = old - self.position[i].div_euclid(SUBPIXELS);
            }
            let (low, high) = camera_bounds(region, i);
            let dest = origin + step;
            let correction = if dest <= low {
                dest - low
            } else if dest >= high - 1 {
                dest - (high - 1)
            } else {
                0
            };
            let pixel = self.position[i].div_euclid(SUBPIXELS);
            self.set_pixel(i, pixel + correction);
            scroll[i] = step - correction;
            if extent.is_some() && dest > low && dest >= high - 1 {
                let pixel = self.position[i].div_euclid(SUBPIXELS);
                let overflow = scroll[i] + origin + pixel + 2 * e - (high + screen);
                if overflow >= 0 {
                    self.set_pixel(i, pixel - overflow);
                }
            }
        }
        (scroll[0], scroll[1])
    }
    /// Obtain the modified scroll for the relative cursor.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `region` The region used by this operation.
    /// - `movement` The movement used by this operation.
    ///
    /// Returns the modified scroll.
    fn modified_scroll(&mut self, camera: Camera, region: Region, movement: Point) -> Point {
        let mut scroll = [0; 2];
        for (i, (origin, delta, screen)) in [
            (camera.x, movement.0, WIDTH as i32 - 1),
            (camera.y, movement.1, HEIGHT as i32 - 1),
        ]
        .into_iter()
        .enumerate()
        {
            let (low, high) = camera_bounds(region, i);
            let mut dest = origin + delta.div_euclid(SUBPIXELS);
            let (minimum, maximum) = match self.mode {
                CursorMode::Ordinary => (0, screen),
                CursorMode::Grid { extent, .. } => {
                    (0, screen - 2 * if i == 0 { extent.0 } else { extent.1 })
                }
            };
            let pixel = self.position[i].div_euclid(SUBPIXELS);
            if dest < low {
                self.set_pixel(i, (pixel + dest - low).max(minimum));
                dest = low;
            }
            if dest >= high {
                self.set_pixel(i, (pixel + dest - high).min(maximum));
                dest = high - 1;
            }
            scroll[i] = dest - origin;
        }
        (scroll[0], scroll[1])
    }
    /// Advance an ordinary or grid controller observation. The caller
    /// applies the returned displacement to the live camera exactly once.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `region` The region used by this operation.
    /// - `mask` The bit mask used to select active bits.
    ///
    /// Returns the step.
    pub fn step(&mut self, camera: Camera, region: Region, mask: u8) -> Observation {
        let mut action = None;
        let mut scripted_step = None;
        let scroll = if !self.mode.grid() && self.scripted.is_some() {
            scripted_step = self.scripted.as_mut().unwrap().consume();
            if scripted_step.is_none() {
                self.scripted = None;
            }
            // In the ordinary callback 5980 consumes the queued request
            // before the normal central-band scroll tail.
            self.auto_scroll(camera, region)
        } else {
            let mut d = mask;
            let mut n = self.speed_for(d);
            let (px, py) = self.point();
            let (mx, my) = (
                (camera.x + px).rem_euclid(32) != 0,
                (camera.y + py).rem_euclid(32) != 0,
            );
            let grid = self.mode.grid();
            if d & 15 == 0 {
                self.speed = SUBPIXELS;
                if grid {
                    d = (if mx { self.previous_direction & 12 } else { 0 })
                        | (if my { self.previous_direction & 3 } else { 0 });
                    if d != 0 {
                        n = self.speed_for(d);
                    }
                }
            }
            if let Some((dx, dy)) = direction(d) {
                let (mut x, mut y) = (dx * n, dy * n);
                if d & 15 != 0 {
                    if grid {
                        if x == 0 && mx {
                            d |= self.previous_direction & 12;
                            x = if self.previous_direction & 8 != 0 {
                                SUBPIXELS
                            } else {
                                d |= 4;
                                -SUBPIXELS
                            };
                        }
                        if y == 0 && my {
                            d |= self.previous_direction & 3;
                            y = if self.previous_direction & 2 != 0 {
                                SUBPIXELS
                            } else {
                                d |= 1;
                                -SUBPIXELS
                            };
                        }
                        self.previous_direction = d;
                    }
                    if d & 32 != 0 {
                        let scroll = self.modified_scroll(camera, region, (x, y));
                        if grid {
                            self.calculate_hover(camera);
                        }
                        return Observation {
                            scroll,
                            hover: self.hover,
                            action: None,
                            scripted_step,
                        };
                    }
                    self.position[0] += x;
                    self.position[1] += y;
                    for i in 0..2 {
                        let pixel = self.position[i].div_euclid(SUBPIXELS);
                        let value = if grid {
                            pixel.max(0)
                        } else {
                            pixel.clamp(0, (if i == 0 { WIDTH } else { HEIGHT }) as i32 - 1)
                        };
                        self.set_pixel(i, value);
                    }
                }
                self.calculate_hover(camera);
                action = Buttons::action(mask);
            }
            self.auto_scroll(camera, region)
        };
        Observation {
            scroll,
            hover: self.hover,
            action,
            scripted_step,
        }
    }
}

/// Obtain the camera bounds for the relative.
///
/// - `region` The region used by this operation.
/// - `axis` The axis used by this operation.
///
/// Returns the camera bounds values in the order shown by the signature.
pub(super) fn camera_bounds(region: Region, axis: usize) -> (i32, i32) {
    let (low, size) = match region {
        Region::Full => (32, 62 * 32),
        Region::Centered => (512, 32 * 32),
    };
    (
        low,
        low + size
            - if axis == 0 {
                WIDTH as i32
            } else {
                HEIGHT as i32
            },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_scroll_preserves_subpixels_and_keeps_a_large_grid_cursor_inside_the_map() {
        let region = Region::Centered;
        let interior = Camera { x: 700, y: 700 };
        let mut cursor = RelativeCursor::new((90, 100));
        let observation = cursor.step(interior, region, 0);
        assert_eq!(observation.scroll, (-1, 0));
        assert_eq!(cursor.point(), (91, 100));
        assert_eq!(cursor.fractions(), (14, 0));

        let (left, right) = camera_bounds(region, 0);
        for (edge, point) in [(left, (70, 100)), (right - 1, (257, 100))] {
            cursor.set_absolute(point);
            let observation = cursor.step(
                Camera {
                    x: edge,
                    ..interior
                },
                region,
                0,
            );
            assert_eq!(observation.scroll, (0, 0));
            assert_eq!(cursor.point(), point);
        }

        let camera = Camera {
            x: right - 1,
            ..interior
        };
        cursor.set_absolute((300, 80));
        cursor.set_mode(
            camera,
            CursorMode::Grid {
                limit: (256, 160),
                extent: (32, 32),
            },
        );
        cursor.set_pixel(0, 300);
        cursor.set_pixel(1, 80);
        let observation = cursor.step(camera, region, 0);
        assert_eq!(observation.scroll, (0, 0));
        assert_eq!(cursor.point(), (256, 80));
    }

    #[test]
    fn out_of_map_and_conflicting_direction_inputs_do_not_publish_a_hover_action() {
        let region = Region::Full;
        let camera = Camera { x: 640, y: 640 };
        let mut cursor = RelativeCursor::new((160, 96));
        let valid = cursor.step(camera, region, 0).hover;
        assert!(valid.is_some());
        let conflicted = cursor.step(camera, region, 3 | 64);
        assert_eq!(conflicted.hover, valid);
        assert_eq!(conflicted.action, None);
        cursor.set_absolute((-800, 96));
        assert_eq!(cursor.step(camera, region, 0).hover, None);
    }

    #[test]
    fn ordinary_cursor_reaches_both_map_corners() {
        let region = Region::Full;
        let (x, right) = camera_bounds(region, 0);
        let (y, bottom) = camera_bounds(region, 1);
        for (camera, mask, corner) in [
            (Camera { x, y }, 5, (0, 0)),
            (
                Camera {
                    x: right - 1,
                    y: bottom - 1,
                },
                10,
                (319, 223),
            ),
        ] {
            let mut cursor = RelativeCursor::new((160, 112));
            for _ in 0..160 {
                cursor.step(camera, region, mask);
            }
            assert_eq!(cursor.point(), corner);
            assert_eq!(cursor.hover(), camera.cell(corner.0, corner.1));
        }
    }

    #[test]
    fn modified_pan_clamps_both_camera_edges_and_keeps_the_pointer_within_its_mode() {
        let region = Region::Centered;
        let (left, _) = camera_bounds(region, 0);
        let (_, bottom) = camera_bounds(region, 1);
        let camera = Camera {
            x: left + 1,
            y: bottom - 2,
        };
        let mut cursor = RelativeCursor::new((1, 222));
        let observation = cursor.step(camera, region, 32 | 6);
        assert_eq!(observation.scroll, (-1, 1));
        assert_eq!(cursor.point(), (0, 223));
        assert_eq!(cursor.pan_remaining(), 59);
        assert_eq!(observation.action, None);

        cursor.set_absolute((3, 221));
        cursor.set_mode(
            camera,
            CursorMode::Grid {
                limit: (256, 160),
                extent: (32, 16),
            },
        );
        cursor.set_pixel(0, 3);
        cursor.set_pixel(1, 221);
        let observation = cursor.step(camera, region, 32 | 6);
        assert_eq!(observation.scroll, (-1, 1));
        assert_eq!(cursor.point(), (0, HEIGHT as i32 - 1 - 32));
        assert!(observation.hover.is_some());
    }

    #[test]
    fn a_grid_cursor_finishes_misaligned_axes_even_during_an_orthogonal_request() {
        let region = Region::Full;
        let camera = Camera { x: 640, y: 640 };
        let mut cursor = RelativeCursor::new((160, 96));
        cursor.set_mode(
            camera,
            CursorMode::Grid {
                limit: (256, 192),
                extent: (16, 16),
            },
        );
        cursor.set_pixel(0, 161);
        cursor.previous_direction = 8;
        let first = cursor.step(camera, region, 1);
        assert_eq!(first.scroll, (0, 0));
        assert_eq!(cursor.previous_direction(), 9);
        assert_eq!(cursor.point(), (162, 94));
        assert!(cursor.fractions().1 > 0);
        assert!(cursor.speed() > SUBPIXELS);

        cursor.set_pixel(1, 99);
        cursor.previous_direction = 2;
        let second = cursor.step(camera, region, 8);
        assert_eq!(second.scroll, (0, 0));
        assert_eq!(cursor.previous_direction(), 10);
        assert_eq!(cursor.point().1, 100);

        cursor.previous_direction = 0;
        let before = cursor.point().1;
        cursor.step(camera, region, 8);
        assert_eq!(cursor.previous_direction(), 9);
        assert_eq!(cursor.point().1, before - 1);

        cursor.set_pixel(0, 161);
        cursor.previous_direction = 0;
        cursor.step(camera, region, 1);
        assert_eq!(cursor.previous_direction(), 5);
        assert_eq!(cursor.point().0, 160);
    }

    #[test]
    fn scripted_displacement_defers_actions_and_keeps_edge_scrolling_active() {
        let region = Region::Full;
        let camera = Camera { x: 640, y: 640 };
        let mut cursor = RelativeCursor::new((113, 151));
        cursor.queue_displacement((23, -20));
        let first = cursor.step(camera, region, 64);
        assert_eq!(first.scripted_step, Some((16, -16)));
        assert_eq!(first.scroll, (-1, 1));
        assert_eq!(first.action, None);
        let second = cursor.step(camera, region, 64);
        assert_eq!(second.scripted_step, Some((7, -4)));
        assert_eq!(second.action, None);
        let end = cursor.step(camera, region, 64);
        assert_eq!(end.scripted_step, None);
        assert_eq!(end.action, None);
        assert_eq!(cursor.step(camera, region, 64).action, Some(Button::A));
    }
}
