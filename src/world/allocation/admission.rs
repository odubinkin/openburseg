//! Admission and retention of structure identities in the world rosters.

use super::*;

impl World {
    /// A retained source operand identifies the admission that issued it.
    /// It can read the previous record while vacant and a new one on
    /// reuse; ordinary actor handles never gain either behavior.
    ///
    /// - `issued` The issued used by this operation.
    ///
    /// Returns the field operand record if it is available.
    pub(in crate::world) fn field_operand_record(&self, issued: UnitId) -> Option<&Unit> {
        self.issued_unit(self.field_allocations.retained_field_for_issued(issued)?)
    }

    /// Obtain the building operand rank for the mission world.
    ///
    /// - `issued` The issued used by this operation.
    ///
    /// Returns the building operand rank if it is available.
    pub(in crate::world) fn building_operand_rank(&self, issued: BuildingId) -> Option<usize> {
        issued
            .dormant_admission_rank()
            .or_else(|| self.buildings.get(issued.0)?.admission)
    }

    /// Obtain the building operand at rank for the mission world.
    ///
    /// - `rank` The rank used by this operation.
    ///
    /// Returns the building operand at rank if it is available.
    pub(in crate::world) fn building_operand_at_rank(&self, rank: usize) -> Option<BuildingId> {
        let admission = *self.map_admissions.get(rank)?;
        Some(
            admission
                .and_then(MapAdmission::retained_identity)
                .unwrap_or_else(|| BuildingId::dormant_admission(rank)),
        )
    }

    /// Obtain the building operand record for the mission world.
    ///
    /// - `issued` The issued used by this operation.
    ///
    /// Returns the building operand record if it is available.
    pub(in crate::world) fn building_operand_record(
        &self,
        issued: BuildingId,
    ) -> Option<&Building> {
        let rank = self.building_operand_rank(issued)?;
        let record = self
            .map_admissions
            .get(rank)?
            .as_ref()?
            .retained_identity()?;
        self.buildings.get(record.0)
    }

    /// Obtain the building operand geometry for the mission world.
    ///
    /// - `issued` The issued used by this operation.
    ///
    /// Returns the building operand geometry if it is available.
    pub(in crate::world) fn building_operand_geometry(
        &self,
        issued: BuildingId,
    ) -> Option<(BuildingKind, crate::mission::Cell)> {
        if let Some(record) = self.building_operand_record(issued) {
            return Some((record.kind, record.origin));
        }
        let (_, kind) = self.structure_admission_metadata(self.building_operand_rank(issued)?)?;
        // Rejected and never-issued records still have constructor
        // metadata, but never acquired a positioned origin.
        Some((kind, crate::mission::Cell { x: 0, y: 0 }))
    }

    /// Read the rival house recorded in the mission world.
    ///
    /// Returns the rival house.
    pub fn rival_house(&self) -> House {
        self.rival_house
    }

    /// Set the result rival.
    ///
    /// - `house` The house selected for this operation.
    pub(crate) fn set_result_rival(&mut self, house: House) {
        self.rival_house = house;
    }

    /// The late-defeat check observes retained building admission metadata,
    /// not the current FIELD roster or only occupied construction sites.
    ///
    /// - `house` The house selected for this operation.
    ///
    /// Returns true when the mission world has rival structure record.
    pub fn has_rival_structure_record(&self, house: House) -> bool {
        self.map_admissions.iter().flatten().any(|entry| {
            let (owner, kind) = match *entry {
                MapAdmission::Placed(id) => {
                    let b = &self.buildings[id.0];
                    (b.owner, b.kind)
                }
                MapAdmission::Reserved { owner, kind, .. }
                | MapAdmission::Retired { owner, kind, .. } => (owner, kind),
                MapAdmission::HitBeforeIssue { .. } => return false,
            };
            owner == house && !matches!(kind.id(), 0 | 1 | 14 | 15 | 16)
        })
    }

    /// A registration follows the reused pool admission; actor handles held
    /// by scripts and cargo continue to identify the original logical unit.
    ///
    /// - `kind` The entity, resource, or operation type.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns whether the field test or action succeeded.
    pub(in crate::world) fn reserve_field(&mut self, kind: FieldKind, id: UnitId) -> bool {
        let Ok(previous) = self.field_allocations.reserve(kind, id) else {
            return false;
        };
        let rank = self
            .field_allocations
            .global_rank(id)
            .expect("reserved field admission");
        self.map.rebind_field_markers(previous, rank, id);
        self.clear_reused_field_visibility(rank, previous);
        true
    }

    /// Check the admission occupied condition for the mission world.
    ///
    /// - `rank` The rank used by this operation.
    ///
    /// Returns whether the admission occupied test or action succeeded.
    pub(super) fn admission_occupied(&self, rank: usize) -> bool {
        match self.map_admissions[rank] {
            Some(MapAdmission::Placed(id)) => self.building(id).is_some(),
            Some(MapAdmission::Reserved { id, .. }) => self.allocated_building(id).is_some(),
            Some(MapAdmission::Retired { .. } | MapAdmission::HitBeforeIssue { .. }) | None => {
                false
            }
        }
    }

    /// Obtain the first free admission for the mission world.
    ///
    /// Returns the first free admission if it is available.
    pub(in crate::world) fn first_free_admission(&self) -> Option<usize> {
        (0..GENERAL_BUILD_ADMISSIONS).find(|&rank| !self.admission_occupied(rank))
    }

    /// Reserve the structure admission.
    ///
    /// - `id` The identity of the structure involved in the operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the structure admission if it is available.
    pub(in crate::world) fn reserve_structure_admission(
        &mut self,
        id: BuildingId,
        owner: House,
        kind: BuildingKind,
    ) -> Option<usize> {
        let rank = terrain_admission(kind).or_else(|| self.first_free_admission())?;
        if kind.is_terrain() {
            self.begin_terrain_constructor(rank, owner, self.buildings[id.0].health);
        } else {
            self.build_roster.push(rank);
        }
        self.reset_building_admission_visibility(rank, self.structure_at_admission(rank));
        self.map_admissions[rank] = Some(MapAdmission::Reserved { id, owner, kind });
        self.buildings[id.0].admission = Some(rank);
        self.map.rebind_structure_markers(rank, Some(id));
        self.rebind_building_operands(rank, id);
        Some(rank)
    }

    /// Terrain constructors share one admission of each kind. Orders keep
    /// their own payment state even when a later constructor replaces its
    /// resident. The replaced identity remains retired.
    ///
    /// - `rank` The rank used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `health` The health value to set or compare.
    pub(super) fn begin_terrain_constructor(&mut self, rank: usize, owner: House, health: u16) {
        if let Some(previous) = self.structure_at_admission(rank) {
            self.buildings[previous.0].construction.released = true;
            self.scripts.buildings.remove(&previous);
        }
        let slot = rank - GENERAL_BUILD_ADMISSIONS;
        self.terrain_admissions[slot] = TerrainAdmission {
            health,
            health_limit: health,
            cargo_status: super::super::refinery::CargoStatus::Unavailable,
            script: None,
        };
        self.build_roster.push(rank);
        let count = &mut self.terrain_type_counts[owner.id()][slot];
        *count = count.wrapping_add(1);
    }

    /// Begin the terrain placement.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `health` The health value to set or compare.
    ///
    /// Returns the terrain placement.
    pub(in crate::world) fn begin_terrain_placement(
        &mut self,
        owner: House,
        kind: BuildingKind,
        health: u16,
    ) -> usize {
        let rank = terrain_admission(kind).expect("terrain admission");
        self.begin_terrain_constructor(rank, owner, health);
        self.initialize_unplaced_admission(rank, owner, kind, health);
        rank
    }

    /// An order releases the shared record, including after another yard
    /// has already placed or cancelled it. The retained owner is debited
    /// on each release, independently of the allocation flag.
    ///
    /// - `rank` The rank used by this operation.
    pub(in crate::world) fn release_terrain_admission(&mut self, rank: usize) {
        let (owner, kind) = self
            .structure_admission_metadata(rank)
            .expect("terrain admission");
        let slot = rank - GENERAL_BUILD_ADMISSIONS;
        let count = &mut self.terrain_type_counts[owner.id()][slot];
        *count = count.wrapping_sub(1);
        if let Some(id) = self.structure_at_admission(rank) {
            self.buildings[id.0].construction.released = true;
            self.terrain_admissions[slot].health = self.buildings[id.0].health;
            self.terrain_admissions[slot].health_limit =
                self.buildings[id.0].construction.health_limit;
            self.terrain_admissions[slot].cargo_status = self.buildings[id.0].cargo_status;
            self.terrain_admissions[slot].script = self.scripts.buildings.remove(&id);
            self.retire_structure_admission(rank, id, owner, kind);
        } else {
            self.remove_build_roster_admission(rank);
        }
        if let Some(state) = &mut self.terrain_admissions[slot].script {
            state.vm.deactivate();
        }
    }

    /// Obtain the terrain admission mut for the mission world.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the terrain admission mut.
    pub(in crate::world) fn terrain_admission_mut(
        &mut self,
        kind: BuildingKind,
    ) -> &mut TerrainAdmission {
        let rank = terrain_admission(kind).expect("terrain kind");
        &mut self.terrain_admissions[rank - GENERAL_BUILD_ADMISSIONS]
    }

    /// Obtain the retained terrain health for the mission world.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the retained terrain health if it is available.
    pub fn retained_terrain_health(&self, kind: BuildingKind) -> Option<(u16, u16)> {
        let rank = terrain_admission(kind)?;
        let state = &self.terrain_admissions[rank - GENERAL_BUILD_ADMISSIONS];
        matches!(
            self.map_admissions[rank],
            Some(MapAdmission::Retired { .. })
        )
        .then_some((state.health, state.health_limit))
    }

    /// Obtain the terrain type count for the mission world.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the terrain type count if it is available.
    pub(in crate::world) fn terrain_type_count(
        &self,
        owner: House,
        kind: BuildingKind,
    ) -> Option<u8> {
        let rank = terrain_admission(kind)?;
        Some(self.terrain_type_counts[owner.id()][rank - GENERAL_BUILD_ADMISSIONS])
    }

    /// The constructor's owner/type are visible to a retained map marker
    /// before placement. Rejection leaves this record without an identity.
    ///
    /// - `rank` The rank used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `health` The health value to set or compare.
    pub(in crate::world) fn initialize_unplaced_admission(
        &mut self,
        rank: usize,
        owner: House,
        kind: BuildingKind,
        health: u16,
    ) {
        self.reset_building_admission_visibility(rank, self.structure_at_admission(rank));
        self.map_admissions[rank] = Some(MapAdmission::Retired {
            owner,
            kind,
            previous: None,
            health,
            destroying: false,
        });
        self.map.rebind_structure_markers(rank, None);
    }

    /// Unlike a new failed constructor, release does not reset the last
    /// observation mask. The registration is no longer a live target.
    ///
    /// - `rank` The rank used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    pub(in crate::world) fn retire_structure_admission(
        &mut self,
        rank: usize,
        id: BuildingId,
        owner: House,
        kind: BuildingKind,
    ) {
        self.remove_build_roster_admission(rank);
        self.retire_building_marker_visibility(rank, id);
        let building = &self.buildings[id.0];
        self.map_admissions[rank] = Some(MapAdmission::Retired {
            owner,
            kind,
            previous: Some(id),
            health: building.health,
            destroying: building.destroying,
        });
        self.map.rebind_structure_markers(rank, None);
    }

    /// Record the placed admission.
    ///
    /// - `rank` The rank used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    pub(in crate::world) fn record_placed_admission(&mut self, rank: usize, id: BuildingId) {
        if self.structure_at_admission(rank) != Some(id) {
            self.build_roster.push(rank);
        }
        self.reset_building_admission_visibility(
            rank,
            self.structure_at_admission(rank).filter(|&old| old != id),
        );
        self.map_admissions[rank] = Some(MapAdmission::Placed(id));
        self.map.rebind_structure_markers(rank, Some(id));
        self.rebind_building_operands(rank, id);
    }

    /// Remove the build roster admission.
    ///
    /// - `rank` The rank used by this operation.
    pub(in crate::world) fn remove_build_roster_admission(&mut self, rank: usize) {
        let mut index = 0;
        while index < self.build_roster.len() {
            if self.build_roster[index] == rank {
                self.build_roster.remove(index);
            }
            // Release advances past a successor shifted into the removed
            // position. Consecutive aliases may therefore remain.
            index += 1;
        }
    }

    /// Previously stored BUILD words keep their admission through vacancy.
    /// Once it is issued again, consumers address the new record while
    /// stable handles to the previous structure remain retired.
    ///
    /// - `rank` The rank used by this operation.
    /// - `current` The current used by this operation.
    pub(super) fn rebind_building_operands(&mut self, rank: usize, current: BuildingId) {
        let buildings = &self.buildings;
        let should_rebind = |target: Option<Target>| {
            let Some(Target::Building(previous)) = target else {
                return false;
            };
            previous != current
                && previous
                    .dormant_admission_rank()
                    .or_else(|| buildings.get(previous.0)?.admission)
                    == Some(rank)
        };
        let rebind = |target: &mut Option<Target>| {
            if should_rebind(*target) {
                *target = Some(Target::Building(current));
            }
        };
        for unit in self.units.matching_mut(|unit| {
            unit.allocated()
                && [
                    unit.movement_target,
                    unit.attack_target,
                    unit.transport.link,
                ]
                .into_iter()
                .any(should_rebind)
        }) {
            rebind(&mut unit.movement_target);
            rebind(&mut unit.attack_target);
            rebind(&mut unit.transport.link);
        }
        for team in &mut self.team_states {
            rebind(&mut team.target);
        }
    }

    /// Obtain the structure at admission for the mission world.
    ///
    /// - `rank` The rank used by this operation.
    ///
    /// Returns the structure at admission if it is available.
    pub(in crate::world) fn structure_at_admission(&self, rank: usize) -> Option<BuildingId> {
        match self.map_admissions.get(rank).copied().flatten()? {
            MapAdmission::Placed(id) | MapAdmission::Reserved { id, .. } => Some(id),
            MapAdmission::Retired { .. } | MapAdmission::HitBeforeIssue { .. } => None,
        }
    }

    /// A constructor-issued target can still be compared against a retired
    /// registration without making that target live. Before first use the
    /// default ordinal is the first BUILD admission.
    ///
    /// - `rank` The rank used by this operation.
    ///
    /// Returns the retained structure target if it is available.
    pub(in crate::world) fn retained_structure_target(&self, rank: usize) -> Option<BuildingId> {
        match self.map_admissions.get(rank).copied()? {
            Some(MapAdmission::Placed(id) | MapAdmission::Reserved { id, .. }) => Some(id),
            Some(MapAdmission::Retired { previous, .. }) => {
                Some(previous.unwrap_or_else(|| BuildingId::dormant_admission(rank)))
            }
            Some(MapAdmission::HitBeforeIssue { .. }) | None if rank != 0 => {
                self.retained_structure_target(0)
            }
            Some(MapAdmission::HitBeforeIssue { .. }) | None => {
                Some(BuildingId::dormant_admission(0))
            }
        }
    }

    /// Retained type and owner of a logical BUILD admission, including
    /// the default metadata before its first use. No placed entity is implied.
    ///
    /// - `rank` The rank used by this operation.
    ///
    /// Returns the structure admission metadata if it is available.
    pub fn structure_admission_metadata(&self, rank: usize) -> Option<(House, BuildingKind)> {
        match self.map_admissions.get(rank).copied()? {
            Some(MapAdmission::Placed(id) | MapAdmission::Reserved { id, .. }) => {
                self.buildings.get(id.0).map(|b| (b.owner, b.kind))
            }
            Some(MapAdmission::Retired { owner, kind, .. }) => Some((owner, kind)),
            Some(MapAdmission::HitBeforeIssue { .. }) | None => Some((
                House::Harkonnen,
                BuildingKind::from_id(0).expect("default BUILD kind"),
            )),
        }
    }

    /// Obtain the structure admission access for the mission world.
    ///
    /// - `rank` The rank used by this operation.
    ///
    /// Returns the structure admission access if it is available.
    pub(in crate::world) fn structure_admission_access(
        &self,
        rank: usize,
    ) -> Option<BuildingAccess> {
        let record = *self.map_admissions.get(rank)?.as_ref()?;
        match record {
            MapAdmission::HitBeforeIssue { health } if health != 0 => None,
            _ => Some(
                record
                    .retained_identity()
                    .map_or_else(BuildingAccess::default, |id| self.buildings[id.0].access),
            ),
        }
    }

    /// The BUILD selector encodes a constructor ordinal even when the
    /// registration is vacant. This does not imply a live facility.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the building marker target if it is available.
    pub fn building_marker_target(&self, cell: crate::mission::Cell) -> Option<BuildingId> {
        if cell.x >= 64 || cell.y >= 64 {
            return None;
        }
        let tile = self.map.at(cell);
        if let Some(id) = tile.building {
            return Some(id);
        }
        if !tile.has_building_object() {
            return None;
        }
        self.retained_structure_target(tile.shared_admission()?)
    }

    /// The BUILD tile selector can snap to a retained record even when it
    /// has no live facility. A never-used admission has the reset position.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the building marker origin if it is available.
    pub(in crate::world) fn building_marker_origin(
        &self,
        cell: crate::mission::Cell,
    ) -> Option<crate::mission::Cell> {
        let tile = self.map.at(cell);
        if let Some(id) = tile.building {
            return self.buildings.get(id.0).map(|b| b.origin);
        }
        if !tile.has_building_object() {
            return None;
        }
        let rank = tile.shared_admission()?;
        let id = match self.map_admissions.get(rank)? {
            Some(MapAdmission::Placed(id) | MapAdmission::Reserved { id, .. }) => Some(*id),
            Some(MapAdmission::Retired { previous, .. }) => *previous,
            Some(MapAdmission::HitBeforeIssue { .. }) | None => None,
        };
        Some(id.map_or(crate::mission::Cell { x: 0, y: 0 }, |id| {
            self.buildings[id.0].origin
        }))
    }

    /// Obtain the building marker owner for the mission world.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the building marker owner if it is available.
    pub fn building_marker_owner(&self, cell: crate::mission::Cell) -> Option<House> {
        let tile = self.map.at(cell);
        if let Some(id) = tile.building {
            return self.buildings.get(id.0).map(|b| b.owner);
        }
        if !tile.has_building_object() {
            return None;
        }
        self.structure_admission_metadata(tile.shared_admission()?)
            .map(|(owner, _)| owner)
    }

    /// Health readback through the map-only selector, including a retained
    /// admission whose last building identity is no longer live.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the building marker health if it is available.
    pub fn building_marker_health(&self, cell: crate::mission::Cell) -> Option<u16> {
        if cell.x >= 64 || cell.y >= 64 {
            return None;
        }
        let tile = self.map.at(cell);
        if let Some(id) = tile.building {
            return self.buildings.get(id.0).map(|b| b.health);
        }
        let rank = tile.shared_admission()?;
        match *self.map_admissions.get(rank)? {
            Some(MapAdmission::Retired { kind, health, .. }) => Some(
                self.retained_terrain_health(kind)
                    .map_or(health, |(hp, _)| hp),
            ),
            Some(MapAdmission::HitBeforeIssue { health }) => Some(health),
            None => Some(0),
            _ => None,
        }
    }

    /// Resolve a remembered construction admission independently of whether its
    /// current occupant is still an actionable object. HOUSE tests the retained
    /// owner/type first, then the destination setter tests object validity.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the remembered structure record if it is available.
    pub(in crate::world) fn remembered_structure_record(
        &self,
        id: BuildingId,
    ) -> Option<(House, BuildingKind, Option<BuildingId>)> {
        let rank = self.buildings.get(id.0)?.admission?;
        match self.map_admissions[rank]? {
            MapAdmission::Placed(id) | MapAdmission::Reserved { id, .. } => {
                let b = self.buildings.get(id.0)?;
                Some((b.owner, b.kind, b.allocated().then_some(id)))
            }
            MapAdmission::Retired { owner, kind, .. } => Some((owner, kind, None)),
            MapAdmission::HitBeforeIssue { .. } => None,
        }
    }

    /// Cargo delivery reads the admission remembered by its payload. An empty
    /// retired record can still be selected; re-admission replaces its contents.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the remembered facility if it is available.
    pub(in crate::world) fn remembered_facility(&self, id: BuildingId) -> Option<&Building> {
        let b = self.buildings.get(id.0)?;
        if b.allocated() {
            return Some(b);
        }
        match self.map_admissions[b.admission?] {
            Some(MapAdmission::Placed(id) | MapAdmission::Reserved { id, .. }) => {
                self.buildings.get(id.0)
            }
            _ => None,
        }
    }

    /// Initial hostile contact spreads this owner's BUILD work across
    /// successive script passes. Refinery work must continue uninterrupted.
    /// Retired and deferred admissions have no live script, but their
    /// historical owner/type still influence later buildings' delays.
    /// Never-used general admissions have the initial Harkonnen/terrain
    /// classification; dedicated terrain admissions follow all of them
    /// and cannot change the delay of a persistent structure.
    ///
    /// - `owner` The house that owns or controls the entity.
    pub(in crate::world) fn stagger_build_scripts(&mut self, owner: House) {
        let mut delay = 16;
        for admission in self
            .map_admissions
            .iter()
            .take(GENERAL_BUILD_ADMISSIONS)
            .copied()
        {
            let (last_owner, refinery, live) = match admission {
                Some(MapAdmission::Placed(id)) => {
                    let b = &self.buildings[id.0];
                    (b.owner, b.kind.id() == 12, b.placed().then_some(id))
                }
                Some(MapAdmission::Reserved { owner, kind, .. })
                | Some(MapAdmission::Retired { owner, kind, .. }) => (owner, kind.id() == 12, None),
                Some(MapAdmission::HitBeforeIssue { .. }) | None => (House::Harkonnen, false, None),
            };
            if last_owner == owner && !refinery {
                if let Some(state) = live.and_then(|id| self.scripts.buildings.get_mut(&id)) {
                    state.delay = delay;
                }
                delay += 16;
            }
        }
    }
}
