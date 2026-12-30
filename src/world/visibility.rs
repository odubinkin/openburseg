//! Logical ownership observations, independent of the raster/shroud and of
//! the permanent allocation owner. Stable actor IDs carry historical state.
#[cfg(test)]
mod tests;

use super::{
    geometry::Position,
    live::LiveError,
    map::{FieldMarker, MapContact, WorldMap},
    rules::WorldRules,
    traversal::Target,
    BuildingId, UnitId, World,
};
use crate::{
    assets::GameAssets,
    catalog::TypeCatalog,
    mission::{BuildingKind, Cell, FieldKind, House, Order},
};
use std::collections::BTreeMap;

/// The observers used by the visibility module.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct Observers([bool; 6]);

impl Observers {
    /// Check the contains condition for the observers.
    ///
    /// - `house` The house selected for this operation.
    ///
    /// Returns whether the contains test or action succeeded.
    pub fn contains(self, house: House) -> bool {
        self.0[house.id()]
    }
    /// Obtain the houses for the observers.
    ///
    /// Returns an iterator over houses.
    pub fn houses(self) -> impl Iterator<Item = House> {
        House::ALL.into_iter().filter(move |&h| self.contains(h))
    }
    /// Obtain the owner for the observers.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `selected` The selected used by this operation.
    ///
    /// Returns the constructed observers.
    fn owner(owner: House, selected: House) -> Self {
        if owner == selected {
            Self([true; 6])
        } else {
            let mut result = Self::default();
            result.insert(owner);
            result
        }
    }
    /// Obtain the observation for the observers.
    ///
    /// - `observer` The observer used by this operation.
    /// - `worm` Whether worm applies to this operation.
    ///
    /// Returns the constructed observers.
    fn observation(observer: House, worm: bool) -> Self {
        let mut result = Self::default();
        result.insert(observer);
        if observer == House::Atreides && !worm {
            result.insert(House::Fremen);
        }
        result
    }
    /// Insert the observers.
    ///
    /// - `house` The house selected for this operation.
    fn insert(&mut self, house: House) {
        self.0[house.id()] = true;
    }
    /// Check the intersects condition for the observers.
    ///
    /// - `other` The other used by this operation.
    ///
    /// Returns whether the intersects test or action succeeded.
    fn intersects(self, other: Self) -> bool {
        self.houses().any(|h| other.contains(h))
    }
    /// Apply the union operation to the observers.
    ///
    /// - `other` The other used by this operation.
    fn union(&mut self, other: Self) {
        for h in other.houses() {
            self.insert(h);
        }
    }
}

/// The two source counters are independently updated by registration and
/// forgetting. They are not the count of allocated actors. Direct mask
/// replacement and the Atreides/Fremen alias can make their net values
/// differ from a census of the current visibility sets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct ContactCounts {
    /// The hostile stored for this contact counts.
    pub hostile: i32,
    /// The related stored for this contact counts.
    pub related: i32,
}

/// The visibility used by the visibility module.
#[derive(Debug, Clone, Default, save_derive::Save)]
pub(super) struct Visibility {
    // A surviving marker can still observe an empty field admission.
    // Its last mask stays here until that admission is reused.
    /// The fields stored for this visibility.
    fields: BTreeMap<FieldMarker, Observers>,
    /// The buildings stored for this visibility.
    buildings: BTreeMap<BuildingId, Observers>,
    /// The vacant buildings stored for this visibility.
    vacant_buildings: BTreeMap<usize, Observers>,
    /// The field selection revisions stored for this visibility.
    field_selection_revisions: BTreeMap<UnitId, u64>,
    /// The counts stored for this visibility.
    counts: [ContactCounts; 6],
    /// Whether runtime applies to this visibility.
    runtime: bool,
}

/// The observation used by the visibility module.
#[derive(Debug, Clone, Copy)]
struct Observation {
    /// The next stored for this observation.
    next: Observers,
    /// Whether increment applies to this observation.
    increment: bool,
    /// The source's already-registered/automation branch only merges flags.
    effects: bool,
    /// Whether hostile applies to this observation.
    hostile: bool,
    /// Whether ground contact applies to this observation.
    ground_contact: bool,
}

impl Visibility {
    /// Obtain the field for the visibility.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the field.
    fn field(&self, id: UnitId) -> Observers {
        self.marker(FieldMarker::Issued(id))
    }
    /// Obtain the marker for the visibility.
    ///
    /// - `marker` The marker used by this operation.
    ///
    /// Returns the marker.
    fn marker(&self, marker: FieldMarker) -> Observers {
        self.fields.get(&marker).copied().unwrap_or_default()
    }
    /// Obtain the building for the visibility.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the building.
    fn building(&self, id: BuildingId) -> Observers {
        self.buildings.get(&id).copied().unwrap_or_default()
    }
    /// Obtain the plan for the visibility.
    ///
    /// - `marker` The marker used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `observer` The observer used by this operation.
    /// - `selected` The selected used by this operation.
    /// - `automated` Whether automated applies to this operation.
    /// - `catalog` The catalog of field and structure types.
    /// - `rules` The world rules that govern this operation.
    ///
    /// Returns the plan if it is available.
    fn plan(
        &self,
        marker: FieldMarker,
        owner: House,
        kind: usize,
        observer: House,
        selected: House,
        automated: bool,
        catalog: &TypeCatalog,
        rules: &WorldRules,
    ) -> Option<Observation> {
        let previous = self.marker(marker);
        let mask = Observers::observation(observer, kind == 25);
        let existing = previous.intersects(mask);
        let mut next = previous;
        next.union(mask);
        if existing && automated {
            return Some(Observation {
                next,
                increment: false,
                effects: false,
                hostile: false,
                ground_contact: false,
            });
        }
        let meta = &catalog.fields[kind];
        if !contact_eligible(catalog, kind) && kind != 25 {
            return None;
        }
        if owner == selected || (selected == House::Atreides && owner == House::Fremen) {
            next = Observers([true; 6]);
        }
        let hostile = !rules.related(selected, owner, observer);
        Some(Observation {
            next,
            increment: !existing,
            effects: true,
            hostile,
            ground_contact: hostile && meta.movement_class != 4 && kind != 25,
        })
    }
    /// Apply the count operation to the visibility.
    ///
    /// - `observer` The observer used by this operation.
    /// - `hostile` Whether hostile applies to this operation.
    /// - `delta` The change used by this operation.
    fn count(&mut self, observer: House, hostile: bool, delta: i32) {
        let count = &mut self.counts[observer.id()];
        if hostile {
            count.hostile += delta;
        } else {
            count.related += delta;
        }
    }
    /// Apply the commit operation to the visibility.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `observer` The observer used by this operation.
    /// - `observation` The observation used by this operation.
    fn commit(&mut self, id: UnitId, observer: House, observation: Observation) {
        if observation.increment {
            self.count(observer, observation.hostile, 1);
        }
        self.fields
            .insert(FieldMarker::Issued(id), observation.next);
    }
}

impl World {
    /// Read a seat's live sight independently of campaign observer history.
    /// - `owner` Observing controller.
    /// - `cell` Physical map location.
    /// Returns none for campaign worlds and the current sight bit in a match.
    pub(super) fn seat_sight(&self, owner: House, cell: Cell) -> Option<bool> {
        self.skirmish
            .as_ref()
            .map(|net| net.sight[cell.index()] & (1 << owner.id()) != 0)
    }

    /// Translate per-seat exploration into the observer format used by the campaign.
    /// - `target` Live object at its current position.
    /// Returns no override in a campaign, where map callbacks record contacts directly.
    fn seat_observers(&self, target: Target) -> Option<Observers> {
        let sight = &self.skirmish.as_ref()?.sight;
        let mask = match target {
            Target::Unit(id) => self
                .unit(id)
                .and_then(|u| u.cell())
                .map_or(0, |c| sight[c.index()]),
            Target::Building(id) => self.building(id).map_or(0, |b| {
                b.footprint
                    .iter()
                    .fold(0u8, |bits, c| bits | sight[c.index()])
            }),
            _ => 0,
        };
        Some(Observers(std::array::from_fn(|i| mask & (1 << i) != 0)))
    }

    /// Test physical contact independently of automatic combat knowledge.
    /// - `owner` Issuing house.
    /// - `target` Object resolved from the authorized projection.
    /// Returns whether the object is on explored ground for this seat.
    pub(super) fn target_in_sight(&self, owner: House, target: Target) -> bool {
        self.seat_observers(target)
            .is_some_and(|known| known.contains(owner))
    }

    /// Automatic acquisition uses logical contacts, including published rebuilds.
    /// - `owner` House performing the scan.
    /// - `target` Candidate object.
    /// Returns whether the house knows this object for combat.
    pub fn combat_visible(&self, owner: House, target: Target) -> bool {
        let observers = match target {
            // Mobile contacts expire on leaving explored ground.
            Target::Unit(id) => self
                .seat_observers(target)
                .unwrap_or_else(|| self.field_observers(id)),
            Target::Building(id) => self.building_observers(id),
            _ => return false,
        };
        observers.contains(owner)
    }

    /// Obtain the field observers for the mission world.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the field observers.
    pub fn field_observers(&self, id: UnitId) -> Observers {
        if self.unit(id).is_none() {
            return Observers::default();
        }
        self.visibility.field(id)
    }
    /// Obtain the building observers for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the building observers.
    pub fn building_observers(&self, id: BuildingId) -> Observers {
        let Some(b) = self.allocated_building(id) else {
            return Observers::default();
        };
        let mut flags = self.visibility.building(id);
        if let Some(current) = self.seat_observers(Target::Building(id)) {
            if !b.placed() {
                return Observers::default();
            }
            flags.union(current);
        }
        flags
    }

    /// A campaign publishes the selected house to its AI opponents. No
    /// multiplayer participant is the selected house for every other seat.
    /// - `owner` House owning the structure.
    /// Returns the initial logical observers.
    fn initial_building_observers(&self, owner: House) -> Observers {
        if self.skirmish.is_some() {
            let mut flags = Observers::default();
            flags.insert(owner);
            flags
        } else {
            Observers::owner(owner, self.mission.house)
        }
    }

    /// Obtain the contact counts for the mission world.
    ///
    /// - `house` The house selected for this operation.
    ///
    /// Returns the contact counts.
    pub fn contact_counts(&self, house: House) -> ContactCounts {
        self.visibility.counts[house.id()]
    }

    /// INI construction registers FIELD owners. A foreign unit on a
    /// revealed cell is not a contact until a live pass registers it.
    ///
    /// - `catalog` The catalog of field and structure types.
    /// - `rules` The world rules that govern this operation.
    pub(super) fn initialize_visibility(&mut self, catalog: &TypeCatalog, rules: &WorldRules) {
        let selected = self.mission.house;
        for u in self.units.iter() {
            if u.position().is_none() {
                continue;
            }
            if let Some(observation) = self.visibility.plan(
                FieldMarker::Issued(u.id),
                u.owner,
                u.kind.id(),
                u.owner,
                selected,
                false,
                catalog,
                rules,
            ) {
                self.visibility.commit(u.id, u.owner, observation);
            }
        }
        for b in self.buildings.iter() {
            let initial = self.initial_building_observers(b.owner);
            self.visibility
                .buildings
                .entry(b.id)
                .or_default()
                .union(initial);
        }
    }

    /// Enable the contact feedback.
    pub(super) fn enable_contact_feedback(&mut self) {
        self.visibility.runtime = true;
    }

    /// 023260: record a logical observer, applying source metadata, duplicate
    /// registration and allied-visibility rules. Hostile ground observations
    /// also activate both houses. Return whether either automation latch changed.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `observer` The observer used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn observe_ground_contact(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        observer: House,
    ) -> Result<bool, LiveError> {
        if self.unit(id).is_none_or(|u| u.position().is_none()) {
            return Ok(false);
        }
        self.observe_allocated_contact(assets, id, observer)
    }

    /// Explicit source owner-observation calls may address detached
    /// allocated actors; ordinary map registration still requires a
    /// physical position. Neither operation creates occupancy here.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `observer` The observer used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(super) fn observe_allocated_contact(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        observer: House,
    ) -> Result<bool, LiveError> {
        if self.unit(id).is_none() {
            return Ok(false);
        }
        self.observe_field_record(assets, id, observer)
    }

    /// A map marker addresses the field admission, including when its last
    /// actor was suspended or released. A vacant admission has no UNIT pass
    /// to execute an order, but still updates houses and contact feedback.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `observer` The observer used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    fn observe_field_record(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        observer: House,
    ) -> Result<bool, LiveError> {
        self.observe_marker(assets, FieldMarker::Issued(id), observer)
    }

    /// Observe the marker.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `marker` The marker used by this operation.
    /// - `observer` The observer used by this operation.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    fn observe_marker(
        &mut self,
        assets: &GameAssets,
        marker: FieldMarker,
        observer: House,
    ) -> Result<bool, LiveError> {
        let Some((owner, kind)) = self.field_marker_metadata(marker) else {
            return Ok(false);
        };
        let actor = match marker {
            FieldMarker::Issued(id) => Some(id),
            FieldMarker::Unissued(_) => None,
        };
        let responds_to_order = actor
            .and_then(|id| self.unit(id))
            .is_some_and(|u| u.order == Order::Sabotage);
        let kind = kind.id();
        let selected = self.mission.house;
        let Some(observation) = self.visibility.plan(
            marker,
            owner,
            kind,
            observer,
            selected,
            self.house_automation[observer.id()],
            &assets.catalog,
            &assets.world_rules,
        ) else {
            return Ok(false);
        };
        if observation.increment {
            self.visibility.count(observer, observation.hostile, 1);
        }
        let campaign = self.skirmish.is_none();
        let changed = campaign
            && observation.ground_contact
            && (!self.house_automation[owner.id()] || !self.house_automation[observer.id()]);
        if campaign && observation.ground_contact {
            if !self.house_automation[owner.id()] {
                self.stagger_build_scripts(owner);
            }
            self.house_automation[owner.id()] = true;
            self.house_automation[observer.id()] = true;
        }
        if campaign
            && self.visibility.runtime
            && self.control_mode != super::control::ControlMode::Inactive
            && observation.effects
            && observation.hostile
            && observer == selected
            && kind != 25
        {
            self.warn_contact(selected);
            self.mark_contact_team(actor);
        }
        if observation.effects && observation.hostile && responds_to_order {
            if let Some(id) = actor {
                self.request_combat_order(assets, id, 11)?;
                // coverage-exclude-start: responds_to_order is true only when actor names an allocated unit in the sabotage order.
            }
            // coverage-exclude-end
        }
        self.visibility.fields.insert(marker, observation.next);
        Ok(changed)
    }

    /// 02344C walks active owners, not all possible houses. The source
    /// explicitly clears the associated observation and subtracts its counter.
    ///
    /// - `rules` The world rules that govern this operation.
    /// - `id` The identity of the field unit involved in the operation.
    pub(super) fn forget_field_visibility(&mut self, rules: &WorldRules, id: UnitId) {
        if self.unit(id).is_none() {
            return;
        }
        self.forget_marker_visibility(rules, FieldMarker::Issued(id));
    }

    /// Apply the forget marker visibility operation to the mission world.
    ///
    /// - `rules` The world rules that govern this operation.
    /// - `marker` The marker used by this operation.
    pub(super) fn forget_marker_visibility(&mut self, rules: &WorldRules, marker: FieldMarker) {
        let Some((owner, _)) = self.field_marker_metadata(marker) else {
            return;
        };
        let actor = match marker {
            FieldMarker::Issued(id) => Some(id),
            FieldMarker::Unissued(_) => None,
        };
        // A selected foreign actor is cleared even if its mask is already
        // empty. A later observation in the same actor pass cannot undo it.
        if let Some(id) = actor.filter(|_| owner != self.mission.house) {
            self.invalidate_field_selection(id);
        }
        let mut flags = self.visibility.marker(marker);
        let active: Vec<_> = self.active_houses().collect();
        for observer in active {
            if flags.contains(observer) {
                self.visibility.count(
                    observer,
                    !rules.related(self.mission.house, owner, observer),
                    -1,
                );
                flags.0[observer.id()] = false;
            }
        }
        self.visibility.fields.insert(marker, flags);
    }

    /// Invalidate the field selection.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    pub(super) fn invalidate_field_selection(&mut self, id: UnitId) {
        let revision = self
            .visibility
            .field_selection_revisions
            .entry(id)
            .or_default();
        *revision = revision.wrapping_add(1);
    }

    /// Obtain the field selection revision for the mission world.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the field selection revision.
    pub(crate) fn field_selection_revision(&self, id: UnitId) -> u64 {
        self.visibility
            .field_selection_revisions
            .get(&id)
            .copied()
            .unwrap_or_default()
    }

    /// 019B48 tests the marker at the real actor position, not the
    /// prospective reserved cell, and excludes air movement.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn refresh_field_visibility(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        let Some(u) = self.unit(id) else {
            return Ok(());
        };
        if assets.catalog.fields[u.kind.id()].movement_class == 4 {
            return Ok(());
        }
        let revealed = match u.cell() {
            Some(cell) => self.map.at(cell).revealed,
            // A deployed actor at the suspended target coordinate
            // still reports contact, even though it occupies no cell.
            None if u.position() == Some(Position::OFF_MAP) => true,
            None => return Ok(()),
        };
        if u.owner == self.mission.house || revealed {
            self.observe_ground_contact(assets, id, self.mission.house)?;
        } else {
            self.forget_field_visibility(&assets.world_rules, id);
        }
        Ok(())
    }

    /// Clear the reused field visibility.
    ///
    /// - `rank` The rank used by this operation.
    /// - `previous` The previous, if supplied.
    pub(super) fn clear_reused_field_visibility(&mut self, rank: usize, previous: Option<UnitId>) {
        // New construction clears the mask but does not undo prior contact
        // counters, including observations before the first allocation.
        self.visibility.fields.remove(&FieldMarker::Unissued(rank));
        if let Some(id) = previous {
            self.visibility.fields.remove(&FieldMarker::Issued(id));
        }
    }

    /// Reset the building admission visibility.
    ///
    /// - `rank` The rank used by this operation.
    /// - `previous` The previous, if supplied.
    pub(super) fn reset_building_admission_visibility(
        &mut self,
        rank: usize,
        previous: Option<BuildingId>,
    ) {
        self.visibility.vacant_buildings.remove(&rank);
        if let Some(id) = previous {
            self.visibility.buildings.remove(&id);
        }
    }

    /// Retire the building marker visibility.
    ///
    /// - `rank` The rank used by this operation.
    /// - `id` The identity of the structure involved in the operation.
    pub(super) fn retire_building_marker_visibility(&mut self, rank: usize, id: BuildingId) {
        let mask = self.visibility.buildings.remove(&id).unwrap_or_default();
        self.visibility.vacant_buildings.insert(rank, mask);
    }

    /// Read the observation history at a registration independently of
    /// whether the corresponding BUILD identity is still allocated.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the building marker observers.
    pub fn building_marker_observers(&self, cell: Cell) -> Observers {
        let tile = self.map.at(cell);
        if let Some(id) = tile.building {
            return self.visibility.building(id);
        }
        tile.shared_admission()
            .filter(|_| tile.has_building_object())
            .and_then(|rank| self.visibility.vacant_buildings.get(&rank).copied())
            .unwrap_or_default()
    }

    /// Observations of the registration, not of an allocated actor. Useful
    /// to terrain consumers even when no typed live target can be encoded.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the field marker observers.
    pub fn field_marker_observers(&self, cell: Cell) -> Observers {
        self.map
            .at(cell)
            .field_marker()
            .map_or(Observers::default(), |m| self.visibility.marker(m))
    }

    /// Direct source owner changes overwrite the mask without replaying the
    /// counter registrations. This is distinct from an observation.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    pub(super) fn reset_field_visibility(&mut self, id: UnitId) {
        if let Some(u) = self.unit(id) {
            self.visibility.fields.insert(
                FieldMarker::Issued(id),
                Observers::owner(u.owner, self.mission.house),
            );
        }
    }
    /// Merge the facility visibility.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    /// - `building` The identity of the structure to inspect or update.
    pub(super) fn merge_facility_visibility(&mut self, id: UnitId, building: BuildingId) {
        let mut flags = self.visibility.field(id);
        flags.union(self.visibility.building(building));
        self.visibility
            .fields
            .insert(FieldMarker::Issued(id), flags);
    }
    /// Register the building visibility.
    ///
    /// - `id` The identity of the structure involved in the operation.
    pub(super) fn register_building_visibility(&mut self, id: BuildingId) {
        if let Some(b) = self.building(id) {
            let mut flags = self.visibility.building(id);
            flags.union(self.initial_building_observers(b.owner));
            if self.skirmish.is_none() && b.footprint.iter().any(|&c| self.map.at(c).revealed) {
                flags.union(Observers::observation(self.mission.house, false));
            }
            self.visibility.buildings.insert(id, flags);
            // coverage-exclude-start: Placement and capture register a building only after committing its placed allocation. Their intervening reveal callbacks do not demolish it.
        }
        // coverage-exclude-end
    }

    /// Autonomous reconstruction publishes the completed BUILD record
    /// to every house after placement, even under the player's shroud.
    ///
    /// - `id` The identity of the structure involved in the operation.
    pub(super) fn publish_rebuilt_building(&mut self, id: BuildingId) {
        self.visibility.buildings.insert(id, Observers([true; 6]));
    }

    /// A later scenario placement can overwrite a BUILD marker, so
    /// consume construction-time contacts before painting that footprint.
    pub(super) fn publish_scenario_building_contacts(&mut self) {
        // Only selected-house FIELD markers have been registered before
        // live play; their owner observations are initialized separately.
        for contact in self.map.take_contacts() {
            if let MapContact::BuildingAt(cell) = contact {
                self.observe_building_at(cell);
            }
        }
    }

    /// Observe the building at.
    ///
    /// - `cell` The map cell to inspect or update.
    fn observe_building_at(&mut self, cell: Cell) {
        // The shared raster cannot grant discoveries to the first seat.
        if self.skirmish.is_some() {
            return;
        }
        let tile = self.map.at(cell);
        let mask = Observers::observation(self.mission.house, false);
        if let Some(id) = tile.building {
            self.visibility.buildings.entry(id).or_default().union(mask);
        } else if let Some(rank) = tile
            .shared_admission()
            .filter(|_| tile.has_building_object())
        {
            self.visibility
                .vacant_buildings
                .entry(rank)
                .or_default()
                .union(mask);
        }
    }

    /// Consume the map's ordered contact callbacks within the current world
    /// operation, rather than observing every actor in the world at frame end.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn publish_map_contacts(&mut self, assets: &GameAssets) -> Result<(), LiveError> {
        let selected = self.mission.house;
        for contact in self.map.take_contacts() {
            match contact {
                MapContact::Field(marker) => {
                    self.observe_marker(assets, marker, selected)?;
                }
                MapContact::BuildingAt(cell) => self.observe_building_at(cell),
            }
        }
        Ok(())
    }

    /// 019B48 mode one: observe the actual position before registering
    /// a prospective cell and revealing its footprint.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `position` The position at which to perform the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn register_field_at(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        position: Position,
    ) -> Result<(), LiveError> {
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let (actual, owner, kind, history) =
            (actor.cell(), actor.owner, actor.kind, actor.motion.history);
        self.refresh_field_visibility(assets, id)?;
        let Some(actual) = actual else {
            return Ok(());
        };
        if assets.catalog.fields[kind.id()].movement_class == 4 {
            return Ok(());
        }
        let Some(cell) = position.cell() else {
            return Ok(());
        };
        let rules = &assets.world_rules;
        let selected = self.mission.house;
        if rules.related(selected, owner, selected)
            && !self.map.at(cell).is_exposed(rules)
            && kind.id() != 25
        {
            self.reveal_radius(assets, actual, 1)?;
        }
        let admission = self
            .field_allocations
            .global_rank(id)
            .map(|rank| (rank, self.structure_at_admission(rank)));
        self.map.place_field_marker(cell, id, admission);
        if owner == selected {
            let width = (u16::from(rules.fields[kind.id()].width) + 3).min(32);
            let trail = if kind.id() == 25 { history } else { [None; 2] };
            for p in std::iter::once(position).chain(trail.into_iter().flatten()) {
                for c in assets.geometry.field_region_cells(p, width) {
                    self.reveal_hidden_cell(assets, c)?;
                }
            }
        }
        Ok(())
    }

    /// Resolve a unit's sight from its deployed position and the campaign table.
    /// - `assets` Unit sight rules.
    /// - `unit` Observer admitted by the caller.
    /// Returns no area for cargo or zero-sight units, including aircraft.
    pub(super) fn unit_sight(assets: &GameAssets, unit: &super::Unit) -> Option<(Cell, u8)> {
        let radius = assets.world_rules.fields[unit.kind.id()].sight;
        unit.cell().filter(|_| radius > 0).map(|c| (c, radius))
    }

    /// Use the same footprint center and sight table for placement, BUILD and initial vision.
    /// - `assets` Loaded game assets.
    /// - `kind` Actor type.
    /// - `origin` Structure origin.
    /// Returns the sight center and radius for a valid footprint.
    pub(super) fn building_sight(
        assets: &GameAssets,
        kind: BuildingKind,
        origin: Cell,
    ) -> Option<(Cell, u8)> {
        let shape = &assets.battlefield.animations.footprints
            [usize::from(assets.catalog.buildings[kind.id()].footprint_id)];
        Some((
            WorldMap::building_sight_center(origin, shape)?,
            assets.world_rules.buildings[kind.id()].sight,
        ))
    }

    /// Record a sight event for its observer. The campaign map also
    /// drives contact callbacks, while seats reconstruct their shroud from the mask.
    /// - `assets` Loaded game assets.
    /// - `center` Center of the sight area.
    /// - `owner` Acting or observing house.
    /// - `radius` Sight radius in cells.
    /// Returns success or an error updating visibility.
    pub(super) fn reveal_for_house(
        &mut self,
        assets: &GameAssets,
        owner: House,
        center: Cell,
        radius: u8,
    ) -> Result<(), LiveError> {
        if let Some(net) = &mut self.skirmish {
            for cell in WorldMap::radius_cells(center, radius).filter(|&c| self.map.active(c)) {
                net.sight[cell.index()] |= 1 << owner.id();
            }
        } else if owner == self.mission.house {
            self.reveal_radius(assets, center, radius)?;
        }
        Ok(())
    }

    /// Reveal the building sight.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `sight_at_visit` The sight at visit, if supplied.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn reveal_building_sight(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
        origin: Cell,
        sight_at_visit: Option<u8>,
    ) -> Result<(), LiveError> {
        if let Some((center, radius)) = Self::building_sight(assets, kind, origin) {
            self.reveal_for_house(assets, owner, center, sight_at_visit.unwrap_or(radius))?;
        }
        Ok(())
    }

    /// Reveal the radius.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `center` The center point of the affected area.
    /// - `radius` The distance from the center of the affected area.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn reveal_radius(
        &mut self,
        assets: &GameAssets,
        center: Cell,
        radius: u8,
    ) -> Result<(), LiveError> {
        if self.map.active(center) {
            for cell in WorldMap::radius_cells(center, radius) {
                self.reveal_hidden_cell(assets, cell)?;
            }
        }
        Ok(())
    }

    /// Each nested contact runs after marking the cell and before writing
    /// its shroud edges, so the next probe sees the resulting state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn reveal_hidden_cell(&mut self, assets: &GameAssets, c: Cell) -> Result<(), LiveError> {
        if self.map.at(c).revealed || !self.map.begin_reveal(c, &assets.world_rules) {
            return Ok(());
        }
        self.publish_map_contacts(assets)?;
        for neighbor in WorldMap::shroud_refresh_cells(c) {
            let exterior = self.map.at(neighbor).revealed && self.exterior_shroud_mark(neighbor);
            if let Some(overlay) =
                self.map
                    .plan_shroud_refresh(neighbor, &assets.world_rules, false, exterior)
            {
                self.publish_map_contacts(assets)?;
                if self.map.at(neighbor).overlay != overlay {
                    self.map.at_mut(neighbor).overlay = overlay;
                }
            }
        }
        Ok(())
    }

    /// The two rows of exterior probes sample every fourth type count
    /// (kinds 2, 6, ...) in each of the five stock houses. The north row
    /// samples structures from column zero; the south row samples fields
    /// from column 24. Only the same bit used by an in-map reveal matters.
    ///
    /// - `c` The relevant map cell.
    ///
    /// Returns whether the exterior shroud mark test or action succeeded.
    pub(super) fn exterior_shroud_mark(&self, c: Cell) -> bool {
        let x = usize::from(c.x);
        let kind = x % 8 * 4 + 2;
        match c.y {
            0 if x < 40 => {
                let counts = self.building_counts(House::ALL[x / 8]);
                counts.get(kind).is_some_and(|count| count & 8 != 0)
            }
            63 => Self::southern_field_tally_block(c.x).is_some_and(|(owner, first_kind)| {
                FieldKind::from_id(first_kind + 2)
                    .is_ok_and(|kind| self.owned_field_count(owner, kind) & 8 != 0)
            }),
            _ => false,
        }
    }

    /// Obtain the exterior shroud rows for the mission world.
    ///
    /// Returns the exterior shroud rows.
    pub(super) fn exterior_shroud_rows(&self) -> super::map::ShroudExterior {
        [0, 63].map(|y| std::array::from_fn(|x| self.exterior_shroud_mark(Cell { x: x as u8, y })))
    }
}

/// Field types that can trigger the enemy contact warning.
/// - `catalog` Unit and building definitions.
/// - `kind` Actor type.
/// Returns whether the unit type can trigger a warning.
pub(super) fn contact_eligible(catalog: &TypeCatalog, kind: usize) -> bool {
    kind != 25 && catalog.fields[kind].movement_flags & 0x8000 != 0
}
