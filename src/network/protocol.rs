//! Protocol v2. The header precedes every gameplay WebSocket message.
//! Relay routing is a separate envelope and cannot confer a seat.
use super::{lobby::*, orders::*, wire::*, *};
use crate::{assets::GameAssets, world::skirmish::Preset};
/// Version written on every game protocol packet.
pub const VERSION: u16 = openburseg_relay::GAME_VERSION;
/// Fixed-width credential for resuming a guest seat.
pub type Token = [u8; 16];

impl Compatibility {
    /// Build the compatibility fingerprint from local assets and rules.
    ///
    /// - `assets` game data and authored layouts installed locally.
    ///
    /// Returns the local fingerprint or an error constructing an authored preset.
    pub fn local(assets: &GameAssets) -> Result<Self> {
        let mut layouts = blake3::Hasher::new();
        for &(id, _) in crate::world::skirmish::maps::MAPS {
            layouts.update(
                &Preset::authored(assets, id)
                    .map_err(|_| Error::Invalid)?
                    .digest(),
            );
        }
        let mut catalog = Vec::new();
        for t in assets
            .catalog
            .fields
            .iter()
            .map(|f| &f.stats)
            .chain(assets.catalog.buildings.iter().map(|b| &b.stats))
        {
            t.id.put(&mut catalog);
            t.flags.put(&mut catalog);
            t.max_health.put(&mut catalog);
            t.cost.put(&mut catalog);
            t.build_duration.put(&mut catalog);
            t.minimum_technology.put(&mut catalog);
            t.prerequisites.put(&mut catalog);
            (t.required_upgrade as u8).put(&mut catalog);
            t.house_mask.put(&mut catalog);
        }
        for b in &assets.catalog.buildings {
            b.footprint_id.put(&mut catalog);
            for p in b.products {
                p.put(&mut catalog)
            }
        }
        for f in &assets.catalog.fields {
            f.projectile.put(&mut catalog);
            f.impact_effect.put(&mut catalog);
            f.attack_sound.put(&mut catalog)
        }
        Ok(Self {
            protocol: VERSION,
            schema: SCHEMA,
            rules: RULES,
            catalog: *blake3::hash(&catalog).as_bytes(),
            layouts: *layouts.finalize().as_bytes(),
        })
    }
}
impl Wire for String {
    /// Append a length-prefixed text field.
    ///
    /// - `out` wire buffer to append to.
    fn put(&self, out: &mut Vec<u8>) {
        (self.len() as u16).put(out);
        out.extend(self.as_bytes())
    }
    /// Decode a bounded player name and check its characters.
    ///
    /// - `input` unread wire bytes containing the length and name.
    ///
    /// Returns the name or a wire or text validation error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        let n = count(input, 32)?;
        let (name, rest) = input.split_at(n);
        *input = rest;
        let name = std::str::from_utf8(name).map_err(|_| Error::Invalid)?;
        if name.trim().is_empty() || name.chars().any(char::is_control) {
            return Err(Error::Invalid);
        }
        Ok(name.into())
    }
}
impl Wire for Vec<u8> {
    /// Append a length-prefixed byte payload.
    ///
    /// - `out` wire buffer to append to.
    fn put(&self, out: &mut Vec<u8>) {
        (self.len() as u16).put(out);
        out.extend(self)
    }
    /// Read a bounded byte payload.
    ///
    /// - `input` unread wire bytes containing the length and payload.
    ///
    /// Returns the copied payload or an error if the length or data is invalid.
    fn read(input: &mut &[u8]) -> Result<Self> {
        let n = count(input, CHUNK)?;
        let (bytes, rest) = input.split_at(n);
        *input = rest;
        Ok(bytes.to_vec())
    }
}
/// Role that is permitted to send a game protocol message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    /// Authoritative host connection.
    Host,
    /// Guest connection that consumes host observations.
    Guest,
}
impl Sender {
    /// Determine the maximum packet size for this sender.
    /// Returns the role's packet limit in bytes.
    fn limit(self) -> usize {
        if self == Self::Host {
            MAX_HOST
        } else {
            MAX_GUEST
        }
    }
}
/// Declare message variants and generate their wire dispatch.
macro_rules! messages {
 ($($tag:literal $side:ident $name:ident {$($key:ident:$ty:ty),*}),+ $(,)?)=>{
 #[derive(Clone,PartialEq,Eq)]
 pub enum Message{$($name{$($key:$ty),*}),+}
 impl Message{
 pub fn sender(&self)->Sender{match self{$(Self::$name{..}=>Sender::$side),+}}
 pub fn tag(&self)->u8{match self{$(Self::$name{..}=>$tag),+}}
 fn put(&self,out:&mut Vec<u8>){match self{$(Self::$name{$($key),*}=>{$($key.put(out);)*}),+}}
 fn read(tag:u8,input:&mut &[u8])->Result<Self>{
 Ok(match tag{$($tag=>Self::$name{$($key:<$ty>::read(input)?),*},)+_=>return Err(Error::Invalid)})
 }
 }
 }
}
messages! {
 1 Guest Hello{compat:Compatibility,name:String},
 2 Host Offer{state:RoomState},
 3 Guest Join{revision:u64},
 4 Host Granted{seat:u8,token:Token},
 5 Host Reject{code:u8,detail:u64},
 6 Host Room{state:RoomState},
 7 Guest Choose{revision:u64,house:u8},
 8 Guest Ready{revision:u64,on:bool},
 9 Host Prepare{state:RoomState,setup:[u8;32],preset:[u8;32],stream:u64},
 10 Host Countdown{ms:u16},
 11 Host Go{},
 12 Guest Submit{order:Order},
 13 Host Result{receipt:Receipt},
 14 Host Events{batch:Batch},
 15 Guest Progress{stream:u64,seq:u64,tick:u64},
 16 Host Ping{time:u64,tick:u64,seq:u64,digest:Option<[u8;32]>},
 17 Guest Pong{time:u64,seq:u64},
 18 Guest Resume{token:Token,stream:u64,seq:u64,retained:bool,first_pending:Option<u64>},
 19 Host Resumed{seat:u8,token:Token,next:u64},
 20 Guest Request{request:u64,reason:u8,stream:u64,seq:u64},
 21 Host Begin{request:u64,manifest:Manifest},
 22 Host Chunk{id:u64,index:u16,bytes:Vec<u8>},
 23 Host End{id:u64},
 24 Guest Installed{id:u64,seq:u64},
 25 Host Cancelled{id:u64},
 26 Host CaughtUp{stream:u64,seq:u64,tick:u64},
 27 Guest Leave{},
 28 Host Rematch{state:RoomState,token:Token},
 29 Host Abort{reason:u8},
 30 Host Acknowledged{id:u64,code:u8,next:u64},
 31 Guest Query{id:u64},
 32 Host Latency{seat:u8,ms:u16},
 33 Guest FetchReplay{offset:u32},
 34 Host ReplayBlock{offset:u32,total:u32,bytes:Vec<u8>},
}
/// One game protocol envelope independent of the relay wrapper.
#[derive(Clone, PartialEq, Eq)]
pub struct Packet {
    /// Room ID from the packet header.
    pub room: u64,
    /// Match ID from the packet header.
    pub match_id: u64,
    /// Role-specific message carried by the envelope.
    pub message: Message,
}
impl Packet {
    /// Encode a packet using the current protocol version.
    /// Returns the wire bytes or an error if they exceed the sender's limit.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        if let Message::Submit { order } = &self.message {
            order.validate()?;
        }
        VERSION.put(&mut bytes);
        self.message.tag().put(&mut bytes);
        self.room.put(&mut bytes);
        self.match_id.put(&mut bytes);
        #[cfg(all(test, not(target_arch = "wasm32")))]
        let timer = qualification::profile::timer();
        self.message.put(&mut bytes);
        #[cfg(all(test, not(target_arch = "wasm32")))]
        qualification::profile::elapsed(timer, |p, ns| p.encode_ns += ns);
        if bytes.len() > self.message.sender().limit() {
            return Err(Error::Limit);
        }
        Ok(bytes)
    }
    /// Decode and verify a complete game packet.
    ///
    /// - `bytes` entire binary game packet.
    /// - `sender` transport-established sender role.
    ///
    /// Returns a packet consistent with its sender and header, or a protocol error.
    pub fn parse(mut bytes: &[u8], sender: Sender) -> Result<Self> {
        if bytes.len() > sender.limit() {
            return Err(Error::Limit);
        }
        if u16::read(&mut bytes)? != VERSION {
            return Err(Error::Version);
        }
        let tag = u8::read(&mut bytes)?;
        let room = u64::read(&mut bytes)?;
        let match_id = u64::read(&mut bytes)?;
        let message = Message::read(tag, &mut bytes)?;
        if !bytes.is_empty() || message.sender() != sender {
            return Err(Error::Invalid);
        }
        use Message::*;
        if !matches!(message, Hello { .. } | Reject { .. }) && (room == 0 || match_id == 0) {
            return Err(Error::Identity);
        }
        match &message {
            Hello { .. } if room != 0 || match_id != 0 => return Err(Error::Identity),
            Room { state } | Offer { state } | Prepare { state, .. } | Rematch { state, .. } => {
                state.validate()?;
                if state.match_id != match_id {
                    return Err(Error::Identity);
                }
            }
            Submit { order } if order.match_id != match_id => return Err(Error::Identity),
            Events { batch }
                if batch.identity.match_id != match_id || batch.identity.room != room =>
            {
                return Err(Error::Identity)
            }
            Begin { manifest, .. }
                if manifest.identity.match_id != match_id || manifest.identity.room != room =>
            {
                return Err(Error::Identity)
            }
            Granted { seat, .. } | Resumed { seat, .. } | Latency { seat, .. } if *seat >= 3 => {
                return Err(Error::Identity)
            }
            _ => (),
        }
        Ok(Self {
            room,
            match_id,
            message,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_and_wasm_wire_fixture() {
        let packet = Packet {
            room: 1 << 40,
            match_id: 1 << 48,
            message: Message::Join { revision: 1 << 56 },
        };
        // Provenance: hand-assembled little-endian u16 version, Join tag 3,
        // then u64 room, match and revision with bits 40, 48 and 56 set.
        let expected = [
            2, 0, 3, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        ];
        assert_eq!(packet.encode().unwrap(), expected);
        assert!(Packet::parse(&expected, Sender::Guest).unwrap() == packet);
        for i in 0..expected.len() {
            assert!(Packet::parse(&expected[..i], Sender::Guest).is_err())
        }
        assert!(Packet::parse(&expected, Sender::Host).is_err());
        let mut bad = expected.to_vec();
        bad.push(1);
        assert!(Packet::parse(&bad, Sender::Guest).is_err())
    }
}
