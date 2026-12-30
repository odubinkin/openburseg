//! Source asset-load and UI descriptor operations. The trace consumer is
//! an explicitly selected host boundary, not a simulated interrupt or VDP.
use super::*;
use crate::emc_loader::boot::dispatch::scenario::briefing::raster::second::decompress::apply_original_c32_from_rom;

use crate::mission_intro::display_setup::sync::begin_original_fe4_wait;

use crate::mission_intro::display_setup::sync::poll_original_fe4_wait;

use crate::mission_intro::display_setup::sync::OriginalFe4WaitProgress;

use crate::mission_intro::display_setup::vdp::queue_submit::submit_original_descriptor_ram;
use crate::mission_intro::display_setup::vdp::queue_submit::ORIGINAL_QUEUE_DESCRIPTOR_RAM;
use crate::mission_intro::display_setup::vdp::queue_submit::ORIGINAL_QUEUE_ENTRY_BYTES;
use crate::mission_intro::display_setup::vdp::queue_submit::ORIGINAL_QUEUE_READ_INDEX_RAM;
use crate::mission_intro::display_setup::vdp::queue_submit::ORIGINAL_QUEUE_RING_BYTES;
use crate::mission_intro::display_setup::vdp::queue_submit::ORIGINAL_QUEUE_WRITE_INDEX_RAM;

use crate::mission_intro::display_setup::vdp::VdpWriteRun;
pub mod assets;
pub(crate) mod queue;
pub mod screen;
mod sprites;

pub use queue::TransferKind;

pub use sprites::original_project_sprites;

/// The transfer used by the video module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    /// The descriptor stored for this transfer.
    pub descriptor: [u8; 10],
    /// The entity, resource, or operation type.
    pub kind: TransferKind,
    /// Only memory-to-device transfers capture source CPU bytes.
    /// Fill and VRAM-local copy have no CPU payload.
    pub payload: Vec<u8>,
}
/// A direct publication, ordered relative to captured descriptor transfers.
/// Repeated port writes retain their exact run length without storing a
/// synthetic VRAM image. The payload is immutable across trace snapshots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectDisplayPublication {
    /// The after transfers stored for this direct display publication.
    pub after_transfers: usize,
    /// The after waits stored for this direct display publication.
    pub after_waits: usize,
    /// The runs stored for this direct display publication.
    pub runs: std::sync::Arc<[VdpWriteRun]>,
}

/// Host explicitly opts into collecting transfers instead of rendering.
/// No E006 tick, Z80 execution or device status register is fabricated.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TraceConsumer {
    /// The transfers stored for this trace consumer.
    pub transfers: Vec<Transfer>,
    /// The batches stored for this trace consumer.
    pub batches: Vec<TransferBatch>,
    /// The direct display stored for this trace consumer.
    pub direct_display: Vec<DirectDisplayPublication>,
    /// The waits stored for this trace consumer.
    pub waits: usize,
    /// The ordinary exporter acknowledges loader waits without a clock.
    /// Differential tests can instead drive them through real callbacks.
    #[cfg(any())]
    pub(crate) vblank: Option<super::runtime::frame::VblankObservation>,
    /// The observations stored for this trace consumer.
    #[cfg(any())]
    pub(crate) observations: Vec<super::runtime::frame::InterruptReport>,
}

/// The transfer batch used by the video module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferBatch {
    /// The transfers stored for this transfer batch.
    pub transfers: std::ops::Range<usize>,
    /// Whether display enabled applies to this transfer batch.
    pub display_enabled: bool,
}

impl TraceConsumer {
    /// Capture the pending descriptor ring at the actual wait, before
    /// reusable scratch RAM can be overwritten. This explicit host sink
    /// acknowledges all requests without applying the interrupt quota,
    /// synthesizing VDP memory, or advancing an interrupt.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `r` The r to update.
    ///
    /// Returns the computed index or count, or an error if the operation cannot complete.
    pub fn acknowledge(&mut self, rom: &Cartridge, r: &mut GenesisRam) -> Result<usize, Error> {
        queue::guard_queue(rom)?;
        self.acknowledge_descriptors(rom, r)
    }

    /// Capture a bounded descriptor batch after validating the dispatch table.
    ///
    /// - `rom` The cartridge containing any ROM-backed transfer payloads.
    /// - `r` Scratch RAM containing the queue and receiving its new read index.
    ///
    /// Returns the number of transfers acknowledged, or an error for an invalid batch.
    fn acknowledge_descriptors(
        &mut self,
        rom: &Cartridge,
        r: &mut GenesisRam,
    ) -> Result<usize, Error> {
        let mut rd = word(r, ORIGINAL_QUEUE_READ_INDEX_RAM)?;
        let wr = word(r, ORIGINAL_QUEUE_WRITE_INDEX_RAM)?;
        if rd >= ORIGINAL_QUEUE_RING_BYTES
            || wr >= ORIGINAL_QUEUE_RING_BYTES
            || rd % ORIGINAL_QUEUE_ENTRY_BYTES != 0
            || wr % ORIGINAL_QUEUE_ENTRY_BYTES != 0
        {
            return Err(Error::Invalid("invalid VDP ring indices"));
        }
        let mut transfers = Vec::new();
        while rd != wr {
            let a = ORIGINAL_QUEUE_DESCRIPTOR_RAM + u32::from(rd);
            transfers.push(queue::Descriptor::read(r, a)?.receipt(rom, r)?);
            rd = (rd + ORIGINAL_QUEUE_ENTRY_BYTES) % ORIGINAL_QUEUE_RING_BYTES;
        }
        r.write_word(ORIGINAL_QUEUE_READ_INDEX_RAM, wr)?;
        let count = transfers.len();
        self.record_batch(r, transfers)?;
        Ok(count)
    }

    /// Record the batch.
    ///
    /// - `r` A `GenesisRam` value supplied to the batch operation.
    /// - `transfers` The transfers used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn record_batch(&mut self, r: &GenesisRam, transfers: Vec<Transfer>) -> Result<(), Error> {
        if !transfers.is_empty() {
            let first = self.transfers.len();
            self.batches.push(TransferBatch {
                transfers: first..first + transfers.len(),
                display_enabled: word(r, 0xffe00c)? & 0x40 != 0,
            });
            self.transfers.extend(transfers);
        }
        Ok(())
    }

    /// Obtain the service wait for the trace consumer.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `r` The r to update.
    /// - `latched_word` The latched word used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn service_wait(
        &mut self,
        rom: &Cartridge,
        r: &mut GenesisRam,
        latched_word: u16,
    ) -> Result<(), Error> {
        if latched_word != word(r, ORIGINAL_QUEUE_WRITE_INDEX_RAM)? {
            return Err(Error::Invalid("FE4 latch changed before acknowledgment"));
        }
        #[cfg(any())]
        if let Some(observation) = self.vblank {
            while word(r, ORIGINAL_QUEUE_READ_INDEX_RAM)? != latched_word {
                let frame = super::runtime::frame::observe_original_vblank(rom, r, &observation)?;
                if frame.dma.queued.is_empty() {
                    return Err(Error::Invalid("loader callback did not advance the queue"));
                }
                self.record_batch(r, frame.dma.queued.clone())?;
                self.observations.push(frame);
            }
            return Ok(());
        }
        self.acknowledge(rom, r)?;
        Ok(())
    }

    /// Obtain the wait for the trace consumer.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `r` The r to update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn wait(&mut self, rom: &Cartridge, r: &mut GenesisRam) -> Result<(), Error> {
        let mut trial = r.clone();
        let mut consumer = self.clone();
        match begin_original_fe4_wait(rom, &mut trial)? {
            OriginalFe4WaitProgress::Returned => {}
            OriginalFe4WaitProgress::Pending(token) => {
                consumer.service_wait(rom, &mut trial, token.latched_word())?;
                if !matches!(
                    poll_original_fe4_wait(rom, &mut trial, token)?,
                    OriginalFe4WaitProgress::Returned
                ) {
                    return Err(Error::Invalid("trace consumer did not complete FE4"));
                }
            }
        }
        *r = trial;
        *self = consumer;
        self.waits += 1;
        Ok(())
    }
}

/// Obtain the submit for the video.
///
/// - `rom` The cartridge image from which to read.
/// - `r` The r to update.
/// - `mode` The active mode that selects the processing rules.
/// - `control` The player's selection and input state.
/// - `source` The source record or origin of the operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn submit(
    rom: &Cartridge,
    r: &mut GenesisRam,
    mode: u16,
    control: u32,
    source: u32,
) -> Result<(), Error> {
    if control as u16 == 0 {
        return Err(Error::Invalid(
            "zero-length transfer outside modeled caller",
        ));
    }
    submit_original_descriptor_ram(rom, r, mode, control, source, 0)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_queue_does_not_acknowledge_a_partially_decoded_batch() {
        let rom = Cartridge::from_test_bytes(Vec::new());
        let mut ram = GenesisRam::zeroed_test_fixture();
        let mut sink = TraceConsumer::default();
        let last = ORIGINAL_QUEUE_RING_BYTES - ORIGINAL_QUEUE_ENTRY_BYTES;
        let valid = queue::Descriptor {
            mode: 0x0300,
            source: 0x4872,
            destination: 0x4211,
            count: 19,
        };
        let invalid = queue::Descriptor { count: 0, ..valid };
        ram.write_word(ORIGINAL_QUEUE_READ_INDEX_RAM, last).unwrap();
        ram.write_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM, 10).unwrap();
        ram.write(
            ORIGINAL_QUEUE_DESCRIPTOR_RAM + u32::from(last),
            &valid.encode(),
        )
        .unwrap();
        ram.write(ORIGINAL_QUEUE_DESCRIPTOR_RAM, &invalid.encode())
            .unwrap();
        let saved = ram.clone();
        assert_eq!(
            sink.acknowledge_descriptors(&rom, &mut ram),
            Err(Error::Invalid("unsupported DMA count"))
        );
        assert_eq!(ram, saved);
        assert!(sink.batches.is_empty());
        assert!(sink.transfers.is_empty());

        ram.write(ORIGINAL_QUEUE_DESCRIPTOR_RAM, &valid.encode())
            .unwrap();
        assert_eq!(sink.acknowledge_descriptors(&rom, &mut ram), Ok(2));
        assert_eq!(sink.batches[0].transfers, 0..2);
        assert!(!sink.batches[0].display_enabled);
        assert_eq!(sink.acknowledge_descriptors(&rom, &mut ram), Ok(0));
        assert_eq!(sink.batches.len(), 1);

        ram.write_word(ORIGINAL_QUEUE_READ_INDEX_RAM, 1).unwrap();
        assert_eq!(
            sink.acknowledge_descriptors(&rom, &mut ram),
            Err(Error::Invalid("invalid VDP ring indices"))
        );
        assert_eq!(
            sink.service_wait(&rom, &mut ram, 0),
            Err(Error::Invalid("FE4 latch changed before acknowledgment"))
        );
        assert!(submit(&rom, &mut ram, 0, 0, 0).is_err());
    }

    #[test]
    #[ignore = "requires the locally supplied stock ROM to validate queue and wait routines and the manifest to audit fixture bytes"]
    fn trace_wait_consumes_generated_transfers_and_clears_both_indices() {
        use crate::cartridge::{assert_distinct_from_stock, local_stock_rom};

        let rom = local_stock_rom();
        let mut ram = GenesisRam::zeroed_test_fixture();
        let mut sink = TraceConsumer::default();
        let payload = [0x23, 0x89, 0x12, 0xbe];
        ram.write(0xff3100, &payload).unwrap();
        ram.write_word(0xffe00c, 0x40).unwrap();
        sink.wait(&rom, &mut ram).unwrap();
        assert_eq!(sink.waits, 1);
        assert!(sink.batches.is_empty());
        submit(&rom, &mut ram, 0x0100, 0x1374_0002, 0xff3101).unwrap();
        submit(&rom, &mut ram, 0x0300, 0x3218_0017, 0x8f47).unwrap();
        assert_eq!(word(&ram, ORIGINAL_QUEUE_WRITE_INDEX_RAM).unwrap(), 20);
        sink.wait(&rom, &mut ram).unwrap();
        assert_eq!(sink.waits, 2);
        assert_eq!(
            sink.batches,
            [TransferBatch {
                transfers: 0..2,
                display_enabled: true
            }]
        );
        assert_eq!(sink.transfers[0].payload, payload);
        assert_eq!(sink.transfers[1].kind, TransferKind::Fill { seed: 0x8f47 });
        assert!(sink.transfers[1].payload.is_empty());
        assert_eq!(word(&ram, ORIGINAL_QUEUE_READ_INDEX_RAM).unwrap(), 0);
        assert_eq!(word(&ram, ORIGINAL_QUEUE_WRITE_INDEX_RAM).unwrap(), 0);
        assert_distinct_from_stock(
            sink.transfers
                .iter()
                .map(|t| t.descriptor.to_vec())
                .chain([payload.to_vec()]),
        );
    }
}
