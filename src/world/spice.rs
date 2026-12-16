//! Harvester resource behavior and field-local state. No script host
//! call is reported as successful until its native effects have committed.
use super::{live::LiveError, scripts::GameRandom, traversal::Target, UnitId, World};
use crate::{
    assets::GameAssets,
    battlefield::sprites::{SpriteFrame, Sprites},
    mission::Cell,
};

/// The harvester state maintained across observations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub struct HarvesterState {
    /// Stock cargo is measured on the 0..=100 scale.
    pub load: u8,
    /// The source sets its load/animation flag even on a zero-gain draw.
    pub has_load: bool,
    /// Whether waiting applies to this harvester state.
    pub waiting: bool,
    /// Whether search failed applies to this harvester state.
    pub search_failed: bool,
    /// Secondary drawable image and visibility are independent of the
    /// animation timer. Hiding does not reset the last published image.
    pub terrain_sprite: TerrainSprite,
}

/// The constructor starts with the hidden base descriptor. Once a terrain
/// frame is selected, hiding preserves it for subsequent priority queries.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[derive(save_derive::Save)]
pub enum TerrainSprite {
    /// The hidden base alternative for terrain sprite.
    #[default]
    HiddenBase,
    /// The hidden alternative for terrain sprite.
    Hidden(u8),
    /// The visible alternative for terrain sprite.
    Visible(u8),
}
impl TerrainSprite {
    /// Obtain the retained frame for the terrain sprite.
    ///
    /// Returns the retained frame if it is available.
    pub fn retained_frame(self) -> Option<u8> {
        match self {
            Self::HiddenBase => None,
            Self::Hidden(frame) | Self::Visible(frame) => Some(frame),
        }
    }
    /// Obtain the frame for the terrain sprite.
    ///
    /// - `sprites` The sprites used by this operation.
    ///
    /// Returns the frame if it is available.
    pub fn frame(self, sprites: &Sprites) -> Option<&SpriteFrame> {
        self.retained_frame()
            .and_then(|i| sprites.secondary.get(usize::from(i)))
            .or(sprites.slots[0xdf].frame.as_ref())
    }
    /// Obtain the visible frame for the terrain sprite.
    ///
    /// Returns the visible frame if it is available.
    pub fn visible_frame(self) -> Option<u8> {
        match self {
            Self::Visible(frame) => Some(frame),
            _ => None,
        }
    }
    /// Apply the show operation to the terrain sprite.
    ///
    /// - `frame` The frame to render, decode, or advance.
    pub fn show(&mut self, frame: u8) {
        debug_assert!(frame < 24);
        *self = Self::Visible(frame);
    }
    /// Apply the hide operation to the terrain sprite.
    pub fn hide(&mut self) {
        if let Self::Visible(frame) = *self {
            *self = Self::Hidden(frame);
        }
    }
}

impl World {
    /// UNIT harvest. The gate and the wait branch preserve the exact
    /// number of RNG samples. The depletion draw occurs even at zero gain.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn harvest(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        random: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.kind.id() != 16 || u.spice.load >= 100 {
            return Ok(false);
        }
        let Some(c) = u.cell() else { return Ok(false) };
        if !matches!(self.map.spice_class(assets, c), 8 | 9) {
            return Ok(false);
        }
        if u.spice.waiting {
            let wait = random.next_byte() & 3 != 0;
            if !wait {
                self.unit_mut(id)?.spice.waiting = false;
            }
            return Ok(wait);
        }
        let gain = random.next_byte() & 1;
        let u = self.unit_mut(id)?;
        u.spice.load = (u.spice.load + gain).min(100);
        u.spice.has_load = true;
        // Mode 2 refreshes observations without relocating occupancy.
        self.refresh_field_visibility(assets, id)?;
        let keep = random.next_byte() & 31 != 0;
        if !keep {
            self.map.change_spice(assets, c, -1);
        }
        Ok(keep)
    }

    /// UNIT resource search. A failed search is latched; it does not
    /// spontaneously retry until a source action clears the latch.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the unit spice if available, or an error if the operation fails.
    pub fn find_unit_spice(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<Option<Cell>, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.spice.search_failed {
            return Ok(None);
        }
        let c = u.cell().ok_or(LiveError::InvalidPosition)?;
        let result = self.map.find_spice(assets, c, 32);
        if result.is_none() {
            self.unit_mut(id)?.spice.search_failed = true;
        }
        Ok(result)
    }

    /// Source home search returns whether an OLD home word existed,
    /// even on the call that selects a new home. Ordinary actors encode
    /// their script position as an inline cell. Harvesters search their own
    /// refineries by subcell distance, preferring status-one refineries.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn refresh_home(&mut self, id: UnitId) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let old = u.home.is_some();
        let position = u.script_position();
        let home = if u.kind.id() == 16 {
            let mut chosen = None;
            let mut best = 0;
            for ready in [true, false] {
                for b in self.active_buildings() {
                    if b.kind.id() != 12
                        || b.owner != u.owner
                        || (ready && b.cargo_status != super::refinery::CargoStatus::Reserved)
                    {
                        continue;
                    }
                    // Building origin is a cell corner in the source.
                    let origin = super::geometry::Position {
                        x: i32::from(b.origin.x) * 256,
                        y: i32::from(b.origin.y) * 256,
                    };
                    let d = position.source_word_distance(origin);
                    if best == 0 || (d as i16) < best as i16 {
                        best = d;
                        chosen = Some(Target::Building(b.id));
                    }
                }
                if chosen.is_some() {
                    break;
                }
            }
            chosen
        } else {
            Some(Target::Cell(position.wrapped_cell()))
        };
        if let Some(home) = home {
            self.unit_mut(id)?.home = Some(home);
        }
        Ok(old)
    }
}
