//! Stock transport entry points and reinforcement record scheduling.
//! The native world uses coordinates, typed identities and named assets;
//! source pointer/list transport and console descriptors are not copied.
use super::super::{
    allocation::FieldPresence,
    geometry::{cell_distance, Position},
    live::{LiveError, PendingEffect},
    map::WorldMap,
    motion::{MotionState, Speed},
    refinery::CargoStatus,
    scripts::{GameRandom, ScriptState, Viewport},
    spice::HarvesterState,
    traversal::Target,
    BuildingId, Unit, UnitId, UnitLocation, World,
};
use super::TransportState;
use crate::{
    assets::GameAssets,
    emc::Module,
    mission::{Cell, FieldKind, Heading, House, Region},
};

use std::ops::RangeInclusive;

/// Random coordinate pairs sampled before a complete deterministic scan.
const SPAWN_ATTEMPTS: usize = 32;

/// Coordinates sampled before the packed map offset is applied.
struct SpawnRegion {
    /// Horizontal offsets within the transport entry region.
    x: RangeInclusive<u8>,
    /// Vertical offsets within the transport entry region.
    y: RangeInclusive<u8>,
    /// Packed map index added to each coordinate pair.
    base: u16,
    /// Whether positions outside the active region are rejected.
    require_active: bool,
}

impl SpawnRegion {
    /// Decode a sampled pair and check transport occupancy.
    /// - `map` The mission map to inspect.
    /// - `x` The sampled horizontal offset.
    /// - `y` The sampled vertical offset.
    /// Returns the eligible map cell.
    fn candidate(&self, map: &WorldMap, x: u8, y: u8) -> Option<Cell> {
        let index = self.base + 64 * u16::from(y) + u16::from(x);
        if index == 0 || index >= 4096 {
            return None;
        }
        let cell = Cell {
            x: (index % 64) as u8,
            y: (index / 64) as u8,
        };
        ((!self.require_active || map.active(cell)) && !map.at(cell).has_registered_object())
            .then_some(cell)
    }

    /// Try the bounded random portion of the entry search.
    /// - `map` The mission map to inspect.
    /// - `rng` The caller's transactional random stream.
    /// Returns the candidate, or the last rejected offsets on exhaustion.
    fn probe(&self, map: &WorldMap, rng: &mut GameRandom) -> Result<Cell, (u8, u8)> {
        let draw = |rng: &mut GameRandom, range: &RangeInclusive<u8>| {
            let (first, last) = (*range.start(), *range.end());
            if first == last {
                first
            } else {
                rng.range(first, last)
            }
        };
        let mut last = (*self.x.start(), *self.y.start());
        for _ in 0..SPAWN_ATTEMPTS {
            last = (draw(rng, &self.x), draw(rng, &self.y));
            if let Some(cell) = self.candidate(map, last.0, last.1) {
                return Ok(cell);
            }
        }
        Err(last)
    }

    /// Scan each coordinate pair once without advancing the random stream.
    ///
    /// - `map` The mission map to inspect.
    /// - `after` Start after these rejected offsets, or begin with the first row.
    /// - `accept` Additional condition applied to eligible cells in scan order.
    ///
    /// Returns the first accepted cell in the wrapped row-major scan.
    fn scan(
        &self,
        map: &WorldMap,
        after: Option<(u8, u8)>,
        mut accept: impl FnMut(Cell) -> bool,
    ) -> Option<Cell> {
        let (left, top) = (*self.x.start(), *self.y.start());
        let width = usize::from(*self.x.end() - left) + 1;
        let count = width * (usize::from(*self.y.end() - top) + 1);
        let start = after.map_or(0, |(x, y)| {
            usize::from(y - top) * width + usize::from(x - left) + 1
        });
        (0..count).find_map(|step| {
            let i = (start + step) % count;
            let cell = self.candidate(map, left + (i % width) as u8, top + (i / width) as u8)?;
            accept(cell).then_some(cell)
        })
    }
}

/// Details of the reinforcement report from this operation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReinforcementReport {
    /// The visited stored for this reinforcement report.
    pub visited: usize,
    /// The loaded stored for this reinforcement report.
    pub loaded: usize,
    /// The repeated stored for this reinforcement report.
    pub repeated: usize,
    /// The deferred stored for this reinforcement report.
    pub deferred: usize,
}

impl World {
    /// Initial command for a newly spawned ground unit, aircraft or projectile.
    /// - `assets` Loaded game assets.
    /// - `kind` Actor type.
    /// - `owner` Acting or observing house.
    /// Returns the initial unit order identifier.
    pub(in crate::world) fn spawn_order(
        &self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
    ) -> u16 {
        let rule = &assets.world_rules.fields[kind.id()];
        if self.manual_owner(owner) {
            rule.player_order
        } else {
            rule.ai_order
        }
    }

    /// Source cell selector 0..7, including the independent width/height
    /// draws, absolute edge coordinates, and five related-building passes.
    /// Bound the coordinate draws before scanning the domain once.
    /// Commit RNG only on success for coordinate searches.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `_viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the cell if available, or an error if the operation fails.
    pub fn spawn_cell(
        &self,
        assets: &GameAssets,
        mode: u16,
        _viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<Option<Cell>, LiveError> {
        let empty = |c: Cell| {
            let t = self.map.at(c);
            !t.has_registered_object()
        };
        let mut rng = *random;
        if matches!(mode, 6 | 7) {
            for _ in 0..5 {
                // The source consumes two draws even for a reserved
                // relation member whose logical origin is still zero.
                for b in self.related_buildings(&assets.world_rules, true) {
                    let origin = Position {
                        x: i32::from(b.origin.x) * 256,
                        y: i32::from(b.origin.y) * 256,
                    };
                    let x = assets.geometry.random_motion(origin, 56, true, &mut rng);
                    let y = assets.geometry.random_motion(origin, 56, true, &mut rng);
                    let (Some(x), Some(y)) = (x.cell(), y.cell()) else {
                        continue; // coverage-exclude: A building origin is a map cell. Random motion keeps the origin when the proposed cell falls outside the map.
                    };
                    let c = Cell { x: x.x, y: y.y };
                    if self.map.active(c) && empty(c) && cell_distance(b.origin, c) <= 7 {
                        *random = rng;
                        return Ok(Some(c));
                    }
                }
            }
            *random = rng;
            return Ok(None);
        }
        let Some(region) = self.transport_region(mode) else {
            return Ok(None);
        };
        let cell = match region.probe(&self.map, &mut rng) {
            Ok(cell) => cell,
            Err(last) => region
                .scan(&self.map, Some(last), |_| true)
                .ok_or(LiveError::Pending(PendingEffect::Transport))?,
        };
        *random = rng;
        Ok(Some(cell))
    }

    /// Return the coordinate domain for an entry selector.
    /// - `mode` The transport mode used for the coordinate draws.
    /// Returns the region for modes that draw coordinates.
    fn transport_region(&self, mode: u16) -> Option<SpawnRegion> {
        let size = match self.map.region {
            Region::Full => 62u8,
            Region::Centered => 32,
        };
        let (x, y, base) = match mode {
            0 => (1..=size, 1..=1, 0),
            1 => (size..=size, 1..=size, 0),
            2 => (1..=size, size..=size, 0),
            3 => (1..=1, 1..=size, 0),
            4 => (1..=size, 1..=size, 0),
            5 => {
                let (left, top) = self.mission.initial_map_origin();
                (0..=6, 0..=4, (((top * 64) | left) & 4095) as u16)
            }
            _ => return None,
        };
        Some(SpawnRegion {
            x,
            y,
            base,
            require_active: mode >= 4,
        })
    }

    /// Select an off-screen group origin using the mode-four transport domain.
    /// Each attempt uses independent eligible sources for the two axes.
    ///
    /// - `viewport` The rectangular view to avoid.
    /// - `random` The mission random stream.
    ///
    /// Returns an off-screen origin or a pending effect with the stream unchanged.
    pub(in crate::world) fn fremen_spawn_origin(
        &self,
        viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<Position, LiveError> {
        let local = self.local_viewport(viewport);
        let region = self.transport_region(4).ok_or(LiveError::InvalidPosition)?;
        let mut rng = *random;
        for _ in 0..SPAWN_ATTEMPTS {
            let Ok(x) = region.probe(&self.map, &mut rng) else {
                break;
            };
            let Ok(y) = region.probe(&self.map, &mut rng) else {
                break;
            };
            let cell = Cell { x: x.x, y: y.y };
            if local.is_none_or(|view| !view.contains(cell)) {
                *random = rng;
                return Ok(Position::center(cell));
            }
        }
        // If both source coordinates are inside the rectangular viewport,
        // their combination is inside too. A single off-screen source
        // already supplies an eligible fallback using both of its axes.
        let mut eligible = false;
        let cell = region
            .scan(&self.map, None, |cell| {
                eligible = true;
                local.is_none_or(|view| !view.contains(cell))
            })
            .ok_or_else(|| {
                LiveError::Pending(if eligible {
                    PendingEffect::Palace
                } else {
                    PendingEffect::Transport
                })
            })?;
        *random = rng;
        Ok(Position::center(cell))
    }

    /// Allocate a new logical identity without ever reusing an existing
    /// payload ID. Category caps apply equally to suspended/deployed units.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `location` The location used by this operation.
    /// - `heading` The heading used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the transport actor if available, or an error if the operation fails.
    pub(in crate::world) fn create_transport_actor(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
        location: UnitLocation,
        heading: Heading,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        if matches!(location, UnitLocation::Deployed(_))
            && assets.catalog.fields[kind.id()].movement_class != 4
        {
            return Err(LiveError::Pending(PendingEffect::Transport));
        }
        let id = self.allocate_field_actor(assets, owner, kind, location, heading, rng)?;
        if let Some(id) = id {
            self.map
                .admit_field_sprites(&assets.battlefield, &self.units, &self.units[id.0], true);
        }
        Ok(id)
    }

    /// The carrier request creates at zero and marks only a newly allocated
    /// Carryall as scenario-linked.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the rescue carrier if available, or an error if the operation fails.
    pub(super) fn create_rescue_carrier(
        &mut self,
        assets: &GameAssets,
        owner: House,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let carrier = self.create_transport_actor(
            assets,
            owner,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::default()),
            Heading::from_byte(96),
            rng,
        )?;
        if let Some(id) = carrier {
            self.unit_mut(id)?.scenario_linked = true;
        }
        Ok(carrier)
    }

    /// Ground construction checks placement before registration, script
    /// startup and sprite admission. A rejected birth returns its seat
    /// without unregistering a cell or running deferred-payload stores.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `cell` The map cell to inspect or update.
    /// - `heading` The heading used by this operation.
    /// - `rejection_scope` The rejection scope used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the positioned ground if available, or an error if the operation fails.
    pub fn create_positioned_ground(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
        cell: Cell,
        heading: Heading,
        rejection_scope: FieldPresence,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let position = Position::center(cell);
        let Some(id) = self.allocate_field_actor(
            assets,
            owner,
            kind,
            UnitLocation::Deployed(position),
            heading,
            rng,
        )?
        else {
            return Ok(None);
        };
        if !self.cargo_placement(assets, id, cell)? {
            self.release_unit_slot_in(assets, id, rejection_scope)?;
            return Ok(None);
        }
        self.register_field_at(assets, id, position)?;
        let command = self.spawn_order(assets, owner, kind);
        self.request_combat_order(assets, id, command)?;
        self.map
            .admit_field_sprites(&assets.battlefield, &self.units, &self.units[id.0], true);
        Ok(Some(id))
    }

    /// Allocate the field actor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `location` The location used by this operation.
    /// - `heading` The heading used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the field actor if available, or an error if the operation fails.
    fn allocate_field_actor(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
        location: UnitLocation,
        heading: Heading,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let k = kind.id();
        let meta = &assets.catalog.fields[k];
        if matches!(k, 18..=25) && !(k == 18 && location == UnitLocation::Reserve) {
            return Err(LiveError::Pending(PendingEffect::Transport));
        }
        let air = meta.movement_class == 4;
        let command = (matches!(location, UnitLocation::Deployed(_)) && air)
            .then(|| self.spawn_order(assets, owner, kind));
        let program = assets
            .programs
            .get(&Module::Unit)
            .ok_or(LiveError::InvalidPosition)?;
        let (order, script) = ScriptState::dynamic_field(program, k, command, owner)
            .map_err(|_| LiveError::InvalidPosition)?;
        let id = UnitId(self.units.len());
        if !self.reserve_field(kind, id) {
            return Ok(None);
        }
        let birth_trait = assets
            .world_rules
            .vehicle_birth_trait(meta.movement_class, owner, rng);
        let mut motion = MotionState::new(heading);
        motion.previous_distance = None;
        if air {
            motion.speed = Speed::tune(assets.world_rules.fields[k].speed_coefficient, 255);
        }
        if let UnitLocation::Deployed(p) = location {
            motion.history = [Some(p); 2];
        }
        self.units.push(Unit {
            id,
            owner,
            kind,
            location,
            health: meta.stats.max_health,
            motion,
            order,
            permanent_owner: owner,
            control_timer: 0,
            birth_trait,
            scenario_linked: false,
            movement_target: None,
            attack_target: None,
            home: None,
            spice: HarvesterState::default(),
            transport: TransportState::default(),
            combat: Default::default(),
            animation_frame: 0,
            animation_delay: 0,
            sprite: crate::battlefield::sprites::FieldSprite::initial(
                &assets.battlefield,
                kind,
                owner,
                heading,
            ),
            sprite_priority_class: assets
                .battlefield
                .sprites
                .constructor_class(&assets.battlefield, kind),
            sprite_rough_marker: assets.world_rules.field_sprite_markers[kind.id()],
            air_frame_alternate: false,
        });
        self.note_field_allocation(assets, owner, kind);
        if assets.world_rules.fields[kind.id()].counts_towards_limit {
            self.field_relation_order.push(id);
        }
        self.scripts.units.insert(id, script);
        Ok(Some(id))
    }
    /// Obtain the edge position for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the resulting world-space position, or a live-world error if the action cannot be resolved.
    fn edge_position(
        &self,
        assets: &GameAssets,
        mode: u16,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<Position, LiveError> {
        let x = self
            .spawn_cell(assets, mode, viewport, rng)?
            .ok_or(LiveError::InvalidPosition)?;
        let y = self
            .spawn_cell(assets, mode, viewport, rng)?
            .ok_or(LiveError::InvalidPosition)?;
        Ok(Position::center(Cell { x: x.x, y: y.y }))
    }
    /// Transport constructor: air units are positioned directly; a ground
    /// payload uses an invisible idle Carryall or a new edge-spawned one.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `target` The selected entity, cell, or other target.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the transport if available, or an error if the operation fails.
    pub fn spawn_transport(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
        target: Option<Target>,
        viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let mut trial = self.clone();
        let mut rng = *random;
        let result =
            trial.spawn_transport_inner(assets, owner, kind, target, viewport, &mut rng)?;
        *self = trial;
        *random = rng;
        Ok(result)
    }
    /// Spawn the transport inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `target` The selected entity, cell, or other target.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the transport inner if available, or an error if the operation fails.
    fn spawn_transport_inner(
        &mut self,
        assets: &GameAssets,
        owner: House,
        kind: FieldKind,
        target: Option<Target>,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let local = self.local_viewport(viewport);
        let mode = u16::from(rng.next_byte() & 3);
        let mut pos = self.edge_position(assets, mode, viewport, rng)?;
        if local.is_some_and(|view| pos.cell().is_some_and(|c| view.contains(c))) {
            pos = self.edge_position(assets, mode ^ 3, viewport, rng)?;
        }
        let heading = assets.geometry.bearing(pos, Position { x: 8192, y: 8192 });
        let class = assets.catalog.fields[kind.id()].movement_class;
        if class == 4 {
            let Some(id) = self.create_transport_actor(
                assets,
                owner,
                kind,
                UnitLocation::Deployed(pos),
                heading,
                rng,
            )?
            else {
                return Ok(None);
            };
            self.unit_mut(id)?.scenario_linked = true;
            if target.is_some() {
                self.request_unit_destination(assets, id, target)?;
            }
            if kind.id() == 26 {
                self.starport.frigate = Some(id);
            }
            return Ok(Some(id));
        }
        // Source chooses/creates the carrier before allocating its payload.
        let carrier = match self.idle_carrier(owner, 0, |u| {
            u.cell()
                .is_some_and(|c| local.is_none_or(|view| !view.contains(c)))
        }) {
            Some(id) => id,
            None => {
                let Some(id) = self.create_transport_actor(
                    assets,
                    owner,
                    FieldKind::from_id(0).unwrap(),
                    UnitLocation::Deployed(pos),
                    heading,
                    rng,
                )?
                else {
                    self.note_failed_transport(owner, kind);
                    return Ok(None);
                };
                // 048102 tests ownership relation or existence of a
                // Carryall after allocation, including the new actor.
                if assets
                    .world_rules
                    .related(self.mission.house, owner, self.mission.house)
                    || self.field_exists(Some(owner), Some(FieldKind::from_id(0).unwrap()))
                {
                    self.unit_mut(id)?.scenario_linked = true;
                } // coverage-exclude: A newly allocated carryall already satisfies the field-existence check for its owner.
                id
            }
        };
        let Some(id) = self.create_transport_actor(
            assets,
            owner,
            kind,
            UnitLocation::InCarrier(carrier),
            Heading::from_byte(0),
            rng,
        )?
        else {
            // 048102 releases the selected carrier on a genuine null
            // payload allocation, including a previously allocated one.
            self.release_unit(assets, carrier)?;
            self.note_failed_transport(owner, kind);
            return Ok(None);
        };
        if kind.id() == 16 {
            self.unit_mut(id)?.spice.load = 1;
        }
        self.unit_mut(carrier)?.transport.cargo.push(id);
        if target.is_some() {
            self.request_unit_destination(assets, carrier, target)?;
        }
        Ok(Some(id))
    }
    /// Note the failed transport.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    fn note_failed_transport(&mut self, owner: House, kind: FieldKind) {
        let retry = &mut self.houses[owner.id()].harvester_retry;
        if kind.id() == 16 && *retry == 0 {
            *retry = 1;
        }
    }
    /// HOUSE maintenance tail retries a failed harvester delivery without
    /// a building destination, and decrements the outstanding word only
    /// after a real allocation (source owner maintenance).
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn retry_harvester(
        &mut self,
        assets: &GameAssets,
        owner: House,
        viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        if self.houses[owner.id()].harvester_retry != 0
            && self
                .spawn_transport(
                    assets,
                    owner,
                    FieldKind::from_id(16).unwrap(),
                    None,
                    viewport,
                    random,
                )?
                .is_some()
        {
            self.houses[owner.id()].harvester_retry =
                self.houses[owner.id()].harvester_retry.wrapping_sub(1);
        }
        Ok(())
    }
    /// BUILD ready-cargo carrier request. If no exit exists, type zero
    /// alone may create a carrier at the original zero position/heading.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `building` The identity of the structure to inspect or update.
    /// - `kind` The entity, resource, or operation type.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the building transport if available, or an error if the operation fails.
    pub fn request_building_transport(
        &mut self,
        assets: &GameAssets,
        building: BuildingId,
        kind: u16,
        random: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let mut trial = self.clone();
        let mut rng = *random;
        let b = trial
            .buildings
            .get(building.0)
            .ok_or(LiveError::InvalidPosition)?
            .clone();
        if b.cargo_status != CargoStatus::Ready || b.access.occupant.is_none() {
            return Ok(None);
        }
        let exit = trial.facility_exit_cell(assets, building, false, &mut rng)?;
        let payload = trial
            .unit(b.access.occupant.unwrap())
            .ok_or(LiveError::MissingUnit)?;
        if trial.manual_owner(b.owner)
            && payload.kind.id() == 16
            && payload.motion.history[0].is_none()
            && exit.is_some()
        {
            *random = rng;
            return Ok(None);
        }
        let carrier = match trial.idle_carrier(b.owner, kind, |_| true) {
            Some(id) => Some(id),
            None if kind == 0 && exit.is_none() => {
                trial.create_rescue_carrier(assets, b.owner, &mut rng)?
            }
            None => None,
        };
        let encoded = carrier.filter(|&id| trial.script_target_exists(Target::Unit(id)));
        if let Some(id) = carrier {
            // C6C0 uses two single-endpoint stores, not 023CCC. The
            // carrier already has the building link when the building
            // receives the encoded carrier (possibly no target).
            trial.unit_mut(id)?.movement_target = Some(Target::Building(building));
            trial.set_object_link(assets, Target::Unit(id), Some(Target::Building(building)));
            trial.set_object_link(
                assets,
                Target::Building(building),
                encoded.map(Target::Unit),
            );
            // Dispatch has consumed the ready notification, but the paid
            // child stays linked until the carrier actually picks it up.
            if let Some(order) = trial.buildings[building.0].construction.production.as_mut() {
                order.completion_observed = true;
                order.pickup_dispatched = true;
            }
        }
        *self = trial;
        *random = rng;
        Ok(encoded)
    }
    /// One source reinforcement cadence: sorted record slots, one shared
    /// carrier, cross-house retry, prepend, and optional reserve replacement.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the resulting `ReinforcementReport`, or a live-world error if the action cannot be resolved.
    pub fn reinforcement_pass(
        &mut self,
        assets: &GameAssets,
        viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<ReinforcementReport, LiveError> {
        let mut report = ReinforcementReport::default();
        let mut shared = None;
        let mut slots = self
            .reinforcements
            .iter()
            .map(|r| r.slot)
            .collect::<Vec<_>>();
        slots.sort_unstable();
        for slot in slots {
            let i = self
                .reinforcements
                .iter()
                .position(|r| r.slot == slot)
                .unwrap();
            report.visited += 1;
            let record = self.reinforcements[i].clone();
            if record.remaining_passes == 0 {
                continue;
            }
            if record.remaining_passes > 1 {
                self.reinforcements[i].remaining_passes -= 1;
                continue;
            }
            let mut trial = self.clone();
            let mut rng = *random;
            let u = trial
                .field_operand_record(record.unit)
                .ok_or(LiveError::MissingUnit)?
                .clone();
            // Before the final mission, the signed retained Troopers and
            // Trooper tallies gate Sardaukar delivery. A full count defers
            // the record for ten HOUSE reinforcement passes without RNG.
            if trial.mission.stage <= 8 && u.owner == House::Sardaukar {
                let infantry = [3, 5]
                    .into_iter()
                    .map(|kind| {
                        let kind = FieldKind::from_id(kind).unwrap();
                        i16::from(trial.owned_field_count(u.owner, kind) as i8)
                    })
                    .sum::<i16>();
                if infantry >= 10 {
                    trial.reinforcements[i].remaining_passes = 10;
                    *self = trial;
                    report.deferred += 1;
                    continue;
                }
            }
            let destination = trial.spawn_cell(assets, 7, viewport, &mut rng)?;
            let Some(destination) = destination.filter(|&c| trial.map.active(c)) else {
                trial.reinforcements[i].remaining_passes = 10;
                *self = trial;
                *random = rng;
                report.deferred += 1;
                continue;
            };
            let mut carrier = shared;
            if carrier.is_none() {
                carrier = trial.spawn_transport_inner(
                    assets,
                    u.owner,
                    FieldKind::from_id(0).unwrap(),
                    Some(Target::Cell(destination)),
                    viewport,
                    &mut rng,
                )?;
            }
            if let Some(c) =
                carrier.filter(|&id| trial.unit(id).is_some_and(|a| a.owner == u.owner))
            {
                // The source only prepends the operand. An ordinary
                // reserve joins the carrier; vacancy and reuse keep their
                // own lifetime, position and prior registration.
                if u.location == UnitLocation::Reserve {
                    trial.unit_mut(u.id)?.location = UnitLocation::InCarrier(c);
                }
                trial.unit_mut(c)?.transport.cargo.insert(0, u.id);
                trial.reinforcements.remove(i);
                report.loaded += 1;
                if record.repeat {
                    if let Some(new) = trial.create_transport_actor(
                        assets,
                        u.owner,
                        u.kind,
                        UnitLocation::Reserve,
                        Heading::from_byte(0),
                        &mut rng,
                    )? {
                        let mut next = record;
                        next.unit = new;
                        next.remaining_passes = next.interval_passes;
                        trial.reinforcements.push(next);
                        report.repeated += 1;
                    }
                }
            } else {
                trial.reinforcements[i].remaining_passes = 1;
                report.deferred += 1;
            }
            shared = carrier;
            *self = trial;
            *random = rng;
        }
        Ok(report)
    }
    /// Obtain the ensure harvester for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn ensure_harvester(
        &mut self,
        assets: &GameAssets,
        owner: House,
        viewport: Viewport,
        random: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let kind = FieldKind::from_id(16).unwrap();
        let carryall = FieldKind::from_id(0).unwrap();
        // The source first checks the head payload of each deployed
        // carrier by FIELD admission, even if it is vacant or the
        // payload belongs to another house. Then it scans all fields.
        if self
            .matching_fields(FieldPresence::Deployed, Some(owner), Some(carryall))
            .any(|carrier| {
                carrier
                    .transport
                    .cargo
                    .first()
                    .and_then(|&id| self.field_operand_record(id))
                    .is_some_and(|u| u.kind == kind)
            })
            || self.field_exists(Some(owner), Some(kind))
        {
            return Ok(true);
        }
        let Some(b) = self
            .buildings
            .iter()
            .find(|b| b.placed() && b.owner == owner && b.kind.id() == 12)
            .map(|b| b.id)
        else {
            return Ok(false);
        };
        // 048060 returns one when the refinery exists even if the
        // attempted constructor returns null. The owner retry word is
        // maintained by the transport constructor, not a pending error.
        self.spawn_transport(
            assets,
            owner,
            kind,
            Some(Target::Building(b)),
            viewport,
            random,
        )?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
