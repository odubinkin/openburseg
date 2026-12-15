//! Offline extraction of the named resources used by OpenBurseg.
#![forbid(unsafe_code)]

use std::path::Path;

mod asset_export;
mod cartridge;
mod emc;
mod emc_loader;
mod family7_pool;
mod family9;
mod field_unit_pool;
mod linked_nodes;
mod map_lookup;
mod map_object_pool;
mod mission_dispatch;
mod mission_intro;
mod missions;
mod queue_pool;
mod ram;
mod resources;
mod rom_cpu;
mod terrain_map;
mod unit_creation;
mod unit_metadata;
mod unit_predicate;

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
