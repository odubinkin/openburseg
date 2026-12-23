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
            if let Some(u) = self.unit(q).filter(|u| {
                !u.combat.target_disabled
                    && (self.skirmish.is_none()
                        || (!assets
                            .world_rules
                            .related(self.mission.house, b.owner, u.owner)
                            && self.combat_visible(b.owner, Target::Unit(q))))
            }) {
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
                    // coverage-exclude-start: The preceding unit lookup succeeded, and script_target_position always returns that live unit's script coordinate.
                }
                // coverage-exclude-end
            }
        }
        let mut best = None;
        let mut best_distance = 0x7d00i32;
        let group = assets
            .world_rules
            .related(self.mission.house, b.owner, self.mission.house);
        for u in self
            .field_relation_order
            .iter()
            .rev()
            .filter_map(|&id| self.unit(id))
            .filter(|u| {
                if self.skirmish.is_some() {
                    !assets
                        .world_rules
                        .related(self.mission.house, b.owner, u.owner)
                } else {
                    assets
                        .world_rules
                        .related(self.mission.house, u.owner, self.mission.house)
                        != group
                }
            })
            .filter(|u| !u.combat.target_disabled)
        {
            let Some(p) = self.script_target_position(assets, Target::Unit(u.id)) else {
                continue;
            };
            if !p.cell().is_some_and(|c| self.map.active(c)) {
                continue;
            }
            let d = i32::from(origin.source_word_distance(p) as i16);
            if self.combat_visible(b.owner, Target::Unit(u.id)) {
                if d < best_distance && d < i32::from(limit) {
                    best = Some(Target::Unit(u.id));
                    best_distance = d;
                }
            } else if self.skirmish.is_none()
                && u.kind.id() == 1
                && d < best_distance
                && d < i32::from(limit) * 3
            {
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
        let Some(target) = target else {
            return Ok(false);
        };
        // CB92 starts the idle countdown for every nonzero operand,
        // even before inspecting the tile and resolving its coordinate.
        self.buildings[id.0].construction.turret_idle = 30;
        let base = Self::turret_base(assets, b.kind.id())?;
        let current = i32::from(self.map.at(b.origin).ground) - i32::from(base);
        if !(0..8).contains(&current) {
            return Ok(true);
        }
        let cell = match target {
            Target::Unit(unit) => self
                .unit(unit)
                .map(|u| u.script_position().wrapped_script_cell()),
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
        if !self
            .script_target_cell(t)
            .is_some_and(|c| self.map.active(c))
        {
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
            let count =
                usize::from(assets.battlefield.animations.footprints[shape].animation_count);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{BuildingKind, Cell, Heading, House},
        world::UnitLocation,
    };

    #[test]
    fn a_turret_rechecks_ground_targets_and_clears_engagement_after_release() {
        let assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let turret = world.map.building_at(Cell { x: 34, y: 27 }).unwrap();
        let enemy = world
            .units()
            .iter()
            .find(|unit| unit.owner == House::Harkonnen && unit.kind.id() == 9)
            .unwrap()
            .id;
        let old = Some(Target::Unit(enemy));
        assert_eq!(world.defensive_target(&assets, turret, old, 5000), Ok(old));
        assert_eq!(world.defensive_target(&assets, turret, old, 1), Ok(None));
        assert!(!world.building(turret).unwrap().construction.turret_engaged);
        world.release_unit(&assets, enemy).unwrap();
        assert_eq!(world.defensive_target(&assets, turret, old, 5000), Ok(None));
        assert!(!world.building(turret).unwrap().construction.turret_engaged);
    }

    #[test]
    fn non_turret_building_returns_no_shot_and_rejects_a_turn_request() {
        let assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let building = world.map.building_at(Cell { x: 30, y: 27 }).unwrap();
        let origin = world.building(building).unwrap().origin;
        let before = world.map.at(origin).ground;
        let target = Some(Target::Cell(Cell { x: 34, y: 30 }));
        let mut random = GameRandom::new([117, 41, 159]);
        let seed = random;
        assert_eq!(
            world.turret_fire(&assets, building, target, 4000, &mut random),
            Ok((0, None))
        );
        assert_eq!(
            world.turret_turn(&assets, building, target),
            Err(LiveError::InvalidPosition)
        );
        assert_eq!(world.map.at(origin).ground, before);
        assert_eq!(
            world.building(building).unwrap().construction.turret_idle,
            30
        );
        assert_eq!(random, seed);
    }

    #[test]
    fn turret_rejects_missing_aim_geometry_and_propagates_a_missing_projectile_program() {
        let mut assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let turret = world.map.building_at(Cell { x: 34, y: 27 }).unwrap();
        let enemy = world.map.building_at(Cell { x: 45, y: 43 }).unwrap();
        let kind = world.building(enemy).unwrap().kind;
        let footprint = assets.catalog.buildings[kind.id()].footprint_id;
        let mut random = GameRandom::new([117, 41, 159]);
        let seed = random;
        let units = world.units().len();
        assets.catalog.buildings[kind.id()].footprint_id = 100;
        assert_eq!(
            world.turret_fire(
                &assets,
                turret,
                Some(Target::Building(enemy)),
                8000,
                &mut random
            ),
            Ok((0, None))
        );
        assets.catalog.buildings[kind.id()].footprint_id = footprint;
        let script = assets.programs.remove(&crate::emc::Module::Unit).unwrap();
        let target = Some(Target::Cell(Cell { x: 35, y: 30 }));
        assert_eq!(
            world.turret_fire(&assets, turret, target, 8000, &mut random),
            Err(LiveError::InvalidPosition)
        );
        assert_eq!(world.units().len(), units);
        assert_eq!(random, seed);
        assets.programs.insert(crate::emc::Module::Unit, script);
        let (delay, shot) = world
            .turret_fire(&assets, turret, target, 8000, &mut random)
            .unwrap();
        assert!(delay > 0);
        assert!(shot.is_some());
    }

    #[test]
    fn turret_turns_one_sector_and_skips_firing_at_allies_or_missing_cells() {
        let assets = crate::test_fixtures::assets();
        let owner = House::Atreides;
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let origin = Cell { x: 34, y: 27 };
        let turret = world.map.at(origin).building.unwrap();
        let base = assets.world_rules.turret_bases[0];
        let goal = Some(Target::Cell(Cell { x: 35, y: 30 }));
        let sector = world.turret_direction(&assets, turret, goal).unwrap() / 32;
        world.map.at_mut(origin).ground = base + (sector + 2) % 8;
        assert!(world.turret_turn(&assets, turret, goal).unwrap());
        assert_eq!(world.map.at(origin).ground, base + (sector + 1) % 8);
        assert!(world.turret_turn(&assets, turret, goal).unwrap());
        assert_eq!(world.map.at(origin).ground, base + sector);
        assert!(!world.turret_turn(&assets, turret, goal).unwrap());
        assert_eq!(
            world.turret_direction(&assets, turret, None),
            Ok(sector * 32)
        );
        assert!(!world.turret_turn(&assets, turret, None).unwrap());
        let northwest = Some(Target::Cell(Cell { x: 33, y: 26 }));
        let north = Some(Target::Cell(Cell { x: 34, y: 26 }));
        world.map.at_mut(origin).ground = base;
        assert!(world.turret_turn(&assets, turret, northwest).unwrap());
        assert_eq!(world.map.at(origin).ground, base + 7);
        assert!(world.turret_turn(&assets, turret, north).unwrap());
        assert_eq!(world.map.at(origin).ground, base);
        world.map.at_mut(origin).ground = 0;
        assert!(world.turret_turn(&assets, turret, goal).unwrap());
        assert_eq!(world.map.at(origin).ground, 0);

        let ally = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
        let mut random = GameRandom::new([193, 34, 118]);
        world.buildings[turret.0].construction.turret_engaged = true;
        assert_eq!(
            world.turret_fire(
                &assets,
                turret,
                Some(Target::Unit(ally)),
                32000,
                &mut random
            ),
            Ok((0, None))
        );
        assert!(!world.building(turret).unwrap().construction.turret_engaged);
        assert_eq!(
            world.turret_fire(&assets, turret, None, 32000, &mut random),
            Ok((0, None))
        );
        assert_eq!(
            world.turret_fire(
                &assets,
                turret,
                Some(Target::Cell(Cell { x: 0, y: 0 })),
                32000,
                &mut random
            ),
            Ok((0, None))
        );

        let (delay, shell) = world
            .turret_fire(&assets, turret, goal, 3000, &mut random)
            .unwrap();
        assert_eq!(delay, assets.catalog.fields[9].reload_base);
        let shell = world.unit(shell.unwrap()).unwrap();
        assert_eq!(shell.kind.id(), 23);
        assert!(shell.combat.heavy_bullet);
        assert_eq!(shell.combat.source, Some(Target::Building(turret)));
    }

    #[test]
    fn rocket_turret_acquires_unobserved_aircraft_beyond_the_ground_limit() {
        let assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let origin = Cell { x: 33, y: 35 };
        let kind = BuildingKind::from_id(16).unwrap();
        // A scenario-owned opposing turret doesn't require adjacency to a selected structure.
        let crate::world::construction::PlacementResult::Building(turret) = world
            .construct(&assets, House::Harkonnen, kind, origin)
            .unwrap()
        else {
            panic!("rocket turret site was rejected") // coverage-exclude: The test only attempts placement at a prevalidated site.
        };
        let mut random = GameRandom::new([193, 34, 118]);
        let aircraft = world
            .create_transport_actor(
                &assets,
                House::Atreides,
                FieldKind::from_id(1).unwrap(),
                UnitLocation::Deployed(Position::center(Cell { x: 38, y: 35 })),
                Heading::from_byte(71),
                &mut random,
            )
            .unwrap()
            .unwrap();
        let target = Some(Target::Unit(aircraft));
        assert!(!world.combat_visible(House::Harkonnen, target.unwrap()));
        assert_eq!(
            world.defensive_target(&assets, turret, None, 570),
            Ok(target)
        );
        assert!(world.building(turret).unwrap().construction.turret_engaged);
        world.buildings[turret.0].construction.turret_engaged = false;
        assert_eq!(
            world.defensive_target(&assets, turret, target, 570),
            Ok(target)
        );
        assert!(!world.building(turret).unwrap().construction.turret_engaged);
        assert_eq!(
            world.defensive_target(&assets, turret, target, 400),
            Ok(None)
        );
        assert!(world.turret_turn(&assets, turret, target).is_ok());

        let (delay, shot) = world
            .turret_fire(&assets, turret, target, 570, &mut random)
            .unwrap();
        assert_eq!(delay, assets.catalog.fields[7].reload_base + 30);
        let rocket = world.unit(shot.unwrap()).unwrap();
        assert_eq!(rocket.kind.id(), 20);
        assert_eq!(rocket.health, 30);
        assert_eq!(rocket.attack_target, target);
    }
}
