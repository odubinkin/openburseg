//! Source timing words, direction selections, and construction geometry.
use super::*;
use sprites::{SpriteKind, SLOT_COUNT};

#[cfg(test)]
pub(crate) mod format_tests;

/// The keyframe used by the animation module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keyframe {
    /// The identifier of the object to find or update.
    pub id: u16,
    /// The duration stored for this keyframe.
    pub duration: i16,
}
/// The clip used by the animation module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    /// Retain termination records and, for shared tile clips, all variants.
    pub frames: Vec<Keyframe>,
}
impl Clip {
    /// Decode the clip.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    /// - `valid` The valid used by this operation.
    ///
    /// Returns the clip on success, or the error that prevented it from being created.
    fn decode(bytes: &[u8], valid: impl Fn(u16) -> bool) -> Result<Self> {
        if bytes.is_empty() || bytes.len() > 4096 || !bytes.len().is_multiple_of(4) {
            return Err(invalid("invalid animation clip length"));
        }
        let frames: Vec<_> = bytes
            .chunks_exact(4)
            .map(|row| Keyframe {
                id: word(row, 0),
                duration: word(row, 2) as i16,
            })
            .collect();
        if frames.last().is_none_or(|f| f.duration > 0)
            || frames.iter().any(|f| f.duration > 0 && !valid(f.id))
        {
            return Err(invalid("invalid animation frame or terminator"));
        }
        Ok(Self { frames })
    }
    /// Obtain the variant for the clip.
    ///
    /// - `first` The first item in the operation.
    ///
    /// Returns the variant if it is available.
    pub fn variant(&self, first: usize) -> Option<&[Keyframe]> {
        let frames = self.frames.get(first..)?;
        let end = frames.iter().position(|f| f.duration <= 0)?;
        Some(&frames[..=end])
    }
}
/// The direction used by the animation module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Direction {
    /// The variant stored for this direction.
    pub variant: u16,
    /// The flips stored for this direction.
    pub flips: u16,
}
/// The directions used by the animation module.
#[derive(Debug)]
pub struct Directions {
    /// The infantry stored for this directions.
    pub infantry: [Direction; 8],
    /// The octants stored for this directions.
    pub octants: [Direction; 8],
    /// The sectors stored for this directions.
    pub sectors: [Direction; 16],
    /// The animation change stored for this directions.
    pub animation_delta: [i8; 4],
    /// The sonic stored for this directions.
    pub sonic: [u16; 16],
}
/// The field visual used by the animation module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldVisual {
    /// The base stored for this field visual.
    pub base: u16,
    /// The secondary associated with this field visual, when present.
    pub secondary: Option<u16>,
    /// The active mode that selects the processing rules.
    pub mode: u16,
}
/// The footprint used by the animation module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footprint {
    /// The cells stored for this footprint.
    pub cells: Vec<(u8, u8)>,
    /// The center horizontal coordinate stored for this footprint.
    pub center_x: u16,
    /// The center vertical coordinate stored for this footprint.
    pub center_y: u16,
    /// Animation count recorded for this footprint.
    pub animation_count: u8,
    /// Cursor bounds in the original logical coordinate units (x, y).
    pub placement_bounds: [u16; 2],
    /// Source placement selector IDs for the two validity branches.
    /// Some selectors explicitly denote missing sprite slots.
    pub placement_selectors: [u16; 2],
    /// The hover selector stored for this footprint.
    pub hover_selector: u16,
}
/// The animations used by the animation module.
#[derive(Debug)]
pub struct Animations {
    /// The tile slots stored for this animations.
    pub tile_slots: [u8; 64],
    /// The tile clips stored for this animations.
    pub tile_clips: Vec<Clip>,
    /// The sprite clips stored for this animations.
    pub sprite_clips: Vec<Clip>,
    /// The overlay flags stored for this animations.
    pub overlay_flags: [u8; 128],
    /// The directions stored for this animations.
    pub directions: Directions,
    /// The fields stored for this animations.
    pub fields: Vec<FieldVisual>,
    /// The footprints stored for this animations.
    pub footprints: Vec<Footprint>,
}
impl Animations {
    /// Load the animations.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    /// - `sprites` The sprites used by this operation.
    ///
    /// Returns the animations on success, or the error that prevented it from being created.
    pub(super) fn load(root: &dyn AssetSource, sprites: &Sprites) -> Result<Self> {
        let tile_slots: [u8; 64] = exact(root, "animation/tile-index.bin", 64)?
            .try_into()
            .unwrap();
        if tile_slots.iter().any(|id| *id >= 37) || (0..37).any(|id| !tile_slots.contains(&id)) {
            return Err(invalid("invalid tile animation IDs"));
        }
        let tile_clips = (0..37)
            .map(|id| {
                Clip::decode(&read(root, &format!("animation/tile-{id:02}.bin"))?, |id| {
                    usize::from(id) < METATILE_COUNT
                })
            })
            .collect::<Result<_>>()?;
        let valid_sprite = |id: u16| {
            sprites
                .slots
                .get(usize::from(id))
                .is_some_and(|s| s.kind != SpriteKind::Missing)
        };
        let sprite_clips = (0..24)
            .map(|id| {
                let clip = Clip::decode(
                    &read(root, &format!("animation/sprite-{id:02}.bin"))?,
                    valid_sprite,
                )?;
                if clip.frames[..clip.frames.len() - 1]
                    .iter()
                    .any(|f| f.duration <= 0)
                {
                    return Err(invalid("early sprite clip terminator"));
                }
                Ok(clip)
            })
            .collect::<Result<_>>()?;
        let overlay_flags = exact(root, "animation/overlay-flags.bin", 128)?
            .try_into()
            .unwrap();
        let d = exact(root, "directions.bin", 164)?;
        let direction = |at| Direction {
            variant: word(&d, at),
            flips: word(&d, at + 2),
        };
        let directions = Directions {
            infantry: std::array::from_fn(|i| direction(i * 4)),
            octants: std::array::from_fn(|i| direction(32 + i * 4)),
            sectors: std::array::from_fn(|i| direction(64 + i * 4)),
            animation_delta: std::array::from_fn(|i| d[128 + i] as i8),
            sonic: std::array::from_fn(|i| word(&d, 132 + i * 2)),
        };
        if directions
            .infantry
            .iter()
            .chain(&directions.octants)
            .chain(&directions.sectors)
            .any(|d| d.flips > 3)
            || directions.sonic.iter().any(|id| !valid_sprite(*id))
        {
            return Err(invalid("invalid direction table"));
        }
        let fields = exact(root, "field-visuals.bin", 27 * 6)?
            .chunks_exact(6)
            .map(|row| {
                let base = word(row, 0);
                let second = word(row, 2);
                let secondary = (second != 0xffff).then_some(second);
                let mode = word(row, 4);
                if usize::from(base) >= SLOT_COUNT
                    || !valid_sprite(base)
                    || secondary.is_some_and(|v| !valid_sprite(v))
                    || mode > 5
                {
                    return Err(invalid("invalid field visual selector"));
                }
                Ok(FieldVisual {
                    base,
                    secondary,
                    mode,
                })
            })
            .collect::<Result<_>>()?;
        let bounds = exact(root, "placement-bounds.bin", 28)?;
        let selectors = exact(root, "placement-selectors.bin", 42)?;
        if (0..21).any(|i| usize::from(word(&selectors, 2 * i)) >= SLOT_COUNT) {
            return Err(invalid("invalid placement cursor selector"));
        }
        let footprints = (0..7)
            .map(|id| {
                let bytes = read(root, &format!("footprints/{id}.bin"))?;
                if bytes.len() < 8 {
                    return Err(invalid("short footprint"));
                }
                let count = usize::from(word(&bytes, 0));
                let animation_count = word(&bytes, 6);
                if !(1..=9).contains(&count)
                    || bytes.len() != 8 + count * 2
                    || !(1..=count as u16).contains(&animation_count)
                {
                    return Err(invalid("invalid footprint count"));
                }
                let mut cells = Vec::new();
                for i in 0..count {
                    let v = word(&bytes, 8 + i * 2);
                    if v / 64 > 2 || v % 64 > 2 {
                        return Err(invalid("invalid footprint offset"));
                    }
                    let cell = ((v % 64) as u8, (v / 64) as u8);
                    if cells.contains(&cell) {
                        return Err(invalid("duplicate footprint cell"));
                    }
                    cells.push(cell);
                }
                Ok(Footprint {
                    cells,
                    center_y: word(&bytes, 2),
                    center_x: word(&bytes, 4),
                    animation_count: animation_count as u8,
                    placement_bounds: [word(&bounds, id * 4), word(&bounds, id * 4 + 2)],
                    placement_selectors: [word(&selectors, id * 2), word(&selectors, 14 + id * 2)],
                    hover_selector: word(&selectors, 28 + id * 2),
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            tile_slots,
            tile_clips,
            sprite_clips,
            overlay_flags,
            directions,
            fields,
            footprints,
        })
    }
    /// Obtain the tile variant for the animations.
    ///
    /// - `kind` The entity, resource, or operation type.
    /// - `variant` The variant used by this operation.
    ///
    /// Returns the tile variant if it is available.
    pub fn tile_variant(&self, kind: usize, variant: usize) -> Option<&[Keyframe]> {
        self.tile_clips
            .get(usize::from(*self.tile_slots.get(kind)?))?
            .variant(variant.checked_mul(2)?)
    }
    /// Check whether the animations is overlay.
    ///
    /// - `tile` The tile index or descriptor to inspect or draw.
    ///
    /// Returns true when the animations is overlay.
    pub fn is_overlay(&self, tile: u16) -> bool {
        tile != 0
            && self
                .overlay_flags
                .get(usize::from(tile))
                .is_some_and(|v| *v == 0)
    }
}
