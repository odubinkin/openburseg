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

#[cfg(test)]
mod tests {
    use super::*;

    fn payload() -> Vec<u8> {
        let order = [0x0002u16, 0x0000];
        // provenance: Authored EMC instructions and an IFF header for the section parser test.
        let code = [0x49, 0x2b, 0x48, 0x01, 0x49, 0x7a, 0x48, 0x01];
        let mut data = b"FORM\0\0\0\0EMC2ORDR".to_vec();
        data.extend(u32::try_from(order.len() * 2).unwrap().to_be_bytes());
        data.extend(order.into_iter().flat_map(u16::to_be_bytes));
        data.extend(b"DATA");
        data.extend(u32::try_from(code.len()).unwrap().to_be_bytes());
        data.extend(code);
        data.extend([255; 4]);
        let size = u32::try_from(data.len() - 4).unwrap();
        data[4..8].copy_from_slice(&size.to_be_bytes());
        data
    }

    #[test]
    fn accepts_a_generated_container_and_rejects_inconsistent_blocks() {
        let raw = payload();
        let item = Resource {
            name: "TEST-FORMAT.emc".into(),
            directory_offset: 0,
            name_offset: 0,
            data_offset: 0,
            next_payload_offset: Some(raw.len()),
        };
        let decoded =
            EmcModule::from_resource(&Cartridge::from_test_bytes(raw.clone()), &item).unwrap();
        assert_eq!((decoded.start, decoded.end), (0, raw.len()));
        assert_eq!(decoded.order, [2, 0]);
        assert_eq!(decoded.bytecode, &raw[decoded.data_start..decoded.end - 4]);

        for (offset, error) in [
            (0, "missing EMC FORM signature"),
            (7, "FORM length does not match EMC child blocks"),
            (8, "missing EMC2 format signature"),
            (12, "missing EMC ORDR block"),
            (19, "invalid EMC order-table length"),
            (24, "missing EMC DATA block"),
            (raw.len() - 1, "missing trailing EMC sentinel"),
        ] {
            let mut changed = raw.clone();
            changed[offset] ^= 1;
            assert!(matches!(
                EmcModule::from_resource(&Cartridge::from_test_bytes(changed), &item),
                Err(RomError::Invalid(reason)) if reason == error
            ));
        }
        let rom = Cartridge::from_test_bytes(raw.clone());
        let mut item = item;
        item.next_payload_offset = Some(raw.len() - 1);
        assert!(matches!(
            EmcModule::from_resource(&rom, &item),
            Err(RomError::Invalid("EMC container overlaps next resource"))
        ));
        item.name = "format.txt".into();
        assert!(matches!(
            EmcModule::from_resource(&rom, &item),
            Err(RomError::Invalid("not an EMC resource"))
        ));
        item.name = "cut.emc".into();
        assert!(matches!(
            EmcModule::from_resource(
                &Cartridge::from_test_bytes(raw[..raw.len() - 1].to_vec()),
                &item
            ),
            Err(RomError::OutOfBounds { .. })
        ));
    }

    #[test]
    #[ignore = "requires the locally extracted stock asset manifest to audit fixture bytes"]
    fn generated_emc_container_is_distinct_from_stock_resources() {
        crate::cartridge::assert_distinct_from_stock([payload()]);
    }
}
