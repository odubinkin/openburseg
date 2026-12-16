//! General 038E CPU entry with explicit FD4 continuation.
use super::*;

/// The descriptor submission used by the resumable module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DescriptorSubmission {
    /// Number of descriptors written by this invocation (not consumed).
    pub entries: usize,
    /// Final index recorded for this descriptor submission.
    pub final_index: u16,
    /// Control word after submission, including doubling for an unsplit transfer.
    pub control: u32,
    /// The source record or origin of the operation.
    pub source: u32,
    /// The last descriptor associated with this descriptor submission, when present.
    pub last_descriptor: Option<u32>,
}

/// The state maintained across observations.
#[derive(Debug, Clone, PartialEq, Eq)]
struct State {
    /// The active mode that selects the processing rules.
    mode: u16,
    /// The player's selection and input state.
    control: u32,
    /// The source record or origin of the operation.
    source: u32,
    /// The next stored for this state.
    next: u16,
    /// The saved flag stored for this state.
    saved_flag: u8,
    /// The entries stored for this state.
    entries: usize,
    /// The last descriptor associated with this state, when present.
    last_descriptor: Option<u32>,
    /// Whether bounded applies to this state.
    bounded: bool,
}

/// The pending descriptor submission used by the resumable module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingDescriptorSubmission {
    /// The state stored for this pending descriptor submission.
    state: State,
    /// The latched tick stored for this pending descriptor submission.
    latched_tick: u16,
}

/// The possible descriptor submit progress values used by resumable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DescriptorSubmitProgress {
    /// The operation is waiting for its next observation.
    Waiting(PendingDescriptorSubmission),
    /// The returned alternative for descriptor submit progress.
    Returned(DescriptorSubmission),
}

/// Guard the entry.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn guard_entry(rom: &Cartridge) -> Result<(), MissionIntroError> {
    if !rom.matches_region(
        ORIGINAL_QUEUE_SUBMIT_PC,
        142,
        "3d32711754cfede3aae5e6fc7cd610b822b7a6118685204938e47f0a19f775aa",
    )? || !rom.matches_region(
        ORIGINAL_QUEUE_TICK_WAIT_PC,
        16,
        "e1aedce284a50e47c097ea2c62f206c9d1fa6b9d66abb694e609bf342b8c66c8",
    )?
    {
        return Err(MissionIntroError::Invalid(
            "original 038E/FD4 source changed",
        ));
    }
    Ok(())
}

/// Obtain the raw slot for the resumable.
///
/// - `ram` The emulated RAM image to read or update.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
fn raw_slot(ram: &GenesisRam) -> Result<(u16, u16, bool), MissionIntroError> {
    let old = ram.read_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM)?;
    let mut next = old.wrapping_add(10);
    // Only signed offsets at or above the ring size wrap to zero.
    if next as i16 >= ORIGINAL_QUEUE_RING_BYTES as i16 {
        next = 0;
    }
    Ok((
        old,
        next,
        next == ram.read_word(ORIGINAL_QUEUE_READ_INDEX_RAM)?,
    ))
}

/// Store the word.
///
/// - `ram` The emulated RAM image to read or update.
/// - `address` The memory address to read, write, or resolve.
/// - `value` The value supplied for conversion or assignment.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn store_word(ram: &mut GenesisRam, address: u32, value: u16) -> Result<(), MissionIntroError> {
    if address & 1 != 0 {
        return Err(MissionIntroError::Invalid(
            "odd original 038E descriptor address",
        ));
    }
    ram.write_word(address & 0x00ff_ffff, value)?;
    Ok(())
}

/// Store the long.
///
/// - `ram` The emulated RAM image to read or update.
/// - `address` The memory address to read, write, or resolve.
/// - `value` The value supplied for conversion or assignment.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn store_long(ram: &mut GenesisRam, address: u32, value: u32) -> Result<(), MissionIntroError> {
    store_word(ram, address, (value >> 16) as u16)?;
    store_word(ram, address.wrapping_add(2), value as u16)
}

/// Advance the resumable.
///
/// - `ram` The emulated RAM image to read or update.
/// - `state` The state used by this operation.
///
/// Returns the resulting `DescriptorSubmitProgress`, or an error if the operation cannot complete.
fn advance(
    ram: &mut GenesisRam,
    mut state: State,
) -> Result<DescriptorSubmitProgress, MissionIntroError> {
    while state.control as u16 != 0 {
        // 039C clears the flag on every retry, before the index reads.
        ram.write(ORIGINAL_QUEUE_FLAG_RAM, &[0])?;
        let (old, next, full) = if state.bounded {
            queue_slot(ram)?
        } else {
            raw_slot(ram)?
        };
        state.next = next;
        if full {
            ram.write(ORIGINAL_QUEUE_FLAG_RAM, &[0xff])?;
            return Ok(DescriptorSubmitProgress::Waiting(
                PendingDescriptorSubmission {
                    state,
                    latched_tick: ram.read_word(ORIGINAL_QUEUE_TICK_RAM)?,
                },
            ));
        }
        let descriptor = 0xffffe02au32.wrapping_add_signed(i32::from(old as i16));
        let bus = state.source & 0x00ff_ffff;
        store_word(ram, descriptor, state.mode)?;
        store_long(ram, descriptor.wrapping_add(2), bus)?;
        store_long(ram, descriptor.wrapping_add(6), state.control)?;
        state.entries += 1;
        state.last_descriptor = Some(descriptor);
        if state.mode as i16 >= 0x0300 {
            break;
        }
        let doubled = (state.control as u16).wrapping_mul(2);
        state.control = (state.control & 0xffff0000) | u32::from(doubled);
        let end = bus.wrapping_add(u32::from(doubled));
        if bus >> 16 == end >> 16 {
            break;
        }
        let remainder_bytes = end as u16;
        let first_bytes = doubled.wrapping_sub(remainder_bytes);
        state.source = state
            .source
            .wrapping_add_signed(i32::from(first_bytes as i16));
        let destination = ((state.control >> 16) as u16).wrapping_add(first_bytes);
        state.control = (u32::from(destination) << 16) | u32::from(remainder_bytes >> 1);
        store_word(ram, descriptor.wrapping_add(8), first_bytes >> 1)?;
        // The first split is visible to the interrupt before the next wait.
        ram.write_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM, state.next)?;
    }
    ram.write_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM, state.next)?;
    ram.write(ORIGINAL_QUEUE_FLAG_RAM, &[state.saved_flag])?;
    Ok(DescriptorSubmitProgress::Returned(DescriptorSubmission {
        entries: state.entries,
        final_index: state.next,
        control: state.control,
        source: state.source,
        last_descriptor: state.last_descriptor,
    }))
}

/// Obtain the begin for the resumable.
///
/// - `rom` The cartridge image from which to read.
/// - `ram` The emulated RAM image to read or update.
/// - `mode` The active mode that selects the processing rules.
/// - `control` The player's selection and input state.
/// - `source` The source record or origin of the operation.
/// - `incoming_d2` The incoming d2 used by this operation.
/// - `bounded` Whether bounded applies to this operation.
///
/// Returns the resulting `DescriptorSubmitProgress`, or an error if the operation cannot complete.
pub(super) fn begin(
    rom: &Cartridge,
    ram: &mut GenesisRam,
    mode: u16,
    control: u32,
    source: u32,
    incoming_d2: u16,
    bounded: bool,
) -> Result<DescriptorSubmitProgress, MissionIntroError> {
    guard_entry(rom)?;
    let mut trial = ram.clone();
    let state = State {
        mode,
        control,
        source,
        next: incoming_d2,
        saved_flag: trial.slice(ORIGINAL_QUEUE_FLAG_RAM, 1)?[0],
        entries: 0,
        last_descriptor: None,
        bounded,
    };
    let progress = advance(&mut trial, state)?;
    *ram = trial;
    Ok(progress)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_transfer_publishes_the_first_descriptor_before_waiting_for_room() {
        let mut ram = GenesisRam::zeroed_test_fixture();
        let last = ORIGINAL_QUEUE_RING_BYTES - ORIGINAL_QUEUE_ENTRY_BYTES;
        ram.write_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM, last)
            .unwrap();
        ram.write_word(ORIGINAL_QUEUE_READ_INDEX_RAM, 10).unwrap();
        ram.write_word(ORIGINAL_QUEUE_TICK_RAM, 121).unwrap();
        let state = State {
            mode: 0x0210,
            control: 0x0120_0004,
            source: 0xffab_fffc,
            next: last,
            saved_flag: 0x48,
            entries: 0,
            last_descriptor: None,
            bounded: true,
        };

        let DescriptorSubmitProgress::Waiting(pending) = advance(&mut ram, state).unwrap() else {
            panic!("the second descriptor should wait for the consumer");
        };
        assert_eq!(pending.latched_tick, 121);
        assert_eq!(pending.state.entries, 1);
        assert_eq!(ram.read_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM).unwrap(), 0);
        assert_eq!(ram.slice(ORIGINAL_QUEUE_FLAG_RAM, 1).unwrap(), &[255]);
        assert_eq!(
            ram.slice(ORIGINAL_QUEUE_DESCRIPTOR_RAM + u32::from(last), 10)
                .unwrap(),
            // provenance: Expected descriptor bytes for the test's invented queue address and flags.
            &[0x02, 0x10, 0x00, 0xab, 0xff, 0xfc, 0x01, 0x20, 0, 2]
        );
        assert_eq!(
            ram.slice(ORIGINAL_QUEUE_DESCRIPTOR_RAM, 10).unwrap(),
            &[0; 10]
        );

        ram.write_word(ORIGINAL_QUEUE_TICK_RAM, 122).unwrap();
        ram.write_word(ORIGINAL_QUEUE_READ_INDEX_RAM, 20).unwrap();
        assert_eq!(
            advance(&mut ram, pending.state).unwrap(),
            DescriptorSubmitProgress::Returned(DescriptorSubmission {
                entries: 2,
                final_index: 10,
                control: 0x0124_0004,
                source: 0xffac_0000,
                last_descriptor: Some(0xffff_e02a),
            })
        );
        assert_eq!(ram.read_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM).unwrap(), 10);
        assert_eq!(ram.slice(ORIGINAL_QUEUE_FLAG_RAM, 1).unwrap(), &[0x48]);
        assert_eq!(
            ram.slice(ORIGINAL_QUEUE_DESCRIPTOR_RAM, 10).unwrap(),
            &[0x02, 0x10, 0x00, 0xac, 0, 0, 0x01, 0x24, 0, 2]
        );
    }

    #[test]
    fn raw_fill_wraps_the_write_index_without_doubling_its_length() {
        let mut ram = GenesisRam::zeroed_test_fixture();
        let last = ORIGINAL_QUEUE_RING_BYTES - ORIGINAL_QUEUE_ENTRY_BYTES;
        ram.write_word(ORIGINAL_QUEUE_WRITE_INDEX_RAM, last)
            .unwrap();
        ram.write_word(ORIGINAL_QUEUE_READ_INDEX_RAM, 20).unwrap();
        let state = State {
            mode: 0x0300,
            control: 0x0055_0015,
            source: 0xc5_0099,
            next: last,
            saved_flag: 5,
            entries: 0,
            last_descriptor: None,
            bounded: false,
        };
        assert_eq!(
            advance(&mut ram, state).unwrap(),
            DescriptorSubmitProgress::Returned(DescriptorSubmission {
                entries: 1,
                final_index: 0,
                control: 0x0055_0015,
                source: 0xc5_0099,
                last_descriptor: Some(0xffff_e02a + u32::from(last)),
            })
        );
        assert_eq!(
            ram.slice(ORIGINAL_QUEUE_DESCRIPTOR_RAM + u32::from(last), 10)
                .unwrap(),
            &[3, 0, 0, 0xc5, 0, 0x99, 0, 0x55, 0, 0x15]
        );
    }
}
