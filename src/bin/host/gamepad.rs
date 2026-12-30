//! One gamepad sample per display frame, shared by startup and mission input.

use std::cell::Cell;

/// Directions and B/A share the game's layout. Bits 5 and 7 control zoom.
/// Bits 8 and 9 hold Y and Start. Bits 10 through 13 carry the right stick. Bits 14 and 15 are LB and RB. Bit 16 holds X.
#[derive(Clone, Copy, Default)]
struct Sample {
    /// Current physical buttons.
    held: u32,
    /// Rising edges for menus and actions between simulation ticks.
    pressed: u32,
    /// Signed change in percentage points this frame.
    zoom_delta: f64,
    /// Unfinished portion of the minimum four-point tap.
    tap_left: f64,
}

thread_local! {
    static FRAME: Cell<Sample> = Cell::default();
}

/// Read connected controllers and release stale buttons on disconnect.
pub(super) fn poll() {
    update(read(), super::get_frame_time());
}

/// Keep one rising edge for each new button.
/// - `held` Current physical button mask.
/// - `elapsed` Seconds since the last frame.
fn update(held: u32, elapsed: f32) {
    let last = FRAME.get();
    let direction = |mask: u32| f64::from(mask & 128 != 0) - f64::from(mask & 32 != 0);
    let zoom = direction(held);
    // A tap covers four percentage points in 80 ms. Continuing to hold
    // maintains that speed, without a delay or a second discrete step.
    let travel = 50. * f64::from(elapsed.max(0.).min(0.05));
    let remaining = if held & 160 == 160 {
        0.
    } else if zoom != 0. && zoom != direction(last.held) {
        zoom * 4.
    } else {
        last.tap_left
    };
    let tap_delta = remaining.clamp(-travel, travel);
    let zoom_delta = if zoom == 0. { tap_delta } else { zoom * travel };
    FRAME.set(Sample {
        held,
        pressed: held & !last.held,
        zoom_delta,
        tap_left: remaining - tap_delta,
    });
}

/// Returns whether a new controller input occurred, including unbound buttons.
pub(super) fn any_pressed() -> bool {
    FRAME.get().pressed != 0
}

/// Returns directions and actions without exposing triggers as menu buttons.
/// - `pressed` Select new presses instead of held buttons.
pub(super) fn buttons(pressed: bool) -> u8 {
    let sample = FRAME.get();
    let mask = if pressed { sample.pressed } else { sample.held };
    (mask as u8 & 0x5f) | (u8::from(mask & 512 != 0) << 7)
}

/// Returns the right stick as camera directions, independent of the cursor.
pub(super) fn pan() -> u8 {
    ((FRAME.get().held >> 10) & 15) as u8
}

/// Returns the direction of a new shoulder press, ignoring simultaneous edges.
pub(super) fn cycle_forward() -> Option<bool> {
    match (FRAME.get().pressed >> 14) & 3 {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}

/// Returns whether Y was pressed on this frame.
pub(super) fn return_to_base() -> bool {
    FRAME.get().pressed & 0x100 != 0
}

/// Returns whether X was pressed on this frame.
pub(super) fn recall_selection() -> bool {
    FRAME.get().pressed & (1 << 16) != 0
}

/// Returns the fractional change in zoom for this frame in percentage points.
pub(super) fn zoom() -> f64 {
    FRAME.get().zoom_delta
}

/// Convert left stick axes (positive Y up) into the same bits as WASD.
/// - `x` Horizontal deflection.
/// - `y` Vertical deflection.
/// Returns independent directions so diagonals remain possible.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
fn stick(x: f32, y: f32) -> u8 {
    u8::from(y > 0.4) | u8::from(y < -0.4) << 1 | u8::from(x < -0.4) << 2 | u8::from(x > 0.4) << 3
}

/// Translate the DualShock 4 HID controls when the macOS mapping omits L2/R2.
/// - `code` HID usage page and usage packed by gilrs.
/// - `value` Normalized trigger travel, from zero to one.
/// Returns the private zoom bit for an active trigger.
#[cfg(any(test, target_os = "macos"))]
fn dualshock_trigger(code: u32, value: f32) -> u16 {
    // Generic Desktop Rx/Ry axes and the accompanying digital buttons 7/8.
    match code {
        0x0001_0033 | 0x0009_0007 if value >= 0.35 => 32,
        0x0001_0034 | 0x0009_0008 if value >= 0.35 => 128,
        _ => 0,
    }
}

/// Read the analog and digital trigger reports of Sony's USB and Bluetooth pads.
/// - `pad` Connected gamepad with its most recent HID reports.
/// Returns zero for other devices so their right stick cannot change zoom.
#[cfg(all(not(test), target_os = "macos"))]
fn dualshock_zoom(pad: &gilrs::Gamepad<'_>) -> u16 {
    if pad.vendor_id() != Some(0x054c)
        || !matches!(pad.product_id(), Some(0x05c4 | 0x09cc | 0x0ba0))
    {
        return 0;
    }
    let state = pad.state();
    let buttons = state.buttons().fold(0, |bits, (code, data)| {
        bits | dualshock_trigger(code.into_u32(), data.value())
    });
    state.axes().fold(buttons, |bits, (code, data)| {
        bits | dualshock_trigger(code.into_u32(), (data.value() + 1.) * 0.5)
    })
}

/// Returns the combined state after draining hotplug and input events.
#[cfg(all(
    not(test),
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
fn read() -> u32 {
    use gilrs::{Axis, Button, Gilrs};
    use std::cell::RefCell;
    thread_local! {
        static INPUT: RefCell<Option<Gilrs>> = RefCell::new(Gilrs::new().map_err(|error| {
            eprintln!("Gamepad input unavailable: {error}");
        }).ok());
    }
    INPUT.with_borrow_mut(|input| {
        let Some(input) = input else { return 0 };
        while input.next_event().is_some() {}
        input.gamepads().fold(0, |mask, (_, pad)| {
            let directions = stick(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY));
            let pan = stick(pad.value(Axis::RightStickX), pad.value(Axis::RightStickY));
            let mask = mask
                | (u32::from(pan) << 10)
                | (u32::from(pad.is_pressed(Button::LeftTrigger)) << 14)
                | (u32::from(pad.is_pressed(Button::RightTrigger)) << 15)
                | (u32::from(pad.is_pressed(Button::West)) << 16);
            let mask = [
                Button::Select,
                Button::LeftThumb,
                Button::RightThumb,
                Button::Mode,
                Button::C,
                Button::Z,
            ]
            .into_iter()
            .enumerate()
            .fold(mask, |bits, (i, key)| {
                bits | (u32::from(pad.is_pressed(key)) << (17 + i))
            });
            #[cfg(target_os = "macos")]
            let mask = mask | u32::from(dualshock_zoom(&pad));
            let keys = [
                Button::DPadUp,
                Button::DPadDown,
                Button::DPadLeft,
                Button::DPadRight,
                Button::East,
                Button::LeftTrigger2,
                Button::South,
                Button::RightTrigger2,
                Button::North,
                Button::Start,
            ];
            keys.into_iter()
                .enumerate()
                .fold(mask | u32::from(directions), |bits, (i, key)| {
                    let analog = matches!(key, Button::LeftTrigger2 | Button::RightTrigger2)
                        && pad
                            .button_data(key)
                            .is_some_and(|data| data.value() >= 0.35);
                    bits | (u32::from(analog || pad.is_pressed(key)) << i)
                })
        })
    })
}

/// Returns the standard gamepad mask supplied by the browser plugin.
#[cfg(all(not(test), target_arch = "wasm32"))]
fn read() -> u32 {
    #[link(wasm_import_module = "env")]
    #[allow(unsafe_code, reason = "Browser env ABI")]
    // SAFETY: the bundled plugin exchanges only scalar values and takes no pointers.
    unsafe extern "C" {
        /// Returns the current browser controller mask.
        safe fn openburseg_gamepad() -> u32;
    }
    openburseg_gamepad()
}

/// Returns simulated input in host tests and neutral input on other targets.
#[cfg(any(
    test,
    not(any(
        target_os = "macos",
        target_os = "linux",
        target_os = "windows",
        target_arch = "wasm32"
    ))
))]
fn read() -> u32 {
    #[cfg(test)]
    return crate::graphics::gamepad();
    #[cfg(not(test))]
    0
}

#[cfg(test)]
mod tests {
    use super::super::{gameplay_actions, gameplay_directions, modal_buttons, KeyCode};
    use super::*;

    #[test]
    fn stick_and_dpad_share_cursor_and_menu_directions_without_direct_pan() {
        assert_eq!(stick(0.39, -0.4), 0);
        assert_eq!(stick(-0.8, -0.7), 6);
        let pan = [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right];
        for mask in [stick(0.8, 0.8), 1, 2, 4, 8] {
            update(u32::from(mask), 0.02);
            assert_eq!(super::super::cursor_directions(), mask);
            assert_eq!(gameplay_directions(pan), 0);
            assert_eq!(modal_buttons(true, false), mask);
            update(u32::from(mask), 0.02);
            assert_eq!(modal_buttons(true, false), 0);
            assert_eq!(modal_buttons(false, false), mask);
            poll();
            assert_eq!(super::super::cursor_directions(), 0);
        }
    }

    #[test]
    fn actions_work_outside_window_and_triggers_never_press_start() {
        for (trigger, action, step) in [(128, 64, 1), (32, 16, -1), (160, 0, 0)] {
            update(u32::from(trigger | action), 0.02);
            assert!((zoom() - f64::from(step)).abs() < 1e-6);
            assert_eq!(modal_buttons(true, false), action & 64);
            let options = Some(openburseg::pause::Screen::Options);
            let menu = super::super::menu_buttons(true, false, options);
            assert_eq!(menu, if action == 16 { 128 } else { action });
            assert_eq!(gameplay_actions(true), action);
            update(u32::from(trigger | action), 0.02);
            assert!((zoom() - f64::from(step)).abs() < 1e-6);
            assert_eq!(gameplay_actions(true), 0);
            assert_eq!(gameplay_actions(false), action);
            poll();
            assert_eq!(buttons(false), 0);
        }
    }

    /// Exercise the same fractional projection used by the graphical host.
    fn trigger_view() -> impl FnMut(u16, f32) -> f64 {
        use super::super::renderer::zoom::{projection, WheelInput, ZoomDelta};
        use openburseg::{mission::Region, pause::Graphics, presentation::live::view::Mode};
        let mut display = Graphics::default();
        let mut wheel = WheelInput::default();
        move |mask, dt| {
            update(u32::from(mask), dt);
            let view = projection(
                &mut display,
                &mut wheel,
                ZoomDelta::Trigger(zoom()),
                (960., 672.),
                1.,
                Region::Full,
                None,
            )
            .unwrap();
            let Mode::Extended(scale) = view.mode else {
                panic!("expected Extended view")
            };
            scale * 100. / 3.
        }
    }

    #[test]
    fn dualshock_tap_finishes_one_smooth_step_after_release() {
        let mut project = trigger_view();
        let left = dualshock_trigger(0x0001_0033, 0.48);
        let right = dualshock_trigger(0x0001_0034, 0.52);
        assert_eq!(dualshock_trigger(0x0009_0007, 1.), left);
        assert_eq!(dualshock_trigger(0x0009_0008, 1.), right);
        assert_eq!(dualshock_trigger(0x0001_0033, 0.05), 0);
        assert_eq!(dualshock_trigger(0x0001_0032, 1.), 0);
        for (mask, expected) in [
            (left, 99.),
            (0, 98.),
            (0, 97.),
            (0, 96.),
            (0, 96.),
            (right, 97.),
            (0, 98.),
            (0, 99.),
            (0, 100.),
        ] {
            assert!((project(mask, 0.02) - expected).abs() < 1e-5);
        }
    }

    #[test]
    fn held_zoom_moves_every_frame_and_reverses_without_a_jump() {
        for fps in [30, 60, 120] {
            let mut project = trigger_view();
            let dt = 1. / fps as f32;
            let mut previous = project(0, dt);
            for _ in 0..fps {
                let scale = project(32, dt);
                assert!((previous - scale - 50. / fps as f64).abs() < 1e-5);
                previous = scale;
            }
            assert!((previous - 50.).abs() < 1e-5);
            assert_eq!(project(0, dt), previous);
            let inward = project(128, dt);
            assert!(inward > previous);
            assert!((project(32, dt) - previous).abs() < 1e-5);
            assert!((project(160, dt) - previous).abs() < 1e-5);
            assert!((project(0, dt) - previous).abs() < 1e-5);
        }
    }
}
