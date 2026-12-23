//! Source flag selection and screen-space motion during the 180-observation
//! battlefield ceremony. The flag is presentation state, not a world unit.
use super::{bad, exact, words};
use crate::{
    assets::{AssetSource, Result},
    battlefield::sprites::SpriteFrame,
    mission::House,
    world::scripts::Viewport,
};

/// Loaded flag resources used by this subsystem.
#[derive(Debug)]
pub struct FlagAssets {
    /// The frames to process.
    pub frames: [SpriteFrame; 4],
    /// The positions stored for this flag assets.
    pub positions: [[i16; 2]; 4],
    /// The velocities stored for this flag assets.
    pub velocities: [[i16; 2]; 4],
    /// The palettes stored for this flag assets.
    pub palettes: [u8; House::ALL.len()],
}

impl FlagAssets {
    /// Load the flag assets.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the flag assets on success, or the error that prevented it from being created.
    pub(super) fn load(root: &dyn AssetSource) -> Result<Self> {
        let frames = (0..4)
            .map(|i| {
                SpriteFrame::decode(
                    &exact(root, &format!("campaign/result/flag/{i}.frame"), 86)?,
                    false,
                )
            })
            .collect::<Result<Vec<_>>>()?;
        if frames
            .iter()
            .flat_map(|frame| &frame.pieces)
            .any(|p| p.tile.id() < 2000 || usize::from(p.tile.id()) + p.columns() * p.rows() > 2048)
        {
            return Err(bad("flag tile range"));
        }
        let pairs = |name: &str| -> Result<[[i16; 2]; 4]> {
            let v = words(root, &format!("campaign/result/flag/{name}.bin"), 8)?;
            Ok(std::array::from_fn(|i| {
                [v[i * 2] as i16, v[i * 2 + 1] as i16]
            }))
        };
        let flags = words(
            root,
            "campaign/result/flag/palette-flags.bin",
            House::ALL.len(),
        )?;
        if flags.iter().any(|flags| flags & !0x6000 != 0) {
            return Err(bad("flag palette flags"));
        }
        Ok(Self {
            frames: frames.try_into().unwrap(),
            positions: pairs("position")?,
            velocities: pairs("velocity")?,
            palettes: std::array::from_fn(|i| (flags[i] >> 13) as u8),
        })
    }
}

/// The flag motion used by the ceremony module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagMotion {
    /// The selector stored for this flag motion.
    pub selector: u8,
    /// The color palette used for selection or rendering.
    pub palette: u8,
    /// The position at which to perform the operation.
    pub position: [i16; 2],
    /// The velocity stored for this flag motion.
    pub velocity: [i16; 2],
    /// The previous projection is displayed before the next position is built.
    pub published: Option<[i16; 2]>,
    /// The prepared associated with this flag motion, when present.
    prepared: Option<[i16; 2]>,
}

impl FlagMotion {
    /// Construct the flag motion with the supplied initial state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `selector` The selector used by this operation.
    ///
    /// Returns the flag motion on success, or the error that prevented it from being created.
    pub fn new(assets: &FlagAssets, house: House, selector: u8) -> Result<Self> {
        if selector >= 4 {
            return Err(bad("flag selection"));
        }
        let i = usize::from(selector);
        Ok(Self {
            selector,
            palette: assets.palettes[house.id()],
            position: assets.positions[i],
            velocity: assets.velocities[i],
            published: None,
            prepared: None,
        })
    }

    /// The screen-space payload has X first, with source priority class 16.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the priority.
    pub fn priority(&self, assets: &FlagAssets) -> crate::battlefield::sprites::SpritePriority {
        crate::battlefield::sprites::SpritePriority::for_frame(
            16,
            i32::from(self.position[0]),
            &assets.frames[usize::from(self.selector)],
        )
    }

    /// Step the flag motion.
    pub fn step(&mut self) {
        self.published = self.prepared;
        for (p, v) in self.position.iter_mut().zip(self.velocity) {
            *p += v;
        }
        self.prepared = Some(self.position);
    }
}

/// The ceremony used by the ceremony module.
#[derive(Debug, Clone)]
pub struct Ceremony {
    /// The remaining stored for this ceremony.
    pub remaining: u16,
    /// The flag associated with this ceremony, when present.
    pub flag: Option<FlagMotion>,
    /// The visible battlefield bounds for this operation.
    pub viewport: Viewport,
    /// The track stored for this ceremony.
    pub(super) track: u16,
    /// Whether saved radar applies to this ceremony.
    pub(super) saved_radar: bool,
}

impl Ceremony {
    /// Duration used by ceremony.
    pub const DURATION: u16 = 180;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::MemoryAssets,
        battlefield::{sprites::SpritePiece, TileRef},
    };

    #[test]
    fn rejects_incomplete_flag_palettes() {
        let frame = SpriteFrame {
            source_header: 6,
            pieces: (0..7)
                .map(|index| SpritePiece {
                    cull_width: 8,
                    cull_height: 8,
                    y: 0,
                    size: 0,
                    tile: TileRef(2000 + index),
                    x: index as i16 * 8,
                })
                .collect(),
        };
        let path = "campaign/result/flag/palette-flags.bin";
        let pack = |palette_bytes: &[u8], frame: &SpriteFrame| {
            let mut pack = MemoryAssets::default();
            for index in 0..4 {
                pack.insert(
                    format!("campaign/result/flag/{index}.frame"),
                    frame.encode(),
                )
                .unwrap();
            }
            for name in ["position", "velocity"] {
                pack.insert(format!("campaign/result/flag/{name}.bin"), vec![0; 16])
                    .unwrap();
            }
            pack.insert(path.into(), palette_bytes.to_vec()).unwrap();
            pack
        };
        let palettes = [1_u8, 2, 3, 0, 2, 1];
        let bytes: Vec<_> = palettes
            .iter()
            .flat_map(|&palette| (u16::from(palette) << 13).to_be_bytes())
            .collect();
        let error = FlagAssets::load(&pack(&bytes[..6], &frame))
            .unwrap_err()
            .to_string();
        assert!(error.contains(path), "{error}");

        let flags = FlagAssets::load(&pack(&bytes, &frame)).unwrap();
        assert_eq!(flags.palettes, palettes);
        assert!(FlagMotion::new(&flags, House::Atreides, 4)
            .unwrap_err()
            .to_string()
            .contains("flag selection"));

        let mut invalid_palette = bytes.clone();
        invalid_palette[7] = 0x41;
        assert!(FlagAssets::load(&pack(&invalid_palette, &frame))
            .unwrap_err()
            .to_string()
            .contains("flag palette flags"));
        let mut invalid_frame = frame;
        invalid_frame.pieces[3].tile = TileRef(1851);
        assert!(FlagAssets::load(&pack(&bytes, &invalid_frame))
            .unwrap_err()
            .to_string()
            .contains("flag tile range"));
    }
}
