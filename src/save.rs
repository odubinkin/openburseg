//! Portable mission state codec. Lengths and indices are independent of host word size.
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::Arc,
};

pub(crate) trait Save: Sized {
    fn write(&self, out: &mut Vec<u8>);
    fn read(input: &mut &[u8]) -> Option<Self>;
}
macro_rules! number {
    ($($t:ty),*) => {$(
        impl Save for $t {
            fn write(&self,out:&mut Vec<u8>){out.extend(self.to_le_bytes())}
            fn read(input:&mut &[u8])->Option<Self>{
                let (bytes,rest)=input.split_first_chunk()?; *input=rest; Some(Self::from_le_bytes(*bytes))
            }
        }
    )*};
}
number!(u8, i8, u16, i16, u32, i32, u64, i64);
impl Save for usize {
    fn write(&self, out: &mut Vec<u8>) {
        (*self as u64).write(out)
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        u64::read(input)?.try_into().ok()
    }
}
impl Save for bool {
    fn write(&self, out: &mut Vec<u8>) {
        out.push(*self as u8)
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        match u8::read(input)? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}
impl<T: Save> Save for Option<T> {
    fn write(&self, out: &mut Vec<u8>) {
        self.is_some().write(out);
        if let Some(x) = self {
            x.write(out)
        }
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        Some(if bool::read(input)? {
            Some(T::read(input)?)
        } else {
            None
        })
    }
}
impl<T: Save, const N: usize> Save for [T; N] {
    fn write(&self, out: &mut Vec<u8>) {
        for x in self {
            x.write(out)
        }
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        (0..N)
            .map(|_| T::read(input))
            .collect::<Option<Vec<_>>>()?
            .try_into()
            .ok()
    }
}
macro_rules! collection {
    ($ty:ty, $($t:ident),*) => {
        impl<$($t:Save+Ord),*> Save for $ty {
            fn write(&self,out:&mut Vec<u8>){self.len().write(out);for x in self{x.write(out)}}
            fn read(input:&mut &[u8])->Option<Self>{
                let n=usize::read(input)?;
                if n>input.len(){return None}
                (0..n).map(|_|Save::read(input)).collect()
            }
        }
    }
}
collection!(BTreeSet<T>, T);
collection!(VecDeque<T>, T);
impl<T: Save> Save for Vec<T> {
    fn write(&self, out: &mut Vec<u8>) {
        self.len().write(out);
        for x in self {
            x.write(out)
        }
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        let n = usize::read(input)?;
        if n > input.len() {
            return None;
        }
        (0..n).map(|_| T::read(input)).collect()
    }
}
impl<K: Save + Ord, V: Save> Save for BTreeMap<K, V> {
    fn write(&self, out: &mut Vec<u8>) {
        self.len().write(out);
        for (k, v) in self {
            k.write(out);
            v.write(out)
        }
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        let n = usize::read(input)?;
        if n > input.len() {
            return None;
        }
        (0..n)
            .map(|_| Some((K::read(input)?, V::read(input)?)))
            .collect()
    }
}
impl<T: Save> Save for Arc<T> {
    fn write(&self, out: &mut Vec<u8>) {
        (**self).write(out)
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        Some(Self::new(T::read(input)?))
    }
}
impl Save for String {
    fn write(&self, out: &mut Vec<u8>) {
        self.len().write(out);
        out.extend(self.as_bytes())
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        String::from_utf8(Vec::read(input)?).ok()
    }
}
impl<A: Save, B: Save> Save for (A, B) {
    fn write(&self, out: &mut Vec<u8>) {
        self.0.write(out);
        self.1.write(out)
    }
    fn read(input: &mut &[u8]) -> Option<Self> {
        Some((A::read(input)?, B::read(input)?))
    }
}

use crate::{
    assets::GameAssets,
    mission::{House, MissionDefinition},
    presentation::live::{navigation::Navigation, Camera},
    world::{control::Control, scheduler::MissionSimulation},
};
use std::io::{Read, Write};

/// A snapshot taken at the settings boundary before the input pass completes.
#[derive(save_derive::Save)]
pub struct Snapshot {
    pub simulation: MissionSimulation,
    pub control: Control,
    pub camera: Camera,
    pub navigation: Navigation,
    pub tick: u64,
    pub selection: usize,
}

const MAGIC: &[u8; 4] = b"OBS1";
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub millis: u64,
    pub house: House,
    pub stage: u8,
}

impl Entry {
    pub fn inspect(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_BYTES || !bytes.starts_with(MAGIC) {
            return None;
        }
        let (data, check) = bytes.split_last_chunk::<4>()?;
        if crc32fast::hash(data) != u32::from_le_bytes(*check) {
            return None;
        }
        let mut input = data.get(4..)?;
        let entry = Self {
            millis: u64::read(&mut input)?,
            house: House::read(&mut input)?,
            stage: u8::read(&mut input)?,
        };
        (entry.house.id() < 3 && (1..=9).contains(&entry.stage) && !input.is_empty())
            .then_some(entry)
    }
}
impl Snapshot {
    pub fn encode(&self, millis: u64) -> Option<Vec<u8>> {
        let mut data = MAGIC.to_vec();
        millis.write(&mut data);
        let mission = &self.simulation.world().mission;
        mission.house.write(&mut data);
        mission.stage.write(&mut data);
        let mut raw = Vec::new();
        self.write(&mut raw);
        if raw.len() > MAX_BYTES {
            return None;
        }
        let mut encoder = flate2::write::ZlibEncoder::new(data, flate2::Compression::fast());
        encoder.write_all(&raw).ok()?;
        let mut data = encoder.finish().ok()?;
        crc32fast::hash(&data).write(&mut data);
        (data.len() <= MAX_BYTES).then_some(data)
    }
    pub fn decode(assets: &GameAssets, bytes: &[u8]) -> Option<Self> {
        let entry = Entry::inspect(bytes)?;
        let mut raw = Vec::new();
        flate2::read::ZlibDecoder::new(&bytes[14..bytes.len() - 4])
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut raw)
            .ok()?;
        if raw.len() > MAX_BYTES {
            return None;
        }
        let mut input = raw.as_slice();
        let snapshot = Self::read(&mut input)?;
        let mission = MissionDefinition::from_assets(assets, entry.house, entry.stage).ok()?;
        if !input.is_empty() || snapshot.simulation.world().mission != mission {
            return None;
        }
        Some(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{scripts::GameRandom, World};
    #[test]
    fn round_trip_paused_mission() {
        let assets = crate::test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let camera = Camera::new(&world);
        let navigation = Navigation::new(camera.initial_cursor(&world));
        let control = Control::for_mission(&world);
        let mut simulation = MissionSimulation::new(world, GameRandom::cold_start(), 0, u64::MAX);
        simulation.world_mut().unwrap().spice_income[0] = 1234;
        assert!(simulation.begin_pause(&assets));
        let snap = Snapshot {
            simulation,
            control,
            camera,
            navigation,
            tick: 12,
            selection: 2,
        };
        let mut bytes = snap.encode(123).unwrap();
        let restored = Snapshot::decode(&assets, &bytes).unwrap();
        assert_eq!(restored.simulation.world().spice_income[0], 1234);
        assert_eq!(restored.encode(123).unwrap(), bytes);
        bytes[15] ^= 1;
        assert!(Snapshot::decode(&assets, &bytes).is_none());
        assert!(Snapshot::decode(&assets, &bytes[..10]).is_none());
    }
}
