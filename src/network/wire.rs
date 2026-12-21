//! Fixed-width v1 primitives. No engine save types or native layouts cross the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Limit,
    Version,
    Identity,
    Gap,
    Conflict,
    Timeout,
    Digest,
    Unavailable,
}
pub type Result<T> = std::result::Result<T, Error>;

pub(super) trait Wire: Sized {
    fn put(&self, out: &mut Vec<u8>);
    fn read(input: &mut &[u8]) -> Result<Self>;
    fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.put(&mut out);
        out
    }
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
    fn put(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self))
    }
    fn read(input: &mut &[u8]) -> Result<Self> {
        match u8::read(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Error::Invalid),
        }
    }
}
impl<T: Wire> Wire for Option<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.is_some().put(out);
        if let Some(value) = self {
            value.put(out)
        }
    }
    fn read(input: &mut &[u8]) -> Result<Self> {
        bool::read(input)?.then(|| T::read(input)).transpose()
    }
}
impl<const N: usize> Wire for [u8; N] {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend(self)
    }
    fn read(input: &mut &[u8]) -> Result<Self> {
        let (head, tail) = input.split_first_chunk::<N>().ok_or(Error::Invalid)?;
        *input = tail;
        Ok(*head)
    }
}
pub(super) fn count(input: &mut &[u8], max: usize) -> Result<usize> {
    let n = usize::from(u16::read(input)?);
    if n > max || n > input.len() {
        return Err(Error::Limit);
    }
    Ok(n)
}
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
