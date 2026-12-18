//! In-memory graphics and input for driving the native host one frame at a time.

pub(super) use macroquad::prelude::{
    vec2, Color, DrawTextureParams, FilterMode, KeyCode, MouseButton, Vec2, BLACK, WHITE,
};
use std::{
    cell::{Cell, RefCell},
    future::{poll_fn, Future},
    pin::Pin,
    task::{Context, Poll, Waker},
};

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub elapsed: f32,
    pub window: (f32, f32),
    pub mouse: (f32, f32),
    pub gamepad: u32,
    pub keys: &'static [KeyCode],
    pub text: &'static str,
    pub buttons: &'static [MouseButton],
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            elapsed: 0.020,
            window: (960.0, 672.0),
            mouse: (-1.0, -1.0),
            gamepad: 0,
            keys: &[],
            text: "",
            buttons: &[],
        }
    }
}

#[derive(Debug)]
pub(super) struct Draw {
    pub pixels: Vec<u8>,
    pub position: (f32, f32),
    pub size: (f32, f32),
}

#[derive(Default)]
struct State {
    time: f64,
    frame: Frame,
    previous: Frame,
    draw: Option<Draw>,
    mouse_visible: bool,
    pointer: Option<(Vec2, bool)>,
    outline: Vec<([f32; 4], Color)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub(super) fn step<F: Future>(task: Pin<&mut F>, frame: Frame) -> (Poll<F::Output>, Option<Draw>) {
    STATE.with_borrow_mut(|state| {
        state.outline.clear();
        state.previous = state.frame;
        state.frame = frame;
        state.draw = None;
    });
    let result = task.poll(&mut Context::from_waker(Waker::noop()));
    let draw = STATE.with_borrow_mut(|state| state.draw.take());
    (result, draw)
}

pub(super) struct Texture2D {
    pixels: RefCell<Vec<u8>>,
    uploads: Cell<usize>,
}

impl Texture2D {
    pub fn from_rgba8(width: u16, height: u16, bytes: &[u8]) -> Self {
        let texture = Self {
            pixels: RefCell::new(Vec::new()),
            uploads: Cell::new(0),
        };
        texture.update_from_bytes(u32::from(width), u32::from(height), bytes);
        texture
    }

    pub fn update_from_bytes(&self, width: u32, height: u32, bytes: &[u8]) {
        assert_eq!(bytes.len(), width as usize * height as usize * 4);
        self.uploads.set(self.uploads.get() + 1);
        let mut pixels = self.pixels.borrow_mut();
        pixels.clear();
        pixels.extend_from_slice(bytes);
    }

    pub(super) fn upload_count(&self) -> usize {
        self.uploads.get()
    }

    pub fn set_filter(&self, mode: FilterMode) {
        assert!(matches!(mode, FilterMode::Nearest));
    }
}

pub(super) fn draw_texture_ex(
    texture: &Texture2D,
    x: f32,
    y: f32,
    _tint: Color,
    params: DrawTextureParams,
) {
    let size = params.dest_size.unwrap();
    STATE.with_borrow_mut(|state| {
        state.draw = Some(Draw {
            pixels: texture.pixels.borrow().clone(),
            position: (x, y),
            size: (size.x, size.y),
        });
    });
}

pub(super) fn clear_background(_color: Color) {
    STATE.with_borrow_mut(|state| state.draw = None);
}

pub(super) fn show_mouse(visible: bool) {
    STATE.with_borrow_mut(|state| {
        state.mouse_visible = visible;
        state.pointer = None;
    });
}

pub(super) fn mouse_visible() -> bool {
    STATE.with_borrow(|state| state.mouse_visible)
}

pub(super) fn draw_triangle(first: Vec2, _second: Vec2, _third: Vec2, color: Color) {
    STATE.with_borrow_mut(|state| {
        let (_, white) = state.pointer.get_or_insert((first, false));
        *white |= color == WHITE;
    });
}

pub(super) fn white_pointer_tip() -> Option<(f32, f32)> {
    STATE.with_borrow(|state| {
        state
            .pointer
            .filter(|(_, white)| *white)
            .map(|(tip, _)| (tip.x, tip.y))
    })
}

pub(super) async fn next_frame() {
    let mut yielded = false;
    poll_fn(|cx| {
        if std::mem::replace(&mut yielded, true) {
            Poll::Ready(())
        } else {
            STATE.with_borrow_mut(|state| state.time += f64::from(state.frame.elapsed));
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await;
}

pub(super) fn get_time() -> f64 {
    STATE.with_borrow(|state| state.time)
}

pub(super) fn get_frame_time() -> f32 {
    STATE.with_borrow(|state| state.frame.elapsed)
}

pub(super) fn get_char_pressed() -> Option<char> {
    STATE.with_borrow_mut(|state| {
        let character = state.frame.text.chars().next()?;
        state.frame.text = &state.frame.text[character.len_utf8()..];
        Some(character)
    })
}

pub(super) fn screen_width() -> f32 {
    STATE.with_borrow(|state| state.frame.window.0)
}

pub(super) fn screen_height() -> f32 {
    STATE.with_borrow(|state| state.frame.window.1)
}

pub(super) fn mouse_position() -> (f32, f32) {
    STATE.with_borrow(|state| state.frame.mouse)
}

pub(super) fn gamepad() -> u32 {
    STATE.with_borrow(|state| state.frame.gamepad)
}

pub(super) fn is_key_down(key: KeyCode) -> bool {
    STATE.with_borrow(|state| state.frame.keys.contains(&key))
}

pub(super) fn is_key_pressed(key: KeyCode) -> bool {
    STATE
        .with_borrow(|state| state.frame.keys.contains(&key) && !state.previous.keys.contains(&key))
}

pub(super) fn is_mouse_button_down(button: MouseButton) -> bool {
    STATE.with_borrow(|state| state.frame.buttons.contains(&button))
}

pub(super) fn is_mouse_button_pressed(button: MouseButton) -> bool {
    STATE.with_borrow(|state| {
        state.frame.buttons.contains(&button) && !state.previous.buttons.contains(&button)
    })
}

pub(super) fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, ink: Color) {
    STATE.with_borrow_mut(|state| state.outline.push(([x, y, w, h], ink)));
}

pub(super) fn outline() -> Vec<([f32; 4], Color)> {
    STATE.with_borrow(|state| state.outline.clone())
}
