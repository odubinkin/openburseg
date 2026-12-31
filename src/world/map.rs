//! Native stock scenario terrain initialization and local visibility updates.
//! Cells are logical coordinates, and occupant references are typed entity IDs.
mod construction;
mod registration;
mod shroud;

use super::{
    allocation::FieldAllocations, geometry::Direction, rules::WorldRules, Building, BuildingId,
    Unit, UnitId,
};
use crate::{
    assets::{AssetError, Result},
    battlefield::{animation::Footprint, BattlefieldAssets},
    catalog::TypeCatalog,
    mission::{Cell, House, MissionDefinition, Region, Setup, StructureSpawn},
    save::Save,
};
use std::{collections::BTreeMap, sync::Arc};

mod effects;
mod spice;
use effects::SpriteResidency;
pub use effects::{MissionSprite, SpriteAnimation};
pub(super) use spice::packed_neighbor;

/// Side used by map.
pub const SIDE: usize = 64;
/// Cell count used to bound this operation.
pub const CELL_COUNT: usize = SIDE * SIDE;
/// Type alias for the shroud exterior used by map.
pub(super) type ShroudExterior = [[bool; SIDE]; 2];
/// Concurrent animation load allowed to trigger construction terrain edits.
const TERRAIN_ANIMATION_LIMIT: usize = 163;

/// The two registration classes share a logical admission when both are
/// present. Clearing one class can leave the other without a target.
/// Ordinary single-class registrations continue to use stable typed IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
enum SharedRegistration {
    /// The both alternative for shared registration.
    Both(usize),
    /// The both without target alternative for shared registration.
    BothWithoutTarget,
    /// The building at admission alternative for shared registration.
    BuildingAtAdmission(usize),
    /// The field without target alternative for shared registration.
    FieldWithoutTarget,
    /// The building without target alternative for shared registration.
    BuildingWithoutTarget,
    /// MCV refusal can leave an admission index with neither class set.
    IndexWithoutClass(usize),
}

/// A logical FIELD registration can refer to a previously issued identity or
/// an admission that has never been occupied. Neither implies a live actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, save_derive::Save)]
pub(super) enum FieldMarker {
    /// The issued alternative for field marker.
    Issued(UnitId),
    /// The unissued alternative for field marker.
    Unissued(usize),
}

/// The terrain cell used by the map module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct TerrainCell {
    /// The ground stored for this terrain cell.
    pub ground: u16,
    /// The overlay stored for this terrain cell.
    pub overlay: u8,
    /// Whether revealed applies to this terrain cell.
    pub revealed: bool,
    /// Set only by constructed terrain and building footprints.
    pub owner: Option<House>,
    /// The structure to inspect or update.
    pub building: Option<BuildingId>,
    /// Ground registration marker. A marker outside the unregister footprint
    /// can remain after its actor is detached or released.
    pub unit: Option<UnitId>,
    /// The shared associated with this terrain cell, when present.
    shared: Option<SharedRegistration>,
}

impl TerrainCell {
    /// Obtain the unoccupied for the terrain cell.
    ///
    /// - `ground` The ground used by this operation.
    /// - `overlay` The overlay used by this operation.
    /// - `revealed` Whether revealed applies to this operation.
    ///
    /// Returns the constructed terrain cell.
    pub fn unoccupied(ground: u16, overlay: u8, revealed: bool) -> Self {
        Self {
            ground,
            overlay,
            revealed,
            owner: None,
            building: None,
            unit: None,
            shared: None,
        }
    }

    /// Check whether the terrain cell has field registration.
    ///
    /// Returns true when the terrain cell has field registration.
    pub fn has_field_registration(&self) -> bool {
        self.unit.is_some()
            || matches!(
                self.shared,
                Some(
                    SharedRegistration::Both(_)
                        | SharedRegistration::BothWithoutTarget
                        | SharedRegistration::FieldWithoutTarget
                )
            )
    }

    /// Check whether the terrain cell has building registration.
    ///
    /// Returns true when the terrain cell has building registration.
    pub fn has_building_registration(&self) -> bool {
        self.building.is_some()
            || matches!(
                self.shared,
                Some(
                    SharedRegistration::Both(_)
                        | SharedRegistration::BothWithoutTarget
                        | SharedRegistration::BuildingAtAdmission(_)
                        | SharedRegistration::BuildingWithoutTarget
                )
            )
    }

    /// Obtain the field marker for the terrain cell.
    ///
    /// Returns the field marker if it is available.
    pub(super) fn field_marker(&self) -> Option<FieldMarker> {
        self.unit
            .map(FieldMarker::Issued)
            .or_else(|| match self.shared {
                Some(SharedRegistration::Both(rank)) => Some(FieldMarker::Unissued(rank)),
                _ => None,
            })
    }

    /// Obtain the shared admission for the terrain cell.
    ///
    /// Returns the shared admission if it is available.
    pub(super) fn shared_admission(&self) -> Option<usize> {
        match self.shared {
            Some(
                SharedRegistration::Both(rank) | SharedRegistration::BuildingAtAdmission(rank),
            ) => Some(rank),
            _ => None,
        }
    }

    /// A registration can name a seat even before any entity has occupied it.
    ///
    /// Returns true when the terrain cell has field object.
    pub fn has_field_object(&self) -> bool {
        self.unit.is_some() || matches!(self.shared, Some(SharedRegistration::Both(_)))
    }

    /// Check whether the terrain cell has building object.
    ///
    /// Returns true when the terrain cell has building object.
    pub fn has_building_object(&self) -> bool {
        // General construction admissions plus the three terrain products.
        self.building.is_some()
            || matches!(self.shared, Some(SharedRegistration::Both(rank) | SharedRegistration::BuildingAtAdmission(rank)) if rank < super::allocation::BUILD_ADMISSION_COUNT)
    }

    /// Resource searches test the index independently of the class flags.
    ///
    /// Returns true when the terrain cell has registration target.
    pub fn has_registration_target(&self) -> bool {
        self.unit.is_some()
            || self.building.is_some()
            || matches!(
                self.shared,
                Some(
                    SharedRegistration::Both(_)
                        | SharedRegistration::BuildingAtAdmission(_)
                        | SharedRegistration::IndexWithoutClass(_)
                )
            )
    }

    /// Obtain the registration index without class for the terrain cell.
    ///
    /// Returns the registration index without class if it is available.
    pub(super) fn registration_index_without_class(&self) -> Option<usize> {
        match self.shared {
            Some(SharedRegistration::IndexWithoutClass(rank)) => Some(rank),
            _ => None,
        }
    }

    /// Combined lookup gives FIELD precedence. Do not fall back to BUILD
    /// when the FIELD class is present but its target is absent.
    ///
    /// Returns true when the terrain cell has registered object.
    pub fn has_registered_object(&self) -> bool {
        if self.has_field_registration() {
            self.has_field_object()
        } else {
            self.has_building_object()
        }
    }

    /// Clear the shared target.
    pub(super) fn clear_shared_target(&mut self) {
        self.shared = match (
            self.has_field_registration(),
            self.has_building_registration(),
        ) {
            (true, true) => Some(SharedRegistration::BothWithoutTarget),
            (true, false) => Some(SharedRegistration::FieldWithoutTarget),
            (false, true) => Some(SharedRegistration::BuildingWithoutTarget),
            (false, false) => None,
        };
        self.unit = None;
        self.building = None;
    }

    /// Clear the field registration.
    fn clear_field_registration(&mut self) {
        self.shared = self
            .has_building_registration()
            .then_some(SharedRegistration::BuildingWithoutTarget);
        self.unit = None;
        self.building = None;
    }

    /// Clear the building registration.
    fn clear_building_registration(&mut self) {
        self.shared = self
            .has_field_registration()
            .then_some(SharedRegistration::FieldWithoutTarget);
        self.unit = None;
        self.building = None;
    }

    /// The reveal mark and the current overlay are independent. A marked
    /// cell still carrying a shroud tile is not exposed.
    ///
    /// - `rules` The world rules that govern this operation.
    ///
    /// Returns true when the terrain cell is exposed.
    pub fn is_exposed(&self, rules: &WorldRules) -> bool {
        self.revealed && !(rules.fog[0]..=rules.fog[15]).contains(&self.overlay)
    }
}

/// Ordered observations emitted by source tile mutation and edge refresh.
/// Capture typed occupant identities at the time of the map operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub(super) enum MapContact {
    /// The field alternative for map contact.
    Field(FieldMarker),
    // Resolve the structure after the FIELD callback, which may have
    // changed the registration via a nested order/link update.
    /// The building at alternative for map contact.
    BuildingAt(Cell),
}

/// The world map used by the map module.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct WorldMap {
    /// The region stored for this world map.
    pub region: Region,
    /// The construction animations stored for this world map.
    construction_animations: Vec<ConstructionAnimation>,
    /// The sprite animations stored for this world map.
    sprite_animations: Vec<SpriteAnimation>,
    /// The next sprite animation stored for this world map.
    next_sprite_animation: u64,
    /// The sprite residency stored for this world map.
    sprite_residency: SpriteResidency,
    /// The periodic tiles stored for this world map.
    periodic_tiles: [PeriodicTiles; 2],
    /// Marker display ticks on the clock that advances this world map.
    marker_display_ticks: u64,
    /// Whether marker base image applies to this world map.
    marker_base_image: bool,
    /// The owner marker revision stored for this world map.
    owner_marker_revision: u64,
    /// The owner marker stamps stored for this world map.
    owner_marker_stamps: BTreeMap<Cell, OwnerMarkerStamp>,
    /// The pending contacts stored for this world map.
    pending_contacts: Vec<MapContact>,
    #[cfg(test)]
    #[transient]
    replay_contacts: Option<Vec<MapContact>>,
    /// Legacy save field for retired display-only terrain writes.
    retired_terrain_writes: RetiredTerrainWrites,
    /// The terrain cells, shared until a transaction changes them.
    cells: Arc<Vec<TerrainCell>>,
    /// The restoration layer, shared independently of the live terrain.
    original_ground: Arc<Vec<u8>>,
}

/// Saved layout of an old display-only edge redraw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
struct EdgeImpactRedraw {
    /// The map cell to inspect or update.
    pub cell: Cell,
    /// The previous stored for this edge impact redraw.
    pub previous: (u16, u8),
    /// The replacement stored for this edge impact redraw.
    pub replacement: (u16, u8),
}

/// Saved variants of the old queue of display-only terrain writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
enum TerrainDisplayChange {
    /// The edge impact alternative for terrain display change.
    EdgeImpact(EdgeImpactRedraw),
    /// The ground restored alternative for terrain display change.
    GroundRestored {
        /// The map cell to inspect or update.
        cell: Cell,
        /// The previous stored for this ground restored.
        previous: u16,
        /// The restored stored for this ground restored.
        restored: u16,
        /// The overlay stored for this ground restored.
        overlay: u8,
    },
}

/// Retain the queue's save slot while discarding legacy paints on restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RetiredTerrainWrites;

impl Save for RetiredTerrainWrites {
    /// Encode the legacy slot as an empty sequence.
    /// - `out` Snapshot bytes in schema order.
    fn write(&self, out: &mut Vec<u8>) {
        0usize.write(out);
    }

    /// Consume the old records without preserving their view-dependent paints.
    /// - `input` Unread snapshot bytes.
    ///
    /// Returns the marker for a valid legacy slot.
    fn read(input: &mut crate::save::Input<'_>) -> Option<Self> {
        let len = usize::read(input)?;
        if len > input.bytes.len() {
            return None;
        }
        for _ in 0..len {
            TerrainDisplayChange::read(input)?;
        }
        Some(Self)
    }
}

/// A marker admitted by the building clock. A replaced overlay ends its lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub(crate) struct OwnerMarkerStamp {
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The revision stored for this owner marker stamp.
    pub revision: u64,
    /// The ground stored for this owner marker stamp.
    ground: u16,
}

/// Independent B028/AFCA image-bank clocks. The initial image is the
/// static atlas until the first observed source timer expiration.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
struct PeriodicTiles {
    /// The remaining stored for this periodic tiles.
    remaining: i16,
    /// The phase associated with this periodic tiles, when present.
    phase: Option<usize>,
}
impl PeriodicTiles {
    /// Number of ticks between animation changes.
    const INTERVAL: i16 = 10;

    /// Seek the campaign bank at one observation per match tick, including
    /// after snapshot installation or a backwards replay seek.
    /// - `tick` Logical simulation tick.
    /// Returns the animation bank at the given tick.
    fn at_tick(tick: u64) -> Self {
        let mut bank = Self::default();
        if tick != 0 {
            let elapsed = (tick - 1) % (3 * Self::INTERVAL as u64);
            bank.advance(1);
            for _ in 0..elapsed {
                bank.advance(1);
            }
        }
        bank
    }

    /// Advance the periodic tiles.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    fn advance(&mut self, elapsed: u16) {
        let old = self.remaining;
        self.remaining = old.wrapping_sub(elapsed as i16);
        if old <= elapsed as i16 {
            self.remaining = Self::INTERVAL;
            self.phase = Some(match self.phase {
                Some(1) => 0,
                Some(2) => 1,
                _ => 2,
            });
        }
    }
}

/// The construction animation used by the map module.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
struct ConstructionAnimation {
    /// The origin relative to which coordinates are interpreted.
    origin: Cell,
    /// The footprint stored for this construction animation.
    footprint: Vec<Cell>,
    /// The clip stored for this construction animation.
    clip: usize,
    /// The next frame stored for this construction animation.
    next_frame: usize,
    /// The remaining stored for this construction animation.
    remaining: i16,
}

/// Obtain the invalid for the map.
///
/// - `reason` Cause recorded in the error or status report.
///
/// Returns the invalid.
fn invalid(reason: &str) -> AssetError {
    AssetError::invalid(format!("world map: {reason}"))
}
/// Obtain the cell for the map.
///
/// - `x` The horizontal coordinate.
/// - `y` The vertical coordinate.
///
/// Returns the cell if it is available.
fn cell(x: i32, y: i32) -> Option<Cell> {
    ((0..SIDE as i32).contains(&x) && (0..SIDE as i32).contains(&y)).then_some(Cell {
        x: x as u8,
        y: y as u8,
    })
}
/// Obtain the offset for the map.
///
/// - `c` The relevant map cell.
/// - `dx` The horizontal displacement.
/// - `dy` The vertical displacement.
///
/// Returns the offset if it is available.
fn offset(c: Cell, dx: i32, dy: i32) -> Option<Cell> {
    cell(i32::from(c.x) + dx, i32::from(c.y) + dy)
}
/// Wall adjacency follows the linear terrain grid, including connections
/// across row boundaries. Cells outside the logical map do not exist.
///
/// - `c` The relevant map cell.
///
/// Returns the wall neighbors values in the order shown by the signature.
fn wall_neighbors(c: Cell) -> [Option<Cell>; 4] {
    Direction::CARDINAL.map(|direction| packed_neighbor(c, direction.packed_step(SIDE as i16)))
}
/// Original rounded distance in cells: max + one half of min, rounded up
/// at a half-cell. This is a gameplay metric, not Euclidean distance.
///
/// - `a` The relevant map cell.
/// - `b` The relevant map cell.
///
/// Returns the tile distance.
pub fn tile_distance(a: Cell, b: Cell) -> u16 {
    let dx = u16::from(a.x.abs_diff(b.x));
    let dy = u16::from(a.y.abs_diff(b.y));
    dx.max(dy) + dx.min(dy).div_ceil(2)
}
impl WorldMap {
    /// Restore visual clocks independently of rendering frequency. Construction
    /// tiles themselves come from the authority and must not be repainted here.
    /// - `tick` Logical simulation tick.
    pub(super) fn seek_seat_display(&mut self, tick: u64) {
        self.periodic_tiles = [PeriodicTiles::at_tick(tick); 2];
        self.marker_display_ticks = tick;
        self.marker_base_image = false;
        self.owner_marker_stamps.clear();
        self.owner_marker_revision = 0;
    }

    /// Obtain the cells for the world map.
    ///
    /// Returns the cells.
    pub fn cells(&self) -> &[TerrainCell] {
        &self.cells
    }

    /// Paint the owner marker.
    ///
    /// - `cell` The map cell to inspect or update.
    /// - `owner` The house that owns or controls the entity.
    pub(super) fn paint_owner_marker(&mut self, cell: Cell, owner: House) {
        let tile = self.at_mut(cell);
        tile.overlay = 22 + owner.id() as u8;
        let ground = tile.ground;
        self.owner_marker_revision += 1;
        self.owner_marker_stamps.insert(
            cell,
            OwnerMarkerStamp {
                owner,
                revision: self.owner_marker_revision,
                ground,
            },
        );
    }

    /// Obtain the owner marker stamp for the world map.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the owner marker stamp if it is available.
    pub(crate) fn owner_marker_stamp(&self, cell: Cell) -> Option<OwnerMarkerStamp> {
        let stamp = *self.owner_marker_stamps.get(&cell)?;
        let tile = self.at(cell);
        (tile.ground == stamp.ground && tile.overlay == 22 + stamp.owner.id() as u8)
            .then_some(stamp)
    }

    /// Obtain the at for the world map.
    ///
    /// - `c` The relevant map cell.
    ///
    /// Returns the at.
    pub fn at(&self, c: Cell) -> &TerrainCell {
        &self.cells[c.index()]
    }

    /// Independent logical cell selectors. Source field and structure
    /// lookups test separate occupancy classes; the combined selector
    /// gives the field class priority. Allocation/status checks belong
    /// to the consumer, not to this occupancy lookup.
    ///
    /// - `c` The relevant map cell.
    ///
    /// Returns the field at if it is available.
    pub fn field_at(&self, c: Cell) -> Option<UnitId> {
        (c.x < SIDE as u8 && c.y < SIDE as u8)
            .then(|| self.at(c).unit)
            .flatten()
    }

    /// Obtain the building at for the world map.
    ///
    /// - `c` The relevant map cell.
    ///
    /// Returns the building at if it is available.
    pub fn building_at(&self, c: Cell) -> Option<BuildingId> {
        (c.x < SIDE as u8 && c.y < SIDE as u8)
            .then(|| self.at(c).building)
            .flatten()
    }

    /// Obtain the object at for the world map.
    ///
    /// - `c` The relevant map cell.
    ///
    /// Returns the object at if it is available.
    pub fn object_at(&self, c: Cell) -> Option<super::traversal::Target> {
        use super::traversal::Target;
        if c.x >= SIDE as u8 || c.y >= SIDE as u8 {
            return None;
        }
        let tile = self.at(c);
        if tile.has_field_registration() {
            tile.unit.map(Target::Unit)
        } else {
            tile.building.map(Target::Building)
        }
    }

    /// Obtain the at mut for the world map.
    ///
    /// - `c` The relevant map cell.
    ///
    /// Returns the at mut.
    pub(super) fn at_mut(&mut self, c: Cell) -> &mut TerrainCell {
        &mut Arc::make_mut(&mut self.cells)[c.index()]
    }

    /// Whether the ordered visibility drain has work to commit.
    ///
    /// Returns whether any contact events await processing.
    pub(super) fn has_pending_contacts(&self) -> bool {
        !self.pending_contacts.is_empty()
    }

    /// Take the contacts.
    ///
    /// Returns the collection of contacts.
    pub(super) fn take_contacts(&mut self) -> Vec<MapContact> {
        let contacts = std::mem::take(&mut self.pending_contacts);
        #[cfg(test)]
        if let Some(trace) = &mut self.replay_contacts {
            trace.extend(&contacts);
        }
        contacts
    }

    #[cfg(test)]
    pub(super) fn trace_replay_contacts(&mut self) {
        self.replay_contacts = Some(Vec::new());
    }

    #[cfg(test)]
    pub(super) fn take_replay_contacts(&mut self) -> Vec<MapContact> {
        std::mem::take(self.replay_contacts.as_mut().unwrap())
    }

    /// Check the active condition for the world map.
    ///
    /// - `c` The relevant map cell.
    ///
    /// Returns whether the active test or action succeeded.
    pub fn active(&self, c: Cell) -> bool {
        let margin = match self.region {
            Region::Full => 1,
            Region::Centered => 16,
        };
        let limit = 64 - margin;
        c.x >= margin && c.y >= margin && c.x < limit && c.y < limit
    }

    /// Restore the shadow cell.
    ///
    /// - `cell` The map cell to inspect or update.
    pub(super) fn restore_shadow_cell(&mut self, cell: Cell) {
        self.at_mut(cell).ground = u16::from(self.original_ground[cell.index()]);
    }
    /// Apply the break wall operation to the world map.
    ///
    /// - `c` The relevant map cell.
    /// - `rules` The world rules that govern this operation.
    pub(super) fn break_wall(&mut self, c: Cell, rules: &WorldRules) {
        let t = self.at_mut(c);
        t.ground = rules.wall_base;
        t.owner = None;
        t.unit = None;
        t.building = None;
        t.shared = None;
    }
    /// Apply the crater operation to the world map.
    ///
    /// - `c` The relevant map cell.
    /// - `class` The class used by this operation.
    /// - `rng` The random number generator from which to draw.
    pub(super) fn crater(&mut self, c: Cell, class: i8, rng: &mut super::scripts::GameRandom) {
        let overlay = self.at(c).overlay;
        let next = match overlay {
            1..=4 | 7..=10 => overlay + 2,
            5 | 6 | 11 | 12 => return,
            _ => {
                if matches!(class, 4 | 5) {
                    1 + (rng.next_byte() & 1)
                } else {
                    7 + (rng.next_byte() & 1)
                }
            }
        };
        self.at_mut(c).overlay = next;
    }

    /// Obtain the original ground for the world map.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the original ground.
    pub fn original_ground(&self, cell: Cell) -> u8 {
        self.original_ground[cell.index()]
    }

    /// Restore the patch.
    ///
    /// - `cell` The map cell to inspect or update.
    /// - `rules` The world rules that govern this operation.
    ///
    /// Returns whether the patch test or action succeeded.
    pub(super) fn restore_patch(&mut self, cell: Cell, rules: &WorldRules) -> bool {
        if self.at(cell).ground != rules.ground_patch {
            return false;
        }
        self.restore_shadow_cell(cell);
        true
    }

    /// Construct the world map from the supplied template.
    ///
    /// - `mission` The scenario definition or mission state to use.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub(super) fn from_template(
        mission: &MissionDefinition,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
    ) -> Result<Self> {
        let template = battlefield
            .map(usize::from(mission.map_id))
            .ok_or_else(|| invalid("missing map template"))?;
        Self::from_cells(mission, rules, template)
    }

    /// Build a world map from explicitly supplied terrain cells.
    ///
    /// - `mission` mission that supplies the active region.
    /// - `rules` rules used to initialize terrain metadata.
    /// - `template` original cell layout to apply.
    ///
    /// Returns the prepared map or an error if the template dimensions are invalid.
    pub(super) fn from_cells(
        mission: &MissionDefinition,
        rules: &WorldRules,
        template: &crate::battlefield::MapTemplate,
    ) -> Result<Self> {
        if !matches!(template.side, 32 | 64)
            || template.cells.len() != template.side * template.side
        {
            return Err(invalid("map template bounds"));
        }
        let mut ground = [0u8; CELL_COUNT];
        template.apply(&mut ground);
        Ok(Self {
            region: mission.region,
            construction_animations: Vec::new(),
            sprite_animations: Vec::new(),
            next_sprite_animation: 0,
            sprite_residency: Default::default(),
            periodic_tiles: Default::default(),
            marker_display_ticks: 0,
            marker_base_image: false,
            owner_marker_revision: 0,
            owner_marker_stamps: BTreeMap::new(),
            pending_contacts: Vec::new(),
            #[cfg(test)]
            replay_contacts: None,
            retired_terrain_writes: RetiredTerrainWrites,
            original_ground: Arc::new(ground.to_vec()),
            cells: Arc::new(
                ground
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let margin = usize::from(mission.region.margin());
                        let end = SIDE - margin;
                        let in_template = (margin..end).contains(&(i % SIDE))
                            && (margin..end).contains(&(i / SIDE));
                        TerrainCell {
                            ground: u16::from(v),
                            overlay: if in_template { rules.fog[15] } else { 0 },
                            revealed: false,
                            owner: None,
                            building: None,
                            unit: None,
                            shared: None,
                        }
                    })
                    .collect(),
            ),
        })
    }

    /// Initialize the world map.
    ///
    /// - `mission` The scenario definition or mission state to use.
    /// - `fields_in_slot_order` The fields in slot order used by this operation.
    /// - `buildings` The buildings used by this operation.
    /// - `catalog` The catalog of field and structure types.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    /// - `exterior` The exterior used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn initialize<'a>(
        &mut self,
        mission: &MissionDefinition,
        fields_in_slot_order: impl Iterator<Item = &'a Unit>,
        buildings: impl IntoIterator<Item = &'a Building>,
        catalog: &TypeCatalog,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
        exterior: &ShroudExterior,
    ) -> Result<()> {
        let map = self;
        // The finalizer applies the last counted patch after all structures.
        if let Some(patch) = mission.setup.iter().rev().find_map(|s| match s {
            Setup::GroundPatch(p) => Some(p),
            _ => None,
        }) {
            for &c in patch {
                map.at_mut(c).ground = rules.ground_patch;
            }
        }
        // Rebuild the marked region before registering player-owned units.
        for i in 0..CELL_COUNT {
            let c = Cell {
                x: (i % SIDE) as u8,
                y: (i / SIDE) as u8,
            };
            if map.at(c).revealed {
                map.reveal_cell(c, rules, Some(exterior));
            }
        }
        for u in fields_in_slot_order.filter(|u| u.owner == mission.house) {
            map.register_unit(u, catalog, rules, exterior);
        }
        for b in buildings.into_iter().filter(|b| b.owner == mission.house) {
            let shape = &battlefield.animations.footprints
                [usize::from(catalog.buildings[b.kind.id()].footprint_id)];
            map.reveal_building(b, shape, rules, exterior);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod live_tests;

#[cfg(test)]
mod boundary_tests;
