//! The OpenBurseg engine runs on named, extracted game data.
#![forbid(unsafe_code)]
pub mod assets;
pub mod audio;
pub mod battlefield;
pub mod campaign;
pub mod catalog;
pub mod emc;
pub mod mission;
#[cfg(not(target_arch = "wasm32"))]
pub mod native_storage;
pub mod network;
pub mod pause;
pub mod presentation;
pub mod resources;
pub mod save;
pub mod screens;
pub mod startup;
pub mod tutorial;
pub mod world;

#[cfg(any(test, feature = "test-support"))]
mod test_fixtures;

/// Construct authored assets for the graphical host's device-independent tests.
///
/// Returns an entire in-memory asset set created from fixture definitions.
#[doc(hidden)]
#[cfg(feature = "test-support")]
pub fn authored_host_assets() -> assets::GameAssets {
    let mut assets = test_fixtures::mission_return_assets();
    assets.radar.extend_authored_reveal();
    assets
}
