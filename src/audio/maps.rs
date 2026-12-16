//! Music selection, preview labels and delivery decisions.
use super::{invalid, AudioBank};
use crate::assets::{read, text, AssetSource, Result};

/// The possible delivery values used by maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// The deferred alternative for delivery.
    Deferred,
    /// The direct alternative for delivery.
    Direct,
}
/// The music choice used by the maps module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MusicChoice {
    /// The ordered sequence to process.
    pub sequence: Option<u8>,
    /// The deadline associated with this music choice, when present.
    pub deadline: Option<u16>,
}
/// The preview used by the maps module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// The ordered sequence to process.
    pub sequence: u8,
    /// The name used in diagnostics or output.
    pub label: String,
}
/// The sound maps used by the maps module.
#[derive(Debug)]
pub struct SoundMaps {
    /// The music stored for this sound maps.
    pub music: Vec<MusicChoice>,
    /// The voices stored for this sound maps.
    pub voices: Vec<Option<u8>>,
    /// The events stored for this sound maps.
    pub events: Vec<Option<u8>>,
    /// The delivery stored for this sound maps.
    pub delivery: Vec<Delivery>,
    /// The music previews stored for this sound maps.
    pub music_previews: Vec<Preview>,
    /// The effect previews stored for this sound maps.
    pub effect_previews: Vec<Preview>,
}
/// Obtain the valid sequence for the maps.
///
/// - `game` The game used by this operation.
/// - `id` The identifier of the object to find or update.
///
/// Returns the resulting byte, or an error if the operation cannot complete.
fn valid_sequence(game: &AudioBank, id: u8) -> Result<u8> {
    if game.sequence(id).is_none() {
        return Err(invalid("map references absent game sequence"));
    }
    Ok(id)
}
/// Obtain the preview for the maps.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `name` The resource or item name to look up.
/// - `count` The number of records or iterations to process.
/// - `game` The game used by this operation.
///
/// Returns the resulting collection of `Preview` records, or an error if the operation cannot complete.
fn preview(
    root: &dyn AssetSource,
    name: &str,
    count: usize,
    game: &AudioBank,
) -> Result<Vec<Preview>> {
    let data = text(root, name)?;
    let mut lines = data.lines();
    if lines.next() != Some("DUNE2-AUDIO-PREVIEWS 1") {
        return Err(invalid("preview header"));
    }
    let out = lines
        .map(|row| {
            let (id, label) = row.split_once('\t').ok_or_else(|| invalid("preview row"))?;
            let sequence = valid_sequence(game, id.parse().map_err(|_| invalid("preview ID"))?)?;
            if label.len() != 15 || !label.bytes().all(|b| (32..=126).contains(&b)) {
                return Err(invalid("preview label"));
            }
            Ok(Preview {
                sequence,
                label: label.to_owned(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    if out.len() != count {
        return Err(invalid("preview count"));
    }
    Ok(out)
}
impl SoundMaps {
    /// Load the sound maps.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `game` The game used by this operation.
    ///
    /// Returns the sound maps on success, or the error that prevented it from being created.
    pub(super) fn load(root: &dyn AssetSource, game: &AudioBank) -> Result<Self> {
        let choices = read(root, "audio/music.bin")?;
        let voices = read(root, "audio/voices.bin")?;
        let delivery = read(root, "audio/delivery.bin")?;
        let events = read(root, "audio/events.i8")?;
        if choices.len() != 39 * 4
            || voices.len() != 94
            || delivery.len() != 90
            || events.len() != 65
        {
            return Err(invalid("sound map length"));
        }
        let music = choices
            .chunks_exact(4)
            .map(|r| {
                let seq = i16::from_be_bytes([r[0], r[1]]);
                let delay = u16::from_be_bytes([r[2], r[3]]);
                let sequence = if seq == -1 {
                    None
                } else {
                    Some(valid_sequence(
                        game,
                        u8::try_from(seq).map_err(|_| invalid("music ID"))?,
                    )?)
                };
                let deadline = (delay != u16::MAX).then_some(delay);
                if sequence.is_none() && deadline.is_some() {
                    return Err(invalid("music deadline without sequence"));
                }
                Ok(MusicChoice { sequence, deadline })
            })
            .collect::<Result<Vec<_>>>()?;
        let voices = voices
            .iter()
            .copied()
            .map(|id| {
                if id == 255 {
                    Ok(None)
                } else {
                    valid_sequence(game, id).map(Some)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let delivery = delivery
            .iter()
            .copied()
            .map(|v| match v {
                0 => Ok(Delivery::Deferred),
                1 | 255 => Ok(Delivery::Direct),
                _ => Err(invalid("sound delivery value")),
            })
            .collect::<Result<Vec<_>>>()?;
        // Event 8 maps to source ID 84 even though the game bank has no
        // sequence for it. Preserve the command; do not fabricate a track.
        let events = events
            .iter()
            .copied()
            .map(|id| match id {
                0..=89 => Ok(Some(id)),
                128..=255 => Ok(None),
                _ => Err(invalid("event sound ID")),
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            music,
            voices,
            events,
            delivery,
            music_previews: preview(root, "audio/music-preview.tsv", 18, game)?,
            effect_previews: preview(root, "audio/effect-preview.tsv", 40, game)?,
        })
    }
    /// Obtain the music choice for the sound maps.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the music choice if it is available.
    pub fn music_choice(&self, id: u16) -> Option<MusicChoice> {
        self.music.get(usize::from(id)).copied()
    }
    /// Obtain the voice for the sound maps.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the voice if it is available.
    pub fn voice(&self, id: u16) -> Option<u8> {
        self.voices.get(usize::from(id)).copied().flatten()
    }
    /// Obtain the event for the sound maps.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the event if it is available.
    pub fn event(&self, id: u16) -> Option<u8> {
        self.events.get(usize::from(id)).copied().flatten()
    }
    /// Obtain the delivery for the sound maps.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the delivery if it is available.
    pub fn delivery(&self, id: u8) -> Option<Delivery> {
        self.delivery.get(usize::from(id)).copied()
    }
}
/// The tuning used by the maps module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tuning {
    /// The FM frequencies stored for this tuning.
    pub fm_frequencies: [u16; 13],
    /// The PSG periods stored for this tuning.
    pub psg_periods: [u16; 64],
    /// The FM carrier masks stored for this tuning.
    pub fm_carrier_masks: [u8; 8],
}
impl Tuning {
    /// Load the tuning.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the tuning on success, or the error that prevented it from being created.
    pub(super) fn load(root: &dyn AssetSource) -> Result<Self> {
        let bytes = read(root, "audio/tuning.bin")?;
        if bytes.len() != 2 * (13 + 64) + 8 {
            return Err(invalid("tuning length"));
        }
        let mut words = bytes[..154]
            .chunks_exact(2)
            .map(|r| u16::from_le_bytes([r[0], r[1]]));
        let fm_frequencies = std::array::from_fn(|_| words.next().unwrap());
        let psg_periods = std::array::from_fn(|_| words.next().unwrap());
        let fm_carrier_masks = bytes[154..].try_into().unwrap();
        Ok(Self {
            fm_frequencies,
            psg_periods,
            fm_carrier_masks,
        })
    }
}

#[cfg(test)]
pub(crate) fn authored_sound_maps() -> [(&'static str, Vec<u8>); 6] {
    use std::fmt::Write;

    let previews = |count| {
        let mut text = String::from("DUNE2-AUDIO-PREVIEWS 1\n");
        for id in 0..count {
            writeln!(text, "{id}\tTest Preview {id:02}").unwrap();
        }
        text.into_bytes()
    };
    let music = (0..39u16)
        .flat_map(|id| {
            let entry = if id % 5 == 0 {
                [u16::MAX; 2]
            } else {
                [id, 73 + 7 * id]
            };
            entry.into_iter().flat_map(u16::to_be_bytes)
        })
        .collect();
    [
        ("audio/music.bin", music),
        (
            "audio/voices.bin",
            (0..94u16)
                .map(|i| {
                    if i % 7 == 0 {
                        255
                    } else {
                        ((i * 3) % 53) as u8
                    }
                })
                .collect(),
        ),
        (
            "audio/delivery.bin",
            (0..90)
                .map(|i| if i % 5 == 0 { 255 } else { i % 2 })
                .collect(),
        ),
        (
            "audio/events.i8",
            (0..65)
                .map(|i| if i % 9 == 0 { 135 } else { i + 17 })
                .collect(),
        ),
        ("audio/music-preview.tsv", previews(18)),
        ("audio/effect-preview.tsv", previews(40)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::MemoryAssets;

    #[test]
    fn sound_maps_check_reference_domains_delivery_modes_and_preview_schema() {
        let assets = crate::test_fixtures::assets();
        let load = |replacement: Option<(&str, &[u8])>| {
            let mut files = MemoryAssets::default();
            for (name, mut bytes) in authored_sound_maps() {
                if let Some((_, data)) = replacement.filter(|(path, _)| *path == name) {
                    bytes = data.to_vec();
                }
                files.insert(name.into(), bytes).unwrap();
            }
            SoundMaps::load(&files, &assets.audio.game)
        };
        let maps = load(None).unwrap();
        assert_eq!(maps.voice(0), None);
        assert_eq!(maps.voice(1), Some(3));
        assert_eq!(maps.event(0), None);
        assert_eq!(maps.event(1), Some(18));
        assert_eq!(maps.delivery(0), Some(Delivery::Direct));
        assert_eq!(maps.delivery(2), Some(Delivery::Deferred));
        assert_eq!(maps.music_choice(1).unwrap().deadline, Some(80));
        assert_eq!(maps.music_previews[11].label, "Test Preview 11");

        let music = |first: [u16; 2]| {
            let mut bytes = authored_sound_maps()[0].1.clone();
            for (chunk, word) in bytes.chunks_exact_mut(2).zip(first) {
                chunk.copy_from_slice(&word.to_be_bytes());
            }
            bytes
        };
        for (name, bytes, expected) in [
            ("audio/voices.bin", &b""[..], "sound map length"),
            (
                "audio/music.bin",
                music([u16::MAX, 73]).as_slice(),
                "music deadline without sequence",
            ),
            ("audio/music.bin", music([317, 73]).as_slice(), "music ID"),
            (
                "audio/music.bin",
                music([117, 73]).as_slice(),
                "map references absent game sequence",
            ),
            (
                "audio/delivery.bin",
                &[0x52; 90][..],
                "sound delivery value",
            ),
            ("audio/events.i8", &[0x65; 65][..], "event sound ID"),
            (
                "audio/music-preview.tsv",
                &b"unrecognized\n"[..],
                "preview header",
            ),
            (
                "audio/music-preview.tsv",
                &b"DUNE2-AUDIO-PREVIEWS 1\n"[..],
                "preview count",
            ),
            (
                "audio/music-preview.tsv",
                &b"DUNE2-AUDIO-PREVIEWS 1\n0\tShort\n"[..],
                "preview label",
            ),
        ] {
            let error = load(Some((name, bytes))).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("invalid audio asset: {expected}")
            );
        }
        assert_eq!(
            Tuning::load(&{
                let mut files = MemoryAssets::default();
                files
                    .insert("audio/tuning.bin".into(), vec![0x91; 161])
                    .unwrap();
                files
            })
            .unwrap_err()
            .to_string(),
            "invalid audio asset: tuning length"
        );
    }
}
