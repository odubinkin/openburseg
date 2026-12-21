//! Private skirmishes. Only the authority sees engine identifiers and the world.
#[macro_use]
mod wire;
mod authority;
mod bot;
pub use authority::{Authority, Output};
pub mod client;
pub mod lobby;
pub mod orders;
mod projection;
pub mod protocol;
pub mod replay;
#[cfg(not(target_arch = "wasm32"))]
pub mod server;
mod snapshot;
mod stream;
pub mod transport;
mod view;

pub use projection::{Actor, Projection};
pub use snapshot::{Manifest, Snapshot, Transfer};
pub use stream::{Batch, Stream, WorldReplica};
pub use view::*;
pub use wire::{Error, Result};

pub const SCHEMA: u16 = 1;
pub const RULES: u16 = 1;
pub const MAX_HOST: usize = 65536;
pub const MAX_GUEST: usize = 16384;
pub const MAX_STATE: usize = 4 * 1024 * 1024;
pub const CHUNK: usize = 32768;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod integration;

#[cfg(not(target_arch = "wasm32"))]
pub mod native;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod qualification;
