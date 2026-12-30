//! Browser PCM producer. A Web Audio worklet consumes buffered blocks
//! from the interleaved WASM stream.
use super::*;
use openburseg::audio::synth::{AudioEngine, SAMPLE_RATE};
use std::{cell::RefCell, ptr};

/// Buffer frames used by web.
const BUFFER_FRAMES: u32 = 1024;

/// The stream used by the web module.
struct Stream {
    /// The engine stored for this stream.
    engine: AudioEngine,
    /// The samples stored for this stream.
    samples: Box<[f32]>,
}

thread_local! {
    static STREAM: RefCell<Option<Stream>> = const { RefCell::new(None) };
}

#[link(wasm_import_module = "env")]
#[allow(unsafe_code, reason = "Browser env ABI")]
// SAFETY: these lifecycle imports exchange only scalars. Rust releases
// the stream borrow before any import can request another render.
unsafe extern "C" {
    /// Ask the browser host to initialize the Web Audio sink.
    ///
    /// - `rate` Sample rate requested by the Rust audio engine.
    /// - `frames` Number of audio frames per buffer.
    ///
    /// Returns the browser bridge's integer status.
    safe fn dune2_web_audio_open(rate: u32, frames: u32) -> i32;
    /// Check whether the browser has allowed the first stream to play.
    ///
    /// Returns `0` while waiting for the audio context to run and `1` once playback is allowed.
    safe fn dune2_web_audio_ready() -> i32;
    /// Discard blocks produced before the engine reset.
    safe fn dune2_web_audio_reset();
    /// Disconnect the browser audio sink and release its buffers.
    safe fn dune2_web_audio_close();
}

/// Obtain the dune2 web audio crate version for the web.
///
/// Returns the dune2 web audio crate version.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn dune2_web_audio_crate_version() -> u32 {
    1
}

/// Obtain the dune2 web audio render for the web.
///
/// - `frames` The frames to process.
///
/// Returns null for unavailable frames, otherwise interleaved stereo valid
/// until the next render or stream teardown on the browser thread.
#[allow(unsafe_code, reason = "Unique loader export")]
#[no_mangle]
pub extern "C" fn dune2_web_audio_render(frames: u32) -> *const f32 {
    if frames == 0 || frames > BUFFER_FRAMES {
        return ptr::null();
    }
    STREAM.with_borrow_mut(|stream| {
        let Some(stream) = stream.as_mut() else {
            return ptr::null();
        };
        stream
            .engine
            .render(&mut stream.samples[..frames as usize * 2]);
        // JavaScript copies the samples before it returns to its event loop.
        stream.samples.as_ptr()
    })
}

/// The host audio used by the web module.
pub struct HostAudio {
    /// Whether owns stream applies to this host audio.
    owns_stream: bool,
}

impl HostAudio {
    /// Load the host audio.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `tuning` The tuning used by this operation.
    ///
    /// Returns the host audio on success, or the error that prevented it from being created.
    pub async fn load(bank: &AudioBank, tuning: &Tuning) -> Result<Self, AssetError> {
        STREAM.with_borrow_mut(|slot| {
            if slot.is_some() {
                return Err(AssetError::invalid("Web Audio stream is already open"));
            }
            *slot = Some(Stream {
                engine: AudioEngine::new(bank, tuning),
                samples: vec![0.0; BUFFER_FRAMES as usize * 2].into_boxed_slice(),
            });
            Ok(())
        })?;
        // SAFETY: the loader registers this import before instantiating WASM.
        // No browser callback borrows the stream synchronously during open.
        if dune2_web_audio_open(SAMPLE_RATE, BUFFER_FRAMES) == 0 {
            STREAM.with_borrow_mut(|slot| *slot = None);
            return Err(AssetError::invalid("could not open Web Audio"));
        }
        // Keep the intro clock stopped while the browser requires a gesture.
        // SAFETY: the same loader registers this no-argument status query.
        while dune2_web_audio_ready() == 0 {
            macroquad::prelude::next_frame().await;
        }
        Ok(Self { owns_stream: true })
    }

    /// Apply the accept operation to the host audio.
    ///
    /// - `command` The command to execute or queue.
    pub fn accept(&mut self, command: Command) {
        if self.owns_stream {
            STREAM.with_borrow_mut(|stream| stream.as_mut().unwrap().engine.accept(command));
        }
    }

    /// Advance the host audio.
    ///
    /// - `_elapsed` The number of elapsed ticks since the last observation.
    pub fn advance(&mut self, _elapsed: Duration) {}

    /// Reset the host audio.
    pub fn reset(&mut self) {
        if self.owns_stream {
            STREAM.with_borrow_mut(|stream| stream.as_mut().unwrap().engine.reset());
            // SAFETY: the browser drops queued samples after the borrow ends.
            dune2_web_audio_reset();
        }
    }

    /// Stop the before bank switch.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn stop_before_bank_switch(&mut self) -> Result<(), AssetError> {
        self.close();
        Ok(())
    }

    /// Close the host audio.
    fn close(&mut self) {
        if self.owns_stream {
            // SAFETY: this is the single stream owner. The import disconnects
            // the callback on this thread before we free the sample buffer.
            dune2_web_audio_close();
            STREAM.with_borrow_mut(|slot| *slot = None);
            self.owns_stream = false;
        }
    }
}

impl Drop for HostAudio {
    /// Release the owned resources when the value is dropped.
    fn drop(&mut self) {
        self.close();
    }
}
