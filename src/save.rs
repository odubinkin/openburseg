//! Portable mission state codec. Lengths and indices are independent of host word size.
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::Arc,
};

/// Snapshot layout flags apply to the entire input.
pub(crate) struct Input<'a> {
    /// Unconsumed snapshot payload.
    pub(crate) bytes: &'a [u8],
    /// Whether legacy effects include a victim house.
    pub(crate) network_victims: bool,
    /// OBS1 and OBS2 stored structure counters as bytes.
    pub(crate) legacy_counts: bool,
}

impl<'a> Input<'a> {
    /// Begin reading the canonical save layout.
    /// - `bytes` Encoded snapshot data.
    /// Returns the initialized state.
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            network_victims: false,
            legacy_counts: false,
        }
    }
}

/// Symmetric encoding of a single mission state value.
pub(crate) trait Save: Sized {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>);
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self>;
}
/// Implement fixed-width little-endian encoding.
macro_rules! number {
    ($($t:ty),*) => {$(
        impl Save for $t {
            fn write(&self,out:&mut Vec<u8>){out.extend(self.to_le_bytes())}
            fn read(input:&mut Input<'_>)->Option<Self>{
                let (bytes,rest)=input.bytes.split_first_chunk()?; input.bytes=rest; Some(Self::from_le_bytes(*bytes))
            }
        }
    )*};
}
number!(u8, i8, u16, i16, u32, i32, u64, i64);
impl Save for usize {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        (*self as u64).write(out)
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        u64::read(input)?.try_into().ok()
    }
}
impl Save for bool {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        out.push(*self as u8)
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        match u8::read(input)? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}
impl<T: Save> Save for Option<T> {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        self.is_some().write(out);
        if let Some(x) = self {
            x.write(out)
        }
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        Some(if bool::read(input)? {
            Some(T::read(input)?)
        } else {
            None
        })
    }
}
impl<T: Save, const N: usize> Save for [T; N] {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        for x in self {
            x.write(out)
        }
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        (0..N)
            .map(|_| T::read(input))
            .collect::<Option<Vec<_>>>()?
            .try_into()
            .ok()
    }
}
/// Implement length-prefixed ordered collection encoding.
macro_rules! collection {
    ($ty:ty, $($t:ident),*) => {
        impl<$($t:Save+Ord),*> Save for $ty {
            fn write(&self,out:&mut Vec<u8>){self.len().write(out);for x in self{x.write(out)}}
            fn read(input:&mut Input<'_>)->Option<Self>{
                let n=usize::read(input)?;
                if n>input.bytes.len(){return None}
                (0..n).map(|_|Save::read(input)).collect()
            }
        }
    }
}
collection!(BTreeSet<T>, T);
collection!(VecDeque<T>, T);
impl<T: Save> Save for Vec<T> {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        self.len().write(out);
        for x in self {
            x.write(out)
        }
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        let n = usize::read(input)?;
        if n > input.bytes.len() {
            return None;
        }
        (0..n).map(|_| T::read(input)).collect()
    }
}
impl<K: Save + Ord, V: Save> Save for BTreeMap<K, V> {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        self.len().write(out);
        for (k, v) in self {
            k.write(out);
            v.write(out)
        }
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        let n = usize::read(input)?;
        if n > input.bytes.len() {
            return None;
        }
        (0..n)
            .map(|_| Some((K::read(input)?, V::read(input)?)))
            .collect()
    }
}
impl<T: Save> Save for Arc<T> {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        (**self).write(out)
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        Some(Self::new(T::read(input)?))
    }
}
impl Save for String {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        self.len().write(out);
        out.extend(self.as_bytes())
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
        String::from_utf8(Vec::read(input)?).ok()
    }
}
impl<A: Save, B: Save> Save for (A, B) {
    /// Append this value in schema order.
    /// - `out` Destination byte buffer.
    fn write(&self, out: &mut Vec<u8>) {
        self.0.write(out);
        self.1.write(out)
    }
    /// Decode one value from the front of the input.
    /// - `input` Unread bytes advanced on success.
    /// Returns the decoded value or none on invalid input.
    fn read(input: &mut Input<'_>) -> Option<Self> {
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

/// Mission state captured at the settings boundary or after a victory.
#[derive(save_derive::Save)]
pub struct Snapshot {
    /// World, script contexts, random stream and scheduler clocks.
    pub simulation: MissionSimulation,
    /// Current selection and command state.
    pub control: Control,
    /// Battlefield viewport.
    pub camera: Camera,
    /// Cursor position and motion state.
    pub navigation: Navigation,
    /// Completed host input passes.
    pub tick: u64,
    /// Selected production slot.
    pub selection: usize,
}

const LEGACY_PAUSED_MAGIC: &[u8; 4] = b"OBS1";
const LEGACY_CHECKPOINT_MAGIC: &[u8; 4] = b"OBS2";
/// File signature for manual saves taken while paused.
const PAUSED_MAGIC: &[u8; 4] = b"OBS3";
/// File signature for checkpoints whose header names the next mission.
const CHECKPOINT_MAGIC: &[u8; 4] = b"OBS4";
/// Upper bound for both stored and inflated snapshots.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

/// Calendar fields for a save or replay in the host time zone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LocalTime {
    /// Day of the month, or zero for an unavailable timestamp.
    pub day: u8,
    /// One-based month.
    pub month: u8,
    /// Last two digits of the year.
    pub year: u8,
    /// Hour on the 24-hour clock.
    pub hour: u8,
    /// Minute of the hour.
    pub minute: u8,
}

impl std::fmt::Display for LocalTime {
    /// Format the short date and time used in both lists.
    /// - `f` Destination formatter.
    /// Returns the write result.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.day == 0 {
            return f.write_str("--.--.-- --:--");
        }
        write!(
            f,
            "{:02}.{:02}.{:02} {:02}:{:02}",
            self.day, self.month, self.year, self.hour, self.minute
        )
    }
}

/// Metadata displayed without inflating the mission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Creation time and storage key in Unix milliseconds.
    pub millis: u64,
    /// Display only, filled by the host after inspecting the header.
    pub local_time: LocalTime,
    /// Player faction.
    pub house: House,
    /// Campaign mission number.
    pub stage: u8,
}

impl Entry {
    /// Returns a compact faction, level and timestamp label.
    pub fn label(&self) -> String {
        format!(
            "{:<9} L{}  {}",
            format!("{:?}", self.house).to_ascii_uppercase(),
            self.stage,
            self.local_time
        )
    }

    /// Returns a checked header for a supported save.
    /// - `bytes` Complete encoded record.
    pub fn inspect(bytes: &[u8]) -> Option<Self> {
        let checkpoint =
            bytes.starts_with(CHECKPOINT_MAGIC) || bytes.starts_with(LEGACY_CHECKPOINT_MAGIC);
        if bytes.len() > MAX_BYTES
            || !(checkpoint
                || bytes.starts_with(PAUSED_MAGIC)
                || bytes.starts_with(LEGACY_PAUSED_MAGIC))
        {
            return None;
        }
        let (data, check) = bytes.split_last_chunk::<4>()?;
        if crc32fast::hash(data) != u32::from_le_bytes(*check) {
            return None;
        }
        let mut input = Input::new(data.get(4..)?);
        let entry = Self {
            millis: u64::read(&mut input)?,
            local_time: LocalTime::default(),
            house: House::read(&mut input)?,
            stage: u8::read(&mut input)?,
        };
        let first_stage = if checkpoint { 2 } else { 1 };
        (entry.house.id() < 3
            && (first_stage..=9).contains(&entry.stage)
            && !input.bytes.is_empty())
        .then_some(entry)
    }
}
impl Snapshot {
    /// Returns a compressed snapshot with a checksum if it fits.
    /// - `millis` Creation time in Unix milliseconds.
    pub fn encode(&self, millis: u64) -> Option<Vec<u8>> {
        let mission = &self.simulation.world().mission;
        let (magic, stage) = match self.simulation.next_victory_stage() {
            Some(stage) => (CHECKPOINT_MAGIC, stage),
            None => (PAUSED_MAGIC, mission.stage),
        };
        let mut data = magic.to_vec();
        millis.write(&mut data);
        mission.house.write(&mut data);
        stage.write(&mut data);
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
    /// Returns the restored state if the header and mission match.
    /// - `assets` Loaded resources for this session.
    /// - `bytes` Complete encoded record.
    pub fn decode(assets: &GameAssets, bytes: &[u8]) -> Option<Self> {
        let entry = Entry::inspect(bytes)?;
        let checkpoint =
            bytes.starts_with(CHECKPOINT_MAGIC) || bytes.starts_with(LEGACY_CHECKPOINT_MAGIC);
        let mut raw = Vec::new();
        flate2::read::ZlibDecoder::new(&bytes[14..bytes.len() - 4])
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut raw)
            .ok()?;
        if raw.len() > MAX_BYTES {
            return None;
        }
        // Some network builds wrote an extra Option<House> per active effect
        // under the same OBS1/OBS2 signatures. Retry the whole payload so an
        // animation ID starting with 0 or 1 cannot select the layout locally.
        let saved_stage = entry.stage - u8::from(checkpoint);
        let mission = MissionDefinition::from_assets(assets, entry.house, saved_stage).ok()?;
        let snapshot = [false, true].into_iter().find_map(|network_victims| {
            let mut input = Input {
                bytes: &raw,
                network_victims,
                legacy_counts: bytes.starts_with(LEGACY_PAUSED_MAGIC)
                    || bytes.starts_with(LEGACY_CHECKPOINT_MAGIC),
            };
            let snapshot = Self::read(&mut input)?;
            (input.bytes.is_empty() && snapshot.simulation.world().mission == mission)
                .then_some(snapshot)
        })?;
        let following = snapshot.simulation.next_victory_stage();
        if checkpoint {
            if following != Some(entry.stage) {
                return None;
            }
            MissionDefinition::from_assets(assets, entry.house, entry.stage).ok()?;
        } else if following.is_some() {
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
    fn save_label_uses_local_calendar_without_changing_the_key() {
        let entry = Entry {
            millis: 1735689600000,
            local_time: LocalTime {
                day: 31,
                month: 12,
                year: 24,
                hour: 19,
                minute: 0,
            },
            house: House::Harkonnen,
            stage: 9,
        };
        assert_eq!(entry.label(), "HARKONNEN L9  31.12.24 19:00");
        assert_eq!(LocalTime::default().to_string(), "--.--.-- --:--");
    }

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
