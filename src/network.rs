//! Private skirmishes. Only the authority sees engine identifiers and the world.
#[macro_use]
mod wire;
mod projection;
pub mod lobby;
mod snapshot;
mod stream;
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
