//! Linux and Windows stream the same score and mixer as the other hosts.
//! The output thread owns the device and closes it before a bank switch.
use super::*;
use openburseg::audio::synth::AudioEngine;
#[cfg(any(test, target_os = "linux", target_os = "windows"))]
use openburseg::audio::synth::SAMPLE_RATE;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread::{self, JoinHandle},
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(test, target_os = "linux"))]
mod playback;
#[cfg(any(test, target_os = "windows"))]
mod windows;

/// Frames used by mod.
const FRAMES: usize = 480;
/// Samples used by mod.
const SAMPLES: usize = FRAMES * 2;

/// The interface required of a device.
trait Device {
    /// Write the device.
    ///
    /// - `samples` Audio samples in playback order.
    /// - `running` Flag cleared when the worker should stop waiting for output.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn write(&mut self, samples: &[i16; SAMPLES], running: &AtomicBool) -> Result<(), AssetError>;
    /// Flush queued samples before releasing the device.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn stop(&mut self) -> Result<(), AssetError>;
}

/// The possible message values used by mod.
enum Message {
    /// The score alternative for message.
    Score(Command),
    /// The reset alternative for message.
    Reset,
}

/// Render the blocks.
///
/// - `engine` The engine used by this operation.
/// - `messages` The messages used by this operation.
/// - `running` Flag cleared when the worker should stop waiting for output.
/// - `device` The device to update.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn render_blocks(
    mut engine: AudioEngine,
    messages: Receiver<Message>,
    running: &AtomicBool,
    device: &mut impl Device,
) -> Result<(), AssetError> {
    let mut mixed = [0.0; SAMPLES];
    let mut samples = [0; SAMPLES];
    while running.load(Ordering::Acquire) {
        for message in messages.try_iter().take(1024) {
            match message {
                Message::Score(command) => {
                    engine.accept(command);
                }
                Message::Reset => engine.reset(),
            }
        }
        engine.render(&mut mixed);
        for (out, value) in samples.iter_mut().zip(mixed) {
            *out = (value * 32768.0).round() as i16;
        }
        device.write(&samples, running)?;
    }
    Ok(())
}

/// The host audio used by the mod module.
pub struct HostAudio {
    /// The messages stored for this host audio.
    messages: Sender<Message>,
    /// The running stored for this host audio.
    running: Arc<AtomicBool>,
    /// The worker associated with this host audio, when present.
    worker: Option<JoinHandle<Result<(), AssetError>>>,
    /// Whether reported failure applies to this host audio.
    reported_failure: bool,
}

impl HostAudio {
    /// Load the host audio.
    ///
    /// - `bank` The resource or memory bank to use.
    /// - `tuning` The tuning used by this operation.
    ///
    /// Returns the host audio on success, or the error that prevented it from being created.
    #[cfg(all(not(test), any(target_os = "linux", target_os = "windows")))]
    pub async fn load(bank: &AudioBank, tuning: &Tuning) -> Result<Self, AssetError> {
        #[cfg(target_os = "linux")]
        let open = linux::Output::open;
        #[cfg(target_os = "windows")]
        let open = windows::Output::open;
        Self::start(AudioEngine::new(bank, tuning), open)
    }

    /// Start the host audio.
    ///
    /// - `engine` The engine used by this operation.
    /// - `open` The open used by this operation.
    ///
    /// Returns the resulting value, or an asset error if a required resource is missing or invalid.
    fn start<D: Device>(
        engine: AudioEngine,
        open: impl FnOnce() -> Result<D, AssetError> + Send + 'static,
    ) -> Result<Self, AssetError> {
        let (messages, receiver) = mpsc::channel();
        let (started, ready) = mpsc::sync_channel(1);
        let running = Arc::new(AtomicBool::new(true));
        let worker_running = Arc::clone(&running);
        let worker = thread::Builder::new()
            .name("OpenBurseg audio".into())
            .spawn(move || {
                let mut device = match open() {
                    Ok(device) => device,
                    Err(error) => {
                        let _ = started.send(Err(error));
                        return Ok(());
                    }
                };
                let result = if started.send(Ok(())).is_ok() {
                    render_blocks(engine, receiver, &worker_running, &mut device)
                } else {
                    Ok(())
                };
                let stop = device.stop();
                result.and(stop)
            })
            .map_err(|error| AssetError::invalid(format!("start audio thread: {error}")))?;
        match ready.recv() {
            Ok(Ok(())) => Ok(Self {
                messages,
                running,
                worker: Some(worker),
                reported_failure: false,
            }),
            result => {
                let _ = worker.join();
                Err(result.ok().and_then(Result::err).unwrap_or_else(|| {
                    AssetError::invalid("audio thread exited during device setup")
                }))
            }
        }
    }

    /// Apply the accept operation to the host audio.
    ///
    /// - `command` The command to execute or queue.
    pub fn accept(&mut self, command: Command) {
        let _ = self.messages.send(Message::Score(command));
    }

    /// Reset the host audio.
    pub fn reset(&mut self) {
        let _ = self.messages.send(Message::Reset);
    }

    /// Stop the before bank switch.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn stop_before_bank_switch(&mut self) -> Result<(), AssetError> {
        self.running.store(false, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| AssetError::invalid("audio thread failed"))??;
        }
        Ok(())
    }

    /// Advance the host audio.
    ///
    /// - `_elapsed` The number of elapsed ticks since the last observation.
    pub fn advance(&mut self, _elapsed: Duration) {
        if self.worker.as_ref().is_some_and(JoinHandle::is_finished) && !self.reported_failure {
            eprintln!("OpenBurseg audio: streaming output failed");
            self.reported_failure = true;
        }
    }
}

impl Drop for HostAudio {
    /// Release the owned resources when the value is dropped.
    fn drop(&mut self) {
        // Only final disposal can abandon a stuck device. A bank switch must
        // still join before opening a replacement on the same device.
        self.running.store(false, Ordering::Release);
        if let Some(worker) = &self.worker {
            let start = std::time::Instant::now();
            while !worker.is_finished() {
                if start.elapsed() >= Duration::from_millis(500) {
                    eprintln!("OpenBurseg audio: shutdown timed out, detaching worker");
                    return;
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        if let Err(error) = self.stop_before_bank_switch() {
            eprintln!("OpenBurseg audio: {error}");
        }
    }
}

#[cfg(test)]
mod tests;
