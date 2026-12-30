//! Offline extraction of the named resources used by OpenBurseg.
#![forbid(unsafe_code)]

use std::path::Path;

pub(crate) mod asset_export;
pub(crate) mod cartridge;
pub(crate) mod emc;
pub(crate) mod emc_loader;
pub(crate) mod family7_pool;
pub(crate) mod family9;
pub(crate) mod field_unit_pool;
pub(crate) mod linked_nodes;
pub(crate) mod map_lookup;
pub(crate) mod map_object_pool;
pub(crate) mod mission_dispatch;
pub(crate) mod mission_intro;
pub(crate) mod missions;
pub(crate) mod queue_pool;
pub(crate) mod ram;
pub(crate) mod resources;
pub(crate) mod rom_cpu;
pub(crate) mod terrain_map;
pub(crate) mod unit_creation;
pub(crate) mod unit_metadata;
pub(crate) mod unit_predicate;

pub use asset_export::ExportReport;

/// Validate a locally supplied European Mega Drive ROM and extract its game
/// resources into a new or empty directory.
///
/// - `rom` Path to the unmodified European Mega Drive cartridge image.
/// - `output` Path to a new or empty directory for the named resources.
///
/// Returns the extraction report or an error from ROM validation, decoding, or output.
pub fn extract(rom: impl AsRef<Path>, output: impl AsRef<Path>) -> Result<ExportReport, String> {
    let rom = cartridge::Cartridge::load(rom).map_err(|error| error.to_string())?;
    asset_export::export_assets(&rom, output)
}
