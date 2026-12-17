//! One gamepad sample per display frame, shared by startup and mission input.

use std::cell::Cell;

/// Directions and B/A share the game's layout. Bits 5 and 7 control zoom.
/// Bits 8 and 9 hold Y and Start. Bits 10 through 13 carry the right stick.
#[derive(Clone, Copy, Default)]
struct Sample {
    /// Current physical buttons.
    held: u16,
    /// Rising edges for menus and actions between simulation ticks.
    pressed: u16,
    /// Signed step for this frame only, independent of mouse-wheel input.
    zoom_step: i8,
    /// Seconds until the next held trigger step.
    zoom_wait: f32,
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
fn update(held: u16, elapsed: f32) {
    let last = FRAME.get();
    let direction = |mask: u16| i8::from(mask & 128 != 0) - i8::from(mask & 32 != 0);
    let zoom = direction(held);
    // One immediate step for a tap. Preserve fractional frame time on repeats,
    // but never replay an entire stall when the game regains focus.
    let (zoom_step, zoom_wait) = if zoom == 0 {
        (0, 0.)
    } else if zoom != direction(last.held) {
        (zoom, 0.20)
    } else {
        let remaining = last.zoom_wait - elapsed.clamp(0., 0.08);
        if remaining <= 0. {
            (zoom, remaining + 0.08)
        } else {
            (0, remaining)
        }
    };
    FRAME.set(Sample {
        held,
        pressed: held & !last.held,
        zoom_step,
        zoom_wait,
    });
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

/// Returns whether Y was pressed on this frame.
pub(super) fn return_to_base() -> bool {
    FRAME.get().pressed & 0x100 != 0
}

/// Returns the current zoom step, including timed repeats for held triggers.
pub(super) fn zoom() -> i8 {
    FRAME.get().zoom_step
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
fn read() -> u16 {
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
            let mask = mask | (u16::from(pan) << 10);
            #[cfg(target_os = "macos")]
            let mask = mask | dualshock_zoom(&pad);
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
                .fold(mask | u16::from(directions), |bits, (i, key)| {
                    let analog = matches!(key, Button::LeftTrigger2 | Button::RightTrigger2)
                        && pad
                            .button_data(key)
                            .is_some_and(|data| data.value() >= 0.35);
                    bits | (u16::from(analog || pad.is_pressed(key)) << i)
                })
        })
    })
}

/// Returns the standard gamepad mask supplied by the browser plugin.
#[cfg(all(not(test), target_arch = "wasm32"))]
fn read() -> u16 {
    extern "C" {
        /// Returns the current browser controller mask.
        fn openburseg_gamepad() -> u32;
    }
    // SAFETY: The bundled plugin takes no pointers and returns an integer mask.
    unsafe { openburseg_gamepad() as u16 }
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
fn read() -> u16 {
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
            update(u16::from(mask), 0.02);
            assert_eq!(super::super::cursor_directions(), mask);
            assert_eq!(gameplay_directions(pan), 0);
            assert_eq!(modal_buttons(true, false), mask);
            update(u16::from(mask), 0.02);
            assert_eq!(modal_buttons(true, false), 0);
            assert_eq!(modal_buttons(false, false), mask);
            poll();
            assert_eq!(super::super::cursor_directions(), 0);
        }
    }

    #[test]
    fn actions_work_outside_window_and_triggers_never_press_start() {
        for (trigger, action, step) in [(128, 64, 1), (32, 16, -1), (160, 0, 0)] {
            update(u16::from(trigger | action), 0.02);
            assert_eq!(zoom(), step);
            assert_eq!(modal_buttons(true, false), action & 64);
            let options = Some(openburseg::pause::Screen::Options);
            let menu = super::super::menu_buttons(true, false, options);
            assert_eq!(menu, if action == 16 { 128 } else { action });
            assert_eq!(gameplay_actions(true), action);
            update(u16::from(trigger | action), 0.02);
            assert_eq!(zoom(), 0);
            assert_eq!(gameplay_actions(true), 0);
            assert_eq!(gameplay_actions(false), action);
            poll();
            assert_eq!(buttons(false), 0);
        }
    }

    #[test]
    fn dualshock_analog_taps_step_the_extended_projection() {
        use super::super::renderer::zoom::{projection, WheelInput};
        use openburseg::{mission::Region, pause::Graphics};
        let mut display = Graphics::default();
        let mut wheel = WheelInput::default();
        let mut project = |mask| {
            update(mask, 0.02);
            projection(
                &mut display,
                &mut wheel,
                f32::from(zoom()),
                (960., 672.),
                1.,
                Region::Full,
                None,
            )
            .unwrap();
            display.zoom
        };
        let initial = project(0);
        let left = dualshock_trigger(0x0001_0033, 0.48);
        let right = dualshock_trigger(0x0001_0034, 0.52);
        let smaller = project(left);
        assert!(smaller < initial);
        assert_eq!(project(left), smaller);
        assert_eq!(project(0), smaller);
        assert_eq!(project(right), initial);
        assert_eq!(dualshock_trigger(0x0009_0007, 1.), left);
        assert_eq!(dualshock_trigger(0x0009_0008, 1.), right);
        assert_eq!(dualshock_trigger(0x0001_0033, 0.05), 0);
        assert_eq!(dualshock_trigger(0x0001_0032, 1.), 0);
        update(0, 0.02);
    }

    #[test]
    fn held_triggers_repeat_by_elapsed_time_and_stop_on_release() {
        for (trigger, step) in [(32, -1), (128, 1)] {
            for fps in [30, 60, 120] {
                let dt = 1.0 / fps as f32;
                update(0, dt);
                update(trigger, dt);
                assert_eq!(zoom(), step);
                let mut total = zoom();
                for frame in 1..=fps {
                    update(trigger, dt);
                    if frame < fps / 5 {
                        assert_eq!(zoom(), 0);
                    }
                    total += zoom();
                }
                assert!((11..=12).contains(&(total * step)));
                update(160, dt);
                assert_eq!(zoom(), 0);
                update(trigger ^ 160, dt);
                assert_eq!(zoom(), -step);
                update(0, dt);
                assert_eq!(zoom(), 0);
            }
        }
    }
}
