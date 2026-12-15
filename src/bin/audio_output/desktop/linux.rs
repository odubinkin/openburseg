//! Blocking waits use a bounded timeout so shutdown can flush the device.
use super::*;
use std::{
    ffi::c_void,
    os::raw::{c_char, c_int, c_long, c_uint, c_ulong},
    ptr,
};

/// Type alias for the PCM used by linux.
type Pcm = *mut c_void;

#[cfg_attr(target_os = "linux", link(name = "asound"))]
extern "C" {
    /// Open an ALSA PCM endpoint.
    ///
    /// - `pcm` Out pointer receiving the new PCM handle.
    /// - `name` NUL-terminated ALSA device name.
    /// - `stream` Direction of the stream, such as playback.
    /// - `mode` Open flags, including nonblocking mode.
    ///
    /// Returns zero on success or a negative ALSA error code.
    fn snd_pcm_open(pcm: *mut Pcm, name: *const c_char, stream: c_int, mode: c_int) -> c_int;
    /// Configure the ALSA stream's sample layout and target latency.
    ///
    /// - `pcm` Open PCM device handle.
    /// - `format` Sample encoding and native byte order.
    /// - `access` Frame access layout such as interleaved writes.
    /// - `channels` Number of audio channels in each frame.
    /// - `rate` Sample rate in frames per second.
    /// - `resample` Whether ALSA may resample the stream.
    /// - `latency` Requested buffering latency in microseconds.
    ///
    /// Returns zero on success or a negative ALSA error code.
    fn snd_pcm_set_params(
        pcm: Pcm,
        format: c_int,
        access: c_int,
        channels: c_uint,
        rate: c_uint,
        resample: c_int,
        latency: c_uint,
    ) -> c_int;
    /// Submit interleaved PCM frames to an ALSA playback endpoint.
    ///
    /// - `pcm` Open PCM device configured for interleaved output.
    /// - `buffer` Readable memory containing the requested frames.
    /// - `frames` Number of interleaved frames to submit.
    ///
    /// Returns the count accepted by ALSA or a negative error code.
    fn snd_pcm_writei(pcm: Pcm, buffer: *const c_void, frames: c_ulong) -> c_long;
    /// Wait for the ALSA endpoint to be ready for another operation.
    ///
    /// - `pcm` Open PCM device handle.
    /// - `timeout` Maximum wait in milliseconds.
    ///
    /// Returns a positive value when ready, zero at timeout, or a negative error code.
    fn snd_pcm_wait(pcm: Pcm, timeout: c_int) -> c_int;
    /// Prepare the device for playback after a recoverable underrun.
    ///
    /// - `pcm` Open PCM device handle.
    ///
    /// Returns zero on success or a negative ALSA error code.
    fn snd_pcm_prepare(pcm: Pcm) -> c_int;
    /// Stop playback immediately and discard queued PCM frames.
    ///
    /// - `pcm` Open PCM device handle.
    ///
    /// Returns zero on success or a negative ALSA error code.
    fn snd_pcm_drop(pcm: Pcm) -> c_int;
    /// Release the ALSA device and its associated PCM resources.
    ///
    /// - `pcm` Owned PCM handle being released.
    ///
    /// Returns zero on success or a negative ALSA error code.
    fn snd_pcm_close(pcm: Pcm) -> c_int;
}

/// Playback used by linux.
const PLAYBACK: c_int = 0;
/// Nonblock used by linux.
const NONBLOCK: c_int = 1;
/// S16 native used by linux.
const S16_NATIVE: c_int = if cfg!(target_endian = "little") { 2 } else { 3 };
/// Rw interleaved used by linux.
const RW_INTERLEAVED: c_int = 3;

/// Turn a negative ALSA status into an application audio error.
///
/// - `result` Status returned by the ALSA API.
/// - `operation` Short operation name embedded in the diagnostic.
///
/// Returns success for a nonnegative status or the formatted ALSA error.
fn check(result: c_int, operation: &str) -> Result<(), AssetError> {
    if result < 0 {
        Err(AssetError::invalid(format!("ALSA {operation}: {result}")))
    } else {
        Ok(())
    }
}

/// The output used by the linux module.
pub(super) struct Output {
    /// The PCM stored for this output.
    pcm: Pcm,
}

impl Output {
    /// Open the output.
    ///
    /// Returns the output on success, or the error that prevented it from being created.
    pub(super) fn open() -> Result<Self, AssetError> {
        let mut pcm = ptr::null_mut();
        // SAFETY: ALSA writes its handle to a local out parameter. The
        // playback worker owns the handle and all subsequent calls.
        unsafe {
            check(
                snd_pcm_open(&mut pcm, c"default".as_ptr(), PLAYBACK, NONBLOCK),
                "open",
            )?;
            let output = Self { pcm };
            check(
                snd_pcm_set_params(pcm, S16_NATIVE, RW_INTERLEAVED, 2, SAMPLE_RATE, 1, 30_000),
                "format",
            )?;
            Ok(output)
        }
    }
}

impl Device for Output {
    /// Write the output.
    ///
    /// - `samples` Audio samples in playback order.
    /// - `running` Flag cleared when the worker should stop waiting for output.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn write(&mut self, samples: &[i16; SAMPLES], running: &AtomicBool) -> Result<(), AssetError> {
        let mut offset = 0;
        while offset < SAMPLES && running.load(Ordering::Acquire) {
            // SAFETY: writei copies only the remaining interleaved frames
            // during the call; it does not retain the slice between calls.
            let written = unsafe {
                snd_pcm_writei(
                    self.pcm,
                    samples[offset..].as_ptr().cast(),
                    ((SAMPLES - offset) / 2) as c_ulong,
                )
            };
            if written > 0 {
                offset += written as usize * 2;
                continue;
            }
            let status = if matches!(written, 0 | -11) {
                // SAFETY: the handle is still exclusively owned by this thread.
                unsafe { snd_pcm_wait(self.pcm, 40) }
            } else {
                written as c_int
            };
            match status {
                // Interrupted or still waiting for room in the device.
                -4 | -11 => {}
                // Underrun or suspend: prepare the stream again without an
                // unbounded resume wait inside snd_pcm_recover.
                -32 | -86 => check(unsafe { snd_pcm_prepare(self.pcm) }, "recover")?,
                result => check(result, "write")?,
            }
        }
        Ok(())
    }

    /// Obtain the stop for the output.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn stop(&mut self) -> Result<(), AssetError> {
        let pcm = std::mem::replace(&mut self.pcm, ptr::null_mut());
        if pcm.is_null() {
            return Ok(());
        }
        // SAFETY: the worker has stopped submitting blocks. Drop discards
        // pending samples, and close releases the handle even on drop failure.
        unsafe {
            let stopped = check(snd_pcm_drop(pcm), "stop");
            let closed = check(snd_pcm_close(pcm), "close");
            stopped.and(closed)
        }
    }
}

impl Drop for Output {
    /// Release the owned resources when the value is dropped.
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
