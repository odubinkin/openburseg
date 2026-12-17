//! Sample pointer gestures in the displayed view and consume them on simulation ticks.
use super::*;
use openburseg::{mission::Cell, world::control::MouseGroup};
use std::collections::VecDeque;

/// A point in battlefield pixels.
type Point = (i32, i32);

/// A completed mouse gesture waiting for a simulation tick.
enum Gesture {
    /// Select or issue a contextual order at the primary press cell.
    Click(Cell),
    /// Select units between the press and release points.
    Box(Point, Point),
    /// Cancel the current action or selection.
    Cancel,
}

/// Host-side mouse input for Modern battlefield controls.
#[derive(Default)]
pub(super) struct BattleMouse {
    /// Press origin in battlefield pixels and window coordinates.
    drag: Option<(Point, Vec2)>,
    /// Completed gestures in the order they were sampled.
    pending: VecDeque<Gesture>,
    /// Unit selection used for contextual orders.
    pub(super) group: MouseGroup,
}

impl BattleMouse {
    /// Clear any unfinished drag and queued gestures.
    pub(super) fn cancel(&mut self) {
        self.drag = None;
        self.pending.clear();
    }

    /// Track a press or queue the completed gesture.
    ///
    /// - `hit` Optional pointer hit in battlefield and window coordinates.
    /// - `primary` Whether the primary button was just pressed.
    /// - `secondary` Whether the secondary button was just pressed.
    /// - `held` Whether the primary button remains down.
    fn sample(&mut self, hit: Option<(Point, Vec2)>, primary: bool, secondary: bool, held: bool) {
        if secondary {
            let dragging = self.drag.is_some();
            self.cancel();
            if !dragging {
                self.pending.push_back(Gesture::Cancel);
            }
            return;
        }
        if primary {
            self.drag = hit;
        }
        if !held {
            if let (Some((start, press)), Some((end, release))) = (self.drag.take(), hit) {
                self.pending.push_back(if press.distance(release) >= 4. {
                    Gesture::Box(start, end)
                } else {
                    Gesture::Click(cell(start))
                });
            }
        }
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

impl Host {
    /// Resolve the physical buttons from the current handedness setting.
    ///
    /// Returns the primary and secondary buttons in that order.
    pub(super) fn action_buttons(&self) -> (MouseButton, MouseButton) {
        if self.settings.left_hand() {
            (MouseButton::Right, MouseButton::Left)
        } else {
            (MouseButton::Left, MouseButton::Right)
        }
    }

    /// Determine whether Modern mouse gestures own battlefield input.
    ///
    /// Returns whether Modern controls are enabled and no placement, palace targeting or panel has focus.
    pub(super) fn modern_field(&self) -> bool {
        let world = self.simulation.world();
        self.settings.modern_mouse()
            && self.control.ready_placement(world).is_none()
            && world.palace.targeting.is_none()
            && self.control.panel.is_none()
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
        let hit = view
            .window_mouse
            .filter(|_| view.mouse_inside)
            .and_then(|p| {
                if let Some(project) = self.renderer.view {
                    let (x, y) = project.world((p.x.into(), p.y.into()))?;
                    if !(0.0..2048.).contains(&x) || !(0.0..2048.).contains(&y) {
                        return None;
                    }
                    return Some(((x as i32, y as i32), p));
                }
                let (x, y) = view.mouse?;
                camera.cell(x, y)?;
                Some(((camera.x + x, camera.y + y), p))
            });
        let held = is_mouse_button_down(self.action_buttons().0);
        self.mouse.sample(hit, primary, secondary, held);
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
                match self.mouse.group.click(&self.assets, world, &mut self.control, c) {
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

    /// Paint the selection box for an active gesture.
    ///
    /// - `view` Current pointer and Classic picture mapping.
    pub(super) fn draw_mouse_selection(&self, view: FrameView) {
        if !self.modern_field() {
            return;
        }
        let Some(scene) = self.renderer.presented.as_ref() else {
            return;
        };
        let (Some((start, _)), Some(end)) = (self.mouse.drag, view.window_mouse) else {
            return;
        };
        let (anchor, ui, dpi) = if let Some(v) = self.renderer.view {
            (v.project((start.0.into(), start.1.into())), v.ui, v.dpi)
        } else {
            let camera = scene.sprites().camera;
            let x = view.left + (start.0 - camera.x) as f32 * view.scale;
            let y = view.top + (start.1 - camera.y) as f32 * view.scale;
            #[cfg(not(test))]
            let dpi = f64::from(screen_dpi_scale());
            #[cfg(test)]
            let dpi = 1.;
            ((x.into(), y.into()), view.scale.into(), dpi)
        };
        let outline = live::view::RadarOutline::drag(anchor, (end.x.into(), end.y.into()), ui, dpi);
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
    }
}
