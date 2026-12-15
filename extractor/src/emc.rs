//! Structural decoder for the on-cartridge FORM/EMC2 script containers.
//!
//! The extractor checks block lengths and the 0xFFFFFFFF terminator, then
//! reads the order table and bytecode for the local asset pack. The engine
//! decodes instructions in [`openburseg::emc::Program`] and executes them
//! in [`openburseg::emc::Vm`].

use crate::cartridge::Cartridge;
use crate::cartridge::RomError;
use crate::resources::Resource;

/// The EMC module used by the EMC module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmcModule {
    /// The resource or item name to look up.
    pub name: String,
    /// The first position of the range.
    pub start: usize,
    /// The end of the range.
    pub end: usize,
    /// The order to assign or inspect.
    pub order: Vec<u16>,
    /// The data start stored for this EMC module.
    pub data_start: usize,
    /// The bytecode stored for this EMC module.
    pub bytecode: Vec<u8>,
}

impl EmcModule {
    /// Construct the EMC module from the supplied resource.
    ///
    /// - `rom` The cartridge image from which to read.
    /// - `item` The item used by this operation.
    ///
    /// Returns the resulting value, or an error if the cartridge data cannot be read.
    pub fn from_resource(rom: &Cartridge, item: &Resource) -> Result<Self, RomError> {
        if !item.name.to_ascii_uppercase().ends_with(".EMC") {
            return Err(RomError::Invalid("not an EMC resource"));
        }
        let start = item.data_offset;
        if rom.slice(start, 4)? != b"FORM" {
            return Err(RomError::Invalid("missing EMC FORM signature"));
        }
        let form_declared = rom.long(start + 4)? as usize;
        if rom.slice(start + 8, 4)? != b"EMC2" {
            return Err(RomError::Invalid("missing EMC2 format signature"));
        }
        if rom.slice(start + 12, 4)? != b"ORDR" {
            return Err(RomError::Invalid("missing EMC ORDR block"));
        }
        let order_len = rom.long(start + 16)? as usize;
        if order_len == 0 || !order_len.is_multiple_of(2) {
            return Err(RomError::Invalid("invalid EMC order-table length"));
        }
        let data_header = start
            .checked_add(20)
            .and_then(|n| n.checked_add(order_len))
            .ok_or(RomError::Invalid("EMC offset overflow"))?;
        if rom.slice(data_header, 4)? != b"DATA" {
            return Err(RomError::Invalid("missing EMC DATA block"));
        }
        let data_len = rom.long(data_header + 4)? as usize;
        let data_start = data_header + 8;
        let terminator_start = data_start
            .checked_add(data_len)
            .ok_or(RomError::Invalid("EMC code length overflow"))?;
        let end = terminator_start
            .checked_add(4)
            .ok_or(RomError::Invalid("EMC terminator overflow"))?;
        if rom.slice(terminator_start, 4)? != [0xff, 0xff, 0xff, 0xff] {
            return Err(RomError::Invalid("missing trailing EMC sentinel"));
        }
        if end - start != form_declared + 4 {
            return Err(RomError::Invalid(
                "FORM length does not match EMC child blocks",
            ));
        }
        if item.next_payload_offset.is_some_and(|upper| end > upper) {
            return Err(RomError::Invalid("EMC container overlaps next resource"));
        }
        let mut order = Vec::with_capacity(order_len / 2);
        for pos in (start + 20..data_header).step_by(2) {
            order.push(rom.word(pos)?);
        }
        let bytecode = rom.slice(data_start, data_len)?.to_vec();
        Ok(Self {
            name: item.name.clone(),
            start,
            end,
            order,
            data_start,
            bytecode,
        })
    }
}
