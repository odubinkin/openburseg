//! Structure placement, damage lifecycle, and cleanup of occupied cells.

use super::super::{
    allocation::{ActiveRosterCursor, BuildVisit, BuildingPresence, FieldPresence},
    geometry::Position,
    live::{LiveError, PendingEffect},
    map::packed_neighbor,
    refinery::CargoStatus,
    scripts::GameRandom,
    traversal::Target,
    BuildingId, UnitId, UnitLocation, World,
};
use super::RebuildOrder;
use crate::{
    assets::GameAssets,
    mission::{BuildingKind, Cell, FieldKind, Heading, HealthRatio, House, Order},
};

impl World {
    /// 01048C: refresh one owner's deployed capacity and power. A
    /// destroying building still contributes until its final release.
    /// Technology is a separate retained owner value, not a live aggregate.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    pub fn recompute_owner_capacity(&mut self, assets: &GameAssets, owner: House) {
        // A missing owner returns before any economic mutation in 01048C.
        if self.active_house(owner).is_none() {
            return;
        }
        let (mut storage, mut produced, mut used) = (0u32, 0u32, 0u32);
        for b in self.active_buildings().filter(|b| b.owner == owner) {
            let k = b.kind.id();
            let def = &assets.catalog.buildings[k];
            storage += u32::from(assets.world_rules.buildings[k].storage);
            if def.power_consumption < 0 {
                let p = def.power_consumption.unsigned_abs();
                let power = if b.health < def.stats.max_health {
                    HealthRatio::from_raw(
                        HealthRatio::scaled_fraction(def.stats.max_health, b.health)
                            .clamp(128, 255),
                    )
                    .initial_health(p)
                } else {
                    p
                };
                produced += u32::from(power);
            } else {
                used += def.power_consumption as u32;
            }
        }
        let h = &mut self.houses[owner.id()];
        h.storage = storage;
        h.power_produced = produced;
        h.power_used = used;
        if owner == self.mission.house && h.technology == 0 {
            self.credit_floor = 0;
        }
    }

    /// 00FA28: compute the selected/allied or opposing relation mask.
    /// Only callers that explicitly publish the result update a house.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    pub fn refresh_owner_technology(&mut self, assets: &GameAssets, owner: House) {
        if self.skirmish.is_some() {
            self.refresh_skirmish_technology(owner);
            return;
        }
        let mut mask = self
            .related_buildings(&assets.world_rules, owner == self.mission.house)
            .filter(|b| b.placed())
            .fold(0u32, |m, b| m | (1 << b.kind.id()));
        if mask & (1 << 4) != 0 {
            mask |= 1 << 3;
        }
        self.houses[owner.id()].technology = mask;
    }

    /// 0235DE: the demolition-time storage refresh counts allocated
    /// refinery/silo orders too, but does not touch the retained power.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    fn refresh_owner_storage(&mut self, assets: &GameAssets, owner: House) {
        let counts = self.building_counts(owner);
        self.houses[owner.id()].storage = [12, 17]
            .into_iter()
            .map(|k| u32::from(counts[k]) * u32::from(assets.world_rules.buildings[k].storage))
            .sum();
    }
    /// Obtain the power degradation for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns the computed index or count, or a live-world error if the action cannot be resolved.
    pub fn power_degradation(
        &mut self,
        assets: &GameAssets,
        owner: House,
    ) -> Result<usize, LiveError> {
        let mut w = self.clone();
        if owner == w.mission.house {
            w.update_radar();
        }
        let h = w.houses[owner.id()];
        let ratio =
            HealthRatio::scaled_fraction(h.power_used as u16, h.power_produced as u16).min(256);
        let protected = w.damage_protected && owner == w.mission.house;
        let mut cursor = ActiveRosterCursor::default();
        let mut visited = 0;
        while let Some(visit) =
            cursor.next_build_visit(&w, BuildingPresence::Placed, Some(owner), None)
        {
            let kind = match visit {
                BuildVisit::Building(id) => w.building(id).expect("placed roster entry").kind,
                BuildVisit::RetainedTerrain { kind, .. } => kind,
            };
            let max = assets.catalog.buildings[kind.id()].stats.max_health;
            let limit = HealthRatio::from_raw(ratio)
                .initial_health(max)
                .max(max / 2);
            match visit {
                BuildVisit::Building(id) => {
                    let b = &mut w.buildings[id.0];
                    b.construction.health_limit = limit;
                    if limit < b.health {
                        let damage = ((b.health - limit) >> 3) + 1;
                        w.damage_building(assets, id, damage)?;
                    }
                }
                BuildVisit::RetainedTerrain { .. } => {
                    // HOUSE still writes the vacated admission's ceiling.
                    // Wear cannot kill a terrain record at the positive
                    // half-health floor, but stops once death was scheduled.
                    let state = w.terrain_admission_mut(kind);
                    state.health_limit = limit;
                    let dying = state
                        .script
                        .as_ref()
                        .is_some_and(|s| s.vm.registers[0] == 1);
                    if !protected && !dying && limit < state.health {
                        state.health -= ((state.health - limit) >> 3) + 1;
                    }
                }
            }
            visited += 1;
        }
        *self = w;
        Ok(visited)
    }
    /// Foundation wear occurs on its own deadline, above the half-health floor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn foundation_decay(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> Result<bool, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?;
        if b.destroying
            || !b.construction.foundation_damage
            || b.health <= assets.catalog.buildings[b.kind.id()].stats.max_health / 2
        {
            return Ok(false);
        }
        self.damage_building(
            assets,
            id,
            assets.world_rules.foundation_decay[b.owner.id()],
        )?;
        Ok(true)
    }
    /// 010CDC: on capture or lethal damage the building still exists.
    /// Clear its reservation and deployed pursuers, not cached movement,
    /// suspended payload state, home identities or TEAM staging targets.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    pub(in crate::world) fn clear_building_links(&mut self, assets: &GameAssets, id: BuildingId) {
        self.unlink_object(assets, Target::Building(id));
        self.clear_incoming_building_targets(id);
    }

    /// Clear the incoming building targets.
    ///
    /// - `id` The identity of the structure involved in the operation.
    pub(in crate::world) fn clear_incoming_building_targets(&mut self, id: BuildingId) {
        let target = Some(Target::Building(id));
        let ids: Vec<_> = self.deployed_fields().map(|u| u.id).collect();
        for id in ids {
            let u = self.unit_mut(id).expect("deployed field");
            if u.movement_target == target {
                u.movement_target = None;
            }
            if u.attack_target == target {
                u.attack_target = None;
            }
        }
    }

    /// Final destruction removes the live footprint and owner count.
    /// The original rubble tile clip replaces the construction clip and
    /// survives object release until its source terminal record.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn demolish_building(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        w.demolish_inner(assets, id, true)?;
        *self = w;
        Ok(())
    }
    /// Obtain the demolish inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `dispose_cargo` Whether dispose cargo applies to this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn demolish_inner(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        dispose_cargo: bool,
    ) -> Result<(), LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        self.clear_building_indicator(id);
        let shape = usize::from(assets.catalog.buildings[b.kind.id()].footprint_id);
        self.buildings[id.0].construction.footprint_retired = true;
        self.start_demolition_rubble(assets, b.origin, shape, &b.footprint)?;
        // The ownership marker is a map overlay with a separate lifetime.
        // Remove it at the building's release cell, preserving full fog.
        if b.construction.visual.marker_painted {
            let cell = packed_neighbor(b.origin, assets.world_rules.building_marker_offsets[shape])
                .ok_or(LiveError::InvalidPosition)?;
            let t = self.map.at_mut(cell);
            if t.overlay > 0 && t.overlay < assets.world_rules.fog[15] {
                t.overlay = 0;
            }
        }
        // The death transition clears existing cargo and BUILD[22] handles
        // Starport deliveries. The final BUILD[23] release leaves FIELD
        // admissions made after those callbacks intact.
        if dispose_cargo {
            if b.kind.id() == 11 {
                self.destroy_starport_cargo(assets, id)?;
            } else if let Some(q) = b.access.occupant {
                self.release_unit(assets, q)?;
            }
        }
        if let Some(order) = b.construction.production {
            self.retire_structure_order(order);
        }
        // The source cleanup still follows the facility's stored partner
        // after its map cells are gone. It clears matching deployed targets
        // and preserves detached words and cached routes.
        self.clear_building_links(assets, id);
        self.record_demolished_site(b.owner, b.kind, b.origin);
        // Registration aliases can still observe the retired BUILD mask.
        if let Some(rank) = b.admission {
            self.remove_build_roster_admission(rank);
        }
        let b = &mut self.buildings[id.0];
        b.construction.released = true;
        b.construction.visual.marker_painted = false;
        self.building_relation_order.retain(|&q| q != id);
        b.destroying = true;
        b.construction.production = None;
        b.construction.upgrade = None;
        b.construction.repairing = false;
        b.construction.repair_remaining = 0;
        b.construction.repair_total = 0;
        b.construction.repair_saved_target = None;
        b.construction.credit_blocked = false;
        b.health = 0;
        b.access = Default::default();
        b.cargo_status = Default::default();
        let (owner, kind) = (b.owner, b.kind);
        self.scripts.buildings.remove(&id);
        self.refresh_owner_technology(assets, owner);
        match kind.id() {
            9 => self.recompute_owner_capacity(assets, owner),
            12 | 17 => self.refresh_owner_storage(assets, owner),
            18 if owner == self.mission.house => {
                self.update_radar();
            }
            _ => {}
        }
        Ok(())
    }

    /// Start the demolition rubble.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `shape` The shape used by this operation.
    /// - `footprint` The footprint used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn start_demolition_rubble(
        &mut self,
        assets: &GameAssets,
        origin: Cell,
        shape: usize,
        footprint: &[Cell],
    ) -> Result<(), LiveError> {
        let animation = usize::from(assets.world_rules.rubble_animations[shape]);
        let frame = assets
            .battlefield
            .animations
            .tile_variant(animation, 0)
            .and_then(|v| v.first())
            .ok_or(LiveError::InvalidPosition)?;
        for &cell in footprint {
            // Clear the BUILD class and shared admission even if another
            // object took over the footprint. Preserve the FIELD class.
            self.map.clear_building_cell(cell);
        }
        let count = usize::from(assets.battlefield.animations.footprints[shape].animation_count);
        self.map.start_tile_animation(
            &assets.battlefield,
            origin,
            footprint.iter().take(count).copied().collect(),
            animation,
            *frame,
        );
        Ok(())
    }

    /// Record the demolished site.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `cell` The map cell to inspect or update.
    fn record_demolished_site(&mut self, owner: House, kind: BuildingKind, cell: Cell) {
        if let Some(slot) = self.rebuild_orders[owner.id()]
            .iter_mut()
            .find(|s| s.is_none())
        {
            *slot = Some(RebuildOrder { kind, cell });
        }
    }
    /// `BUILD[22]`: the second wave consumes the following source table
    /// words, not a second traversal of the first footprint.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn destruction_effects(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        let mut r = *rng;
        let b = w.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        w.clear_building_indicator(id);
        w.building_destruction_waves(assets, b.kind, b.origin, Some(id), &mut r)?;
        *self = w;
        *rng = r;
        Ok(())
    }

    /// Obtain the building destruction waves for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn building_destruction_waves(
        &mut self,
        assets: &GameAssets,
        kind: BuildingKind,
        origin: Cell,
        id: Option<BuildingId>,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let shape = usize::from(assets.catalog.buildings[kind.id()].footprint_id);
        let mut strength = 0u16;
        for (index, wave) in assets.world_rules.demolition_waves[shape]
            .iter()
            .enumerate()
        {
            if index == 1 {
                // The first explosion wave requests the shake before
                // destroying Starport cargo and running the second wave.
                self.camera_effects.request_shake(60);
                self.feedback(
                    id.and_then(|i| self.building(i)).map(|b| b.owner),
                    Some(origin),
                    crate::network::Cue::Shake(60),
                );
                if kind.id() == 11 {
                    self.destroy_starport_cargo(assets, id.ok_or(LiveError::InvalidPosition)?)?;
                }
            }
            for &off in wave {
                let c = packed_neighbor(origin, off)
                    .ok_or(LiveError::Pending(PendingEffect::Construction))?;
                let mut x = i32::from(rng.range(3, 10)) * 16;
                if rng.next_byte() & 1 != 0 {
                    x = -x
                }
                let mut y = i32::from(rng.range(3, 10)) * 16;
                if rng.next_byte() & 1 == 0 {
                    y = -y
                }
                let p = Position::center(c);
                let p = Position {
                    x: (p.x + x) & 65535,
                    y: p.y + y + if x < 0 { -1 } else { 0 },
                };
                self.impact_inner(assets, 6, p, strength, None, rng)?;
                strength = strength.wrapping_add(u16::from(rng.range(10, 25)));
            }
        }
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Effect(51));
        self.feedback(
            id.and_then(|i| self.building(i)).map(|b| b.owner),
            Some(origin),
            crate::network::Cue::Effect(51),
        );
        Ok(())
    }
    /// `BUILD[23]` removes the footprint before testing each survivor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn finish_demolition(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        let mut r = *rng;
        let b = w.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        w.demolish_inner(assets, id, false)?;
        w.demolition_survivors(assets, b.owner, b.kind, &b.footprint, &mut r)?;
        *self = w;
        *rng = r;
        Ok(())
    }

    /// Finish the retained terrain demolition.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn finish_retained_terrain_demolition(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let origin = Cell { x: 0, y: 0 };
        let shape = usize::from(assets.catalog.buildings[kind.id()].footprint_id);
        let footprint = assets.world_rules.demolition_waves[shape][0]
            .iter()
            .map(|&offset| packed_neighbor(origin, offset).ok_or(LiveError::InvalidPosition))
            .collect::<Result<Vec<_>, _>>()?;
        self.start_demolition_rubble(assets, origin, shape, &footprint)?;
        // The rebuild list uses the zero kind as its empty entry.
        if kind.id() != 0 {
            self.record_demolished_site(owner, kind, origin);
        }
        let rank = super::super::allocation::terrain_admission(kind).expect("terrain kind");
        self.release_terrain_admission(rank);
        if let Some(id) = self.retained_structure_target(rank) {
            self.clear_building_links(assets, id);
        }
        self.refresh_owner_technology(assets, owner);
        self.demolition_survivors(assets, owner, kind, &footprint, rng)
    }

    /// Obtain the demolition survivors for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `footprint` The footprint used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn demolition_survivors(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        footprint: &[Cell],
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let chance = assets.world_rules.buildings[kind.id()].survivor_chance;
        for &c in footprint {
            if u16::from(rng.next_byte()) >= chance {
                continue;
            }
            let heading = Heading::from_byte(rng.next_byte());
            let kind = FieldKind::from_id(4).unwrap();
            if !self.ordinary_allocation_allowed(assets, owner, kind) {
                continue;
            }
            let Some(u) = self.create_positioned_ground(
                assets,
                owner,
                kind,
                c,
                heading,
                FieldPresence::Deployed,
                rng,
            )?
            else {
                continue;
            };
            let factor = u16::from(rng.next_byte() | 3);
            self.unit_mut(u)?.health = HealthRatio::from_raw(factor)
                .initial_health(assets.catalog.fields[4].stats.max_health);
            if self.manual_owner(owner) {
                self.request_combat_order(assets, u, Order::Retreat as u16)?;
                let p = Position::center(c);
                let a = assets.geometry.random_motion(p, 32, true, rng);
                let d = assets.geometry.random_motion(p, 32, true, rng);
                self.unit_mut(u)?.movement_target =
                    (Position { x: a.x, y: d.y }).cell().map(Target::Cell);
            } else {
                self.request_combat_order(assets, u, Order::Move as u16)?;
            }
        }
        Ok(())
    }
    /// Commit the source building-arrival continuation. The arrival cell
    /// must belong to this building; pending cargo/capture paths are atomic.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `arrival` The arrival used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the resulting world-space position, or a live-world error if the action cannot be resolved.
    pub fn enter_building_at(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        id: BuildingId,
        arrival: Position,
        random: &mut GameRandom,
    ) -> Result<Position, LiveError> {
        let b = self
            .allocated_building(id)
            .ok_or(LiveError::InvalidPosition)?;
        if !arrival
            .cell()
            .is_some_and(|c| self.map.building_at(c) == Some(id) || b.footprint.contains(&c))
        {
            return Err(LiveError::InvalidPosition);
        }
        let u = self.unit(actor).ok_or(LiveError::MissingUnit)?;
        if u.position().is_none() {
            return Err(LiveError::InvalidPosition);
        }
        let released = u.combat.target_disabled || b.health == 0;
        let allied = assets
            .world_rules
            .related(self.mission.house, b.owner, u.owner);
        let mut w = self.clone();
        let mut rng = *random;
        w.invalidate_field_selection(actor);
        let to = if released {
            w.release_unit(assets, actor)?;
            arrival
        } else if !allied {
            // Traversal admitted the step earlier. Entry uses the owners
            // at contact, even when control changed during the step.
            w.enter_hostile_building(assets, actor, id, &mut rng)?;
            arrival
        } else {
            w.receive_allied_building_payload(assets, actor, id)?
        };
        *self = w;
        *random = rng;
        Ok(to)
    }

    /// Common allied continuation after an admitted step or cargo delivery.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the resulting world-space position, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn receive_allied_building_payload(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        id: BuildingId,
    ) -> Result<Position, LiveError> {
        let building = self.buildings.get(id.0).ok_or(LiveError::InvalidPosition)?;
        let kind = building.kind.id();
        match kind {
            12 => self.receive_refinery_payload(assets, actor, id),
            13 => self.receive_repair_payload(assets, actor, id),
            _ => {
                let interior = Position {
                    x: (i32::from(building.origin.x) + 1) * 256,
                    y: (i32::from(building.origin.y) + 1) * 256,
                };
                let status = if assets.catalog.buildings[kind].stats.flags & 16 != 0 {
                    CargoStatus::Ready
                } else {
                    CargoStatus::Reserved
                };
                self.suspend_for_facility(assets, actor, id)?;
                self.unit_mut(actor)?.transport.drop_candidate = Some(interior);
                self.buildings[id.0].prepend_cargo(actor);
                self.set_building_cargo_status(id, status);
                Ok(interior)
            }
        }
    }

    /// Source 04898C hostile continuation. Low-health refineries and
    /// repair bays keep their cargo; other captured producers discard it.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `actor` The actor used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn enter_hostile_building(
        &mut self,
        assets: &GameAssets,
        actor: UnitId,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let u = self.unit(actor).ok_or(LiveError::MissingUnit)?.clone();
        let b = self
            .allocated_building(id)
            .ok_or(LiveError::InvalidPosition)?
            .clone();
        // Hostile entry follows the same visibility merge and suspension
        // prefix as allied entry. All subsequent effects run with the
        // attacker detached, and retire its slot without a second public
        // unregister/visibility pass.
        self.merge_facility_visibility(actor, id);
        self.suspend_payload(assets, actor, UnitLocation::Reserve)?;
        if u.kind.id() == 6 {
            // The hostile continuation reads the position AFTER suspension.
            // FFFFFFFF is the source's invalid-position sentinel, not the
            // building center. Preserve its signed radial effect.
            self.impact_inner(assets, 4, Position { x: -1, y: -1 }, 500, None, rng)?;
            self.release_unit_slot(assets, actor)?;
            return Ok(());
        }
        if b.health >= assets.catalog.buildings[b.kind.id()].stats.max_health / 4 {
            self.damage_building_inner(assets, id, u.health.saturating_mul(2).min(b.health / 2))?;
            let p = self
                .script_target_position(assets, Target::Building(id))
                .ok_or(LiveError::InvalidPosition)?;
            self.emit_impact(assets, 3, p, 0);
            self.unlink_object(assets, Target::Building(id));
            self.release_unit_slot(assets, actor)?;
            return Ok(());
        }
        let retained = matches!(b.kind.id(), 12 | 13);
        if let Some(q) = b.access.occupant {
            if retained {
                // Capture relinks the building's list in head-to-tail
                // order and leaves their repair and deployment state.
                for payload in std::iter::once(q).chain(b.construction.cargo_tail.iter().copied()) {
                    self.relink_owner(assets, payload, u.owner, true)?;
                }
            } else {
                if b.kind.id() == 11 {
                    let tail = std::mem::take(&mut self.buildings[id.0].construction.cargo_tail);
                    self.detach_cargo_chain(&tail);
                }
                self.release_unit_slot(assets, q)?;
            }
        }
        if let Some(order) = b.construction.production {
            self.retire_structure_order(order);
        }
        self.clear_building_links(assets, id);
        self.building_relation_order.retain(|&q| q != id);
        self.building_relation_order.push(id);
        let target = &mut self.buildings[id.0];
        target.owner = u.owner;
        target.construction.visual.marker_painted = false;
        target.construction.production = None;
        // Capture retires the production child and stops repairs. An
        // upgrade has no child and retains its paid work under the new owner.
        target.construction.repairing = false;
        target.construction.turret_target = None;
        target.construction.turret_engaged = false;
        target.access.reserved_for = None;
        if !retained {
            target.access.occupant = None;
            target.cargo_status = Default::default();
            target.construction.repair_remaining = 0;
            target.construction.repair_total = 0;
            target.construction.repair_saved_target = None;
        }
        match target.kind.id() {
            3 => {}
            4 => {
                target.construction.choice = match target.construction.faction {
                    House::Atreides => 13,
                    House::Ordos => 14,
                    _ => 15,
                }
            }
            5 => target.construction.choice = 0,
            k => {
                if k == 8 {
                    target.construction.choice = 1;
                }
                target.construction.faction = u.owner;
            }
        }
        // Capture clears the former owner's bit only when its last
        // allocated structure of this type is gone. Only the new owner
        // receives a capacity refresh; the former owner waits for HOUSE.
        if self.building_counts(b.owner)[b.kind.id()] == 0 {
            self.houses[b.owner.id()].technology &= !(1 << b.kind.id());
        }
        self.houses[u.owner.id()].technology |= 1 << b.kind.id();
        self.recompute_owner_capacity(assets, u.owner);
        // Capture reveals from the occupied building's origin, unlike
        // construction, which reveals from its footprint center.
        if let Err(error) = self.reveal_radius(
            assets,
            b.origin,
            assets.world_rules.buildings[b.kind.id()].sight,
        ) {
            return Err(error); // coverage-exclude: Reveal visits allocated actors whose order restarts use the validated UNIT program.
        }
        self.map
            .paint_building_footprint(&self.buildings[id.0], &self.field_allocations);
        self.register_building_visibility(id);
        self.release_unit_slot(assets, actor)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{MissionDefinition, Setup, StructureMode, StructureSpawn},
        test_fixtures,
    };

    fn opposing_facility(assets: &GameAssets, kind: u16) -> (World, BuildingId, UnitId, Cell) {
        let origin = Cell { x: 38, y: 35 };
        let mut mission = MissionDefinition::from_assets(assets, House::Atreides, 5).unwrap();
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: House::Ordos,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: origin,
            mode: StructureMode::FindOrCreate {
                scenario_id: 23,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
        let world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let facility = world.map.at(origin).building.unwrap();
        let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
        (world, facility, actor, origin)
    }

    #[test]
    fn hostile_entry_damages_a_funded_factory_and_only_captures_it_below_threshold() {
        let assets = test_fixtures::assets();
        let (world, facility, actor, origin) = opposing_facility(&assets, 4);
        let health = world.building(facility).unwrap().health;
        let mut random = GameRandom::new([19, 141, 58]);

        let mut strong = world.clone();
        let adjacent = Position::center(Cell { x: 37, y: 35 });
        assert_eq!(
            strong.enter_building_at(&assets, actor, facility, adjacent, &mut random),
            Err(LiveError::InvalidPosition)
        );
        let arrival = Position::center(origin);
        assert_eq!(
            strong.enter_building_at(&assets, actor, facility, arrival, &mut random),
            Ok(arrival)
        );
        assert!(strong.unit(actor).is_none());
        assert_eq!(strong.building(facility).unwrap().owner, House::Ordos);
        assert_eq!(
            strong.building(facility).unwrap().health,
            health - health / 2
        );

        let mut damaged = world;
        damaged.buildings[facility.0].health = health / 4 - 1;
        assert_eq!(
            damaged.enter_building_at(&assets, actor, facility, arrival, &mut random),
            Ok(arrival)
        );
        assert!(damaged.unit(actor).is_none());
        let captured = damaged.building(facility).unwrap();
        assert_eq!(captured.owner, House::Atreides);
        assert_eq!(captured.construction.faction, House::Ordos);
        assert_eq!(captured.construction.choice, 14);
        assert_eq!(damaged.map.at(origin).owner, Some(House::Atreides));
        assert_eq!(
            damaged.houses[House::Atreides.id()].technology & (1 << 4),
            1 << 4
        );
        assert_eq!(damaged.houses[House::Ordos.id()].technology & (1 << 4), 0);
    }

    #[test]
    fn factory_capture_chooses_the_default_product_for_the_retained_catalog() {
        let assets = test_fixtures::assets();
        for (kind, catalog, expected) in [
            (3, House::Harkonnen, 9),
            (4, House::Atreides, 13),
            (4, House::Ordos, 14),
            (4, House::Harkonnen, 15),
            (5, House::Ordos, 0),
        ] {
            let (mut world, facility, actor, origin) = opposing_facility(&assets, kind);
            let factory = &mut world.buildings[facility.0];
            factory.health = 1;
            factory.construction.faction = catalog;
            factory.construction.choice = 9;
            let arrival = Position::center(origin);
            let mut random = GameRandom::new([57, 138, 249]);
            assert_eq!(
                world.enter_building_at(&assets, actor, facility, arrival, &mut random),
                Ok(arrival)
            );
            let captured = world.building(facility).unwrap();
            assert_eq!(captured.owner, House::Atreides);
            assert_eq!(captured.construction.faction, catalog);
            assert_eq!(captured.construction.choice, expected);
            assert!(world.unit(actor).is_none());
        }
    }

    #[test]
    fn capture_relinks_repair_cargo_but_releases_a_factorys_reserved_product() {
        let assets = test_fixtures::assets();
        for kind in [4, 13] {
            let (mut world, facility, actor, origin) = opposing_facility(&assets, kind);
            let mut random = GameRandom::new([19, 141, 58]);
            let cargo = world
                .create_transport_actor(
                    &assets,
                    House::Ordos,
                    FieldKind::from_id(9).unwrap(),
                    UnitLocation::InBuilding(facility),
                    Heading::from_byte(0),
                    &mut random,
                )
                .unwrap()
                .unwrap();
            world.buildings[facility.0].prepend_cargo(cargo);
            world.set_building_cargo_status(facility, CargoStatus::Ready);
            world.buildings[facility.0].health = 1;
            let arrival = Position::center(origin);
            assert_eq!(
                world.enter_building_at(&assets, actor, facility, arrival, &mut random),
                Ok(arrival)
            );
            let captured = world.building(facility).unwrap();
            assert_eq!(captured.owner, House::Atreides);
            if kind == 13 {
                assert_eq!(captured.access.occupant, Some(cargo));
                assert_eq!(captured.cargo_status, CargoStatus::Ready);
                assert_eq!(world.unit(cargo).unwrap().owner, House::Atreides);
                assert_eq!(
                    world.unit(cargo).unwrap().location,
                    UnitLocation::InBuilding(facility)
                );
            } else {
                assert!(captured.access.occupant.is_none());
                assert_eq!(captured.cargo_status, CargoStatus::Empty);
                assert!(world.unit(cargo).is_none());
            }
        }
    }

    #[test]
    fn capturing_a_starport_releases_its_head_and_leaves_the_remaining_cargo_linked() {
        let assets = test_fixtures::assets();
        let (mut world, facility, actor, origin) = opposing_facility(&assets, 11);
        let mut random = GameRandom::new([127, 61, 219]);
        let cargo: Vec<_> = [7, 9, 10]
            .into_iter()
            .map(|kind| {
                world
                    .create_transport_actor(
                        &assets,
                        House::Ordos,
                        FieldKind::from_id(kind).unwrap(),
                        UnitLocation::InBuilding(facility),
                        Heading::from_byte(33),
                        &mut random,
                    )
                    .unwrap()
                    .unwrap()
            })
            .collect();
        for &id in cargo.iter().rev() {
            world.buildings[facility.0].prepend_cargo(id);
        }
        world.set_building_cargo_status(facility, CargoStatus::Ready);
        world.buildings[facility.0].health = 1;

        let arrival = Position::center(origin);
        assert_eq!(
            world.enter_building_at(&assets, actor, facility, arrival, &mut random),
            Ok(arrival)
        );
        let captured = world.building(facility).unwrap();
        assert_eq!(captured.owner, House::Atreides);
        assert_eq!(captured.construction.faction, House::Atreides);
        assert_eq!(captured.access.occupant, None);
        assert!(captured.construction.cargo_tail.is_empty());
        assert_eq!(captured.cargo_status, CargoStatus::Empty);
        assert!(world.unit(actor).is_none());
        assert!(world.unit(cargo[0]).is_none());
        for (index, &id) in cargo.iter().enumerate().skip(1) {
            let unit = world.unit(id).unwrap();
            assert_eq!(unit.owner, House::Ordos);
            assert_eq!(unit.location, UnitLocation::Reserve);
            assert_eq!(
                unit.transport.orphan_successor,
                cargo.get(index + 1).copied()
            );
        }
    }

    #[test]
    fn capturing_a_yard_retires_its_unplaced_structure_and_resets_its_choice() {
        use crate::world::construction::Product;

        let assets = test_fixtures::assets();
        let (mut world, yard, actor, origin) = opposing_facility(&assets, 8);
        let mut random = GameRandom::new([29, 73, 241]);
        let product = Product::Structure(BuildingKind::from_id(9).unwrap());
        assert_eq!(
            world.request_production(&assets, yard, product, &mut random),
            Ok(true)
        );
        let child = world.structure_child(yard).unwrap();
        assert!(world.allocated_building(child).is_some());
        assert!(world.building(child).is_none());
        world.buildings[yard.0].health = 1;

        let arrival = Position::center(origin);
        assert_eq!(
            world.enter_building_at(&assets, actor, yard, arrival, &mut random),
            Ok(arrival)
        );
        let captured = world.building(yard).unwrap();
        assert_eq!(captured.owner, House::Atreides);
        assert_eq!(captured.construction.choice, 1);
        assert!(captured.construction.production.is_none());
        assert!(world.allocated_building(child).is_none());
    }
}

#[cfg(test)]
mod transition_tests;
