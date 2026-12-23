//! Terrain and footprint checks for placing structures on the battlefield.

use super::super::{
    cells,
    live::LiveError,
    map::{packed_neighbor, TerrainCell},
    refinery::CargoStatus,
    scripts::ScriptState,
    Building, BuildingId, World,
};
use super::{BuildingState, Placement, PlacementContext, PlacementResult};
use crate::{
    assets::GameAssets,
    battlefield::BattlefieldAssets,
    catalog::TypeCatalog,
    emc::{Module, Vm},
    mission::{BuildingKind, Cell, House},
};

impl World {
    /// Source F0FC/F4BE result: 1 with foundation, negative missing
    /// count without it, zero for rejected placement. Foreign placement
    /// ignores adjacency and occupancy. A permitted foreign placement
    /// replaces the registered map footprint, not the old building record.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    ///
    /// Returns the placement.
    pub fn placement(
        &self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        origin: Cell,
    ) -> Placement {
        self.placement_with_context(assets, owner, kind, origin, PlacementContext::Gameplay)
    }

    /// Obtain the placement with context for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `context` The context used by this operation.
    ///
    /// Returns the placement with context.
    pub fn placement_with_context(
        &self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        origin: Cell,
        context: PlacementContext,
    ) -> Placement {
        self.placement_from_tables(
            (&assets.catalog, &assets.battlefield, &assets.world_rules),
            owner,
            kind,
            origin,
            match context {
                PlacementContext::Gameplay => Some(&assets.geometry.exit_offsets),
                PlacementContext::Scenario => None,
            },
            None,
        )
    }

    /// Obtain the placement from tables for the mission world.
    ///
    /// - `tables` The tables used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `gameplay_exit_offsets` The gameplay exit offsets, if supplied.
    /// - `origin_tile` An optional local terrain view for the footprint origin.
    ///
    /// Returns the placement from tables.
    pub(in crate::world) fn placement_from_tables(
        &self,
        tables: (
            &TypeCatalog,
            &BattlefieldAssets,
            &crate::world::rules::WorldRules,
        ),
        owner: House,
        kind: BuildingKind,
        origin: Cell,
        gameplay_exit_offsets: Option<&[[i16; 16]; 7]>,
        origin_tile: Option<&TerrainCell>,
    ) -> Placement {
        let (catalog, battlefield, rules) = tables;
        let loading = gameplay_exit_offsets.is_none();
        let k = kind.id();
        let def = &catalog.buildings[k];
        let shape = usize::from(def.footprint_id);
        let mut result = Placement {
            valid: false,
            missing_foundation: 0,
            score: if k == 1 { 0 } else { -1 },
        };
        let Ok(footprint) = cells(origin, &battlefield.animations.footprints[shape]) else {
            if matches!(k, 0 | 1) {
                result.score = 15;
            }
            return result;
        };
        let selected = self.issuer_house(owner);
        let owned = owner == selected || k == 14;
        let slab = def.stats.flags & 8 != 0;
        let mut eligible = [false; 4];
        let mut contact = false;
        for (i, &c) in footprint.iter().enumerate() {
            if !self.map.active(c) {
                if k == 0 || k == 1 {
                    result.score = 15
                }
                return result;
            }
            let t = origin_tile
                .filter(|_| c == origin)
                .unwrap_or_else(|| self.map.at(c));
            let class = battlefield.terrain_class(t.ground, t.overlay).unwrap_or(-1);
            if owned && k == 1 {
                let weight = i16::from(rules.placement_weights[i]);
                if t.has_registered_object() && class != 12 {
                    result.score += weight;
                } else if matches!(class, 4 | 5 | 13) {
                    eligible[i] = true;
                } else {
                    if matches!(class, 10..=12) && t.owner == Some(selected) {
                        contact = true;
                    }
                    result.missing_foundation += 1;
                    result.score += weight;
                }
            } else {
                let Some(rule) = usize::try_from(class)
                    .ok()
                    .and_then(|n| rules.terrain.get(n))
                else {
                    return result;
                };
                if !loading
                    && !(if slab {
                        rule.slab_allowed
                    } else {
                        rule.building_allowed
                    })
                {
                    return result;
                }
                if !slab {
                    if owned && matches!(class, 10..=12) {
                        if t.owner.unwrap_or(House::Harkonnen) != selected {
                            return result;
                        }
                    } else if class != 10 {
                        result.missing_foundation += 1;
                    }
                }
            }
            if owned && k != 1 && t.has_registered_object() {
                return result;
            }
        }
        if let Some(exit_offsets) = gameplay_exit_offsets.filter(|_| owned && k != 8) {
            let mut adjacent = false;
            for (n, &off) in exit_offsets[shape].iter().enumerate() {
                if off == 0 {
                    if footprint.iter().any(|&c| {
                        let t = self.map.at(c);
                        battlefield.terrain_class(t.ground, t.overlay) == Some(10)
                            && t.owner == Some(selected)
                    }) {
                        adjacent = true;
                    }
                    break;
                }
                let Some(c) = packed_neighbor(origin, off) else {
                    continue;
                };
                let t = self.map.at(c);
                // The map-only selector reads the retained BUILD owner
                // even without a placed building. A foreign BUILD record
                // also prevents falling through to the material owner.
                let related = match self.building_marker_owner(c) {
                    Some(owner) => owner == selected,
                    None => {
                        matches!(
                            battlefield.terrain_class(t.ground, t.overlay),
                            Some(10 | 11)
                        ) && t.owner == Some(selected)
                    }
                };
                if related
                    && (k != 1
                        || eligible.iter().enumerate().any(|(i, &v)| {
                            v && rules
                                .placement_neighbors
                                .get(i * 12 + n)
                                .is_some_and(|&x| x != 0)
                        }))
                {
                    adjacent = true;
                    if k != 1 {
                        break;
                    }
                }
            }
            if k == 1 && contact && result.score < 15 {
                adjacent = true
            }
            if !adjacent {
                if k == 1 {
                    result.score = 15
                }
                return result;
            }
        }
        result.valid = result.score < 15;
        if !result.valid && k == 1 {
            result.score = 15;
        }
        result
    }
    /// Check the building capacity condition for the mission world.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the building capacity test or action succeeded.
    pub(super) fn building_capacity(&self, kind: BuildingKind) -> bool {
        // A terrain constructor uses its dedicated admission even if a
        // previous terrain order still refers to it.
        kind.is_terrain() || self.map_allocation_budget() > 0
    }
    /// Obtain the construct for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    ///
    /// Returns the resulting `PlacementResult`, or a live-world error if the action cannot be resolved.
    pub fn construct(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        origin: Cell,
    ) -> Result<PlacementResult, LiveError> {
        let mut trial = self.clone();
        let result = trial.construct_inner(assets, owner, kind, origin)?;
        *self = trial;
        Ok(result)
    }
    /// Obtain the construct inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    ///
    /// Returns the resulting `PlacementResult`, or a live-world error if the action cannot be resolved.
    pub(super) fn construct_inner(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        origin: Cell,
    ) -> Result<PlacementResult, LiveError> {
        // E580 admits a direct constructor before attempting placement.
        // A failed placement frees the admission but retains its owner/type,
        // which remains observable in a later hostile-contact stagger.
        if kind.is_terrain() {
            let health = assets.catalog.buildings[kind.id()].stats.max_health;
            let rank = self.begin_terrain_placement(owner, kind, health);
            let result = self.construct_with_defaults(assets, owner, kind, origin, None, None)?;
            self.release_terrain_admission(rank);
            return Ok(result);
        }
        if let Some(rank) = self.first_free_admission() {
            self.initialize_unplaced_admission(
                rank,
                owner,
                kind,
                assets.catalog.buildings[kind.id()].stats.max_health,
            );
        }
        self.construct_with_defaults(assets, owner, kind, origin, None, None)
    }

    /// Obtain the construct with defaults for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `defaults` The defaults, if supplied.
    /// - `reserved` The reserved, if supplied.
    ///
    /// Returns the resulting `PlacementResult`, or a live-world error if the action cannot be resolved.
    pub(super) fn construct_with_defaults(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        origin: Cell,
        defaults: Option<super::PlacedDefaults>,
        reserved: Option<super::DeferredStructure>,
    ) -> Result<PlacementResult, LiveError> {
        // The original validates the requested product before converting
        // it, then places using the actual converted metadata.
        if defaults.is_some() && !self.placement(assets, owner, kind, origin).valid {
            return Ok(PlacementResult::Rejected);
        }
        let kind = defaults.map_or(kind, |d| d.kind);
        let placement = self.placement(assets, owner, kind, origin);
        // A prepared product already owns its admission, including the
        // last free slot. Do not demand an additional admission to place it.
        let owns_admission = reserved
            .and_then(|s| s.identity)
            .and_then(|id| self.allocated_building(id))
            .is_some_and(|b| {
                b.construction.deferred
                    && !b.destroying
                    && b.owner == owner
                    && b.kind.is_terrain() == kind.is_terrain()
            });
        if !placement.valid || (!owns_admission && !self.building_capacity(kind)) {
            return Ok(PlacementResult::Rejected);
        }
        let def = &assets.catalog.buildings[kind.id()];
        let shape = &assets.battlefield.animations.footprints[usize::from(def.footprint_id)];
        let footprint = cells(origin, shape).map_err(|_| LiveError::InvalidPosition)?;
        if kind.is_terrain() {
            let selected = self.issuer_house(owner);
            let wall = kind.id() == 14;
            let slab = BuildingKind::from_id(0).unwrap();
            let rules = &assets.world_rules;
            let battlefield = &assets.battlefield;
            let mut did = false;
            for pass in 0..if kind.id() == 1 { 2 } else { 1 } {
                for &c in &footprint {
                    if !wall && !self.placement(assets, selected, slab, c).valid {
                        continue;
                    }
                    if !self
                        .map
                        .paint_terrain_product(c, owner, selected, wall, battlefield, rules)
                    {
                        continue;
                    }
                    self.reveal_construction(assets, owner, c, 1)?;
                    let clear_overlay = (pass == 1 && owner == selected)
                        || (pass == 0 && self.map.at(c).is_exposed(rules));
                    self.map
                        .finish_terrain_product(c, wall, clear_overlay, battlefield, rules);
                    did = true;
                }
            }
            return Ok(if did {
                PlacementResult::Terrain
            } else {
                PlacementResult::Rejected
            });
        }
        let hp = def.stats.max_health;
        let mut state = BuildingState::new(owner, hp);
        state.foundation_damage = placement.missing_foundation != 0;
        let snapshot = reserved.unwrap_or_else(|| self.deferred_structure(assets, owner, kind));
        let admission = snapshot
            .admission
            .or_else(|| self.first_free_admission())
            .ok_or(LiveError::InvalidPosition)?;
        let selected = self.manual_owner(owner);
        state.upgrade_level = defaults.map_or(snapshot.upgrade_level, |d| d.upgrade);
        state.upgrade_available = snapshot.upgrade_available;
        let requested_choice = if defaults.is_some_and(|d| d.choose_factory_default) {
            super::factory_default(
                kind.id(),
                owner,
                owner,
                state.upgrade_level,
                self.houses[owner.id()].technology,
            )
        } else {
            snapshot.choice
        };
        state.choice = super::catalog::placed_constructor_choice(
            &assets.world_rules,
            kind,
            owner,
            requested_choice,
        );
        let health = placement.foundation_health(hp, footprint.len());
        let id = snapshot
            .identity
            .unwrap_or(BuildingId(self.buildings.len()));
        if snapshot.identity.is_some()
            && !self
                .allocated_building(id)
                .is_some_and(|b| b.construction.deferred && b.owner == owner)
        {
            return Err(LiveError::InvalidPosition);
        }
        // Positioning clears the reservation link, but does not rewrite
        // the cargo head, status or remaining repair on the same record.
        let mut access = super::super::traversal::BuildingAccess::default();
        let mut cargo_status = CargoStatus::Unavailable;
        if let Some(previous) = self.allocated_building(id) {
            access.occupant = previous.access.occupant;
            cargo_status = previous.cargo_status;
            state.cargo_tail = previous.construction.cargo_tail.clone();
            state.repair_remaining = previous.construction.repair_remaining;
            state.repair_total = previous.construction.repair_total;
        }
        let b = Building {
            id,
            admission: Some(admission),
            owner,
            kind,
            origin,
            footprint,
            health,
            access,
            cargo_status,
            destroying: false,
            construction: state,
        };
        let program = assets
            .programs
            .get(&Module::Build)
            .ok_or(LiveError::InvalidPosition)?;
        let vm = Vm::new(program, kind.id()).map_err(|_| LiveError::InvalidPosition)?;
        // E6CC initializes the BUILD context before removing displaced
        // units and revealing cells. A nested first contact must see the
        // placed admission even though its footprint is painted later.
        if snapshot.identity.is_some() {
            // E6CC changes the existing constructor record in place.
            // Its relation node stays where E580 inserted it.
            self.buildings[id.0] = b.clone();
        } else {
            self.buildings.push(b.clone());
            self.building_relation_order.push(id);
        }
        self.record_placed_admission(admission, id);
        self.scripts
            .buildings
            .insert(id, ScriptState { vm, delay: 0 });
        for &c in &b.footprint {
            // Seat shroud edges use the four neighbors, even for a corner of a large footprint.
            if self.skirmish.is_some() {
                self.reveal_construction(assets, owner, c, 1)?;
            }
            self.release_registered_field(assets, c)?;
            // E6CC removes each cell's effects immediately after its field
            // actor. Nested release/link callbacks can observe earlier cells.
            self.map.remove_animations_at(c);
        }
        self.recompute_owner_capacity(assets, owner);
        // The second pass inside start_building_animation also removes effects
        // introduced by nested callbacks before installing the initial clip.
        self.map
            .start_building_animation(&b, shape, &assets.battlefield, &assets.world_rules)
            .map_err(|_| LiveError::InvalidPosition)?;
        self.reveal_building_sight(assets, owner, kind, origin, None)?;
        self.map
            .paint_building_footprint(&b, &self.field_allocations);
        self.register_building_visibility(id);
        self.houses[owner.id()].technology |= 1 << kind.id();
        if kind.id() == 2 {
            self.palace.launch_origin[owner.id()] = super::super::geometry::Position {
                x: i32::from(origin.x) * 256,
                y: i32::from(origin.y) * 256,
            };
        }
        // Only the selected-yard confirmation reconciles the retained
        // product against the post-placement catalog. E580/E6CC direct
        // constructors and autonomous placement retain their earlier choice.
        if selected && defaults.is_some() {
            let mask = self.production_mask(assets, id).unwrap_or(0);
            let choice = self.buildings[id.0].construction.choice;
            if choice >= 32 || mask & (1u32 << choice) == 0 {
                self.buildings[id.0].construction.choice =
                    super::catalog::first_catalog_choice(&assets.catalog, kind, mask, choice);
            }
        }
        Ok(PlacementResult::Building(id))
    }
    /// The player effect setup checks the same cell with its own marker
    /// temporarily absent. It does not allocate a building until expiry.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns true when the mission world can deploy MCV.
    pub(crate) fn can_deploy_mcv(&self, assets: &GameAssets, id: super::super::UnitId) -> bool {
        let Some(u) = self.unit(id) else {
            return false;
        };
        let Some(c) = u.cell() else {
            return false;
        };
        if u.kind.id() != 17 || !u.alive() {
            return false;
        }
        let mut origin_tile = *self.map.at(c);
        origin_tile.clear_shared_target();
        self.placement_from_tables(
            (&assets.catalog, &assets.battlefield, &assets.world_rules),
            u.owner,
            BuildingKind::from_id(8).unwrap(),
            c,
            Some(&assets.geometry.exit_offsets),
            Some(&origin_tile),
        )
        .valid
    }

    /// `UNIT[9]` uses a different source contract from player deployment:
    /// unregister the actor and try the four ordered candidate origins.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(crate) fn deploy_yard_callback(
        &mut self,
        assets: &GameAssets,
        id: super::super::UnitId,
    ) -> Result<bool, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let position = u.position().ok_or(LiveError::InvalidPosition)?;
        let c = position.cell().ok_or(LiveError::InvalidPosition)?;
        let mut trial = self.clone();
        trial.refresh_field_visibility(assets, id)?;
        trial.map.unregister_live(&u, assets);
        for offset in assets.geometry.yard_callback_offsets {
            let Some(at) = packed_neighbor(c, offset) else {
                continue;
            };
            if let PlacementResult::Building(_) =
                trial.construct_inner(assets, u.owner, BuildingKind::from_id(8).unwrap(), at)?
            {
                trial.release_unit(assets, id)?;
                *self = trial;
                return Ok(true);
            }
        }
        // Mode one re-registers the actor, including visibility and the
        // empty-cell gate. Failed admissions keep their constructor history.
        trial.register_field_at(assets, id, position)?;
        *self = trial;
        Ok(false)
    }

    /// MCV clears its own footprint reservation for the yard validator.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the MCV if available, or an error if the operation fails.
    pub fn deploy_mcv(
        &mut self,
        assets: &GameAssets,
        id: super::super::UnitId,
    ) -> Result<Option<BuildingId>, LiveError> {
        let site = self
            .unit(id)
            .ok_or(LiveError::MissingUnit)?
            .cell()
            .ok_or(LiveError::InvalidPosition)?;
        self.deploy_mcv_at(assets, id, site)
    }

    /// FIELD expiry uses the MCV record from the current visit, even
    /// after entering a facility or being released by a bloom.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns the MCV at if available, or an error if the operation fails.
    pub(in crate::world) fn deploy_mcv_at(
        &mut self,
        assets: &GameAssets,
        id: super::super::UnitId,
        c: Cell,
    ) -> Result<Option<BuildingId>, LiveError> {
        let u = self.issued_unit(id).ok_or(LiveError::MissingUnit)?;
        if u.kind.id() != 17 {
            return Err(LiveError::InvalidPosition);
        }
        let mut w = self.clone();
        w.map.clear_registration_target(c);
        let kind = BuildingKind::from_id(8).unwrap();
        let result = if w.placement(assets, w.issuer_house(u.owner), kind, c).valid {
            w.construct_inner(assets, u.owner, kind, c)?
        } else {
            PlacementResult::Rejected
        };
        if let PlacementResult::Building(b) = result {
            w.buildings[b.0].health = assets.catalog.buildings[8].stats.max_health;
            w.buildings[b.0].cargo_status = CargoStatus::Empty;
            w.buildings[b.0].construction.foundation_damage = false;
            if w.skirmish.is_none() && w.mission.stage >= 7 {
                w.buildings[b.0].construction.upgrade_level = 1;
            }
            w.map.finish_mcv_registration(c);
            if u.allocated() {
                w.release_unit(assets, id)?;
            } else {
                // Conversion repeats the type-tally debit on the retained
                // record. Its allocation, UNIT and quota were already freed.
                w.adjust_field_type_tally(u.owner, u.kind, -1);
            }
            w.owner_effect(u.owner, 20);
            *self = w;
            Ok(Some(b))
        } else {
            w.restore_field_registration(id, c)?;
            w.owner_effect(u.owner, 47);
            *self = w;
            Ok(None)
        }
    }

    /// Restore the shared registration target after temporary placement
    /// validation. Keep the original FIELD/BUILD registration classes;
    /// a BUILD-only marker may therefore name a vacant BUILD admission.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn restore_field_registration(
        &mut self,
        id: super::super::UnitId,
        cell: Cell,
    ) -> Result<(), LiveError> {
        if cell.x >= 64 || cell.y >= 64 {
            return Err(LiveError::InvalidPosition);
        }
        let rank = self
            .field_allocations
            .issued_global_rank(id)
            .filter(|&rank| self.field_allocations.retained_field_at_index(rank) == Some(id))
            .ok_or(LiveError::MissingUnit)?;
        let building = self.structure_at_admission(rank);
        self.map
            .restore_registration_target(cell, rank, id, building);
        Ok(())
    }
}
#[cfg(test)]
mod tests;
