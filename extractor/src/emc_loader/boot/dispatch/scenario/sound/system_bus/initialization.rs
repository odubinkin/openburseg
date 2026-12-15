//! Source driver upload, reset and bank initialization (68000 only).
//! A bank plan keeps the caller's arguments and requests; replay needs
//! explicit grants and ring heads for *each* transaction. No Z80 state
//! or sound playback is produced by the plan.
use super::*;
use std::sync::Arc;

/// Driver source used by initialization.
pub const DRIVER_SOURCE: usize = 0x00294e;
/// Driver end used by initialization.
pub const DRIVER_END: usize = 0x0041d8;

/// Driver RAM bytes used by initialization.
pub const DRIVER_RAM_BYTES: usize = 0x2000;

/// The driver upload used by the initialization module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverUpload {
    /// The source record or origin of the operation.
    pub source: usize,
    /// The payload stored for this driver upload.
    pub payload: Arc<[u8]>,
    /// The zero bytes stored for this driver upload.
    pub zero_bytes: usize,
}
/// Obtain the original driver upload plan for the initialization.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns the resulting `DriverUpload`, or an error if the operation cannot complete.
pub fn original_driver_upload_plan(rom: &Cartridge) -> Result<DriverUpload, EmcLoaderError> {
    guard(
        rom,
        0x00152a,
        0x00156e,
        "cfc29dc7fa27b74fc1b26fd54372558ce9cb020ecb026cc332b3447be4de73a5",
    )?;
    original_bus_acquire(rom, false)?;
    Ok(DriverUpload {
        source: DRIVER_SOURCE,
        payload: Arc::from(rom.slice(DRIVER_SOURCE, DRIVER_END - DRIVER_SOURCE)?),
        zero_bytes: DRIVER_RAM_BYTES - (DRIVER_END - DRIVER_SOURCE),
    })
}

/// Reset the initialization.
///
/// - `pc` The program counter at the operation.
/// - `value` The value supplied for conversion or assignment.
///
/// Returns the reset.
fn reset(pc: usize, value: u16) -> OriginalZ80BusWrite {
    write(pc, Z80_RESET_PORT, OriginalZ80WriteWidth::Word, value)
}

/// The driver reset used by the initialization module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverReset {
    /// The writes stored for this driver reset.
    pub writes: [OriginalZ80BusWrite; 3],
    /// The delay subtractions stored for this driver reset.
    pub delay_subtractions: u8,
    /// The return program counter stored for this driver reset.
    pub return_pc: usize,
}
/// At 0x156E the driver holds reset for 15 loop iterations, releases the bus,
/// then clears reset and restores the status register. No elapsed time is assumed.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns the resulting `DriverReset`, or an error if the operation cannot complete.
pub fn original_driver_reset(rom: &Cartridge) -> Result<DriverReset, EmcLoaderError> {
    guard(
        rom,
        0x00156e,
        0x001596,
        "26dfe41f41e6082617b751d57ce9f0c22f5a5855d7beb921f35ff156233a08dd",
    )?;
    Ok(DriverReset {
        writes: [reset(0x1574, 0), release(0x1582), reset(0x158a, 0x100)],
        delay_subtractions: 15,
        return_pc: 0x1594,
    })
}

/// Supported types of packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketKind {
    /// The raw byte alternative for packet kind.
    RawByte(i32),
    /// The raw long24 alternative for packet kind.
    RawLong24(i32),
    /// The stop all alternative for packet kind.
    StopAll,
}
/// The sound packet plan used by the initialization module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundPacketPlan {
    /// The caller program counter stored for this sound packet plan.
    pub caller_pc: usize,
    /// The entity, resource, or operation type.
    pub kind: PacketKind,
}
impl SoundPacketPlan {
    /// Obtain the guard for the sound packet plan.
    ///
    /// - `rom` The cartridge image from which to read.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn guard(self, rom: &Cartridge) -> Result<(), EmcLoaderError> {
        let (a, z, sha) = match self.kind {
            PacketKind::RawByte(_) => (
                0x0015f8,
                0x001608,
                "ff64908fd3af1ce1606ed81b826e26e597ee67b9db7dd0209a1fc34300d553aa",
            ),
            PacketKind::RawLong24(_) => (
                0x001608,
                0x001624,
                "f4de8ffaf30c367fd31131c73e83e3ae8b4cd42155781561a0a628ed86ad10b9",
            ),
            PacketKind::StopAll => (
                0x0016a6,
                0x0016b4,
                "b3ddfe0847e75418700b42dbc35698df1d0d1fcbcc48bf199a2fbbf28df1e0df",
            ),
        };
        guard(rom, a, z, sha)?;
        guard_sound_rom(rom)
    }
}

/// The sound initialization used by the initialization module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundInitialization {
    /// The original four long stack arguments in callee order.
    pub arguments: [u32; 4],
    /// The driver stored for this sound initialization.
    pub driver: DriverUpload,
    /// The reset stored for this sound initialization.
    pub reset: DriverReset,
    /// The packets stored for this sound initialization.
    pub packets: [SoundPacketPlan; 6],
}

/// At 0x1624 the driver upload and reset precede two single-byte requests
/// and four three-byte requests. Each longer request sends the low 24 bits
/// of its argument in little-endian order.
///
/// - `rom` The cartridge image from which to read.
/// - `arguments` The arguments used by this operation.
///
/// Returns the resulting `SoundInitialization`, or an error if the operation cannot complete.
pub fn original_sound_initialization(
    rom: &Cartridge,
    arguments: [u32; 4],
) -> Result<SoundInitialization, EmcLoaderError> {
    guard(
        rom,
        0x001624,
        0x001664,
        "635b15f930d7874371aaef23b4369857c161ec8a3d4f8c6583e58afe8ef66855",
    )?;
    let packets = [
        SoundPacketPlan {
            caller_pc: 0x1634,
            kind: PacketKind::RawByte(-1),
        },
        SoundPacketPlan {
            caller_pc: 0x163c,
            kind: PacketKind::RawByte(11),
        },
        SoundPacketPlan {
            caller_pc: 0x1644,
            kind: PacketKind::RawLong24(arguments[0] as i32),
        },
        SoundPacketPlan {
            caller_pc: 0x164c,
            kind: PacketKind::RawLong24(arguments[1] as i32),
        },
        SoundPacketPlan {
            caller_pc: 0x1654,
            kind: PacketKind::RawLong24(arguments[2] as i32),
        },
        SoundPacketPlan {
            caller_pc: 0x165c,
            kind: PacketKind::RawLong24(arguments[3] as i32),
        },
    ];
    for p in packets {
        p.guard(rom)?;
    }
    Ok(SoundInitialization {
        arguments,
        driver: original_driver_upload_plan(rom)?,
        reset: original_driver_reset(rom)?,
        packets,
    })
}

/// The possible sound bank values used by initialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundBank {
    /// The title alternative for sound bank.
    Title,
    /// The game alternative for sound bank.
    Game,
}
/// The sound bank plan used by the initialization module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundBankPlan {
    /// The resource or memory bank to use.
    pub bank: SoundBank,
    /// The prelude associated with this sound bank plan, when present.
    pub prelude: Option<SoundPacketPlan>,
    /// The initializations stored for this sound bank plan.
    pub initializations: Vec<SoundInitialization>,
    /// The final RAM latch stores of 02DC98, not a device return.
    pub clears_controller_on_return: bool,
}
/// Preserve request order at 0x2DC98 and 0x2DCE8. Both begin with four
/// sentinel pointers before loading the selected bank. The stack presents
/// arguments in reverse order.
///
/// - `rom` The cartridge image from which to read.
/// - `bank` The resource or memory bank to use.
///
/// Returns the resulting `SoundBankPlan`, or an error if the operation cannot complete.
pub fn original_sound_bank_plan(
    rom: &Cartridge,
    bank: SoundBank,
) -> Result<SoundBankPlan, EmcLoaderError> {
    let (prelude, args, clear) = match bank {
        SoundBank::Title => {
            guard(
                rom,
                0x02dce8,
                0x02dd1e,
                "298d8a2e1ffe2518d9d88f8acc37d3c9cb40622c479073ca3ab215b68697f527",
            )?;
            (
                None,
                vec![[0x2dce4; 4], [0xd0252, 0xd01f5, 0xcf914, 0xc8104]],
                false,
            )
        }
        SoundBank::Game => {
            guard(
                rom,
                0x02dc98,
                0x02dce8,
                "6ccc556438fe5012169d3bc82e3f6bdae3b5b9e319d0aaa3df899a2f24cddb26",
            )?;
            (
                Some(SoundPacketPlan {
                    caller_pc: 0x2dc98,
                    kind: PacketKind::StopAll,
                }),
                vec![[0x2dce4; 4], [0xfe25a, 0xfe129, 0xf6307, 0xd0663]],
                true,
            )
        }
    };
    if let Some(p) = prelude {
        p.guard(rom)?;
    }
    let initializations = args
        .into_iter()
        .map(|a| original_sound_initialization(rom, a))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SoundBankPlan {
        bank,
        prelude,
        initializations,
        clears_controller_on_return: clear,
    })
}
