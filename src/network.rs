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

/// Decode relay admission for browser and native guests.
///
/// - `bytes` First response to a join or resume request.
///
/// Returns success on admission or the corresponding rejection reason.
pub fn relay_admission(bytes: &[u8]) -> Result<()> {
    match bytes {
        [openburseg_relay::JOINED] => Ok(()),
        [openburseg_relay::ROOM_MISSING] => Err(Error::RoomMissing),
        [openburseg_relay::HOST_AWAY] => Err(Error::HostAway),
        [openburseg_relay::ROOM_CLOSED] => Err(Error::RoomClosed),
        [openburseg_relay::FULL] => Err(Error::RoomFull),
        _ => Err(Error::Invalid),
    }
}

/// Version of the replicated view and snapshot layout.
pub const SCHEMA: u16 = 5;
/// Version of the rules used for multiplayer compatibility checks.
pub const RULES: u16 = 13;
/// First revision with attacker-owned statistics.
pub(crate) const KILL_RULES: u16 = 13;
/// Last OBSR revision before synchronized endings.
pub(crate) const LEGACY_RULES: u16 = 11;
/// Maximum host packet length in bytes.
pub const MAX_HOST: usize = 65536;
/// Maximum guest packet length in bytes.
pub const MAX_GUEST: usize = 16384;
/// Maximum snapshot payload and stream history budget in bytes.
pub const MAX_STATE: usize = 4 * 1024 * 1024;
/// Number of payload bytes in a full snapshot chunk.
pub const CHUNK: usize = 32768;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod integration;

#[cfg(not(target_arch = "wasm32"))]
pub mod native;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod qualification;
