//! Exercise the Windows writer without linking WinMM on other test hosts.
#![allow(non_snake_case)]
use super::*;
use std::cell::RefCell;
use std::collections::VecDeque;

#[derive(Default)]
struct Driver {
    fail: &'static str,
    calls: Vec<&'static str>,
    paused: bool,
    queued: VecDeque<*mut WaveHeader>,
    waits: usize,
}

thread_local! {
    static DRIVER: RefCell<Driver> = RefCell::default();
}

fn fails(operation: &'static str) -> bool {
    DRIVER.with_borrow_mut(|d| {
        d.calls.push(operation);
        d.fail == operation
    })
}

pub(super) unsafe fn CreateEventW(_: *const c_void, _: i32, _: i32, _: *const u16) -> Handle {
    if fails("CreateEventW") {
        return ptr::null_mut();
    }
    ptr::dangling_mut()
}

pub(super) unsafe fn CloseHandle(_: Handle) -> i32 {
    if fails("CloseHandle") {
        return 1;
    }
    1
}

pub(super) unsafe fn waveOutOpen(
    device: *mut Handle,
    _: u32,
    _: *const WaveFormat,
    _: usize,
    _: usize,
    _: u32,
) -> u32 {
    if fails("waveOutOpen") {
        return 1;
    }
    // SAFETY: Output supplies writable storage for the device handle.
    unsafe { *device = ptr::dangling_mut() };
    0
}

pub(super) unsafe fn waveOutPause(_: Handle) -> u32 {
    if fails("waveOutPause") {
        return 1;
    }
    DRIVER.with_borrow_mut(|d| d.paused = true);
    0
}

pub(super) unsafe fn waveOutRestart(_: Handle) -> u32 {
    if fails("waveOutRestart") {
        return 1;
    }
    DRIVER.with_borrow_mut(|d| {
        assert!(d.paused);
        assert_eq!(d.queued.len(), BUFFERS);
        d.paused = false;
    });
    0
}

pub(super) unsafe fn waveOutPrepareHeader(_: Handle, _: *mut WaveHeader, _: u32) -> u32 {
    if fails("waveOutPrepareHeader") {
        return 1;
    }
    0
}

pub(super) unsafe fn waveOutWrite(_: Handle, header: *mut WaveHeader, _: u32) -> u32 {
    if fails("waveOutWrite") {
        return 1;
    }
    DRIVER.with_borrow_mut(|d| {
        assert!(!d.queued.contains(&header));
        d.queued.push_back(header);
    });
    0
}

pub(super) unsafe fn waveOutUnprepareHeader(_: Handle, header: *mut WaveHeader, _: u32) -> u32 {
    if fails("waveOutUnprepareHeader") {
        return 1;
    }
    DRIVER.with_borrow(|d| {
        if d.queued.contains(&header) {
            STILL_PLAYING
        } else {
            0
        }
    })
}

pub(super) unsafe fn WaitForSingleObject(_: Handle, timeout: u32) -> u32 {
    DRIVER.with_borrow_mut(|d| {
        assert!(!d.paused);
        assert_eq!(timeout, 10);
        // A 30 ms scheduling delay plus one missed completion event.
        for _ in 0..4 {
            d.queued.pop_front().unwrap();
        }
        assert!(!d.queued.is_empty());
        d.waits += 1;
    });
    WAIT_TIMEOUT
}

pub(super) unsafe fn waveOutReset(_: Handle) -> u32 {
    if fails("waveOutReset") {
        return 1;
    }
    DRIVER.with_borrow_mut(|d| d.queued.clear());
    0
}

pub(super) unsafe fn waveOutClose(_: Handle) -> u32 {
    if fails("waveOutClose") {
        return 1;
    }
    DRIVER.with_borrow(|d| assert!(d.queued.is_empty()));
    0
}

#[test]
fn primes_once_and_refills_after_delayed_completions() {
    let mut output = Output::open().unwrap();
    let running = AtomicBool::new(true);
    for i in 0..BUFFERS + 12 {
        output.write(&[i as i16; SAMPLES], &running).unwrap();
        DRIVER.with_borrow(|d| assert_eq!(d.paused, i + 1 < BUFFERS));
    }
    DRIVER.with_borrow(|d| {
        assert_eq!(d.waits, 3);
        assert_eq!(d.queued.len(), BUFFERS);
    });
    output.stop().unwrap();
}

#[test]
fn failures_release_only_returned_resources() {
    for fail in [
        "CreateEventW",
        "waveOutOpen",
        "waveOutPause",
        "waveOutPrepareHeader",
        "waveOutWrite",
        "waveOutRestart",
        "waveOutReset",
        "waveOutUnprepareHeader",
        "waveOutClose",
    ] {
        DRIVER.set(Driver {
            fail,
            ..Driver::default()
        });
        let running = AtomicBool::new(true);
        let result = Output::open().and_then(|mut output| {
            for _ in 0..BUFFERS {
                output.write(&[1; SAMPLES], &running)?;
            }
            output.stop()
        });
        assert!(result.is_err(), "{fail}");
        DRIVER.with_borrow(|d| {
            assert!(d.calls.contains(&fail));
            let retained = matches!(
                fail,
                "waveOutReset" | "waveOutUnprepareHeader" | "waveOutClose"
            );
            assert_eq!(
                d.calls.contains(&"CloseHandle"),
                !retained && fail != "CreateEventW"
            );
            if fail == "waveOutWrite" {
                assert!(d.calls.ends_with(&[
                    "waveOutReset",
                    "waveOutUnprepareHeader",
                    "waveOutClose",
                    "CloseHandle"
                ]));
            }
        });
    }
    DRIVER.set(Driver::default());
}
