//! Stock target-distance and ranking rules. The rank-all scan is distinct
//! from the hostile-only score used by the tactical target chooser.
use super::super::{geometry::Position, live::LiveError, traversal::Target, UnitId, World};
use crate::{
    assets::GameAssets,
    mission::{Cell, House},
};

/// Direction of the relation-table query used by each scan.
#[derive(Clone, Copy)]
pub(in crate::world) enum Scan {
    /// FIELD and BUILD acquisition look up the candidate first.
    Attack,
    /// Turrets look up their defending house first.
    Defense,
}

impl World {
    /// Bind the campaign relation group or the seat's opponent filter once per scan.
    /// - `assets` Selected-house relation tables.
    /// - `owner` Observing house.
    /// - `scan` Relation table orientation.
    /// Returns a predicate on each candidate owner.
    pub(in crate::world) fn opponents<'a>(
        &self,
        assets: &'a GameAssets,
        owner: House,
        scan: Scan,
    ) -> impl Fn(House) -> bool + 'a {
        let selected = self.mission.house;
        let rules = &assets.world_rules;
        let group = self
            .skirmish
            .is_none()
            .then(|| rules.related(selected, owner, selected));
        move |other| match group {
            Some(friendly) => rules.related(selected, other, selected) != friendly,
            None => !match scan {
                Scan::Attack => rules.related(selected, other, owner),
                Scan::Defense => rules.related(selected, owner, other),
            },
        }
    }

    /// Apply the extra terrain exposure check for campaign aircraft.
    /// - `assets` Terrain rules.
    /// - `owner` Aircraft owner.
    /// - `cell` Visible target position.
    /// Returns whether object visibility suffices or the terrain is exposed.
    fn aircraft_exposed(&self, assets: &GameAssets, owner: House, cell: Cell) -> bool {
        self.skirmish.is_some() || owner != self.mission.house || self.exposed(assets, cell)
    }

    /// Check the exposed condition for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns whether the exposed test or action succeeded.
    fn exposed(&self, assets: &GameAssets, c: Cell) -> bool {
        self.map.at(c).is_exposed(&assets.world_rules)
    }
    /// Tactical visibility is the object's historical observer set, not the
    /// currently drawn shroud tile (aircraft and buildings differ here).
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns whether the combat visible test or action succeeded.
    pub fn combat_visible(&self, owner: House, target: Target) -> bool {
        if let Some(net) = &self.skirmish {
            let visible = |c: Cell| net.sight[c.index()] & (1 << owner.id()) != 0;
            return match target {
                Target::Unit(id) => self.unit(id).and_then(|u| u.cell()).is_some_and(visible),
                Target::Building(id) => self
                    .building(id)
                    .is_some_and(|b| b.footprint.iter().copied().any(visible)),
                _ => false,
            };
        }
        match target {
            Target::Unit(id) => self.unit(id).is_some() && self.field_observers(id).contains(owner),
            Target::Building(id) => {
                self.allocated_building(id).is_some() && self.building_observers(id).contains(owner)
            }
            _ => false,
        }
    }
    /// Range to the source-facing cell of a rectangular building, not
    /// its center. The eight choices are derived from footprint geometry.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `from` The from used by this operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the attack distance if it is available.
    pub fn attack_distance(
        &self,
        assets: &GameAssets,
        from: Position,
        target: Target,
    ) -> Option<u32> {
        let mut pos = self.script_target_position(assets, target)?;
        if let Target::Building(id) = target {
            let b = self.allocated_building(id)?;
            let shape = &assets.battlefield.animations.footprints
                [usize::from(assets.catalog.buildings[b.kind.id()].footprint_id)];
            let w = shape.cells.iter().map(|c| c.0).max()? + 1;
            let h = shape.cells.iter().map(|c| c.1).max()? + 1;
            let direction =
                (((u16::from(assets.geometry.bearing(from, pos).units()) + 16) & 255) / 32 + 4) % 8;
            let (dx, dy) = match direction {
                0 => ((w - 1) / 2, 0),
                1 => (w - 1, 0),
                2 => (w - 1, (h - 1) / 2),
                3 => (w - 1, h - 1),
                4 => (w / 2, h - 1),
                5 => (0, h - 1),
                6 => (0, (h - 1) / 2),
                _ => (0, 0),
            };
            pos = Position::center(Cell {
                x: b.origin.x + dx,
                y: b.origin.y + dy,
            });
        }
        Some(u32::from(from.source_word_distance(pos)))
    }
    /// Obtain the ranked field score for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the ranked field score.
    pub fn ranked_field_score(&self, assets: &GameAssets, actor: UnitId, target: UnitId) -> i16 {
        let Some(p) = self.unit(actor).map(|u| u.script_position()) else {
            return 0;
        };
        let Some(u) = self.unit(target) else { return 0 };
        // The direct scorer reads the logical coordinate independently
        // of deployment. Only its caller restricts the candidate roster.
        let q = u.script_position();
        let Some(c) = q.cell() else { return 0 };
        let terrain = self.map.spice_class(assets, c);
        if !self.exposed(assets, c)
            || !usize::try_from(terrain)
                .ok()
                .and_then(|n| assets.world_rules.terrain.get(n))
                .is_some_and(|t| t.rank_allowed)
        {
            return 0;
        }
        let mut score: i16 = match assets.catalog.fields[u.kind.id()].movement_class {
            0 => 100,
            1 | 2 => 1000,
            3 => 5000,
            _ => 0,
        };
        if u.motion.speed.stride != 0 || u.combat.reload != 0 {
            score = score.wrapping_shl(2)
        }
        let d = p.rounded_cells(q) as i16;
        if d != 0 && score != 0 {
            score /= d
        }
        if d < 2 {
            score = score.wrapping_add(score)
        }
        score
    }
    /// Obtain the ranked field for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    ///
    /// Returns the ranked field if it is available.
    pub fn ranked_field(&self, assets: &GameAssets, actor: UnitId) -> Option<UnitId> {
        let mut best = None;
        let mut score = 0;
        // The local source iterator follows the active category-seat
        // roster, not logical creation IDs or the relation-list order.
        // Equal nonzero scores select the later active entry.
        for u in self.deployed_fields() {
            let s = self.ranked_field_score(assets, actor, u.id);
            if s >= score {
                score = s;
                best = Some(u.id)
            }
        }
        if score == 0 {
            None
        } else {
            best
        }
    }
    /// `UNIT[54]` encodes the single rank-all winner only after ranking.
    /// A disabled winner produces no target; do not search for a runner-up.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    ///
    /// Returns the ranked combat target if it is available.
    pub fn ranked_combat_target(&self, assets: &GameAssets, actor: UnitId) -> Option<Target> {
        self.ranked_field(assets, actor)
            .map(Target::Unit)
            .filter(|&target| self.script_target_exists(target))
    }
    /// Target the score.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the score.
    pub fn target_score(&self, assets: &GameAssets, actor: UnitId, target: Target) -> u16 {
        let Some(p) = self.unit(actor) else { return 0 };
        let from = p.script_position();
        if !self.combat_visible(p.owner, target) {
            return 0;
        }
        let (weight, dist, field) = match target {
            Target::Unit(id) => {
                let Some(q) = self.unit(id) else { return 0 };
                let Some(to) = self.script_target_position(assets, target) else {
                    return 0;
                };
                let m = &assets.catalog.fields[q.kind.id()];
                let source = &assets.catalog.fields[p.kind.id()];
                if id == actor
                    || q.combat.target_disabled
                    || assets
                        .world_rules
                        .related(self.mission.house, q.owner, p.owner)
                    || m.stats.flags & 0x2000 == 0
                    || !to.cell().is_some_and(|c| self.map.active(c))
                    || !from.cell().is_some_and(|c| self.map.active(c))
                    || (m.movement_class == 4
                        && (source.stats.flags & 0x1000 == 0
                            || !self.aircraft_exposed(assets, q.owner, to.cell().unwrap())))
                {
                    return 0;
                }
                (
                    assets.world_rules.fields[q.kind.id()].target_weight,
                    from.rounded_cells(to),
                    true,
                )
            }
            Target::Building(id) => {
                let Some(b) = self.allocated_building(id) else {
                    return 0; // coverage-exclude: The visibility gate already required an allocated building for this target.
                };
                if assets
                    .world_rules
                    .related(self.mission.house, p.owner, b.owner)
                {
                    return 0;
                }
                let to = Position {
                    x: i32::from(b.origin.x) * 256,
                    y: i32::from(b.origin.y) * 256,
                };
                (
                    assets.world_rules.buildings[b.kind.id()].target_weight,
                    from.rounded_cells(to),
                    false,
                )
            }
            _ => return 0, // coverage-exclude: The visibility gate rejects inline targets before scoring.
        };
        let result = if dist != 0 {
            ((u32::from(weight) / dist) as u16).wrapping_add(u16::from(field))
        } else {
            weight
        };
        result.min(0x7d00)
    }
    /// Select from the opposite relation group. Building-first mode can
    /// return without touching the actor's home; the field scan alone
    /// initializes a missing home, even for unsupported mode values.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `mode` The active mode that selects the processing rules.
    ///
    /// Returns the combat target if available, or an error if the operation fails.
    pub fn choose_combat_target(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        mode: u16,
    ) -> Result<Option<Target>, LiveError> {
        let kind = self.unit(actor).ok_or(LiveError::MissingUnit)?.kind.id();
        if mode == 4 {
            if let Some(b) = self.scan_combat_buildings(assets, actor, mode) {
                return Ok(Some(b));
            }
        }
        let field = self.scan_combat_fields(assets, actor, mode)?;
        if mode == 4 || kind == 8 {
            return Ok(field);
        }
        let building = self.scan_combat_buildings(assets, actor, mode);
        Ok(match (field, building) {
            (Some(f), Some(b)) => Some(
                if self.target_score(assets, actor, f) > self.target_score(assets, actor, b) {
                    f
                } else {
                    b
                },
            ),
            (f, b) => f.or(b),
        })
    }

    /// Ordered field acquisition uses its own eligibility predicate,
    /// not the direct hostile score. It initializes the actor's missing
    /// home even when no candidate qualifies.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `mode` The active mode that selects the processing rules.
    ///
    /// Returns the combat fields if available, or an error if the operation fails.
    pub fn scan_combat_fields(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        mode: u16,
    ) -> Result<Option<Target>, LiveError> {
        let u = self.unit(actor).ok_or(LiveError::MissingUnit)?.clone();
        let from = u.script_position();
        let range = u32::from(assets.catalog.fields[u.kind.id()].attack_range) * 256;
        let opponent = self.opponents(assets, u.owner, Scan::Attack);
        let home = if let Some(h) = u.home {
            self.script_target_position(assets, h).unwrap_or_default()
        } else {
            self.unit_mut(actor)?.home = from.cell().map(Target::Cell);
            from
        };
        let eligible = |p: Position| match mode {
            0 | 4 => true,
            1 => i32::from(from.source_word_distance(p) as i16) <= range as i32,
            2 => i32::from(home.source_word_distance(p) as i16) <= (2 * range) as i32,
            _ => false,
        };
        // The source field score's boolean-as-cell check yields one in
        // both stock active rectangles. Preserve first eligible head.
        let field = self
            .field_relation_order
            .iter()
            .rev()
            .filter_map(|&id| self.unit(id))
            .filter(|q| opponent(q.owner))
            .filter(|q| {
                !q.combat.target_disabled && self.combat_visible(u.owner, Target::Unit(q.id))
            })
            .find(|q| {
                self.script_target_position(assets, Target::Unit(q.id))
                    .is_some_and(|p| {
                        p.cell().is_some_and(|c| self.map.active(c))
                            && from.rounded_cells(p) != 0
                            && eligible(p)
                    })
                    && (assets.catalog.fields[q.kind.id()].movement_class != 4
                        || assets.catalog.fields[u.kind.id()].stats.flags & 0x1000 != 0)
            })
            .map(|q| Target::Unit(q.id));
        Ok(field)
    }

    /// Ordered building acquisition retains later equal scores, with
    /// no mutation of the actor's stored home.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `mode` The active mode that selects the processing rules.
    ///
    /// Returns the combat buildings if it is available.
    pub fn scan_combat_buildings(
        &self,
        assets: &GameAssets,
        actor: UnitId,
        mode: u16,
    ) -> Option<Target> {
        let u = self.unit(actor)?;
        let from = u.script_position();
        let range = u32::from(assets.catalog.fields[u.kind.id()].attack_range) * 256;
        let opponent = self.opponents(assets, u.owner, Scan::Attack);
        // The building scan rereads the stored (centered) home rather
        // than the first field scan's original subcell position.
        let home = u
            .home
            .and_then(|h| self.script_target_position(assets, h))
            .unwrap_or_default();
        let mut building = None;
        let mut score = 0;
        for b in self
            .building_relation_order
            .iter()
            .rev()
            .filter_map(|&id| self.allocated_building(id))
        {
            if !opponent(b.owner) || (self.skirmish.is_some() && !b.placed()) {
                continue;
            }
            let t = Target::Building(b.id);
            if !self
                .script_target_position(assets, t)
                .is_some_and(|p| match mode {
                    0 | 4 => true,
                    1 => i32::from(from.source_word_distance(p) as i16) <= range as i32,
                    2 => i32::from(home.source_word_distance(p) as i16) <= (2 * range) as i32,
                    _ => false,
                })
            {
                continue;
            }
            let s = self.target_score(assets, actor, t);
            if s != 0 && s >= score {
                score = s;
                building = Some(t);
            }
        }
        building
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{Cell, FieldKind, Heading},
        world::{allocation::FieldPresence, scripts::GameRandom, UnitLocation},
    };

    #[test]
    fn air_target_scoring_requires_antiair_capability_and_exposure() {
        let mut assets = crate::test_fixtures::assets();
        let house = House::Atreides;
        let rival = House::Harkonnen;
        let mut world = World::from_assets(&assets, house, 5).unwrap();
        let mut random = GameRandom::new([84, 191, 44]);
        let site = Cell { x: 32, y: 38 };
        let tank = FieldKind::from_id(9).unwrap();
        let air = FieldKind::from_id(0).unwrap();
        let actor = world
            .create_positioned_ground(
                &assets,
                rival,
                tank,
                site,
                Heading::from_byte(19),
                FieldPresence::Deployed,
                &mut random,
            )
            .unwrap()
            .unwrap();
        let target = world
            .create_transport_actor(
                &assets,
                house,
                air,
                UnitLocation::Deployed(Position::center(site)),
                Heading::from_byte(77),
                &mut random,
            )
            .unwrap()
            .unwrap();
        assets.catalog.fields[air.id()].stats.flags |= 0x2000;
        assets.catalog.fields[tank.id()].stats.flags &= !0x1000;
        assets.world_rules.fields[air.id()].target_weight = 733;
        let field = Target::Unit(target);
        world
            .observe_ground_contact(&assets, target, rival)
            .unwrap();
        assert!(world.combat_visible(rival, field));
        assert!(!world.combat_visible(rival, Target::Cell(site)));
        assert_eq!(world.target_score(&assets, actor, field), 0);

        assets.catalog.fields[tank.id()].stats.flags |= 0x1000;
        world.map.at_mut(site).revealed = true;
        world.map.at_mut(site).overlay = assets.world_rules.fog[3];
        assert_eq!(world.target_score(&assets, actor, field), 0);
        world.map.at_mut(site).overlay = 0;
        assert_eq!(world.target_score(&assets, actor, field), 733);
        assert_eq!(
            world.ranked_field_score(&assets, UnitId(usize::MAX), target),
            0
        );

        world.unit_mut(actor).unwrap().home = None;
        assert_eq!(
            world.choose_combat_target(&assets, actor, u16::MAX),
            Ok(None)
        );
        assert_eq!(world.unit(actor).unwrap().home, Some(Target::Cell(site)));

        let air_cell = Cell {
            x: site.x + 1,
            y: site.y,
        };
        world.unit_mut(target).unwrap().location =
            UnitLocation::Deployed(Position::center(air_cell));
        assets.catalog.fields[tank.id()].attack_range = 2;
        assets.catalog.fields[tank.id()].stats.flags &= !0x1000;
        assert_eq!(world.scan_combat_fields(&assets, actor, 1), Ok(None));
        assets.catalog.fields[tank.id()].stats.flags |= 0x1000;
        assert_eq!(world.scan_combat_fields(&assets, actor, 1), Ok(Some(field)));

        let friendly = Target::Building(world.map.building_at(Cell { x: 45, y: 43 }).unwrap());
        assert!(world.combat_visible(rival, friendly));
        assert_eq!(world.target_score(&assets, actor, friendly), 0);
    }

    #[test]
    fn ranked_hover_field_scores_its_motion_and_distance() {
        let mut assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
        let cell = Cell { x: 24, y: 26 };
        let hover = world.map.at(cell).unit.unwrap();
        let kind = world.unit(hover).unwrap().kind;
        assets.catalog.fields[kind.id()].movement_class = 3;
        world.map.at_mut(cell).overlay = 0;
        let terrain = usize::try_from(world.map.spice_class(&assets, cell)).unwrap();
        assets.world_rules.terrain[terrain].rank_allowed = true;
        assert_eq!(world.ranked_field_score(&assets, actor, hover), 10000);
        world.unit_mut(hover).unwrap().motion.speed.stride = 1;
        assert_eq!(
            world.ranked_field_score(&assets, actor, hover),
            20000_i16.wrapping_mul(2)
        );
    }
}
