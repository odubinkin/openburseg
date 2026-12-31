//! Fixed-width v1 primitives. No engine save types or native layouts cross the wire.
/// Failure reported while processing multiplayer wire or session state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Malformed data or an invalid state transition.
    Invalid,
    /// Declared size, count, or queue exceeded a bound.
    Limit,
    /// Room not found. Check the code and relay.
    RoomMissing,
    /// Host reconnecting. Try again shortly.
    HostAway,
    /// Game already started.
    RoomClosed,
    /// No guest slots available.
    RoomFull,
    /// Peer protocol or data schema version is incompatible.
    Version,
    /// Room, match, seat, or stream identity did not match expectations.
    Identity,
    /// Required observation or stream sequence is missing.
    Gap,
    /// Repeated data conflicts with an earlier value.
    Conflict,
    /// A transport or synchronization deadline expired.
    Timeout,
    /// Content digest did not match the announced value.
    Digest,
    /// Requested transport, operation, or resource is unavailable.
    Unavailable,
}
/// Result used by multiplayer protocol and replication operations.
pub type Result<T> = std::result::Result<T, Error>;

/// Canonical binary representation of a protocol value.
pub(super) trait Wire: Sized {
    /// Append one wire value.
    ///
    /// - `out` destination buffer.
    fn put(&self, out: &mut Vec<u8>);
    /// Decode a value and advance over the consumed bytes.
    ///
    /// - `input` unread part of the input.
    ///
    /// Returns decoded value or a wire error.
    fn read(input: &mut &[u8]) -> Result<Self>;
    /// Encode a value into a new buffer.
    /// Returns the canonical wire bytes.
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.put(&mut out);
        out
    }
    /// Decode exactly one bounded value.
    ///
    /// - `input` complete encoded value.
    /// - `limit` maximum byte length allowed.
    ///
    /// Returns the decoded value or an error for oversized, invalid, or trailing input.
    fn decode(mut input: &[u8], limit: usize) -> Result<Self> {
        if input.len() > limit {
            return Err(Error::Limit);
        }
        let value = Self::read(&mut input)?;
        if !input.is_empty() {
            return Err(Error::Invalid);
        }
        Ok(value)
    }
}
/// Implement fixed-width little-endian encoding and decoding for integer primitives.
macro_rules! integer {
 ($($t:ty),*)=>{$(
 impl Wire for $t{
 fn put(&self,out:&mut Vec<u8>){out.extend(self.to_le_bytes())}
 fn read(input:&mut &[u8])->Result<Self>{
 let (head,tail)=input.split_first_chunk::<{std::mem::size_of::<Self>()}>().ok_or(Error::Invalid)?;
 *input=tail;Ok(Self::from_le_bytes(*head))
 }
 }
 )*}
}
integer!(u8, u16, i16, u32, i32, u64);
impl Wire for bool {
    /// Encode a Boolean as a zero or one byte.
    ///
    /// - `out` destination wire buffer.
    fn put(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self))
    }
    /// Read and validate the Boolean marker.
    ///
    /// - `input` unread input bytes.
    ///
    /// Returns false, true, or an error for a missing or invalid marker.
    fn read(input: &mut &[u8]) -> Result<Self> {
        match u8::read(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Error::Invalid),
        }
    }
}
impl<T: Wire> Wire for Option<T> {
    /// Encode an optional value with a presence marker.
    ///
    /// - `out` destination wire buffer.
    fn put(&self, out: &mut Vec<u8>) {
        self.is_some().put(out);
        if let Some(value) = self {
            value.put(out)
        }
    }
    /// Decode an optional value from its presence marker and payload.
    ///
    /// - `input` unread input bytes.
    ///
    /// Returns the optional value or a marker or payload decoding error.
    fn read(input: &mut &[u8]) -> Result<Self> {
        bool::read(input)?.then(|| T::read(input)).transpose()
    }
}
impl<const N: usize> Wire for [u8; N] {
    /// Append a fixed-size array without a length prefix.
    ///
    /// - `out` destination wire buffer.
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self)
    }
    /// Decode exactly the fixed number of bytes.
    ///
    /// - `input` unread input bytes.
    ///
    /// Returns the array or an error for truncated input.
    fn read(input: &mut &[u8]) -> Result<Self> {
        let (head, tail) = input.split_first_chunk::<N>().ok_or(Error::Invalid)?;
        *input = tail;
        Ok(*head)
    }
}
/// Read a bounded element or byte count.
///
/// - `input` input beginning with the encoded count.
/// - `max` maximum count accepted by this caller.
///
/// Returns the count if it fits the limit and remaining payload.
pub(super) fn count(input: &mut &[u8], max: usize) -> Result<usize> {
    let n = usize::from(u16::read(input)?);
    if n > max || n > input.len() {
        return Err(Error::Limit);
    }
    Ok(n)
}
/// Define a record whose fields use their declared wire order.
macro_rules! record {
 ($name:ident {$($field:ident:$ty:ty),* $(,)?})=>{
 #[derive(Debug,Clone,PartialEq,Eq)]
 pub struct $name {$(pub $field:$ty),*}
 impl Wire for $name{
 fn put(&self,out:&mut Vec<u8>){$(self.$field.put(out);)*}
 fn read(input:&mut &[u8])->Result<Self>{Ok(Self{$($field:<$ty>::read(input)?),*})}
 }
 }
}
