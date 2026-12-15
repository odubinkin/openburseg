use super::*;
use openburseg::audio::{self, AudioBank, Sequence, Tuning};

#[path = "../../../audio/synth/test_fixtures.rs"]
mod test_fixtures;

type Block = [i16; SAMPLES];

fn desktop_fixture() -> (AudioBank, Tuning) {
    let (mut bank, tuning) = test_fixtures::audio_fixture();
    // Play each voice type on its own so an audible voice cannot mask silence
    // from another type in the device tests.
    bank.sequences = bank
        .sequences
        .pop()
        .unwrap()
        .tracks
        .into_iter()
        .map(|track| Sequence { tracks: vec![track] })
        .collect();
    (bank, tuning)
}

struct CapturedOutput {
    blocks: Sender<Block>,
    next: Receiver<()>,
    flushed: Sender<()>,
}

impl Device for CapturedOutput {
    fn write(&mut self, samples: &Block, running: &AtomicBool) -> Result<(), AssetError> {
        self.blocks.send(*samples).unwrap();
        // Pace the worker so that the test can send commands between blocks.
        while running.load(Ordering::Acquire) {
            match self.next.recv_timeout(Duration::from_millis(10)) {
                Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
        Ok(())
    }

    fn stop(&mut self) -> Result<(), AssetError> {
        self.flushed.send(()).unwrap();
        Ok(())
    }
}

#[test]
fn desktop_stream_plays_fm_psg_and_pcm_then_flushes_the_retired_bank() {
    let (bank, tuning) = desktop_fixture();
    for sequence in 0..u8::try_from(bank.sequences.len()).unwrap() {
        let (blocks, captured) = mpsc::channel();
        let (advance, next) = mpsc::channel();
        let (flushed, stopped) = mpsc::channel();
        let mut host = HostAudio::start(AudioEngine::new(&bank, &tuning), move || {
            Ok(CapturedOutput {
                blocks,
                next,
                flushed,
            })
        })
        .unwrap();
        let mut reference = AudioEngine::new(&bank, &tuning);
        let read = || captured.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(read(), [0; SAMPLES]);
        reference.render(&mut [0.0; SAMPLES]);

        host.accept(Command::Start(sequence));
        assert!(reference.accept(Command::Start(sequence)));
        let mut audible = 0;
        for _ in 0..40 {
            advance.send(()).unwrap();
            let mut expected = [0.0; SAMPLES];
            reference.render(&mut expected);
            let block = read();
            assert_eq!(
                block,
                expected.map(|value| (value * 32768.0).round() as i16)
            );
            audible += usize::from(block.iter().any(|sample| sample.abs_diff(0) > 32));
        }
        assert!(audible > 0, "sequence {sequence}");
        let stats = reference.stats();
        assert_eq!(
            [
                stats.fm_notes,
                stats.tone_notes,
                stats.noise_notes,
                stats.pcm_notes,
            ],
            std::array::from_fn(|index| u64::from(index == usize::from(sequence))),
        );

        host.reset();
        advance.send(()).unwrap();
        assert_eq!(read(), [0; SAMPLES]);

        host.accept(Command::Start(sequence));
        assert!(
            (0..40).any(|_| {
                advance.send(()).unwrap();
                read().iter().any(|&sample| sample != 0)
            }),
            "sequence {sequence} after reset"
        );
        host.advance(Duration::ZERO);
        host.stop_before_bank_switch().unwrap();
        assert_eq!(stopped.try_recv(), Ok(()));
        assert_eq!(captured.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        println!(
            "Sequence {sequence}: {audible} audible stereo blocks, reset silence and bank flush"
        );
    }
}

#[test]
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[ignore = "requires the default audio device"]
fn desktop_stream_submits_audible_blocks_to_default_device() {
    #[cfg(target_os = "linux")]
    use linux::Output;
    #[cfg(target_os = "windows")]
    use windows::Output;

    struct ObservedOutput {
        device: Output,
        audible: Sender<()>,
    }

    impl Device for ObservedOutput {
        fn write(&mut self, samples: &Block, running: &AtomicBool) -> Result<(), AssetError> {
            self.device.write(samples, running)?;
            if running.load(Ordering::Acquire)
                && samples.iter().any(|sample| sample.abs_diff(0) > 32)
            {
                let _ = self.audible.send(());
            }
            Ok(())
        }

        fn stop(&mut self) -> Result<(), AssetError> {
            self.device.stop()
        }
    }

    let (bank, tuning) = desktop_fixture();
    for sequence in 0..u8::try_from(bank.sequences.len()).unwrap() {
        let (audible, observed) = mpsc::channel();
        let mut host = HostAudio::start(AudioEngine::new(&bank, &tuning), move || {
            Ok(ObservedOutput {
                device: Output::open()?,
                audible,
            })
        })
        .unwrap();
        host.accept(Command::Start(sequence));
        observed.recv_timeout(Duration::from_secs(2)).unwrap();
        host.stop_before_bank_switch().unwrap();
    }
}
