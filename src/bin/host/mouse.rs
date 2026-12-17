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
    group: MouseGroup,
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
        self.mouse.group.reconcile(world, &mut self.control);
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
        let camera = scene.sprites().camera;
        let extended = self.renderer.view;
        let project = |(x, y): Point| {
            if let Some(v) = extended {
                let (x, y) = v.project((x.into(), y.into()));
                vec2(x as f32, y as f32)
            } else {
                vec2(
                    view.left + (x - camera.x) as f32 * view.scale,
                    view.top + (y - camera.y) as f32 * view.scale,
                )
            }
        };
        let color = Color::new(0.4, 1., 0.45, 1.);
        if self.mouse.group.members().len() > 1 {
            for &id in self.mouse.group.members() {
                if let Some(pos) = self.simulation.world().unit(id).and_then(|u| u.position()) {
                    let x = pos.x / 8;
                    let y = pos.y / 8;
                    let p = project((x - 12, y - 12));
                    let q = project((x + 12, y + 12));
                    let visible = extended.map_or_else(
                        || {
                            (0..WIDTH as i32).contains(&(x - camera.x))
                                && (0..HEIGHT as i32).contains(&(y - camera.y))
                        },
                        |v| v.world(v.project((x.into(), y.into()))).is_some(),
                    );
                    if !visible {
                        continue;
                    }
                    draw_rectangle_lines(p.x, p.y, q.x - p.x, q.y - p.y, 2., color);
                }
            }
        }
        if let (Some((start, _)), Some(end)) = (self.mouse.drag, view.window_mouse) {
            let p = project(start);
            draw_rectangle_lines(
                p.x.min(end.x),
                p.y.min(end.y),
                (p.x - end.x).abs(),
                (p.y - end.y).abs(),
                2.,
                color,
            );
        }
    }
}
