//! Source descriptor classes of 00082E, including device-local operations.
//! A receipt does not claim that VDP memory has been written or read.
use super::*;

/// The possible memory destination values used by queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryDestination {
    /// The VRAM alternative for memory destination.
    Vram,
    /// The CRAM alternative for memory destination.
    Cram,
    /// The VSRAM alternative for memory destination.
    Vsram,
}

/// Supported types of transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferKind {
    /// The payload is a snapshot of the aligned 68000 source bytes.
    Memory {
        /// The selected entity, cell, or other target.
        target: MemoryDestination,
        /// The aligned source stored for this memory.
        aligned_source: u32,
    },
    /// The original CPU writes this seed word to the data port. The
    /// device's subsequent byte fill is deliberately not simulated.
    Fill {
        /// The seed stored for this fill.
        seed: u16 },
    /// The original writes the low 16-bit VRAM address to R95/R96.
    /// No source bytes are available without an external device.
    VramCopy {
        /// The source record or origin of the operation.
        source: u16 },
}

/// The descriptor used by the queue module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Descriptor {
    /// The active mode that selects the processing rules.
    pub mode: u16,
    /// The source record or origin of the operation.
    pub source: u32,
    /// The destination stored for this descriptor.
    pub destination: u16,
    /// The number of records or iterations to process.
    pub count: u16,
}
impl Descriptor {
    /// Obtain the class for the descriptor.
    ///
    /// Returns the class.
    pub fn class(self) -> u16 {
        self.mode >> 8
    }
    /// Read the descriptor.
    ///
    /// - `r` A `GenesisRam` value supplied to the descriptor operation.
    /// - `a` The first operand.
    ///
    /// Returns the result of the read operation or its error.
    pub fn read(r: &GenesisRam, a: u32) -> Result<Self, Error> {
        let d = Self {
            mode: word(r, a)?,
            source: long(r, a + 2)?,
            destination: word(r, a + 6)?,
            count: word(r, a + 8)?,
        };
        if d.class() > 4 {
            // The ROM has five entries, with no runtime range check.
            // Do not invent a target from adjacent code or data.
            return Err(Error::Invalid("DMA class outside source jump table"));
        }
        if d.count == 0 || (d.class() < 3 && d.count > 0x7fff) {
            return Err(Error::Invalid("unsupported DMA count"));
        }
        // 038E masks source to 24 bits. 08F2 masks VRAM transfers
        // again, whereas CRAM/VSRAM use D5 directly for R97.
        // A device-local split can legitimately advance the long
        // source beyond 24 bits: only its low word is used by 09D4.
        if matches!(d.class(), 1 | 2) && d.source > 0x00ff_ffff {
            return Err(Error::Invalid("DMA source outside producer address domain"));
        }
        Ok(d)
    }
    /// Obtain the encode for the descriptor.
    ///
    /// Returns the encode values in the order shown by the signature.
    pub fn encode(self) -> [u8; 10] {
        let mut bytes = [0; 10];
        bytes[..2].copy_from_slice(&self.mode.to_be_bytes());
        bytes[2..6].copy_from_slice(&self.source.to_be_bytes());
        bytes[6..8].copy_from_slice(&self.destination.to_be_bytes());
        bytes[8..].copy_from_slice(&self.count.to_be_bytes());
        bytes
    }
    /// Obtain the receipt for the descriptor.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `r` A `GenesisRam` value supplied to the receipt operation.
    ///
    /// Returns the resulting `Transfer`, or an error if the operation cannot complete.
    pub fn receipt(self, rom: &Cartridge, r: &GenesisRam) -> Result<Transfer, Error> {
        let (kind, payload) = match self.class() {
            0..=2 => {
                let source = bus(self.source) & !1;
                let target = match self.class() {
                    0 => MemoryDestination::Vram,
                    1 => MemoryDestination::Cram,
                    2 => MemoryDestination::Vsram,
                    _ => unreachable!(),
                };
                (
                    TransferKind::Memory {
                        target,
                        aligned_source: source,
                    },
                    mapped(rom, r, source, usize::from(self.count) * 2)?,
                )
            }
            3 => (
                TransferKind::Fill {
                    seed: self.source as u16,
                },
                Vec::new(),
            ),
            4 => (
                TransferKind::VramCopy {
                    source: self.source as u16,
                },
                Vec::new(),
            ),
            _ => unreachable!(),
        };
        Ok(Transfer {
            descriptor: self.encode(),
            kind,
            payload,
        })
    }
}

/// Guard the actual five-entry absolute table, memory handler, fill and
/// copy branches together. The table is inside the first guarded range.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns success after the operation completes, or the error that interrupted it.
pub(crate) fn guard_queue(rom: &Cartridge) -> Result<(), Error> {
    for (start, end, digest) in [
        (
            0x00082e,
            0x00097e,
            "e43cf4c54a738fb6d8b341e8d35ca5a487efdbf4f589008dc155838a5b9d1cde",
        ),
        (
            0x00097e,
            0x0009d4,
            "3c9a60bb182befbca4cff331c969795f07d2dbb79adc630ed71fbf32ed6c948b",
        ),
        (
            0x0009d4,
            0x000a3c,
            "e75b08efacf9368f19c80a992251200b6ebabbc5012b9e7428ed39143b3ba603",
        ),
    ] {
        guard(rom, start, end, digest)?;
    }
    Ok(())
}
