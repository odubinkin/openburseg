//! Native mission state, initialized from named scenario and gameplay assets.
//! Time evolution and scripts are separate work.
mod actor_records;
mod initialization;
pub mod skirmish;
pub use actor_records::{ActorIter, ActorRecords};

pub mod allegiance;
pub mod allocation;
pub mod camera;
pub mod combat;
pub mod construction;
pub mod control;
pub mod economy;
pub mod geometry;
pub mod host;
pub mod live;
pub mod map;
pub mod motion;
pub mod palace;
pub mod radar;
pub mod refinery;
pub mod route;
pub mod rules;
pub mod scheduler;
pub mod scripts;
pub mod spice;
pub mod starport;
pub mod teams;
pub mod transport;
pub mod traversal;
pub mod visibility;
mod visual;
use crate::{
    assets::{AssetError, GameAssets, Result},
    battlefield::{animation::Footprint, BattlefieldAssets},
    catalog::{TypeCatalog, BUILDING_COUNT, FIELD_COUNT},
    emc::{Module, Program},
    mission::{
        BuildingKind, Cell, FieldKind, Heading, House, HouseSetup, MissionDefinition, Order, Setup,
        StructureMode, TeamSpawn,
    },
};
use economy::{initialize_houses, HouseState};
use geometry::Position;
use map::WorldMap;
use motion::MotionState;
use rules::WorldRules;
use scripts::ScriptContexts;
use std::collections::BTreeMap;

/// The unit ID used by the world module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, save_derive::Save)]
pub struct UnitId(usize);

/// The building ID used by the world module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, save_derive::Save)]
pub struct BuildingId(usize);

impl BuildingId {
    // Dormant constructor records are not positions in the building arena.
    /// First dormant used by building ID.
    const FIRST_DORMANT: usize = usize::MAX - (allocation::BUILD_ADMISSION_COUNT - 1);

    /// Obtain the dormant admission for the building ID.
    ///
    /// - `rank` The rank used by this operation.
    ///
    /// Returns the constructed building ID.
    fn dormant_admission(rank: usize) -> Self {
        debug_assert!(rank < allocation::BUILD_ADMISSION_COUNT);
        // Legacy saves assigned the highest 73 IDs to the original ranks.
        let offset = (rank + allocation::BUILD_ADMISSION_COUNT - allocation::LEGACY_BUILD_COUNT)
            % allocation::BUILD_ADMISSION_COUNT;
        Self(Self::FIRST_DORMANT + offset)
    }

    /// Obtain the dormant admission rank for the building ID.
    ///
    /// Returns the dormant admission rank if it is available.
    pub fn dormant_admission_rank(self) -> Option<usize> {
        let offset = self.0.checked_sub(Self::FIRST_DORMANT)?;
        Some((offset + allocation::LEGACY_BUILD_COUNT) % allocation::BUILD_ADMISSION_COUNT)
    }
}

/// The possible unit location values used by world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum UnitLocation {
    /// The deployed alternative for unit location.
    Deployed(Position),
    /// The reserve alternative for unit location.
    Reserve,
    /// A unit remains allocated while held by a facility.
    InBuilding(BuildingId),
    /// Allocated cargo with no independent map occupancy.
    InCarrier(UnitId),
    /// A surviving map marker may still read the last stored coordinate.
    Released(Position),
}

/// The unit used by the world module.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct Unit {
    /// The identifier of the object to find or update.
    pub id: UnitId,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The entity, resource, or operation type.
    pub kind: FieldKind,
    /// The location stored for this unit.
    pub location: UnitLocation,
    /// The health value to set or compare.
    pub health: u16,
    /// The motion stored for this unit.
    pub motion: MotionState,
    /// The order to assign or inspect.
    pub order: Order,
    /// Current owner may change without changing the permanent allocation owner.
    pub permanent_owner: House,
    /// The control timer stored for this unit.
    pub control_timer: u8,
    /// Source constructor random trait for class-one vehicles.
    pub birth_trait: bool,
    /// Source linked-field flag (scenario registration or route-rescue
    /// Carryall creation). `UNIT[27]` applies its speed reduction.
    pub scenario_linked: bool,
    /// The movement target associated with this unit, when present.
    pub movement_target: Option<traversal::Target>,
    /// The attack target associated with this unit, when present.
    pub attack_target: Option<traversal::Target>,
    /// The home associated with this unit, when present.
    pub home: Option<traversal::Target>,
    /// The spice stored for this unit.
    pub spice: spice::HarvesterState,
    /// The transport stored for this unit.
    pub transport: transport::TransportState,
    /// The combat stored for this unit.
    pub combat: combat::CombatState,
    /// Source animation selector, before directional frame resolution.
    pub animation_frame: u8,
    /// Animation delay on the clock that advances this unit.
    pub animation_delay: u16,
    /// Last published primary sprite; rendering cannot advance this state.
    pub sprite: crate::battlefield::sprites::FieldSprite,
    /// Constructor descriptor class is retained across ordinary frame refreshes.
    pub sprite_priority_class: u8,
    /// Construction-time rough-ground projection marker.
    pub sprite_rough_marker: bool,
    /// Whether air frame alternate applies to this unit.
    pub air_frame_alternate: bool,
}

impl Unit {
    /// Check the controlled condition for the unit.
    ///
    /// Returns whether the controlled test or action succeeded.
    pub fn controlled(&self) -> bool {
        self.control_timer != 0
    }
    /// Check the allocated condition for the unit.
    ///
    /// Returns whether the allocated test or action succeeded.
    pub fn allocated(&self) -> bool {
        !matches!(self.location, UnitLocation::Released(_))
    }
    /// Check the alive condition for the unit.
    ///
    /// Returns whether the alive test or action succeeded.
    pub fn alive(&self) -> bool {
        self.allocated() && self.health != 0 && !self.combat.dying
    }
    /// Obtain the heading for the unit.
    ///
    /// Returns the heading.
    pub fn heading(&self) -> Heading {
        self.motion.primary.current
    }
    /// Obtain the cell for the unit.
    ///
    /// Returns the cell if it is available.
    pub fn cell(&self) -> Option<Cell> {
        self.position()?.cell()
    }
    /// The script observes a retained coordinate even while a unit is
    /// inside a facility or waiting for a successful cargo deployment.
    /// This never implies physical map occupancy.
    ///
    /// Returns the script position.
    pub fn script_position(&self) -> geometry::Position {
        self.position()
            .or(self.transport.drop_candidate)
            .unwrap_or(geometry::Position::OFF_MAP)
    }
    /// Obtain the marker position for the unit.
    ///
    /// Returns the marker position.
    fn marker_position(&self) -> Position {
        match self.location {
            UnitLocation::Released(position) => position,
            _ => self.script_position(),
        }
    }
    /// Obtain the position for the unit.
    ///
    /// Returns the position if it is available.
    pub fn position(&self) -> Option<geometry::Position> {
        match self.location {
            UnitLocation::Deployed(position) => Some(position),
            UnitLocation::Reserve
            | UnitLocation::InBuilding(_)
            | UnitLocation::InCarrier(_)
            | UnitLocation::Released(_) => None,
        }
    }
}

/// The building used by the world module.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct Building {
    /// The identifier of the object to find or update.
    pub id: BuildingId,
    /// A remembered delivery destination can outlive its original building.
    admission: Option<usize>,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The entity, resource, or operation type.
    pub kind: BuildingKind,
    /// The origin relative to which coordinates are interpreted.
    pub origin: Cell,
    /// The footprint stored for this building.
    pub footprint: Vec<Cell>,
    /// The health value to set or compare.
    pub health: u16,
    /// The access stored for this building.
    pub access: traversal::BuildingAccess,
    /// The cargo status stored for this building.
    pub cargo_status: refinery::CargoStatus,
    /// Whether destroying applies to this building.
    pub destroying: bool,
    /// The construction stored for this building.
    pub construction: construction::BuildingState,
}

impl Building {
    /// Script identity exists from admission until final retirement.
    ///
    /// Returns whether the allocated test or action succeeded.
    pub fn allocated(&self) -> bool {
        !self.construction.released
    }

    /// A reserved construction product has no footprint or BUILD pass.
    ///
    /// Returns whether the placed test or action succeeded.
    pub fn placed(&self) -> bool {
        self.allocated() && !self.construction.deferred
    }

    /// Apply the prepend cargo operation to the building.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    fn prepend_cargo(&mut self, id: UnitId) {
        if let Some(previous) = self.access.occupant.replace(id) {
            self.construction.cargo_tail.insert(0, previous);
        }
    }

    /// Advance the cargo head.
    fn advance_cargo_head(&mut self) {
        self.access.occupant = if self.construction.cargo_tail.is_empty() {
            None
        } else {
            Some(self.construction.cargo_tail.remove(0))
        };
    }
}

/// The pending reinforcement used by the world module.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct PendingReinforcement {
    /// The slot index to inspect or use.
    pub slot: u8,
    /// Identifies the FIELD admission even after the issued actor retires.
    pub unit: UnitId,
    /// The location code stored for this pending reinforcement.
    pub location_code: u16,
    /// The remaining passes stored for this pending reinforcement.
    pub remaining_passes: u16,
    /// The interval passes stored for this pending reinforcement.
    pub interval_passes: u16,
    /// Whether repeat applies to this pending reinforcement.
    pub repeat: bool,
}

#[cfg(test)]
#[derive(Debug, Default)]
struct WorldCloneCount;

#[cfg(test)]
thread_local! {
    static WORLD_CLONES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
impl Clone for WorldCloneCount {
    fn clone(&self) -> Self {
        WORLD_CLONES.with(|count| count.set(count.get() + 1));
        Self
    }
}

/// Mission data shared across world transactions. Direct field reads borrow the
/// definition, while mutating a condition detaches it from earlier snapshots.
/// The save codec writes the inner definition without ownership metadata.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct WorldMission(std::sync::Arc<MissionDefinition>);

impl std::ops::Deref for WorldMission {
    /// Shared mission definition.
    type Target = MissionDefinition;

    /// Borrow the mission definition.
    ///
    /// Returns the current shared data.
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for WorldMission {
    /// Detach shared data before writing.
    ///
    /// Returns exclusive access to the mission definition.
    fn deref_mut(&mut self) -> &mut Self::Target {
        std::sync::Arc::make_mut(&mut self.0)
    }
}

impl PartialEq<MissionDefinition> for WorldMission {
    /// Compare mission contents.
    ///
    /// - `other` Unwrapped definition to compare.
    ///
    /// Returns whether both definitions match.
    fn eq(&self, other: &MissionDefinition) -> bool {
        self.0.as_ref() == other
    }
}

impl From<MissionDefinition> for WorldMission {
    /// Share a mission across world snapshots.
    ///
    /// - `mission` Definition to store.
    ///
    /// Returns the shared mission.
    fn from(mission: MissionDefinition) -> Self {
        Self(mission.into())
    }
}

#[derive(Debug, Default, Clone)]
struct StructureCounts {
    terrain: [[u16; allocation::TERRAIN_ADMISSION_COUNT]; 6],
    // Factory and barracks conversions preserve the original recorded type.
    adjustments: [[u16; BUILDING_COUNT]; 6],
}

impl crate::save::Save for StructureCounts {
    fn write(&self, out: &mut Vec<u8>) {
        self.terrain.write(out);
        self.adjustments.write(out);
    }

    fn read(input: &mut crate::save::Input<'_>) -> Option<Self> {
        if input.legacy_counts {
            let terrain = <[[u8; allocation::TERRAIN_ADMISSION_COUNT]; 6]>::read(input)?;
            let adjustments = <[[i8; BUILDING_COUNT]; 6]>::read(input)?;
            // A conversion stores +1 for the old kind and -1 for the new one.
            return Some(Self {
                terrain: terrain.map(|row| row.map(u16::from)),
                adjustments: adjustments.map(|row| row.map(|delta| delta as u16)),
            });
        }
        Some(Self {
            terrain: crate::save::Save::read(input)?,
            adjustments: crate::save::Save::read(input)?,
        })
    }
}

/// The world used by the world module.
#[derive(Debug, Clone, save_derive::Save)]
pub struct World {
    /// Bound before construction. Campaign saves always restore the default.
    #[transient]
    skirmish: Option<Box<skirmish::MatchRules>>,
    /// Counts copies in transaction tests without affecting the runtime layout.
    #[cfg(test)]
    #[transient]
    _clone_count: WorldCloneCount,
    /// The scenario definition or mission state to use.
    pub mission: WorldMission,
    /// The units stored for this mission world.
    units: ActorRecords<Unit>,
    /// The field allocations stored for this mission world.
    field_allocations: allocation::FieldAllocations,
    /// Oldest to newest field relation membership; relinking moves to the head.
    field_relation_order: Vec<UnitId>,
    /// The buildings stored for this mission world.
    buildings: ActorRecords<Building>,
    /// Logical first-free admissions, including the last owner/type of retired orders.
    map_admissions: allocation::MapAdmissions,
    /// BUILD walks admissions in constructor order. Terrain constructors can
    /// append the same admission more than once, independently of identity.
    build_roster: Vec<usize>,
    /// The terrain admissions stored for this mission world.
    terrain_admissions: [allocation::TerrainAdmission; allocation::TERRAIN_ADMISSION_COUNT],
    structure_counts: StructureCounts,
    /// Oldest to newest persistent map relation membership. Captures relink.
    building_relation_order: Vec<BuildingId>,
    /// The teams stored for this mission world.
    teams: Vec<TeamSpawn>,
    /// The team states stored for this mission world.
    team_states: Vec<teams::TeamState>,
    /// Owner AI activation latched by hostile ground contact.
    pub house_automation: [bool; 6],
    /// The visibility stored for this mission world.
    visibility: visibility::Visibility,
    /// The reinforcements stored for this mission world.
    reinforcements: Vec<PendingReinforcement>,
    /// Declared house settings, preserved independently of runtime values.
    pub house_setup: [Option<HouseSetup>; 6],
    // The most recent ordinary owner declaration selects the rival even
    // if that house is later pruned from the active roster.
    /// The rival house stored for this mission world.
    rival_house: House,
    /// The starport stock stored for this mission world.
    pub starport_stock: [Option<u16>; FIELD_COUNT],
    /// The starport stored for this mission world.
    pub starport: starport::StarportState,
    /// The map stored for this mission world.
    pub map: WorldMap,
    /// The houses stored for this mission world.
    pub houses: [HouseState; 6],
    /// The scripts stored for this mission world.
    pub scripts: ScriptContexts,
    /// Original income counters for the selected alliance and its opposition.
    pub spice_income: [u16; 2],
    /// Typed source sound requests awaiting logical dispatch.
    pub sound_cues: Vec<crate::audio::dispatch::Cue>,
    /// The combat statistics stored for this mission world.
    pub combat_statistics: combat::CombatStatistics,
    /// The impact cues stored for this mission world.
    pub impact_cues: Vec<combat::ImpactCue>,
    /// Source five independent priority slots; clearing one never shifts the others.
    pub rebuild_orders: [[Option<construction::RebuildOrder>; 5]; 6],
    /// Shared mutable credit floor used by HOUSE and refinery income.
    pub credit_floor: u32,
    /// The independently timed, resident low-credit notice.
    pub credit_warning: economy::CreditWarning,
    /// Whether radar active applies to this mission world.
    pub radar_active: bool,
    /// The radar stored for this mission world.
    pub radar: radar::RadarState,
    /// Player display preference, independent of the powered radar state.
    pub radar_enabled: bool,
    /// Source LOOKAROUND suppresses shroud drawing, not logical discovery.
    pub hide_shroud: bool,
    /// Source PLAYTESTER protects the selected house from ordinary damage.
    damage_protected: bool,
    /// The palace stored for this mission world.
    pub palace: palace::MissionPalace,
    /// The camera effects stored for this mission world.
    pub camera_effects: camera::CameraEffects,
    /// The current pointer sample can be changed by a southern blast.
    battlefield_cursor_y: Option<u16>,
    /// The battlefield grid pan associated with this mission world, when present.
    battlefield_grid_pan: Option<camera::GridPanState>,
    /// The last house chooser's display count survives scenario loads.
    house_chooser_ticks: u16,
    /// The selection marker associated with this mission world, when present.
    selection_marker: Option<(control::Selection, Position)>,
    /// The selection marker motion associated with this mission world, when present.
    selection_marker_motion: Option<UnitId>,
    /// Whether selection marker motion held applies to this mission world.
    selection_marker_motion_held: bool,
    /// The control mode stored for this mission world.
    control_mode: control::ControlMode,
    /// The control cells stored for this mission world.
    control_cells: control::ControlCells,
    // The selected command actor can die during a FIELD pass, when the
    // input handler is not running.
    /// The command unit associated with this mission world, when present.
    command_unit: Option<UnitId>,
    /// The command death selection associated with this mission world, when present.
    command_death_selection: Option<UnitId>,
    /// The indicator selection associated with this mission world, when present.
    indicator_selection: Option<BuildingId>,
    // The scenario's last successfully created player yard is remembered
    // for foreign-selection restoration, without selecting it on entry.
    /// The initial previous building associated with this mission world, when present.
    initial_previous_building: Option<BuildingId>,
}

// The original allocation limits are gameplay-visible and shared across
// houses. No original slot numbers, record layout, or pointers are used here.
/// The possible category values used by world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
enum Category {
    /// The aircraft alternative for category.
    Aircraft,
    /// The frigate alternative for category.
    Frigate,
    /// The projectile alternative for category.
    Projectile,
    /// The worm alternative for category.
    Worm,
    /// The saboteur alternative for category.
    Saboteur,
    /// The ground alternative for category.
    Ground,
}

impl Category {
    /// All used by category.
    const ALL: [Self; 6] = [
        Self::Aircraft,
        Self::Frigate,
        Self::Projectile,
        Self::Worm,
        Self::Saboteur,
        Self::Ground,
    ];
    /// Obtain the for kind for the category.
    ///
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the constructed category.
    fn for_kind(kind: FieldKind) -> Self {
        match kind.id() {
            0 | 1 => Self::Aircraft,
            26 => Self::Frigate,
            18..=24 => Self::Projectile,
            25 => Self::Worm,
            6 => Self::Saboteur,
            _ => Self::Ground,
        }
    }

    /// Compute the first logical script rank for this category.
    ///
    /// Returns the offset implied by the preceding gameplay quotas.
    fn admission_offset(self) -> usize {
        Self::ALL[..self as usize]
            .iter()
            .map(|category| category.capacity())
            .sum()
    }

    /// Identify the category and its local rank for a script admission index.
    ///
    /// - `index` The global FIELD admission index.
    ///
    /// Returns the category and local rank if the index is valid.
    fn from_admission_index(mut index: usize) -> Option<(Self, usize)> {
        for category in Self::ALL {
            let capacity = category.capacity();
            if index < capacity {
                return Some((category, index));
            }
            index -= capacity;
        }
        None
    }

    /// Obtain the capacity for the category.
    ///
    /// Returns the capacity.
    fn capacity(self) -> usize {
        match self {
            Self::Aircraft => 11,
            Self::Frigate | Self::Saboteur => 1,
            Self::Projectile => 10,
            Self::Worm => 2,
            Self::Ground => 77,
        }
    }
}

/// Obtain the invalid for the world.
///
/// - `reason` Cause recorded in the error or status report.
///
/// Returns the invalid.
fn invalid(reason: &str) -> AssetError {
    AssetError::invalid(format!("world: {reason}"))
}

/// Obtain the cells for the world.
///
/// - `origin` The origin relative to which coordinates are interpreted.
/// - `shape` The shape used by this operation.
///
/// Returns the resulting collection of `Cell` records, or an error if the operation cannot complete.
fn cells(origin: Cell, shape: &Footprint) -> Result<Vec<Cell>> {
    shape
        .cells
        .iter()
        .map(|&(x, y)| {
            Cell::new(
                origin
                    .x
                    .checked_add(x)
                    .ok_or_else(|| invalid("footprint overflow"))?,
                origin
                    .y
                    .checked_add(y)
                    .ok_or_else(|| invalid("footprint overflow"))?,
            )
        })
        .collect()
}

impl World {
    /// Obtain the units for the mission world.
    ///
    /// Returns the units.
    pub fn units(&self) -> &ActorRecords<Unit> {
        &self.units
    }
    /// Stable identity history, including reserved and retired records.
    ///
    /// Returns the buildings.
    pub fn buildings(&self) -> &ActorRecords<Building> {
        &self.buildings
    }
    /// Walk the live field relation group newest-first, including relinked
    /// actors in their new head position rather than their allocation order.
    ///
    /// - `rules` The world rules that govern this operation.
    /// - `related` Whether related applies to this operation.
    ///
    /// Returns an iterator over related fields.
    pub fn related_fields<'a>(
        &'a self,
        rules: &'a WorldRules,
        related: bool,
    ) -> impl Iterator<Item = &'a Unit> + 'a {
        self.field_relation_order
            .iter()
            .rev()
            .filter_map(|&id| self.unit(id))
            .filter(move |u| {
                rules.related(self.mission.house, u.owner, self.mission.house) == related
            })
    }
    /// 020654/020664 and 0206DA/0206E8: the allocated relation group,
    /// newest first. A general structure joins at order acceptance,
    /// not placement. Each consumer applies its own placed/status gate.
    /// Dedicated terrain records never enter this relation.
    ///
    /// - `rules` The world rules that govern this operation.
    /// - `related` Whether related applies to this operation.
    ///
    /// Returns an iterator over related buildings.
    pub fn related_buildings<'a>(
        &'a self,
        rules: &'a WorldRules,
        related: bool,
    ) -> impl Iterator<Item = &'a Building> + 'a {
        self.building_relation_order
            .iter()
            .rev()
            .filter_map(|&id| self.allocated_building(id))
            .filter(move |b| {
                rules.related(self.mission.house, b.owner, self.mission.house) == related
            })
    }
    /// Physical building, including the destruction interval before demolition.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the building if it is available.
    pub fn building(&self, id: BuildingId) -> Option<&Building> {
        self.buildings.get(id.0).filter(|b| b.placed())
    }
    /// Allocated map identity, including a not-yet-placed yard product.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the allocated building if it is available.
    pub fn allocated_building(&self, id: BuildingId) -> Option<&Building> {
        self.buildings.get(id.0).filter(|b| b.allocated())
    }
    /// Obtain the teams for the mission world.
    ///
    /// Returns the teams.
    pub fn teams(&self) -> &[TeamSpawn] {
        &self.teams
    }
    /// Obtain the reinforcements for the mission world.
    ///
    /// Returns the reinforcements.
    pub fn reinforcements(&self) -> &[PendingReinforcement] {
        &self.reinforcements
    }
    /// Obtain the unit for the mission world.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the unit if it is available.
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.issued_unit(id).filter(|u| u.allocated())
    }

    /// This identity still exists for script readback after its slot
    /// is retired. A replacement actor receives a different identity.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns the issued unit if it is available.
    fn issued_unit(&self, id: UnitId) -> Option<&Unit> {
        self.units.get(id.0)
    }

    /// Terrain queries that read occupant metadata can still see it while
    /// the marker's admission is vacant.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the field marker actor if it is available.
    fn field_marker_actor(&self, cell: Cell) -> Option<&Unit> {
        self.issued_unit(self.map.field_at(cell)?)
    }

    /// Obtain the field marker metadata for the mission world.
    ///
    /// - `marker` The marker used by this operation.
    ///
    /// Returns the field marker metadata if it is available.
    fn field_marker_metadata(&self, marker: map::FieldMarker) -> Option<(House, FieldKind)> {
        match marker {
            map::FieldMarker::Issued(id) => self.issued_unit(id).map(|u| (u.owner, u.kind)),
            // Reset admissions retain the default Harkonnen Carryall
            // metadata, independently of which allocation category owns them.
            map::FieldMarker::Unissued(_) => Some((
                House::Harkonnen,
                FieldKind::from_id(0).expect("default FIELD kind"),
            )),
        }
    }

    /// Reset FIELD metadata has a zero target ordinal. Encoding it can
    /// address the first live admission, not the unissued registration.
    ///
    /// Returns the unissued field target if it is available.
    fn unissued_field_target(&self) -> Option<UnitId> {
        self.field_allocations
            .retained_field_at_index(0)
            .filter(|&id| self.script_target_exists(traversal::Target::Unit(id)))
    }

    /// Obtain the field marker owner for the mission world.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the field marker owner if it is available.
    fn field_marker_owner(&self, cell: Cell) -> Option<House> {
        self.field_marker_metadata(self.map.at(cell).field_marker()?)
            .map(|(owner, _)| owner)
    }

    /// Obtain the field marker position for the mission world.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the field marker position if it is available.
    fn field_marker_position(&self, cell: Cell) -> Option<Position> {
        match self.map.at(cell).field_marker()? {
            map::FieldMarker::Issued(id) => self.issued_unit(id).map(Unit::marker_position),
            map::FieldMarker::Unissued(_) => Some(Position::default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_field_catalogue_fails_during_world_initialization() {
        let mut assets = crate::test_fixtures::assets();
        let mission = MissionDefinition::from_assets(&assets, House::Atreides, 1).unwrap();
        assets.catalog.fields.clear();
        let result = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        );
        assert_eq!(
            result.err().unwrap().to_string(),
            "world: missing field type"
        );
    }

    #[test]
    fn gameplay_capacities_are_shared_by_category() {
        let cap = |id| Category::for_kind(FieldKind::from_id(id).unwrap()).capacity();
        assert_eq!((cap(0), cap(1), cap(26)), (11, 11, 1));
        assert_eq!((cap(18), cap(24), cap(25), cap(6)), (10, 10, 2, 1));
        assert_eq!((cap(2), cap(17)), (77, 77));
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn stock_world_rosters_and_reserve_links() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let assets = GameAssets::load(root).unwrap();
        let mut counts = [0usize; 4];
        for house in [House::Atreides, House::Harkonnen, House::Ordos] {
            for stage in 1..=9 {
                let world = World::from_assets(&assets, house, stage).unwrap();
                counts[0] += world.units().len();
                counts[1] += world.buildings().len();
                counts[2] += world.teams().len();
                counts[3] += world.reinforcements().len();
                assert!(world.house_setup[house.id()].unwrap().human);
                assert!(world
                    .buildings()
                    .iter()
                    .all(|b| !b.kind.is_terrain() && b.footprint.contains(&b.origin)));
                for r in world.reinforcements() {
                    let unit = world.unit(r.unit).unwrap();
                    assert_eq!(unit.location, UnitLocation::Reserve);
                    assert!(r.remaining_passes > 0);
                    assert_eq!(r.remaining_passes, r.interval_passes);
                }
            }
        }
        assert_eq!(counts, [770, 520, 142, 143]);
    }
}

#[cfg(test)]
mod network_tests;
