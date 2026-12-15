//! Display-buffer setup, map patterns and video transfer requests.
//!
//! The setup stage covers 0x0059DA and 0x005A7A..0x005ADA. The caller
//! supplies the cartridge and RAM. Synchronization and VDP transfers are
//! handled separately.

pub mod map_upload;
pub mod sync;
pub mod vdp;
