//! Defensive target selection, turret tracking, and building weapons.

use super::super::{
    combat::Shot, geometry::Position, live::LiveError, scripts::GameRandom, traversal::Target,
    BuildingId, UnitId, World,
};
use crate::{assets::GameAssets, mission::FieldKind};

impl World {
    /// `BUILD[8]` retains the old in-range target before examining the
    /// opposite group. Unmarked ornithopters use the triple-range exit.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `old` The old, if supplied.
    /// - `limit` The maximum value or count to allow.
    ///
    /// Returns the defensive target if available, or an error if the operation fails.
    pub fn defensive_target(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        old: Option<Target>,
        limit: i16,
    ) -> Result<Option<Target>, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        let origin = Position {
            x: i32::from(b.origin.x) * 256,
            y: i32::from(b.origin.y) * 256,
        };
        if let Some(Target::Unit(q)) = old {
            if let Some(u) = self.unit(q).filter(|u| !u.combat.target_disabled) {
                if let Some(p) = self.script_target_position(assets, Target::Unit(q)) {
                    let range = i32::from(limit)
                        * if assets.catalog.fields[u.kind.id()].movement_class == 4 {
                            3
                        } else {
                            1
                        };
                    if i32::from(origin.source_word_distance(p) as i16) < range {
                        return Ok(old);
                    }
                }
            }
        }
        let mut best = None;
        let mut best_distance = 0x7d00i32;
        let group = assets
            .world_rules
            .related(self.mission.house, b.owner, self.mission.house);
        for u in self
            .related_fields(&assets.world_rules, !group)
            .filter(|u| !u.combat.target_disabled)
        {
            let Some(p) = self.script_target_position(assets, Target::Unit(u.id)) else { continue };
            if !p.cell().is_some_and(|c| self.map.active(c)) {
                continue;
            }
            let d = i32::from(origin.source_word_distance(p) as i16);
            if self.combat_visible(b.owner, Target::Unit(u.id)) {
                if d < best_distance && d < i32::from(limit) {
                    best = Some(Target::Unit(u.id));
                    best_distance = d;
                }
            } else if u.kind.id() == 1 && d < best_distance && d < i32::from(limit) * 3 {
                best = Some(Target::Unit(u.id));
                break;
            }
        }
        let state = &mut self.buildings[id.0].construction;
        // The script stores the returned target in register 2; acquisition
        // itself changes only the independent engagement latch.
        state.turret_engaged = best.is_some();
        Ok(best)
    }
    /// Obtain the turret base for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the resulting 16-bit word, or a live-world error if the action cannot be resolved.
    fn turret_base(assets: &GameAssets, kind: usize) -> Result<u16, LiveError> {
        match kind {
            15 => Ok(assets.world_rules.turret_bases[0]),
            16 => Ok(assets.world_rules.turret_bases[1]),
            _ => Err(LiveError::InvalidPosition),
        }
    }
    /// `BUILD[9]`: at most one sector per call, retaining signed half-turn ties.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn turret_turn(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        target: Option<Target>,
    ) -> Result<bool, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        let Some(target) = target else { return Ok(false) };
        // CB92 starts the idle countdown for every nonzero operand,
        // even before inspecting the tile and resolving its coordinate.
        self.buildings[id.0].construction.turret_idle = 30;
        let base = Self::turret_base(assets, b.kind.id())?;
        let current = i32::from(self.map.at(b.origin).ground) - i32::from(base);
        if !(0..8).contains(&current) {
            return Ok(true);
        }
        let cell = match target {
            Target::Unit(unit) => self.unit(unit).map(|u| u.script_position().wrapped_script_cell()),
            _ => self.script_target_cell(target),
        };
        let Some(c) = cell else { return Ok(false) };
        let desired = i32::from(
            assets
                .geometry
                .bearing(Position::center(b.origin), Position::center(c))
                .octant() as u8,
        );
        if current == desired {
            return Ok(false);
        }
        let mut d = desired - current;
        if d > 4 {
            d -= 8
        }
        if d < -4 {
            d += 8
        }
        let next = (current + if d < 0 { -1 } else { 1 }) & 7;
        self.map.at_mut(b.origin).ground = base + next as u16;
        self.buildings[id.0].construction.turret_sector = next as u8;
        Ok(true)
    }
    /// Obtain the turret direction for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the resulting 16-bit word, or a live-world error if the action cannot be resolved.
    pub fn turret_direction(
        &self,
        assets: &GameAssets,
        id: BuildingId,
        target: Option<Target>,
    ) -> Result<u16, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?;
        Ok(target
            .filter(|t| self.script_target_exists(*t))
            .and_then(|t| self.script_target_position(assets, t))
            .map_or(u16::from(b.construction.turret_sector) * 32, |p| {
                (u16::from(
                    assets
                        .geometry
                        .bearing(Position::center(b.origin), p)
                        .units(),
                ) + 16)
                    & 0xe0
            }))
    }
    /// `BUILD[11]`: emit the source bullet or anti-air rocket and return
    /// its original script delay and start the directional muzzle clip.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `limit` The maximum value or count to allow.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the computed values in the order of the return tuple, or a live-world error if the action cannot be resolved.
    pub fn turret_fire(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        target: Option<Target>,
        limit: i16,
        rng: &mut GameRandom,
    ) -> Result<(u16, Option<UnitId>), LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.destroying || !matches!(b.kind.id(), 15 | 16) {
            return Ok((0, None));
        }
        let Some(t) = target else {
            return Ok((0, None));
        };
        if !self.script_target_cell(t).is_some_and(|c| self.map.active(c)) {
            return Ok((0, None));
        }
        let origin = Position {
            x: i32::from(b.origin.x) * 256,
            y: i32::from(b.origin.y) * 256,
        };
        let Some(aim) = self.script_target_position(assets, t) else {
            return Ok((0, None));
        };
        if let Target::Unit(q) = t {
            let u = self.unit(q).ok_or(LiveError::MissingUnit)?;
            if u.kind.id() != 1
                && (u.combat.target_disabled
                    || u.position().is_none()
                    || i32::from(origin.source_word_distance(aim) as i16) >= i32::from(limit)
                    || assets
                        .world_rules
                        .related(self.mission.house, b.owner, u.owner))
            {
                let state = &mut self.buildings[id.0].construction;
                state.turret_target = None;
                state.turret_engaged = false;
                return Ok((0, None));
            }
        }
        let k = if b.kind.id() == 16 && (origin.source_word_distance(aim) as i16) >= 0x300 {
            20
        } else {
            23
        };
        let strength = if k == 20 { 30 } else { 20 };
        let delay = assets.catalog.fields[if k == 20 { 7 } else { 9 }].reload_base
            + if k == 20 { strength } else { 0 };
        // CDD0 paints the sector-specific muzzle clip before projectile
        // allocation, even when the field pool is full. Rockets skip it.
        if k == 23 {
            let base = Self::turret_base(assets, b.kind.id())?;
            let ground = self.map.at(b.origin).ground;
            // A construction or rubble frame can occupy the root when the
            // turret fires. The source masks the resulting clip index even
            // when the ground tile is outside the ordinary eight sectors.
            let offset = if b.kind.id() == 16 { 0x23 } else { 0x1b };
            let clip = usize::from(ground.wrapping_sub(base).wrapping_add(offset) & 63);
            let frame = assets
                .battlefield
                .animations
                .tile_variant(clip, 0)
                .and_then(|v| v.first())
                .ok_or(LiveError::InvalidPosition)?;
            let shape = usize::from(assets.catalog.buildings[b.kind.id()].footprint_id);
            let count = usize::from(assets.battlefield.animations.footprints[shape].animation_count);
            self.map.start_tile_animation(
                &assets.battlefield,
                b.origin,
                b.footprint.iter().take(count).copied().collect(),
                clip,
                *frame,
            );
        }
        let shot = self.spawn_projectile(
            assets,
            Shot {
                origin: Position::center(b.origin),
                kind: FieldKind::from_id(k).unwrap(),
                owner: b.owner,
                strength,
                target: t,
                source: Some(Target::Building(id)),
                heavy_bullet: true,
            },
            rng,
        )?;
        Ok((if shot.is_some() { delay } else { 0 }, shot))
    }
}
