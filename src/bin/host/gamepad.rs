//! One gamepad sample per display frame, shared by startup and mission input.

use std::cell::Cell;

/// Directions and B/A share the game's layout. Bits 5 and 7 control zoom.
/// Bit 8 is the top face button and stays outside the legacy controller byte.
#[derive(Clone, Copy, Default)]
struct Sample {
    /// Current physical buttons.
    held: u16,
    /// Rising edges for menus and actions between simulation ticks.
    pressed: u16,
}

thread_local! {
    static FRAME: Cell<Sample> = Cell::default();
}

/// Read connected controllers and release stale buttons on disconnect.
pub(super) fn poll() {
    let held = read();
    update(held);
}

/// Keep one rising edge for each new button.
/// - `held` Current physical button mask.
fn update(held: u16) {
    FRAME.set(Sample {
        held,
        pressed: held & !FRAME.get().held,
    });
}

/// Returns directions and actions without exposing triggers as menu buttons.
/// - `pressed` Select new presses instead of held buttons.
pub(super) fn buttons(pressed: bool) -> u8 {
    let sample = FRAME.get();
    (if pressed { sample.pressed } else { sample.held }) as u8 & 0x5f
}

/// Returns whether Y was pressed on this frame.
pub(super) fn return_to_base() -> bool {
    FRAME.get().pressed & 0x100 != 0
}

/// Returns one zoom step per trigger press, cancelling simultaneous presses.
pub(super) fn zoom() -> i8 {
    let edges = FRAME.get().pressed;
    i8::from(edges & 128 != 0) - i8::from(edges & 32 != 0)
}

/// Convert left stick axes (positive Y up) into the same bits as WASD.
/// - `x` Horizontal deflection.
/// - `y` Vertical deflection.
/// Returns independent directions so diagonals remain possible.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
fn stick(x: f32, y: f32) -> u8 {
    u8::from(y > 0.4) | u8::from(y < -0.4) << 1 | u8::from(x < -0.4) << 2 | u8::from(x > 0.4) << 3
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
            ];
            keys.into_iter()
                .enumerate()
                .fold(mask | u16::from(directions), |bits, (i, key)| {
                    bits | (u16::from(pad.is_pressed(key)) << i)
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
            update(u16::from(mask));
            assert_eq!(super::super::cursor_directions(), mask);
            assert_eq!(gameplay_directions(pan), 0);
            assert_eq!(modal_buttons(true, false), mask);
            update(u16::from(mask));
            assert_eq!(modal_buttons(true, false), 0);
            assert_eq!(modal_buttons(false, false), mask);
            poll();
            assert_eq!(super::super::cursor_directions(), 0);
        }
    }

    #[test]
    fn actions_work_outside_window_and_triggers_never_press_start() {
        for (trigger, action, step) in [(128, 64, 1), (32, 16, -1), (160, 0, 0)] {
            update(u16::from(trigger | action));
            assert_eq!(zoom(), step);
            assert_eq!(modal_buttons(true, false), action & 64);
            let options = Some(openburseg::pause::Screen::Options);
            let menu = super::super::menu_buttons(true, false, options);
            assert_eq!(menu, if action == 16 { 128 } else { action });
            assert_eq!(gameplay_actions(true), action);
            update(u16::from(trigger | action));
            assert_eq!(zoom(), 0);
            assert_eq!(gameplay_actions(true), 0);
            assert_eq!(gameplay_actions(false), action);
            poll();
            assert_eq!(buttons(false), 0);
        }
    }
}
