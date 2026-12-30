//! Device boundary for the graphical executable. The native library
//! stays safe, platform-independent Rust. Only this host module uses the
//! operating system's output API.
use openburseg::{
    assets::AssetError,
    audio::{dispatch::Command, AudioBank, Tuning},
};
use std::time::Duration;

/// Platform support for the enclosing mod module.
#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use openburseg::audio::synth::{AudioEngine, SAMPLE_RATE};
    use std::{
        cell::Cell,
        ffi::c_void,
        panic::{catch_unwind, AssertUnwindSafe},
        ptr,
        rc::Rc,
        sync::{
            atomic::{AtomicBool, Ordering},
            mpsc::{self, Receiver, Sender},
            Arc,
        },
    };

    /// Type alias for the queue used by platform.
    type Queue = *mut c_void;
    /// Type alias for the status used by platform.
    type Status = i32;

    /// The stream format used by the platform module.
    #[repr(C)]
    struct StreamFormat {
        /// The audio sample frequency in samples per second.
        sample_rate: f64,
        /// The format ID stored for this stream format.
        format_id: u32,
        /// The format flags stored for this stream format.
        format_flags: u32,
        /// The bytes per packet stored for this stream format.
        bytes_per_packet: u32,
        /// The frames per packet stored for this stream format.
        frames_per_packet: u32,
        /// The bytes per frame stored for this stream format.
        bytes_per_frame: u32,
        /// The channels per frame stored for this stream format.
        channels_per_frame: u32,
        /// The bits per channel stored for this stream format.
        bits_per_channel: u32,
        /// The reserved stored for this stream format.
        reserved: u32,
    }

    /// The queue buffer used by the platform module.
    #[repr(C)]
    struct QueueBuffer {
        /// The capacity stored for this queue buffer.
        capacity: u32,
        /// The data to process.
        data: *mut c_void,
        /// The byte size stored for this queue buffer.
        byte_size: u32,
        /// The user data stored for this queue buffer.
        user_data: *mut c_void,
        /// The packet capacity stored for this queue buffer.
        packet_capacity: u32,
        /// The packets stored for this queue buffer.
        packets: *mut c_void,
        /// Packet count recorded for this queue buffer.
        packet_count: u32,
    }

    impl QueueBuffer {
        /// Check that the device returned storage for a complete output block.
        /// Returns an error if the data pointer is null or its capacity is too small.
        fn check_capacity(&self) -> Result<(), AssetError> {
            if self.capacity < BUFFER_BYTES || self.data.is_null() {
                return Err(AssetError::invalid(
                    "AudioQueue returned an undersized buffer",
                ));
            }
            Ok(())
        }
    }

    /// Type alias for the callback used by platform.
    type Callback = extern "C" fn(*mut c_void, Queue, *mut QueueBuffer);

    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        /// Obtain the audio queue new output for the extern.
        ///
        /// - `format` The format used by this operation.
        /// - `callback` The callback invoked when the associated operation is reached.
        /// - `user_data` The user data used by this operation.
        /// - `run_loop` The run loop used by this operation.
        /// - `run_loop_mode` The run loop mode used by this operation.
        /// - `flags` The flags that control the operation.
        /// - `out` The out used by this operation.
        ///
        /// Returns the audio queue new output.
        fn AudioQueueNewOutput(
            format: *const StreamFormat,
            callback: Callback,
            user_data: *mut c_void,
            run_loop: *mut c_void,
            run_loop_mode: *const c_void,
            flags: u32,
            out: *mut Queue,
        ) -> Status;
        /// Obtain the audio queue allocate buffer for the extern.
        ///
        /// - `queue` The queue used by this operation.
        /// - `bytes` The byte sequence to read, copy, or interpret.
        /// - `out` The out used by this operation.
        ///
        /// Returns the audio queue allocate buffer.
        fn AudioQueueAllocateBuffer(queue: Queue, bytes: u32, out: *mut *mut QueueBuffer)
            -> Status;
        /// Obtain the audio queue enqueue buffer for the extern.
        ///
        /// - `queue` The queue used by this operation.
        /// - `buffer` The buffer used by this operation.
        /// - `packet_count` The packet count used to locate, size, or bound the operation.
        /// - `packets` The packets used by this operation.
        ///
        /// Returns the audio queue enqueue buffer.
        fn AudioQueueEnqueueBuffer(
            queue: Queue,
            buffer: *mut QueueBuffer,
            packet_count: u32,
            packets: *const c_void,
        ) -> Status;
        /// Obtain the audio queue start for the extern.
        ///
        /// - `queue` The queue used by this operation.
        /// - `start` The first position of the range.
        ///
        /// Returns the audio queue start.
        fn AudioQueueStart(queue: Queue, start: *const c_void) -> Status;
        /// Obtain the audio queue stop for the extern.
        ///
        /// - `queue` The queue used by this operation.
        /// - `immediate` The immediate used by this operation.
        ///
        /// Returns the audio queue stop.
        fn AudioQueueStop(queue: Queue, immediate: u8) -> Status;
        /// Obtain the audio queue dispose for the extern.
        ///
        /// - `queue` The queue used by this operation.
        /// - `immediate` The immediate used by this operation.
        ///
        /// Returns the audio queue dispose.
        fn AudioQueueDispose(queue: Queue, immediate: u8) -> Status;
    }

    /// Buffer frames used by platform.
    const BUFFER_FRAMES: usize = 480;
    /// Buffer bytes used by platform.
    const BUFFER_BYTES: u32 = (BUFFER_FRAMES * 2 * std::mem::size_of::<f32>()) as u32;
    /// Buffer count used to bound this operation.
    const BUFFER_COUNT: usize = 3;

    /// The possible message values used by platform.
    enum Message {
        /// The score alternative for message.
        Score(Command),
        /// The reset alternative for message.
        Reset,
    }
    /// The state maintained across observations.
    struct State {
        /// The engine stored for this state.
        engine: AudioEngine,
        /// The receiver stored for this state.
        receiver: Receiver<Message>,
        /// The failed stored for this state.
        failed: Arc<AtomicBool>,
        #[cfg(test)]
        callbacks: Arc<std::sync::atomic::AtomicUsize>,
    }
    impl State {
        /// Apply the fill operation to the state.
        ///
        /// - `output` The output to update.
        fn fill(&mut self, output: &mut [f32]) {
            if self.failed.load(Ordering::Relaxed) {
                output.fill(0.0);
                return;
            }
            for message in self.receiver.try_iter().take(1024) {
                match message {
                    Message::Score(command) => {
                        self.engine.accept(command);
                    }
                    Message::Reset => self.engine.reset(),
                }
            }
            self.engine.render(output);
            #[cfg(test)]
            self.callbacks.fetch_add(1, Ordering::Relaxed);
        }

        /// Fill a device buffer and resubmit it, latching errors at the callback boundary.
        /// - `output` The audio samples to fill.
        /// - `enqueue` Resubmits the filled buffer to the audio queue.
        fn fill_and_enqueue(&mut self, output: &mut [f32], enqueue: impl FnOnce() -> Status) {
            if catch_unwind(AssertUnwindSafe(|| self.fill(output))).is_err() {
                self.failed.store(true, Ordering::Relaxed);
                output.fill(0.0);
            }
            if enqueue() != 0 {
                self.failed.store(true, Ordering::Relaxed);
            }
        }
    }

    /// AudioQueue invokes callbacks serially on its output thread because
    /// the queue is created with no supplied run loop. The state stays
    /// allocated until synchronous queue disposal has completed.
    ///
    /// - `user` The user used by this operation.
    /// - `queue` The queue used by this operation.
    /// - `buffer` The buffer used by this operation.
    #[allow(unsafe_code, reason = "Serial AudioQueue callback")]
    extern "C" fn callback(user: *mut c_void, queue: Queue, buffer: *mut QueueBuffer) {
        // SAFETY: both pointers are supplied by the live AudioQueue;
        // allocated audio data is aligned for the configured float stream.
        unsafe {
            let state = &mut *user.cast::<State>();
            let buffer_ref = &mut *buffer;
            let output =
                std::slice::from_raw_parts_mut(buffer_ref.data.cast::<f32>(), BUFFER_FRAMES * 2);
            state.fill_and_enqueue(output, || {
                buffer_ref.byte_size = BUFFER_BYTES;
                AudioQueueEnqueueBuffer(queue, buffer, 0, ptr::null())
            });
        }
    }

    /// Obtain the check for the platform.
    ///
    /// - `status` Status returned by the operation being checked.
    /// - `operation` Operation name used to identify errors.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn check(status: Status, operation: &str) -> Result<(), AssetError> {
        if status == 0 {
            Ok(())
        } else {
            Err(AssetError::invalid(format!(
                "AudioQueue {operation}: OSStatus {status}"
            )))
        }
    }

    /// The host audio used by the platform module.
    pub struct HostAudio {
        /// The queue stored for this host audio.
        queue: Queue,
        /// The state stored for this host audio.
        state: Rc<Cell<State>>,
        /// The sender stored for this host audio.
        sender: Sender<Message>,
        /// The failed stored for this host audio.
        failed: Arc<AtomicBool>,
        /// Whether reported failure applies to this host audio.
        reported_failure: bool,
        #[cfg(test)]
        callbacks: Arc<std::sync::atomic::AtomicUsize>,
    }
    impl HostAudio {
        /// Load the host audio.
        ///
        /// - `bank` The resource or memory bank to use.
        /// - `tuning` The tuning used by this operation.
        ///
        /// Returns the host audio on success, or the error that prevented it from being created.
        #[cfg(not(test))]
        pub async fn load(bank: &AudioBank, tuning: &Tuning) -> Result<Self, AssetError> {
            Self::open(bank, tuning)
        }
        /// Create callback state which owns no device until the queue is opened.
        ///
        /// - `bank` The sample and score bank for this output.
        /// - `tuning` The oscillator tuning for the mixer.
        ///
        /// Returns the output with an inactive queue.
        fn new(bank: &AudioBank, tuning: &Tuning) -> Self {
            let (sender, receiver) = mpsc::channel();
            let failed = Arc::new(AtomicBool::new(false));
            #[cfg(test)]
            let callbacks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let state = Rc::new(Cell::new(State {
                engine: AudioEngine::new(bank, tuning),
                receiver,
                failed: Arc::clone(&failed),
                #[cfg(test)]
                callbacks: Arc::clone(&callbacks),
            }));
            Self {
                queue: ptr::null_mut(),
                state,
                sender,
                failed,
                reported_failure: false,
                #[cfg(test)]
                callbacks,
            }
        }

        #[cfg(test)]
        pub(crate) fn without_device(bank: &AudioBank, tuning: &Tuning) -> Self {
            Self::new(bank, tuning)
        }
        /// Open the host audio.
        ///
        /// - `bank` The resource or memory bank to use.
        /// - `tuning` The tuning used by this operation.
        ///
        /// Returns the host audio on success, or the error that prevented it from being created.
        #[allow(unsafe_code, reason = "Reviewed platform boundary")]
        fn open(bank: &AudioBank, tuning: &Tuning) -> Result<Self, AssetError> {
            let mut output = Self::new(bank, tuning);
            // Only this thread touches the owner. The serial callback receives
            // the stable Cell payload, never the reference count.
            let state = output.state.as_ptr();
            let format = StreamFormat {
                sample_rate: f64::from(SAMPLE_RATE),
                format_id: u32::from_be_bytes(*b"lpcm"),
                format_flags: 1 | 8, // native-endian packed IEEE float
                bytes_per_packet: 8,
                frames_per_packet: 1,
                bytes_per_frame: 8,
                channels_per_frame: 2,
                bits_per_channel: 32,
                reserved: 0,
            };
            // SAFETY: all arguments use the C AudioQueue ABI; the state
            // is boxed and survives until the queue is synchronously disposed.
            // The initial buffers are filled before starting the queue.
            unsafe {
                check(
                    AudioQueueNewOutput(
                        &format,
                        callback,
                        state.cast(),
                        ptr::null_mut(),
                        ptr::null(),
                        0,
                        &mut output.queue,
                    ),
                    "create",
                )?; // coverage-exclude: Creation uses a fixed supported format. Failure depends on system AudioQueue availability.
                for _ in 0..BUFFER_COUNT {
                    let mut buffer = ptr::null_mut();
                    check(
                        AudioQueueAllocateBuffer(output.queue, BUFFER_BYTES, &mut buffer),
                        "allocate",
                    )?; // coverage-exclude: The live queue and fixed buffer size are valid. Failure requires resource exhaustion inside AudioQueue.
                    let b = &mut *buffer;
                    b.check_capacity()?;
                    std::slice::from_raw_parts_mut(b.data.cast::<f32>(), BUFFER_FRAMES * 2)
                        .fill(0.0);
                    b.byte_size = BUFFER_BYTES;
                    check(
                        AudioQueueEnqueueBuffer(output.queue, buffer, 0, ptr::null()),
                        "prime",
                    )?; // coverage-exclude: Priming uses a fresh queue and its own validated buffer. Only AudioQueue can reject this operation.
                }
                check(AudioQueueStart(output.queue, ptr::null()), "start")?;
            }
            Ok(output)
        }
        /// Apply the accept operation to the host audio.
        ///
        /// - `command` The command to execute or queue.
        pub fn accept(&mut self, command: Command) {
            if self.sender.send(Message::Score(command)).is_err() {
                self.failed.store(true, Ordering::Relaxed);
            }
        }
        /// Reset the host audio.
        pub fn reset(&mut self) {
            if self.sender.send(Message::Reset).is_err() {
                self.failed.store(true, Ordering::Relaxed);
            }
        }
        /// Stop the before bank switch.
        ///
        /// Returns success after the operation completes, or the error that interrupted it.
        #[allow(unsafe_code, reason = "Reviewed platform boundary")]
        pub fn stop_before_bank_switch(&mut self) -> Result<(), AssetError> {
            // Stop the old device queue before loading the new bank. Resetting
            // the mixer alone cannot silence its already-enqueued samples.
            // SAFETY: an open HostAudio owns this queue until synchronous disposal.
            check(
                unsafe { AudioQueueStop(self.queue, 1) },
                "stop for bank switch",
            )
        }
        /// Advance the host audio.
        ///
        /// - `_elapsed` The number of elapsed ticks since the last observation.
        pub fn advance(&mut self, _elapsed: Duration) {
            // The device callback owns the audio clock.
            if self.failed.load(Ordering::Relaxed) && !self.reported_failure {
                eprintln!("OpenBurseg audio: streaming output failed");
                self.reported_failure = true;
            }
        }
    }
    /// Keep the payload alive if synchronous disposal cannot establish quiescence.
    /// - `owner` Host-only owner of the callback payload.
    /// - `status` Result of immediate disposal.
    fn finish_disposal(owner: &Rc<Cell<State>>, status: Status) {
        if status != 0 {
            std::mem::forget(Rc::clone(owner));
            eprintln!("OpenBurseg audio: AudioQueue disposal failed");
        }
    }

    impl Drop for HostAudio {
        /// Release the payload only once no callback can still run.
        #[allow(unsafe_code, reason = "Reviewed platform boundary")]
        fn drop(&mut self) {
            if !self.queue.is_null() {
                // SAFETY: the host owns this live queue. Immediate disposal waits
                // for callbacks on success. Failure retains the payload indefinitely.
                let status = unsafe {
                    let _ = AudioQueueStop(self.queue, 1);
                    AudioQueueDispose(self.queue, 1)
                };
                finish_disposal(&self.state, status);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn silent_bank() -> (AudioBank, Tuning) {
            let bank = AudioBank {
                samples: vec![],
                sequences: vec![],
                instruments: vec![],
                envelopes: vec![],
            };
            let tuning = Tuning {
                fm_frequencies: [0; 13],
                psg_periods: [0; 64],
                fm_carrier_masks: [0; 8],
            };
            (bank, tuning)
        }

        #[test]
        fn audioqueue_rejects_null_and_short_output_buffers() {
            let mut samples = [0.0f32; BUFFER_FRAMES * 2];
            let mut buffer = QueueBuffer {
                capacity: BUFFER_BYTES,
                data: ptr::null_mut(),
                byte_size: 0,
                user_data: ptr::null_mut(),
                packet_capacity: 0,
                packets: ptr::null_mut(),
                packet_count: 0,
            };
            assert!(buffer.check_capacity().is_err());
            buffer.data = samples.as_mut_ptr().cast();
            buffer.capacity -= 1;
            assert!(buffer.check_capacity().is_err());
            buffer.capacity = BUFFER_BYTES;
            buffer.check_capacity().unwrap();
        }

        #[test]
        fn audioqueue_latches_fill_and_enqueue_errors_without_unwinding() {
            let (bank, tuning) = silent_bank();
            let (_, receiver) = mpsc::channel();
            let mut state = State {
                engine: AudioEngine::new(&bank, &tuning),
                receiver,
                failed: Arc::new(AtomicBool::new(false)),
                callbacks: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            };
            let mut samples = [0.5; 2];
            state.fill_and_enqueue(&mut samples, || -932);
            assert!(state.failed.load(Ordering::Relaxed));
            assert_eq!(state.callbacks.load(Ordering::Relaxed), 1);

            state.failed.store(false, Ordering::Relaxed);
            let mut invalid_samples = [0.5; 3];
            let mut enqueued = false;
            state.fill_and_enqueue(&mut invalid_samples, || {
                enqueued = true;
                0
            });
            assert!(enqueued);
            assert!(state.failed.load(Ordering::Relaxed));
            assert_eq!(invalid_samples, [0.0; 3]);
            assert_eq!(state.callbacks.load(Ordering::Relaxed), 1);
        }

        #[test]
        fn disconnected_audio_commands_latch_a_failure_without_an_output_device() {
            for reset in [false, true] {
                let (bank, tuning) = silent_bank();
                let (sender, receiver) = mpsc::channel();
                drop(receiver);
                let (_, receiver) = mpsc::channel();
                let failed = Arc::new(AtomicBool::new(false));
                let callbacks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let mut state = State {
                    engine: AudioEngine::new(&bank, &tuning),
                    receiver,
                    failed: Arc::clone(&failed),
                    callbacks: Arc::clone(&callbacks),
                };
                let mut samples = [0.25; BUFFER_FRAMES * 2];
                let mut host = HostAudio::without_device(&bank, &tuning);
                host.sender = sender;
                host.failed = failed;
                host.callbacks = callbacks;
                if reset {
                    host.reset();
                } else {
                    host.accept(Command::Start(0));
                }
                assert!(host.failed.load(Ordering::Relaxed));
                state.fill(&mut samples);
                assert!(samples.iter().all(|&sample| sample == 0.0));
                assert_eq!(host.callbacks.load(Ordering::Relaxed), 0);
                assert!(!host.reported_failure);
                host.advance(Duration::ZERO);
                assert!(host.reported_failure);
                host.advance(Duration::ZERO);
                assert!(host.reported_failure);
            }
            assert!(check(-734, "test operation")
                .unwrap_err()
                .to_string()
                .contains("test operation: OSStatus -734"));
        }

        #[test]
        fn callback_payload_survives_only_failed_disposal() {
            let (bank, tuning) = silent_bank();
            for status in [0, -1] {
                let host = HostAudio::without_device(&bank, &tuning);
                let weak = Rc::downgrade(&host.state);
                finish_disposal(&host.state, status);
                drop(host);
                assert_eq!(weak.upgrade().is_some(), status != 0);
            }
        }

        #[test]
        #[ignore = "requires a macOS audio output device"]
        fn audioqueue_processes_silent_buffers_and_closes() {
            let (bank, tuning) = silent_bank();
            let mut host = HostAudio::open(&bank, &tuning).unwrap();
            host.reset();
            for _ in 0..50 {
                if host.callbacks.load(Ordering::Relaxed) >= 3 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            assert!(!host.failed.load(Ordering::Relaxed));
            assert!(
                host.callbacks.load(Ordering::Relaxed) >= 3,
                "device never requested audio buffers" // coverage-exclude: This diagnostic runs only when the device test fails.
            );
            host.stop_before_bank_switch().unwrap();
            drop(host);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::HostAudio;

#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    all(test, not(target_arch = "wasm32"))
))]
mod desktop;
#[cfg(all(not(test), any(target_os = "linux", target_os = "windows")))]
pub use desktop::HostAudio;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod silent;
#[cfg(all(test, not(target_arch = "wasm32")))]
pub use silent::HostAudio;

/// Platform support for the enclosing mod module.
#[cfg(not(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "windows",
    target_arch = "wasm32"
)))]
mod platform {
    use super::*;
    use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
    use openburseg::audio::playback::{pal_pcm_rate, PcmCue, PcmSink, ScoreScheduler};

    /// The macroquad PCM used by the platform module.
    struct MacroquadPcm {
        /// The samples stored for this macroquad PCM.
        samples: Vec<Option<Sound>>,
        /// The active associated with this macroquad PCM, when present.
        active: Option<u8>,
    }
    impl PcmSink for MacroquadPcm {
        /// Start the macroquad PCM.
        ///
        /// - `cue` The cue used by this operation.
        fn start(&mut self, cue: PcmCue) {
            self.stop();
            if let Some(sound) = self
                .samples
                .get(usize::from(cue.sample))
                .and_then(Option::as_ref)
            {
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: false,
                        volume: 1.0,
                    },
                );
                self.active = Some(cue.sample);
            }
        }
        /// Apply the stop operation to the macroquad PCM.
        fn stop(&mut self) {
            if let Some(id) = self.active.take() {
                if let Some(sound) = self.samples[usize::from(id)].as_ref() {
                    stop_sound(sound);
                }
            }
        }
    }

    /// The host audio used by the platform module.
    pub struct HostAudio {
        /// The scheduler stored for this host audio.
        scheduler: ScoreScheduler,
        /// The PCM stored for this host audio.
        pcm: MacroquadPcm,
    }
    impl HostAudio {
        /// Load the host audio.
        ///
        /// - `bank` The resource or memory bank to use.
        /// - `_tuning` The tuning used by this operation.
        ///
        /// Returns the host audio on success, or the error that prevented it from being created.
        pub async fn load(bank: &AudioBank, _tuning: &Tuning) -> Result<Self, AssetError> {
            let mut samples = Vec::with_capacity(bank.samples.len());
            for (id, sample) in bank.samples.iter().enumerate() {
                let sound = if let Some(sample) = sample {
                    let wav = sample.wav(pal_pcm_rate(sample))?;
                    Some(
                        load_sound_from_bytes(&wav)
                            .await
                            .map_err(|e| AssetError::invalid(format!("PCM sample {id}: {e:?}")))?,
                    )
                } else {
                    None
                };
                samples.push(sound);
            }
            Ok(Self {
                scheduler: ScoreScheduler::new(bank),
                pcm: MacroquadPcm {
                    samples,
                    active: None,
                },
            })
        }
        #[cfg(test)]
        pub(crate) fn without_device(bank: &AudioBank, _tuning: &Tuning) -> Self {
            Self {
                scheduler: ScoreScheduler::new(bank),
                pcm: MacroquadPcm {
                    samples: vec![None; bank.samples.len()],
                    active: None,
                },
            }
        }

        /// Apply the accept operation to the host audio.
        ///
        /// - `command` The command to execute or queue.
        pub fn accept(&mut self, command: Command) {
            self.scheduler.accept(command, &mut self.pcm);
        }
        /// Advance the host audio.
        ///
        /// - `elapsed` The number of elapsed ticks since the last observation.
        pub fn advance(&mut self, elapsed: Duration) {
            self.scheduler.advance(elapsed, &mut self.pcm);
        }
        /// Reset the host audio.
        pub fn reset(&mut self) {
            self.scheduler.reset(&mut self.pcm);
        }
        /// Stop the before bank switch.
        ///
        /// Returns success after the operation completes, or the error that interrupted it.
        pub fn stop_before_bank_switch(&mut self) -> Result<(), AssetError> {
            self.reset();
            Ok(())
        }
    }
}
#[cfg(not(any(
    test,
    target_os = "linux",
    target_os = "windows",
    target_arch = "wasm32"
)))]
pub use platform::HostAudio;
