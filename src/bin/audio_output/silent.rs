//! The graphical test harness drives score time using its simulated frame clock.
//! Platform output tests use their own concrete backends directly.
use super::*;
use openburseg::audio::playback::{PcmCue, PcmSink, ScoreScheduler};

#[derive(Default)]
struct SilentPcm(Option<PcmCue>);

impl PcmSink for SilentPcm {
    fn start(&mut self, cue: PcmCue) {
        self.0 = Some(cue);
    }

    fn stop(&mut self) {
        self.0 = None;
    }
}

/// Host audio with no callbacks, threads or operating system resources.
pub struct HostAudio {
    scheduler: ScoreScheduler,
    pcm: SilentPcm,
}

impl HostAudio {
    pub(crate) fn without_device(bank: &AudioBank, _tuning: &Tuning) -> Self {
        Self {
            scheduler: ScoreScheduler::new(bank),
            pcm: SilentPcm::default(),
        }
    }

    pub async fn load(bank: &AudioBank, tuning: &Tuning) -> Result<Self, AssetError> {
        Ok(Self::without_device(bank, tuning))
    }

    pub fn accept(&mut self, command: Command) {
        self.scheduler.accept(command, &mut self.pcm);
    }

    pub fn advance(&mut self, elapsed: Duration) {
        self.scheduler.advance(elapsed, &mut self.pcm);
    }

    pub fn reset(&mut self) {
        self.scheduler.reset(&mut self.pcm);
    }

    pub fn stop_before_bank_switch(&mut self) -> Result<(), AssetError> {
        self.reset();
        Ok(())
    }
}

#[test]
fn simulated_clock_drives_pcm_and_bank_switch_silences_it() {
    let assets = openburseg::authored_host_assets();
    let mut host = HostAudio::without_device(&assets.audio.game, &assets.audio.tuning);
    host.accept(Command::Start(0));
    host.advance(Duration::from_millis(19));
    assert!(host.pcm.0.is_none());
    host.advance(Duration::from_millis(21));
    assert_eq!(host.pcm.0.unwrap().sequence, 0);
    host.stop_before_bank_switch().unwrap();
    assert!(host.pcm.0.is_none());
    host.advance(Duration::from_secs(1));
    assert!(host.pcm.0.is_none());
}
