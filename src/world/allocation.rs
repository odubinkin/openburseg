//! Gameplay allocation quotas, independent of stable entity identities.
//! Category-local seats retain first-free ordering because the original
//! aircraft/ground availability signals observe the LAST attempted seat,
//! not just the number of live actors. No ROM addresses or memory layout.
mod admission;

use std::{
    collections::BTreeMap,
    ops::{Index, IndexMut},
};

use super::{
    traversal::{BuildingAccess, Target},
    ActorRecords, Building, BuildingId, Category, Unit, UnitId, World,
};
use crate::{
    assets::GameAssets,
    catalog::FIELD_COUNT,
    mission::{BuildingKind, FieldKind, House},
};

/// Ordinary FIELD traversal visits deployed actors. Scenario rebuild and
/// certain availability checks can also inspect allocated detached actors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldPresence {
    /// The deployed alternative for field presence.
    Deployed,
    /// The allocated alternative for field presence.
    Allocated,
}

impl FieldPresence {
    /// Check the matches condition for the field presence.
    ///
    /// - `unit` The field unit to inspect or update.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the matches test or action succeeded.
    fn matches(self, unit: &Unit, owner: Option<House>, kind: Option<FieldKind>) -> bool {
        (self == Self::Allocated || unit.position().is_some())
            && owner.is_none_or(|house| unit.owner == house)
            && kind.is_none_or(|field_kind| unit.kind == field_kind)
    }
}

/// Detached construction products are allocated but do not run BUILD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingPresence {
    /// The placed alternative for building presence.
    Placed,
    /// The allocated alternative for building presence.
    Allocated,
}

impl BuildingPresence {
    /// Check the matches condition for the building presence.
    ///
    /// - `building` The structure to inspect or update.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the matches test or action succeeded.
    fn matches(
        self,
        building: &Building,
        owner: Option<House>,
        kind: Option<BuildingKind>,
    ) -> bool {
        (self == Self::Allocated || building.placed())
            && owner.is_none_or(|house| building.owner == house)
            && kind.is_none_or(|building_kind| building.kind == building_kind)
    }
}

/// The field availability used by the allocation module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct FieldAvailability {
    /// The most recent aircraft allocation found a nonterminal seat,
    /// or a seat has since been released.
    pub aircraft_open: bool,
    /// The most recent ground allocation reached the terminal seat
    /// (including a failed full scan), until another scan or release.
    pub ground_blocked: bool,
}

impl Default for FieldAvailability {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed field availability.
    fn default() -> Self {
        Self {
            aircraft_open: true,
            ground_blocked: false,
        }
    }
}

/// The field allocations used by the allocation module.
#[derive(Debug, Clone, save_derive::Save)]
pub(super) struct FieldAllocations {
    /// The seats stored for this field allocations.
    seats: [Vec<FieldSeat>; 6],
    /// The issued admissions stored for this field allocations.
    issued_admissions: ActorRecords<Option<(Category, usize)>>,
    /// The active order stored for this field allocations.
    active_order: Vec<UnitId>,
    /// The availability stored for this field allocations.
    pub(super) availability: FieldAvailability,
    /// Source type-count changes independent of the live roster, including
    /// nested death debits, infantry degradation and exterior impacts.
    pub(super) type_tally_adjustments: [[u8; FIELD_COUNT]; 6],
}

/// The possible field seat values used by allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
enum FieldSeat {
    /// A reusable admission whose last issued actor is still addressable.
    Retired(UnitId),
    /// The occupied alternative for field seat.
    Occupied(UnitId),
}

impl Default for FieldAllocations {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed field allocations.
    fn default() -> Self {
        Self {
            seats: std::array::from_fn(|_| Vec::new()),
            availability: FieldAvailability::default(),
            type_tally_adjustments: [[0; FIELD_COUNT]; 6],
            issued_admissions: ActorRecords::default(),
            active_order: Vec::new(),
        }
    }
}

impl FieldAllocations {
    /// Check whether the field allocations has space.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns true when the field allocations has space.
    pub(super) fn has_space(&self, kind: FieldKind) -> bool {
        let category = Category::for_kind(kind);
        let records = &self.seats[category as usize];
        records.len() < category.capacity()
            || records
                .iter()
                .any(|seat| matches!(seat, FieldSeat::Retired(_)))
    }
    /// A null allocation still updates the two stock category signals.
    /// Callers rejecting before the allocation scan do not invoke this.
    ///
    /// - `kind` The entity, resource, or operation type.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the reserve if available, or an error if the operation fails.
    pub(super) fn reserve(&mut self, kind: FieldKind, id: UnitId) -> Result<Option<UnitId>, ()> {
        let category = Category::for_kind(kind);
        let seats = &mut self.seats[category as usize];
        let free = seats
            .iter()
            .enumerate()
            .find_map(|(rank, &seat)| match seat {
                FieldSeat::Retired(previous) => Some((rank, Some(previous))),
                FieldSeat::Occupied(_) => None,
            })
            .or_else(|| (seats.len() < category.capacity()).then_some((seats.len(), None)));
        let nonterminal = free.is_some_and(|(rank, _)| rank + 1 < category.capacity());
        match category {
            Category::Aircraft => self.availability.aircraft_open = nonterminal,
            Category::Ground => self.availability.ground_blocked = !nonterminal,
            _ => {}
        }
        let (rank, previous) = free.ok_or(())?;
        if rank == seats.len() {
            seats.push(FieldSeat::Occupied(id));
        } else {
            seats[rank] = FieldSeat::Occupied(id);
        }
        while self.issued_admissions.len() <= id.0 {
            self.issued_admissions.push(None);
        }
        self.issued_admissions[id.0] = Some((category, rank));
        self.active_order.push(id);
        Ok(previous)
    }
    /// Release the field allocations.
    ///
    /// - `kind` The entity, resource, or operation type.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns whether the release test or action succeeded.
    pub(super) fn release(&mut self, kind: FieldKind, id: UnitId) -> bool {
        let category = Category::for_kind(kind);
        let seats = &mut self.seats[category as usize];
        let Some(rank) = seats.iter().position(|q| *q == FieldSeat::Occupied(id)) else {
            return false;
        };
        seats[rank] = FieldSeat::Retired(id);
        self.active_order.retain(|&q| q != id);
        match category {
            Category::Aircraft => self.availability.aircraft_open = true,
            Category::Ground => self.availability.ground_blocked = false,
            _ => {}
        }
        true
    }
    /// Scenario finalization enumerates the occupied category seats;
    /// subsequent allocation appends and release compacts the active order.
    pub(super) fn finalize_scenario(&mut self) {
        self.active_order = self
            .seats
            .iter()
            .flatten()
            .filter_map(|&seat| match seat {
                FieldSeat::Occupied(id) => Some(id),
                FieldSeat::Retired(_) => None,
            })
            .collect();
    }

    /// Obtain the rank for the field allocations.
    ///
    /// - `kind` The entity, resource, or operation type.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the rank if it is available.
    fn rank(&self, kind: FieldKind, id: UnitId) -> Option<usize> {
        self.seats[Category::for_kind(kind) as usize]
            .iter()
            .position(|q| *q == FieldSeat::Occupied(id))
    }

    /// Obtain the global rank for the field allocations.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the global rank if it is available.
    pub(super) fn global_rank(&self, id: UnitId) -> Option<usize> {
        let (category, rank) = (*self.issued_admissions.get(id.0)?)?;
        (self.seats[category as usize].get(rank) == Some(&FieldSeat::Occupied(id)))
            .then(|| category.admission_offset() + rank)
    }

    /// Obtain the issued global rank for the field allocations.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the issued global rank if it is available.
    pub(super) fn issued_global_rank(&self, id: UnitId) -> Option<usize> {
        let (category, rank) = (*self.issued_admissions.get(id.0)?)?;
        Some(category.admission_offset() + rank)
    }

    /// Obtain the retained field at index for the field allocations.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns the retained field at index if it is available.
    pub(super) fn retained_field_at_index(&self, index: usize) -> Option<UnitId> {
        let (category, rank) = Category::from_admission_index(index)?;
        match *self.seats[category as usize].get(rank)? {
            FieldSeat::Occupied(id) | FieldSeat::Retired(id) => Some(id),
        }
    }

    /// Check whether the field allocations has admission index.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns true when the field allocations has admission index.
    pub(super) fn has_admission_index(&self, index: usize) -> bool {
        Category::from_admission_index(index).is_some()
    }

    /// Obtain the retained field for issued for the field allocations.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the retained field for issued if it is available.
    fn retained_field_for_issued(&self, id: UnitId) -> Option<UnitId> {
        let (category, rank) = (*self.issued_admissions.get(id.0)?)?;
        match self.seats[category as usize][rank] {
            FieldSeat::Occupied(id) | FieldSeat::Retired(id) => Some(id),
        }
    }
}

/// General build admissions used by allocation.
const GENERAL_BUILD_ADMISSIONS: usize = 1024;
// Keep terrain ranks stable for saved orders, map markers and script operands.
const TERRAIN_START: usize = 70;
pub(super) const LEGACY_BUILD_COUNT: usize = TERRAIN_START + TERRAIN_ADMISSION_COUNT;

fn general_ranks() -> impl Iterator<Item = usize> {
    (0..TERRAIN_START).chain(LEGACY_BUILD_COUNT..BUILD_ADMISSION_COUNT)
}

/// Terrain admission count used to bound this operation.
pub(super) const TERRAIN_ADMISSION_COUNT: usize = 3;
/// Build admission count used to bound this operation.
pub(super) const BUILD_ADMISSION_COUNT: usize = GENERAL_BUILD_ADMISSIONS + TERRAIN_ADMISSION_COUNT;

/// BUILD admission records stored only when the corresponding rank is used.
/// Unissued ranks remain addressable to the scripts' logical rules.
#[derive(Debug, Default, Clone, save_derive::Save)]
pub(super) struct MapAdmissions {
    /// Issued or otherwise modified records, indexed by logical admission.
    records: BTreeMap<usize, Option<MapAdmission>>,
}

impl MapAdmissions {
    /// Read a BUILD admission at a logical rank.
    ///
    /// - `rank` The admission rank.
    ///
    /// Returns the record slot for a valid rank, including vacant slots.
    pub(super) fn get(&self, rank: usize) -> Option<&Option<MapAdmission>> {
        (rank < BUILD_ADMISSION_COUNT).then(|| self.records.get(&rank).unwrap_or(&None))
    }

    /// Enumerate the BUILD admission ranks in gameplay order.
    ///
    /// Returns all logical slots, including ranks never used or modified.
    #[cfg(test)]
    pub(super) fn iter(&self) -> impl Iterator<Item = &Option<MapAdmission>> {
        (0..BUILD_ADMISSION_COUNT).map(move |rank| &self[rank])
    }
}

impl Index<usize> for MapAdmissions {
    /// Optional admission at the specified logical rank.
    type Output = Option<MapAdmission>;

    /// Read a valid admission rank.
    ///
    /// - `rank` The admission rank.
    ///
    /// Returns the slot, panicking if the rank is outside the gameplay table.
    fn index(&self, rank: usize) -> &Self::Output {
        self.get(rank).expect("invalid BUILD admission rank")
    }
}

impl IndexMut<usize> for MapAdmissions {
    /// Materialize an admission record for a write to its logical rank.
    ///
    /// - `rank` The admission rank.
    ///
    /// Returns the mutable slot, panicking if its rank is outside the gameplay table.
    fn index_mut(&mut self, rank: usize) -> &mut Self::Output {
        assert!(rank < BUILD_ADMISSION_COUNT, "invalid BUILD admission rank");
        self.records.entry(rank).or_insert(None)
    }
}

/// The terrain admission used by the allocation module.
#[derive(Debug, Clone, Default, save_derive::Save)]
pub(super) struct TerrainAdmission {
    /// The health value to set or compare.
    pub health: u16,
    /// The health limit stored for this terrain admission.
    pub health_limit: u16,
    /// The cargo status stored for this terrain admission.
    pub cargo_status: super::refinery::CargoStatus,
    /// The script associated with this terrain admission, when present.
    pub script: Option<super::scripts::ScriptState>,
}

/// Three terrain products have independent admission histories and never
/// consume the general structure budget.
///
/// - `kind` The entity, resource, or operation type.
///
/// Returns the terrain admission if it is available.
pub(super) fn terrain_admission(kind: BuildingKind) -> Option<usize> {
    match kind.id() {
        14 => Some(TERRAIN_START),
        1 => Some(TERRAIN_START + 1),
        0 => Some(TERRAIN_START + 2),
        _ => None,
    }
}

/// Construction admissions retain an ordered logical history.
/// The first-free order is observable when a house is activated: even
/// retired or reserved admissions contribute to the stagger of BUILD waits.
/// A placed identity remains stable after its admission is reused.
#[derive(Debug, Clone, Copy, save_derive::Save)]
pub(super) enum MapAdmission {
    /// The placed alternative for map admission.
    Placed(BuildingId),
    /// A reset record can be hit through a tile marker before it is issued.
    /// It keeps its reset owner, type and ordinal until a constructor uses it.
    HitBeforeIssue {
        /// The health value to set or compare.
        health: u16,
    },
    /// The retired alternative for map admission.
    Retired {
        /// The house that owns or controls the entity.
        owner: House,
        /// The entity, resource, or operation type.
        kind: BuildingKind,
        /// The previous associated with this retired, when present.
        previous: Option<BuildingId>,
        /// The health value to set or compare.
        health: u16,
        /// Whether destroying applies to this retired.
        destroying: bool,
    },
    /// The reserved alternative for map admission.
    Reserved {
        /// The identifier of the object to find or update.
        id: BuildingId,
        /// The house that owns or controls the entity.
        owner: House,
        /// The entity, resource, or operation type.
        kind: BuildingKind,
    },
}

impl MapAdmission {
    /// Obtain the retained identity for the map admission.
    ///
    /// Returns the retained identity if it is available.
    fn retained_identity(self) -> Option<BuildingId> {
        match self {
            Self::Placed(id) | Self::Reserved { id, .. } => Some(id),
            Self::Retired { previous, .. } => previous,
            Self::HitBeforeIssue { .. } => None,
        }
    }
}

/// A pass indexes the live compact roster, not a snapshot of identities.
/// Source FIELD/BUILD increment their local index after every visited
/// record. Removing an earlier/current record can therefore skip a shifted
/// successor; an appended actor can be visited in the same pass. A caller
/// must advance only once its work has committed (or was skipped).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ActiveRosterCursor {
    /// The zero-based index into the relevant sequence.
    index: usize,
}

/// The possible build visit values used by allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildVisit {
    /// The building alternative for build visit.
    Building(BuildingId),
    /// The retained terrain alternative for build visit.
    RetainedTerrain {
        /// The entity, resource, or operation type.
        kind: BuildingKind,
        /// The house that owns or controls the entity.
        owner: House,
    },
}

impl ActiveRosterCursor {
    /// Obtain the field for the active roster cursor.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    ///
    /// Returns the field if it is available.
    pub fn field(self, world: &World) -> Option<UnitId> {
        world.field_active_order().get(self.index).copied()
    }

    /// Obtain the next matching building for the active roster cursor.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `presence` The presence used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the next matching building if it is available.
    pub fn next_matching_building(
        &mut self,
        world: &World,
        presence: BuildingPresence,
        owner: Option<House>,
        kind: Option<BuildingKind>,
    ) -> Option<BuildingId> {
        while let Some(visit) = self.next_build_visit(world, presence, owner, kind) {
            if let BuildVisit::Building(id) = visit {
                return Some(id);
            }
        }
        None
    }

    /// Source-order traversal also sees retired terrain entries still in
    /// the roster. A detached live entry is included only in allocated scans.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `presence` The presence used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the next build visit if it is available.
    pub fn next_build_visit(
        &mut self,
        world: &World,
        presence: BuildingPresence,
        owner: Option<House>,
        kind: Option<BuildingKind>,
    ) -> Option<BuildVisit> {
        for &rank in world.build_roster.iter().skip(self.index) {
            self.advance();
            match world.map_admissions[rank] {
                Some(MapAdmission::Placed(id) | MapAdmission::Reserved { id, .. })
                    if world
                        .allocated_building(id)
                        .is_some_and(|b| presence.matches(b, owner, kind)) =>
                {
                    return Some(BuildVisit::Building(id));
                }
                Some(MapAdmission::Retired {
                    owner: last_owner,
                    kind: last_kind,
                    ..
                }) if last_kind.is_terrain()
                    && owner.is_none_or(|owner| owner == last_owner)
                    && kind.is_none_or(|kind| kind == last_kind) =>
                {
                    return Some(BuildVisit::RetainedTerrain {
                        owner: last_owner,
                        kind: last_kind,
                    });
                }
                _ => {}
            }
        }
        if self.index == world.build_roster.len() {
            self.advance();
        }
        None
    }

    /// A nested action may change roster membership between calls. The
    /// cursor keeps its position in the live compact order.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `presence` The presence used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the next matching field if it is available.
    pub fn next_matching_field(
        &mut self,
        world: &World,
        presence: FieldPresence,
        owner: Option<House>,
        kind: Option<FieldKind>,
    ) -> Option<UnitId> {
        while let Some(id) = self.field(world) {
            self.advance();
            if world
                .unit(id)
                .is_some_and(|u| presence.matches(u, owner, kind))
            {
                return Some(id);
            }
        }
        // An unsuccessful scan records the end position as visited.
        // If the roster grows, the next scan starts one position later.
        if self.index == world.field_active_order().len() {
            self.advance();
        }
        None
    }

    /// Advance the active roster cursor.
    pub fn advance(&mut self) {
        self.index += 1;
    }
}

impl World {
    /// Obtain the field availability for the mission world.
    ///
    /// Returns the field availability.
    pub fn field_availability(&self) -> FieldAvailability {
        self.field_allocations.availability
    }

    /// Initial slot order followed by dynamic append/compaction, independent
    /// of stable entity identity and relation traversal.
    ///
    /// Returns the field active order.
    pub fn field_active_order(&self) -> &[UnitId] {
        &self.field_allocations.active_order
    }

    /// Allocated roster includes reserved and carried objects.
    ///
    /// Returns an iterator over active fields.
    pub(super) fn active_fields(&self) -> impl Iterator<Item = &Unit> + '_ {
        self.field_active_order()
            .iter()
            .filter_map(|&id| self.unit(id))
    }

    /// Obtain the matching fields for the mission world.
    ///
    /// - `presence` The presence used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns an iterator over matching fields.
    pub fn matching_fields(
        &self,
        presence: FieldPresence,
        owner: Option<House>,
        kind: Option<FieldKind>,
    ) -> impl Iterator<Item = &Unit> + '_ {
        self.active_fields()
            .filter(move |u| presence.matches(u, owner, kind))
    }

    /// The ordinary FIELD iterator excludes only detached objects.
    ///
    /// Returns an iterator over deployed fields.
    pub(super) fn deployed_fields(&self) -> impl Iterator<Item = &Unit> + '_ {
        self.matching_fields(FieldPresence::Deployed, None, None)
    }

    /// Obtain the allocated buildings for the mission world.
    ///
    /// Returns an iterator over allocated buildings.
    fn allocated_buildings(&self) -> impl Iterator<Item = &Building> + '_ {
        self.buildings
            .iter()
            .filter(|building| building.allocated())
    }

    /// Iterate distinct allocated identities, independent of duplicate
    /// admission visits made by the BUILD actor pass.
    ///
    /// - `presence` The presence used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns an iterator over matching buildings.
    pub fn matching_buildings(
        &self,
        presence: BuildingPresence,
        owner: Option<House>,
        kind: Option<BuildingKind>,
    ) -> impl Iterator<Item = &Building> + '_ {
        self.allocated_buildings()
            .filter(move |building| presence.matches(building, owner, kind))
    }

    /// Destroying structures remain placed until final demolition.
    ///
    /// Returns an iterator over active buildings.
    pub(super) fn active_buildings(&self) -> impl Iterator<Item = &Building> + '_ {
        self.matching_buildings(BuildingPresence::Placed, None, None)
    }

    /// Category-local rank is diagnostic only, never an entity handle.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the allocation rank if it is available.
    pub fn allocation_rank(&self, id: UnitId) -> Option<usize> {
        self.field_allocations.rank(self.unit(id)?.kind, id)
    }

    /// Actual remaining seats can differ from the source historical
    /// signal. Constructor admission uses actual seats, UI gates use
    /// the recorded signal.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the field capacity available test or action succeeded.
    pub fn field_capacity_available(&self, kind: FieldKind) -> bool {
        self.field_allocations.has_space(kind)
    }

    /// The original quota is a retained admission counter, not a census
    /// of live actors. In particular, capture relinks a unit without
    /// transferring the quota; release charges its current permanent owner.
    ///
    /// - `_assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns the owner quota used.
    pub fn owner_quota_used(&self, _assets: &GameAssets, owner: House) -> usize {
        usize::from(self.houses[owner.id()].quota_used)
    }

    /// Check the counts for quota condition for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the counts for quota test or action succeeded.
    fn counts_for_quota(assets: &GameAssets, kind: FieldKind) -> bool {
        assets.world_rules.fields[kind.id()].counts_towards_limit
            && assets.catalog.fields[kind.id()].movement_class != 4
    }

    /// Note the field allocation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    pub(super) fn note_field_allocation(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
    ) {
        let state = &mut self.houses[owner.id()];
        state.unit_count += 1;
        if Self::counts_for_quota(assets, kind) {
            state.quota_used = state.quota_used.wrapping_add(1);
        }
    }

    /// Note the field release.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    pub(super) fn note_field_release(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
    ) {
        let state = &mut self.houses[owner.id()];
        state.unit_count = state.unit_count.saturating_sub(1);
        if Self::counts_for_quota(assets, kind) {
            // A captured actor may debit a recipient whose original
            // quota is zero. Preserve that observed game admission gate.
            state.quota_used = state.quota_used.wrapping_sub(1);
        }
    }

    /// Ordinary constructors apply the owner quota before attempting a
    /// category scan. Transport batches, scenario records and special
    /// weapons are explicit forced callers, so they do not use this gate.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns whether the ordinary allocation allowed test or action succeeded.
    pub(super) fn ordinary_allocation_allowed(
        &self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
    ) -> bool {
        let class = assets.catalog.fields[kind.id()].movement_class;
        !assets.world_rules.fields[kind.id()].counts_towards_limit
            || matches!(class, 4 | 5)
            || self.owner_quota_used(assets, owner)
                < usize::from(self.houses[owner.id()].unit_limit)
    }

    /// The map relation budget counts persistent
    /// structures plus reserved general structures. Terrain reservations
    /// have dedicated capacity and do not use relation nodes.
    ///
    /// Returns the allocation budget.
    pub fn map_allocation_budget(&self) -> i16 {
        let occupied = self
            .buildings
            .iter()
            .filter(|b| b.allocated() && !b.kind.is_terrain())
            .count();
        GENERAL_BUILD_ADMISSIONS as i16 - occupied as i16
    }
}

#[cfg(test)]
mod tests;
