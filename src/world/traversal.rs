//! Typed entry and traversal decisions. No raw object handles, global
//! actor pointer, or implicit building/occupant lookup is needed.
use super::{
    geometry::{Direction, Position},
    motion::MotionState,
    route::{Probe, Route, RouteError, STOCK_COST_LIMIT, STOCK_MAX_STEPS},
    rules::WorldRules,
    BuildingId, UnitId, World,
};
use crate::{
    assets::GameAssets,
    mission::{BuildingKind, Cell, FieldKind, House},
};

/// The possible target values used by traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Target {
    /// The cell alternative for target.
    Cell(Cell),
    /// An inline script coordinate on the half-cell lattice, not
    /// necessarily at the center of the cell used for terrain lookup.
    Point(InlinePoint),
    /// The unit alternative for target.
    Unit(UnitId),
    /// The building alternative for target.
    Building(BuildingId),
}

/// The inline point used by the traversal module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct InlinePoint(Position);

impl Target {
    /// Normalize exact cell centers to Cell so player and script targets
    /// compare identically. Preserve all other valid half-cell positions.
    ///
    /// - `position` The position at which to perform the operation.
    ///
    /// Returns the inline position if it is available.
    pub fn from_inline_position(position: Position) -> Option<Self> {
        let cell = position.cell()?;
        if position.x % 128 != 0 || position.y % 128 != 0 {
            return None;
        }
        Some(if position == Position::center(cell) {
            Self::Cell(cell)
        } else {
            Self::Point(InlinePoint(position))
        })
    }

    /// Obtain the inline position for the target.
    ///
    /// Returns the inline position if it is available.
    pub fn inline_position(self) -> Option<Position> {
        match self {
            Self::Cell(c) if c.x < 64 && c.y < 64 => Some(Position::center(c)),
            Self::Point(p) => Some(p.0),
            _ => None,
        }
    }

    /// Obtain the inline cell for the target.
    ///
    /// Returns the inline cell if it is available.
    pub fn inline_cell(self) -> Option<Cell> {
        self.inline_position()?.cell()
    }
}

/// The actor used by the traversal module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Actor {
    /// The identifier of the object to find or update.
    pub id: UnitId,
    /// The entity, resource, or operation type.
    pub kind: FieldKind,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// Whether controlled applies to this actor.
    pub controlled: bool,
    /// A retained map marker can refer to a FIELD that encodes as zero.
    pub encodable: bool,
    /// The movement class stored for this actor.
    pub movement_class: u16,
    /// The selected entity, cell, or other target.
    pub target: Option<Target>,
}

impl Actor {
    /// Obtain the effective owner for the actor.
    ///
    /// Returns the effective owner.
    pub fn effective_owner(self) -> House {
        if self.controlled {
            House::Ordos
        } else {
            self.owner
        }
    }
}

/// The building access used by the traversal module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, save_derive::Save)]
pub struct BuildingAccess {
    /// The occupant associated with this building access, when present.
    pub occupant: Option<UnitId>,
    /// The reserved for associated with this building access, when present.
    pub reserved_for: Option<UnitId>,
}

/// The facility used by the traversal module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facility {
    /// The identifier of the object to find or update.
    pub id: BuildingId,
    /// The entity, resource, or operation type.
    pub kind: BuildingKind,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// Whether capturable applies to this facility.
    pub capturable: bool,
    /// The allowed cargo stored for this facility.
    pub allowed_cargo: u32,
    /// The access stored for this facility.
    pub access: BuildingAccess,
}

/// The possible entry values used by traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// The denied alternative for entry.
    Denied,
    /// The available alternative for entry.
    Available,
    /// The requested alternative for entry.
    Requested,
}

/// Metadata used by a cell's FIELD registration. An unissued admission
/// is not an actor, but its owner, movement class and encoded target
/// still participate in the source traversal predicate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldOccupant {
    /// The identity associated with this field occupant, when present.
    pub identity: Option<UnitId>,
    /// The encoded target associated with this field occupant, when present.
    pub encoded_target: Option<Target>,
    /// The effective owner stored for this field occupant.
    pub effective_owner: House,
    /// The movement class stored for this field occupant.
    pub movement_class: u16,
}

impl From<Actor> for FieldOccupant {
    /// Convert the supplied value into this type.
    ///
    /// - `actor` The actor used by this operation.
    ///
    /// Returns the constructed field occupant.
    fn from(actor: Actor) -> Self {
        Self {
            identity: Some(actor.id),
            encoded_target: actor.encodable.then_some(Target::Unit(actor.id)),
            effective_owner: actor.effective_owner(),
            movement_class: actor.movement_class,
        }
    }
}

/// The BUILD entry predicate consumes metadata and access, not a live
/// footprint. A vacant admission has no issued destination identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingOccupant {
    /// The encoded target associated with this building occupant, when present.
    pub encoded_target: Option<BuildingId>,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// Whether capturable applies to this building occupant.
    pub capturable: bool,
    /// The allowed cargo stored for this building occupant.
    pub allowed_cargo: u32,
    /// The reserved for associated with this building occupant, when present.
    pub reserved_for: Option<UnitId>,
    /// Whether free applies to this building occupant.
    pub free: bool,
}

impl From<Facility> for BuildingOccupant {
    /// Convert the supplied value into this type.
    ///
    /// - `facility` The facility used by this operation.
    ///
    /// Returns the constructed building occupant.
    fn from(facility: Facility) -> Self {
        Self {
            encoded_target: Some(facility.id),
            owner: facility.owner,
            capturable: facility.capturable,
            allowed_cargo: facility.allowed_cargo,
            reserved_for: facility.access.reserved_for,
            free: facility.access.occupant.is_none(),
        }
    }
}

impl BuildingOccupant {
    /// Obtain the entry for the building occupant.
    ///
    /// - `actor` The actor used by this operation.
    ///
    /// Returns the entry.
    pub fn entry(self, actor: Actor) -> Entry {
        let targeted = self
            .encoded_target
            .is_some_and(|id| actor.target == Some(Target::Building(id)));
        if actor.effective_owner() != self.owner {
            if actor.kind.id() == 6 && targeted {
                return Entry::Requested;
            }
            if actor.movement_class != 0 || !self.capturable {
                return Entry::Denied;
            }
            return if targeted {
                Entry::Requested
            } else {
                Entry::Available
            };
        }
        if self.allowed_cargo & (1u32 << actor.kind.id()) == 0 {
            return Entry::Denied;
        }
        if self.reserved_for == Some(actor.id) {
            Entry::Requested
        } else if self.free {
            Entry::Available
        } else {
            Entry::Denied
        }
    }
}

/// Exact stock building admission categories: enemy capture/sabotage,
/// compatible friendly cargo, and explicit unit reservation.
///
/// - `actor` The actor used by this operation.
/// - `facility` The facility used by this operation.
///
/// Returns the building entry.
pub fn building_entry(actor: Actor, facility: Facility) -> Entry {
    BuildingOccupant::from(facility).entry(actor)
}

/// The cell traversal used by the traversal module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellTraversal {
    /// Whether active applies to this cell traversal.
    pub active: bool,
    /// The terrain class stored for this cell traversal.
    pub terrain_class: i8,
    /// The tile owner stored for this cell traversal.
    pub tile_owner: House,
    /// The occupant associated with this cell traversal, when present.
    pub occupant: Option<FieldOccupant>,
    /// The structure to inspect or update.
    pub building: Option<BuildingOccupant>,
}

/// The possible cell cost values used by traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellCost {
    /// The operation cannot continue at this boundary.
    Blocked,
    /// The terrain alternative for cell cost.
    Terrain(u8),
    /// The enter available alternative for cell cost.
    EnterAvailable,
    /// The enter requested alternative for cell cost.
    EnterRequested,
    /// The special target alternative for cell cost.
    SpecialTarget,
}

impl CellCost {
    /// Obtain the score for the cell cost.
    ///
    /// Returns the score.
    pub fn score(self) -> i16 {
        match self {
            Self::Blocked => 256,
            Self::Terrain(v) => i16::from(v),
            Self::EnterAvailable => -1,
            Self::EnterRequested => -2,
            Self::SpecialTarget => 0,
        }
    }
}

/// Obtain the cell cost for the traversal.
///
/// - `rules` The world rules that govern this operation.
/// - `selected` The selected used by this operation.
/// - `actor` The actor used by this operation.
/// - `cell` The map cell to inspect or update.
/// - `diagonal` Whether diagonal applies to this operation.
///
/// Returns the cell cost.
pub fn cell_cost(
    rules: &WorldRules,
    selected: House,
    actor: Actor,
    cell: CellTraversal,
    diagonal: bool,
) -> CellCost {
    if !cell.active && actor.movement_class != 4 {
        return CellCost::Blocked;
    }
    if let Some(other) = cell.occupant {
        if other.identity != Some(actor.id) && actor.kind.id() != 25 {
            if actor.kind.id() == 6 && actor.target == other.encoded_target {
                return CellCost::SpecialTarget;
            }
            if rules.related(selected, actor.effective_owner(), other.effective_owner)
                || other.movement_class != 0
                || !matches!(actor.movement_class, 1 | 2)
            {
                return CellCost::Blocked;
            }
        }
    }
    if let Some(building) = cell.building {
        return match building.entry(actor) {
            Entry::Denied => CellCost::Blocked,
            Entry::Available => CellCost::EnterAvailable,
            Entry::Requested => CellCost::EnterRequested,
        };
    }
    let Some(mut speed) = rules
        .terrain
        .get(usize::try_from(cell.terrain_class).unwrap_or(usize::MAX))
        .and_then(|t| t.speed.get(usize::from(actor.movement_class)))
        .copied()
    else {
        return CellCost::Blocked;
    };
    if actor.kind.id() == 6
        && cell.terrain_class == 11
        && !rules.related(selected, actor.owner, cell.tile_owner)
    {
        speed = 255;
    }
    if speed == 0 {
        return CellCost::Blocked;
    }
    let cost = 255 - speed;
    // The original diagonal discount subtracts floor(cost/4)+floor(cost/8).
    CellCost::Terrain(if diagonal {
        cost - cost / 4 - cost / 8
    } else {
        cost
    })
}

/// Route callback intentionally differs from the step-preparation query:
/// the destination cell is allowed, the unreserved entry result blocks,
/// and the source passes an angle rather than an octant (no diagonal discount).
///
/// - `rules` The world rules that govern this operation.
/// - `selected` The selected used by this operation.
/// - `actor` The actor used by this operation.
/// - `cell` The map cell to inspect or update.
/// - `destination` Whether destination applies to this operation.
///
/// Returns the score.
pub fn route_score(
    rules: &WorldRules,
    selected: House,
    actor: Actor,
    cell: CellTraversal,
    destination: bool,
) -> i16 {
    if destination {
        return 0;
    }
    match cell_cost(rules, selected, actor, cell, false) {
        CellCost::EnterAvailable => 256,
        cost => cost.score(),
    }
}

/// Source step-preparation speed after the entry gate, including structure
/// terrain alias, wall sabotage and the damaged-ground-unit penalty.
///
/// - `rules` The world rules that govern this operation.
/// - `actor` The actor used by this operation.
/// - `terrain_class` The terrain class used by this operation.
/// - `health` The health value to set or compare.
/// - `maximum` The maximum used by this operation.
///
/// Returns the speed if it is available.
pub fn step_speed(
    rules: &WorldRules,
    actor: Actor,
    terrain_class: i8,
    health: u16,
    maximum: u16,
) -> Option<(u8, bool)> {
    let terrain_class = if terrain_class == 12 {
        10
    } else {
        terrain_class
    };
    let terrain = rules.terrain.get(usize::try_from(terrain_class).ok()?)?;
    let mut speed = *terrain.speed.get(usize::from(actor.movement_class))?;
    if actor.kind.id() == 6 && terrain_class == 11 {
        speed = 255;
    }
    if actor.movement_class != 4 && health < maximum / 2 {
        speed -= speed / 4;
    }
    Some((speed, terrain.rough))
}

/// Result of the kinematic part of a source step. The caller must
/// perform the reservation and temporary-control/lifecycle transaction
/// before committing this proposed motion state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedStep {
    /// The motion stored for this prepared step.
    pub motion: MotionState,
    /// The decision stored for this prepared step.
    pub decision: StepDecision,
}

/// The possible step decision values used by traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepDecision {
    /// The rejected alternative for step decision.
    Rejected,
    /// The state is ready for the next operation.
    Ready {
        /// The destination stored for this ready.
        destination: Position,
        /// The reservation associated with this ready, when present.
        reservation: Option<Cell>,
        /// Whether rough applies to this ready.
        rough: bool,
    },
}

impl World {
    /// Obtain the traversal actor for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the traversal actor if it is available.
    pub(super) fn traversal_actor(
        &self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Option<Actor> {
        Some(Self::traversal_actor_from(assets, self.unit(id)?, target))
    }

    /// Obtain the traversal actor from for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `unit` The field unit to inspect or update.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the traversal actor from.
    pub(super) fn traversal_actor_from(
        assets: &GameAssets,
        unit: &super::Unit,
        target: Option<Target>,
    ) -> Actor {
        Actor {
            id: unit.id,
            kind: unit.kind,
            owner: unit.owner,
            controlled: unit.controlled(),
            encodable: unit.allocated() && !unit.combat.target_disabled,
            movement_class: assets.catalog.fields[unit.kind.id()].movement_class,
            target,
        }
    }

    /// Target the cell.
    ///
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the cell if it is available.
    pub fn target_cell(&self, target: Target) -> Option<Cell> {
        match target {
            Target::Cell(_) | Target::Point(_) => target.inline_cell(),
            Target::Unit(id) => self.unit(id)?.cell(),
            Target::Building(id) => self.building(id).map(|b| b.origin),
        }
    }

    /// Target position for aiming, distinct from building origin used
    /// in the path-cost query. Building footprint centers are named assets.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the position if it is available.
    pub fn target_position(&self, assets: &GameAssets, target: Target) -> Option<Position> {
        match target {
            Target::Cell(_) | Target::Point(_) => target.inline_position(),
            Target::Unit(id) => self.unit(id)?.position(),
            Target::Building(id) => {
                let b = self.building(id)?;
                Self::building_aim_position(assets, b.kind, b.origin)
            }
        }
    }

    /// Obtain the building aim position for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    /// - `origin` The origin relative to which coordinates are interpreted.
    ///
    /// Returns the building aim position if it is available.
    fn building_aim_position(
        assets: &GameAssets,
        kind: BuildingKind,
        origin: Cell,
    ) -> Option<Position> {
        let footprint = assets.battlefield.animations.footprints.get(usize::from(
            assets.catalog.buildings[kind.id()].footprint_id,
        ))?;
        Some(Position {
            x: i32::from(origin.x) * 256 + i32::from(footprint.center_x),
            y: i32::from(origin.y) * 256 + i32::from(footprint.center_y),
        })
    }

    /// Coordinate observed by the script, distinct from a deployed
    /// position. An allocated payload exposes its facility interior,
    /// most recent placement attempt, or the off-map sentinel. This projection must
    /// not register occupancy or make an undeployed actor a physical target.
    /// The caller separately applies the script-status gate when required.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the script target position if it is available.
    pub fn script_target_position(&self, assets: &GameAssets, target: Target) -> Option<Position> {
        match target {
            Target::Unit(id) => {
                let u = self.unit(id)?;
                Some(u.script_position())
            }
            Target::Building(id) => {
                let b = self.allocated_building(id)?;
                Self::building_aim_position(assets, b.kind, b.origin)
            }
            _ => self.target_position(assets, target),
        }
    }

    /// Some callbacks read stored coordinates even when the admission
    /// is vacant. Assignment still applies its own target status gate.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the retained operand position if it is available.
    pub(super) fn retained_operand_position(
        &self,
        assets: &GameAssets,
        target: Target,
    ) -> Option<Position> {
        match target {
            Target::Unit(id) => Some(self.field_operand_record(id)?.marker_position()),
            Target::Building(id) => {
                let (kind, origin) = self.building_operand_geometry(id)?;
                Self::building_aim_position(assets, kind, origin)
            }
            _ => target.inline_position(),
        }
    }

    /// The script's containing-cell query, distinct from both the
    /// physical occupancy and the building center used for aiming.
    ///
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the script target cell if it is available.
    pub fn script_target_cell(&self, target: Target) -> Option<Cell> {
        match target {
            Target::Unit(id) => {
                let u = self.unit(id)?;
                u.script_position().script_cell()
            }
            Target::Building(id) => self.allocated_building(id).map(|b| b.origin),
            _ => self.target_cell(target),
        }
    }

    /// The refinery entrance is distinct from the building origin used
    /// by the route-cost destination exception.
    ///
    /// - `unit` The identity of the field unit to inspect or update.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the destination if it is available.
    pub fn route_destination(&self, unit: UnitId, target: Target) -> Option<Cell> {
        let goal = self.script_target_cell(target)?;
        if self.unit(unit)?.kind.id() == 16 {
            if let Target::Building(id) = target {
                if self.allocated_building(id)?.kind.id() == 12 {
                    return Cell::new(goal.x.checked_add(2)?, goal.y.checked_add(1)?).ok();
                }
            }
        }
        Some(goal)
    }

    /// Admission can read the issued building record even without a
    /// footprint. Callers that need an active target gate it separately.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the script facility if it is available.
    pub(super) fn script_facility(&self, assets: &GameAssets, id: BuildingId) -> Option<Facility> {
        let b = self.buildings.get(id.0)?;
        Some(Facility {
            id,
            kind: b.kind,
            owner: b.owner,
            capturable: assets.catalog.buildings[b.kind.id()].stats.flags & 0x80 != 0,
            allowed_cargo: assets.world_rules.buildings[b.kind.id()].allowed_cargo,
            access: b.access,
        })
    }

    /// Obtain the traversal at for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the traversal at if it is available.
    pub fn traversal_at(&self, assets: &GameAssets, cell: Cell) -> Option<CellTraversal> {
        if cell.x >= 64 || cell.y >= 64 {
            return None;
        }
        let t = self.map.at(cell);
        let class = assets.battlefield.terrain_class(t.ground, t.overlay)?;
        let occupant = match t.field_marker() {
            Some(super::map::FieldMarker::Issued(id)) => self
                .issued_unit(id)
                .map(|unit| Self::traversal_actor_from(assets, unit, None).into()),
            Some(marker @ super::map::FieldMarker::Unissued(_)) => {
                let (owner, kind) = self.field_marker_metadata(marker)?;
                Some(FieldOccupant {
                    identity: None,
                    encoded_target: self.unissued_field_target().map(Target::Unit),
                    effective_owner: owner,
                    movement_class: assets.catalog.fields[kind.id()].movement_class,
                })
            }
            None => None,
        };
        let building = if let Some(id) = t.building {
            self.script_facility(assets, id).map(BuildingOccupant::from)
        } else if t.has_building_object() {
            let rank = t.shared_admission()?;
            let (owner, kind) = self.structure_admission_metadata(rank)?;
            let access = self.structure_admission_access(rank);
            Some(BuildingOccupant {
                encoded_target: self.retained_structure_target(rank),
                owner,
                capturable: assets.catalog.buildings[kind.id()].stats.flags & 0x80 != 0,
                allowed_cargo: assets.world_rules.buildings[kind.id()].allowed_cargo,
                reserved_for: access.and_then(|access| access.reserved_for),
                // E580 initializes free cargo before attempting placement;
                // a never-used admission instead has reset, non-free access.
                free: access.is_some_and(|access| access.occupant.is_none()),
            })
        } else {
            None
        };
        Some(CellTraversal {
            active: self.map.active(cell),
            terrain_class: class,
            tile_owner: t.owner.unwrap_or(House::Harkonnen),
            occupant,
            building,
        })
    }

    /// Plan against actual native map occupancy. No move, reservation,
    /// battle effect, or script result is committed by this query.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the resulting `Route`, or an error if the operation cannot complete.
    pub fn plan_unit_route(
        &self,
        assets: &GameAssets,
        id: UnitId,
        target: Target,
    ) -> Result<Route, RouteError> {
        self.plan_unit_route_for(assets, id, target, Some(target))
    }

    /// Obtain the plan unit route for for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `stored_target` The stored target, if supplied.
    ///
    /// Returns the resulting `Route`, or an error if the operation cannot complete.
    pub(super) fn plan_unit_route_for(
        &self,
        assets: &GameAssets,
        id: UnitId,
        target: Target,
        stored_target: Option<Target>,
    ) -> Result<Route, RouteError> {
        let actor = self
            .traversal_actor(assets, id, stored_target)
            .ok_or(RouteError::InvalidRequest)?;
        let start = self
            .unit(id)
            .and_then(|u| u.cell())
            .ok_or(RouteError::InvalidRequest)?;
        let destination = match stored_target {
            Some(target) => self.script_target_cell(target),
            // The empty target word projects to zero for the route-cost
            // exception, which is checked before the active rectangle.
            None => Some(Cell { x: 0, y: 0 }),
        };
        let goal = self
            .route_destination(id, target)
            .ok_or(RouteError::InvalidRequest)?;
        assets.geometry.plan_route(
            start,
            goal,
            STOCK_MAX_STEPS,
            STOCK_COST_LIMIT,
            &mut |probe: Probe, _: Direction| {
                let Some(c) = probe.cell() else {
                    return Ok(256);
                };
                if Some(c) == destination {
                    return Ok(0);
                }
                if actor.movement_class != 4 && !self.map.active(c) {
                    return Ok(256);
                }
                let cell = self
                    .traversal_at(assets, c)
                    .ok_or(RouteError::TraversalUnavailable)?;
                Ok(route_score(
                    &assets.world_rules,
                    self.mission.house,
                    actor,
                    cell,
                    false,
                ))
            },
        )
    }
    /// Prepare one movement step against actual occupancy. This is a
    /// proposal, not a world mutation; even on rejection the aligned
    /// orientation and reset distance are part of the proposed state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    ///
    /// Returns the resulting `PreparedStep`, or an error if the operation cannot complete.
    pub fn prepare_unit_step(
        &self,
        assets: &GameAssets,
        id: UnitId,
        target: Option<Target>,
    ) -> Result<PreparedStep, RouteError> {
        let actor = self
            .traversal_actor(assets, id, target)
            .ok_or(RouteError::InvalidRequest)?;
        let unit = self.unit(id).ok_or(RouteError::InvalidRequest)?;
        let position = unit.position().ok_or(RouteError::InvalidRequest)?;
        let meta = &assets.catalog.fields[unit.kind.id()];
        let mut motion = unit.motion.clone();
        let next = motion.align_step(&assets.geometry, position, meta.turn_rate_base);
        let Some(cell) = next.cell() else {
            return Ok(PreparedStep {
                motion,
                decision: StepDecision::Rejected,
            });
        };
        let t = self
            .traversal_at(assets, cell)
            .ok_or(RouteError::TraversalUnavailable)?;
        let cost = cell_cost(
            &assets.world_rules,
            self.mission.house,
            actor,
            t,
            Direction::from_heading(motion.primary.current).diagonal(),
        );
        if matches!(cost, CellCost::Blocked | CellCost::EnterAvailable) {
            return Ok(PreparedStep {
                motion,
                decision: StepDecision::Rejected,
            });
        }
        let (throttle, rough) = step_speed(
            &assets.world_rules,
            actor,
            t.terrain_class,
            unit.health,
            meta.stats.max_health,
        )
        .ok_or(RouteError::TraversalUnavailable)?;
        motion.begin_step(
            &assets.geometry,
            next,
            assets.world_rules.fields[unit.kind.id()].speed_coefficient,
            throttle,
        );
        Ok(PreparedStep {
            motion,
            decision: StepDecision::Ready {
                destination: next,
                reservation: (actor.movement_class != 5).then_some(cell),
                rough,
            },
        })
    }
}

#[cfg(test)]
mod tests;
