//! A small ring of waveOut buffers, paced by the device completion event.
use super::*;
use std::{cell::Cell, ffi::c_void, mem::size_of, ptr};

/// Type alias for the handle used by windows.
type Handle = *mut c_void;

/// The wave format used by the windows module.
#[repr(C, packed(2))]
struct WaveFormat {
    /// The tag stored for this wave format.
    tag: u16,
    /// The channels stored for this wave format.
    channels: u16,
    /// The rate stored for this wave format.
    rate: u32,
    /// The bytes per second stored for this wave format.
    bytes_per_second: u32,
    /// The block align stored for this wave format.
    block_align: u16,
    /// The bits stored for this wave format.
    bits: u16,
    /// The extra bytes stored for this wave format.
    extra_bytes: u16,
}

/// The wave header used by the windows module.
#[repr(C)]
struct WaveHeader {
    /// The data to process.
    data: *mut i16,
    /// The number of elements to read or process.
    length: u32,
    /// The recorded stored for this wave header.
    recorded: u32,
    /// The user stored for this wave header.
    user: usize,
    /// The flags that control the operation.
    flags: u32,
    /// The loops stored for this wave header.
    loops: u32,
    /// The next stored for this wave header.
    next: *mut WaveHeader,
    /// The reserved stored for this wave header.
    reserved: usize,
}

#[cfg(all(test, not(target_os = "windows")))]
#[path = "waveout_test.rs"]
#[allow(unsafe_code, reason = "WinMM ABI test double")]
mod simulated;
#[cfg(all(test, not(target_os = "windows")))]
use simulated::*;

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
extern "system" {
    /// Obtain the wave out open for the extern.
    ///
    /// - `device` Handle or identifier of the selected hardware endpoint.
    /// - `id` The identifier of the object to find or update.
    /// - `format` The format used by this operation.
    /// - `callback` The callback invoked when the associated operation is reached.
    /// - `instance` The instance used by this operation.
    /// - `flags` The flags that control the operation.
    ///
    /// Returns the wave out open.
    fn waveOutOpen(
        device: *mut Handle,
        id: u32,
        format: *const WaveFormat,
        callback: usize,
        instance: usize,
        flags: u32,
    ) -> u32;
    /// Hold playback until the initial queue is full.
    ///
    /// - `device` Handle of the open waveform output device.
    ///
    /// Returns zero on success or a multimedia error code on failure.
    fn waveOutPause(device: Handle) -> u32;
    /// Start playback of the primed queue.
    ///
    /// - `device` Handle of the open waveform output device.
    ///
    /// Returns zero on success or a multimedia error code on failure.
    fn waveOutRestart(device: Handle) -> u32;
    /// Obtain the wave out prepare header for the extern.
    ///
    /// - `device` Handle or identifier of the selected hardware endpoint.
    /// - `header` The header used by this operation.
    /// - `size` The size used by this operation.
    ///
    /// Returns the wave out prepare header.
    fn waveOutPrepareHeader(device: Handle, header: *mut WaveHeader, size: u32) -> u32;
    /// Obtain the wave out write for the extern.
    ///
    /// - `device` Handle or identifier of the selected hardware endpoint.
    /// - `header` The header used by this operation.
    /// - `size` The size used by this operation.
    ///
    /// Returns the wave out write.
    fn waveOutWrite(device: Handle, header: *mut WaveHeader, size: u32) -> u32;
    /// Obtain the wave out unprepare header for the extern.
    ///
    /// - `device` Handle or identifier of the selected hardware endpoint.
    /// - `header` The header used by this operation.
    /// - `size` The size used by this operation.
    ///
    /// Returns the wave out unprepare header.
    fn waveOutUnprepareHeader(device: Handle, header: *mut WaveHeader, size: u32) -> u32;
    /// Obtain the wave out reset for the extern.
    ///
    /// - `device` Handle or identifier of the selected hardware endpoint.
    ///
    /// Returns the wave out reset.
    fn waveOutReset(device: Handle) -> u32;
    /// Obtain the wave out close for the extern.
    ///
    /// - `device` Handle or identifier of the selected hardware endpoint.
    ///
    /// Returns the wave out close.
    fn waveOutClose(device: Handle) -> u32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    /// Create the event w.
    ///
    /// - `attributes` The attributes used by this operation.
    /// - `manual` The manual used by this operation.
    /// - `initial` The initial used by this operation.
    /// - `name` The resource or item name to look up.
    ///
    /// Returns the create event w.
    fn CreateEventW(
        attributes: *const c_void,
        manual: i32,
        initial: i32,
        name: *const u16,
    ) -> Handle;
    /// Wait the for single object.
    ///
    /// - `handle` Platform identifier for the open resource.
    /// - `milliseconds` The milliseconds used by this operation.
    ///
    /// Returns the wait for single object.
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    /// Close the handle.
    ///
    /// - `handle` Platform identifier for the open resource.
    ///
    /// Returns the close handle.
    fn CloseHandle(handle: Handle) -> i32;
}

/// Six 10 ms blocks leave room for delayed worker wakeups.
const BUFFERS: usize = 6;
/// Recheck ownership after one block if a notification is delayed.
const RETRY_MS: u32 = FRAMES as u32 * 1000 / SAMPLE_RATE;
/// Header size used to bound this operation.
const HEADER_SIZE: u32 = size_of::<WaveHeader>() as u32;
/// Callback event used by windows.
const CALLBACK_EVENT: u32 = 0x0005_0000;
/// Still playing used by windows.
const STILL_PLAYING: u32 = 33;
/// Wait timeout on this subsystem's clock.
const WAIT_TIMEOUT: u32 = 258;

/// Obtain the check for the windows.
///
/// - `status` Status returned by the operation being checked.
/// - `operation` Operation name used to identify errors.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn check(status: u32, operation: &str) -> Result<(), AssetError> {
    if status == 0 {
        Ok(())
    } else {
        Err(AssetError::invalid(format!(
            "waveOut {operation}: {status}"
        )))
    }
}

/// The slot used by the windows module.
struct Slot {
    /// The header stored for this slot.
    header: Cell<WaveHeader>,
    /// The samples stored for this slot.
    samples: Cell<[i16; SAMPLES]>,
    /// Set from successful preparation until the driver returns this header.
    prepared: Cell<bool>,
}

impl Slot {
    /// Construct the slot with the supplied initial state.
    ///
    /// Returns the constructed slot.
    fn new() -> Self {
        Self {
            header: Cell::new(WaveHeader {
                data: ptr::null_mut(),
                length: (SAMPLES * size_of::<i16>()) as u32,
                recorded: 0,
                user: 0,
                flags: 0,
                loops: 0,
                next: ptr::null_mut(),
                reserved: 0,
            }),
            samples: Cell::new([0; SAMPLES]),
            prepared: Cell::new(false),
        }
    }
}

/// The output used by the windows module.
pub(super) struct Output {
    /// The device stored for this output.
    device: Handle,
    /// The event to process.
    event: Handle,
    /// The slots associated with this output, when present.
    slots: Option<Box<[Slot; BUFFERS]>>,
    /// The next stored for this output.
    next: usize,
}

impl Output {
    /// Open the output.
    ///
    /// Returns the output on success, or the error that prevented it from being created.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    pub(super) fn open() -> Result<Self, AssetError> {
        // SAFETY: The event has no inherited handle, name, or security
        // attributes. waveOut signals it when buffer ownership changes.
        let event = unsafe { CreateEventW(ptr::null(), 0, 0, ptr::null()) };
        if event.is_null() {
            return Err(AssetError::invalid("create waveOut completion event"));
        }
        let mut output = Self {
            device: ptr::null_mut(),
            event,
            slots: Some(Box::new(std::array::from_fn(|_| Slot::new()))),
            next: 0,
        };
        let format = WaveFormat {
            tag: 1,
            channels: 2,
            rate: SAMPLE_RATE,
            bytes_per_second: SAMPLE_RATE * 4,
            block_align: 4,
            bits: 16,
            extra_bytes: 0,
        };
        // SAFETY: format is the PCM WAVEFORMATEX layout. The event remains
        // live until the device is closed and the slot storage stays pinned.
        unsafe {
            check(
                waveOutOpen(
                    &mut output.device,
                    u32::MAX,
                    &format,
                    event as usize,
                    0,
                    CALLBACK_EVENT,
                ),
                "open",
            )?;
            check(waveOutPause(output.device), "pause")?;
        }
        Ok(output)
    }
}

impl Device for Output {
    /// Write the output.
    ///
    /// - `samples` Audio samples in playback order.
    /// - `running` Flag cleared when the worker should stop waiting for output.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    fn write(&mut self, samples: &[i16; SAMPLES], running: &AtomicBool) -> Result<(), AssetError> {
        // Prepared slots stay marked until their next write, so only the
        // first pass through the ring can finish priming.
        let slot = &self.slots.as_ref().unwrap()[self.next];
        let start = self.next == BUFFERS - 1 && !slot.prepared.get();
        let header = slot.header.as_ptr();
        // SAFETY: The boxed slots remain valid until their headers are
        // unprepared. The driver may access both cells until unprepare
        // succeeds; Rust does not take exclusive references to either cell.
        unsafe {
            while slot.prepared.get() {
                if !running.load(Ordering::Acquire) {
                    return Ok(());
                }
                let result = waveOutUnprepareHeader(self.device, header, HEADER_SIZE);
                if result == STILL_PLAYING {
                    match WaitForSingleObject(self.event, RETRY_MS) {
                        0 | WAIT_TIMEOUT => continue,
                        status => {
                            return Err(AssetError::invalid(format!(
                                "waveOut completion wait: {status}"
                            )))
                        }
                    }
                }
                check(result, "unprepare")?;
                slot.prepared.set(false);
            }
            slot.samples.set(*samples);
            (*header).data = slot.samples.as_ptr().cast();
            check(
                waveOutPrepareHeader(self.device, header, HEADER_SIZE),
                "prepare",
            )?;
            slot.prepared.set(true);
            check(waveOutWrite(self.device, header, HEADER_SIZE), "write")?;
            if start {
                check(waveOutRestart(self.device), "restart")?;
            }
        }
        self.next = (self.next + 1) % BUFFERS;
        Ok(())
    }

    /// Obtain the stop for the output.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    fn stop(&mut self) -> Result<(), AssetError> {
        if self.device.is_null() {
            return Ok(());
        }
        // SAFETY: The worker owns the handle. Reset returns the queued
        // buffers to this thread before they are unprepared and freed.
        unsafe {
            check(waveOutReset(self.device), "stop")?;
            for slot in self.slots.as_ref().unwrap().iter() {
                if slot.prepared.get() {
                    check(
                        waveOutUnprepareHeader(self.device, slot.header.as_ptr(), HEADER_SIZE),
                        "unprepare",
                    )?;
                    slot.prepared.set(false);
                }
            }
            check(waveOutClose(self.device), "close")?;
        }
        self.device = ptr::null_mut();
        Ok(())
    }
}

impl Drop for Output {
    /// Release the owned resources when the value is dropped.
    #[allow(unsafe_code, reason = "Reviewed platform boundary")]
    fn drop(&mut self) {
        if self.stop().is_err() {
            // The driver may still hold the headers and event. Retain
            // them rather than freeing memory or closing a live event.
            if let Some(slots) = self.slots.take() {
                Box::leak(slots);
            }
            return;
        }
        // SAFETY: No device can signal the private completion event after
        // synchronous close (or a failed open).
        unsafe { CloseHandle(self.event) };
    }
}
