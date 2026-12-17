//! Sample pointer gestures in the displayed view and consume them on simulation ticks.
use super::*;
use openburseg::{
    mission::Cell,
    world::control::{MouseGroup, Selection},
};
use std::collections::VecDeque;

type Point = (i32, i32);

enum Gesture {
    Select(Cell),
    Box(Point, Point),
    Order(Cell),
}

#[derive(Default)]
pub(super) struct BattleMouse {
    drag: Option<(Point, Vec2)>,
    pending: VecDeque<Gesture>,
    pub(super) group: MouseGroup,
}

impl BattleMouse {
    pub(super) fn cancel(&mut self) {
        self.drag = None;
        self.pending.clear();
    }

    fn sample(&mut self, hit: Option<(Point, Vec2)>, primary: bool, secondary: bool, held: bool) {
        if secondary {
            self.drag = None;
            if let Some((point, _)) = hit {
                self.pending.push_back(Gesture::Order(cell(point)));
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
                    Gesture::Select(cell(start))
                });
            }
        }
    }
}

fn cell((x, y): Point) -> Cell {
    Cell {
        x: (x / 32) as u8,
        y: (y / 32) as u8,
    }
}

impl Host {
    pub(super) fn action_buttons(&self) -> (MouseButton, MouseButton) {
        if self.settings.left_hand() {
            (MouseButton::Right, MouseButton::Left)
        } else {
            (MouseButton::Left, MouseButton::Right)
        }
    }

    pub(super) fn modern_field(&self) -> bool {
        let world = self.simulation.world();
        self.settings.modern_mouse()
            && self.control.ready_placement(world).is_none()
            && world.palace.targeting.is_none()
            && self.control.panel.is_none()
    }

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

    /// Building interactions still need the normal panel dispatch and its wait state.
    pub(super) fn dispatch_mouse(&mut self) -> Option<Input> {
        let world = self.simulation.world_mut()?;
        let gesture = self.mouse.pending.pop_front()?;
        let previous = self.control.selection;
        match gesture {
            Gesture::Select(c) => {
                if let Some(input) =
                    self.mouse
                        .group
                        .click(&self.assets, world, &mut self.control, c)
                {
                    return Some(input);
                }
            }
            Gesture::Box(a, b) => self.mouse.group.rectangle(world, &mut self.control, a, b),
            // Keep quick production available when a structure has focus.
            Gesture::Order(_) if matches!(previous, Some(Selection::Building(_))) => {
                return Some(Input::B);
            }
            Gesture::Order(c) => {
                if let Err(error) =
                    self.mouse
                        .group
                        .order(&self.assets, world, &mut self.control, c)
                {
                    eprintln!("OpenBurseg mouse order: {error}");
                }
            }
        }
        self.sprite_frames
            .observe_cursor_action(previous, self.control.selection);
        None
    }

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
