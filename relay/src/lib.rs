//! The outer relay envelope is independent of game state and content.
/// Game packet version accepted on both sides of the relay.
pub const GAME_VERSION: u16 = 2;
/// Game header length including version, tag, room and match identifiers.
pub const GAME_HEADER: usize = 2 + 1 + 8 + 8;
/// Request a new relay room.
pub const CREATE: u8 = 1;
/// Request a guest connection to an open room.
pub const JOIN: u8 = 2;
/// Request to reattach the host to an existing room.
pub const REBIND: u8 = 3;
/// Forward game protocol bytes through the relay.
pub const DATA: u8 = 4;
/// Advertise a room's available seats and phase.
pub const CAPACITY: u8 = 5;
/// Request that the relay disconnect a guest.
pub const DROP: u8 = 6;
/// Confirm room creation and provide its code and host token.
pub const CREATED: u8 = 10;
/// Notify the host that a guest connection opened.
pub const OPENED: u8 = 11;
/// Confirm that the guest has attached to the room.
pub const JOINED: u8 = 12;
/// Notify the host that a guest connection closed.
pub const LOST: u8 = 13;
/// Reject a guest when the room cannot accept the connection.
pub const FULL: u8 = 14;
/// Request to reconnect a guest to an existing room.
pub const RESUME: u8 = 15;
/// Unknown or expired invitation.
pub const ROOM_MISSING: u8 = 16;
/// Host connection temporarily lost.
pub const HOST_AWAY: u8 = 17;
/// Match has left the lobby.
pub const ROOM_CLOSED: u8 = 18;
/// Alphabet used for room invitation codes.
pub const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// Encoded eight-character room invitation.
pub type Code = [u8; 8];
/// Encode an invitation for a first connection or reconnection.
///
/// - `code` room code, normalized to uppercase after trimming whitespace.
/// - `resume` whether to request reconnection.
///
/// Returns the relay request, or `None` if the code is malformed.
pub fn invitation(code: &str, resume: bool) -> Option<Vec<u8>> {
    let code = code.trim().to_ascii_uppercase();
    if code.len() != 8 || !code.bytes().all(|b| ALPHABET.contains(&b)) {
        return None;
    }
    let mut out = vec![if resume { RESUME } else { JOIN }];
    out.extend(code.bytes());
    Some(out)
}
/// Wrap a payload with a relay message tag and peer ID.
///
/// - `bytes` payload to forward.
/// - `id` relay connection ID.
/// - `tag` relay message kind.
///
/// Returns the complete relay envelope.
pub fn routed(tag: u8, id: u64, bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend(id.to_le_bytes());
    out.extend(bytes);
    out
}
/// Read the peer ID and borrowed payload from a relay envelope.
///
/// - `bytes` relay message including the leading tag.
///
/// Returns the ID and payload when the header is complete.
pub fn route(bytes: &[u8]) -> Option<(u64, &[u8])> {
    let (id, body) = bytes.get(1..)?.split_first_chunk::<8>()?;
    Some((u64::from_le_bytes(*id), body))
}
#[cfg(not(target_arch = "wasm32"))]
pub mod socket;
