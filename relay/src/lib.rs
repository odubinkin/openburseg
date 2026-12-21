//! The outer relay envelope is independent of game state and content.
pub const CREATE: u8 = 1;
pub const JOIN: u8 = 2;
pub const REBIND: u8 = 3;
pub const DATA: u8 = 4;
pub const CAPACITY: u8 = 5;
pub const DROP: u8 = 6;
pub const CREATED: u8 = 10;
pub const OPENED: u8 = 11;
pub const JOINED: u8 = 12;
pub const LOST: u8 = 13;
pub const FULL: u8 = 14;
pub const RESUME: u8 = 15;
pub const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub type Code = [u8; 8];
pub fn invitation(code: &str, resume: bool) -> Option<Vec<u8>> {
    let code = code.trim().to_ascii_uppercase();
    if code.len() != 8 || !code.bytes().all(|b| ALPHABET.contains(&b)) {
        return None;
    }
    let mut out = vec![if resume { RESUME } else { JOIN }];
    out.extend(code.bytes());
    Some(out)
}
pub fn routed(tag: u8, id: u64, bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend(id.to_le_bytes());
    out.extend(bytes);
    out
}
pub fn route(bytes: &[u8]) -> Option<(u64, &[u8])> {
    let (id, body) = bytes.get(1..)?.split_first_chunk::<8>()?;
    Some((u64::from_le_bytes(*id), body))
}
#[cfg(not(target_arch = "wasm32"))]
pub mod socket;
