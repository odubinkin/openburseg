//! Bounded 64 KiB scratch space for decoding cartridge data.

use std::fmt;

/// RAM start used by RAM.
pub const RAM_START: u32 = 0x00ff_0000;
/// RAM bytes used by RAM.
pub const RAM_BYTES: usize = 65_536;

/// The possible RAM error values used by RAM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RamError {
    /// Failure caused by out of range.
    OutOfRange {
        /// The memory address to read, write, or resolve.
        address: u32,
        /// The number of elements to read or process.
        length: usize,
    },
}
impl fmt::Display for RamError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { address, length } => write!(
                f,
                "RAM access at 0x{address:08X} for {length} bytes is not in 0xFF0000..=0xFFFFFF"
            ),
        }
    }
}

/// The genesis RAM used by the RAM module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenesisRam {
    /// The byte sequence to read, copy, or interpret.
    bytes: Vec<u8>,
}

impl GenesisRam {
    /// Synthetic RAM fixture for tests and isolated ROM-procedure previews.
    /// Zero-filled RAM is NOT asserted to be the hardware's initial state.
    ///
    /// Returns the constructed genesis RAM.
    pub fn zeroed_test_fixture() -> Self {
        Self {
            bytes: vec![0; RAM_BYTES],
        }
    }

    /// Obtain the range for the genesis RAM.
    ///
    /// - `address` The memory address to read, write, or resolve.
    /// - `length` The number of elements to read or process.
    ///
    /// Returns the computed value, or an error if the operation cannot complete.
    fn range(address: u32, length: usize) -> Result<std::ops::Range<usize>, RamError> {
        let start = address
            .checked_sub(RAM_START)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or(RamError::OutOfRange { address, length })?;
        let end = start
            .checked_add(length)
            .filter(|&n| n <= RAM_BYTES)
            .ok_or(RamError::OutOfRange { address, length })?;
        Ok(start..end)
    }

    /// Obtain the slice for the genesis RAM.
    ///
    /// - `address` The memory address to read, write, or resolve.
    /// - `length` The number of elements to read or process.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    pub fn slice(&self, address: u32, length: usize) -> Result<&[u8], RamError> {
        let range = Self::range(address, length)?;
        Ok(&self.bytes[range])
    }

    /// Obtain the slice mut for the genesis RAM.
    ///
    /// - `address` The memory address to read, write, or resolve.
    /// - `length` The number of elements to read or process.
    ///
    /// Returns the populated output array, or an error if the operation cannot complete.
    pub fn slice_mut(&mut self, address: u32, length: usize) -> Result<&mut [u8], RamError> {
        let range = Self::range(address, length)?;
        Ok(&mut self.bytes[range])
    }

    /// Read the word.
    ///
    /// - `address` The memory address to read, write, or resolve.
    ///
    /// Returns the resulting 16-bit word, or an error if the operation cannot complete.
    pub fn read_word(&self, address: u32) -> Result<u16, RamError> {
        let v = self.slice(address, 2)?;
        Ok(u16::from_be_bytes([v[0], v[1]]))
    }

    /// Read the long.
    ///
    /// - `address` The memory address to read, write, or resolve.
    ///
    /// Returns the resulting 32-bit value, or an error if the operation cannot complete.
    pub fn read_long(&self, address: u32) -> Result<u32, RamError> {
        let v = self.slice(address, 4)?;
        Ok(u32::from_be_bytes([v[0], v[1], v[2], v[3]]))
    }

    /// Write the word.
    ///
    /// - `address` The memory address to read, write, or resolve.
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn write_word(&mut self, address: u32, value: u16) -> Result<(), RamError> {
        self.write(address, &value.to_be_bytes())
    }

    /// Write the genesis RAM.
    ///
    /// - `address` The memory address to read, write, or resolve.
    /// - `data` The data to process.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn write(&mut self, address: u32, data: &[u8]) -> Result<(), RamError> {
        self.slice_mut(address, data.len())?.copy_from_slice(data);
        Ok(())
    }

    /// Obtain the fill for the genesis RAM.
    ///
    /// - `address` The memory address to read, write, or resolve.
    /// - `length` The number of elements to read or process.
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn fill(&mut self, address: u32, length: usize, value: u8) -> Result<(), RamError> {
        self.slice_mut(address, length)?.fill(value);
        Ok(())
    }
}
