//! Allied refinery intake, refining and ordered cargo release.
use super::{
    geometry::{cell_distance, Position},
    live::{LiveError, PendingEffect},
    map::packed_neighbor,
    motion::Orientation,
    scripts::GameRandom,
    BuildingId, UnitId, UnitLocation, World,
};
use crate::{
    assets::GameAssets,
    mission::{Cell, Heading, HealthRatio},
};

/// The possible cargo status values used by refinery.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u16)]
#[derive(save_derive::Save)]
pub enum CargoStatus {
    /// No entry is present in this slot.
    #[default]
    Empty = 0,
    /// The reserved alternative for cargo status.
    Reserved = 1,
    /// The state is ready for the next operation.
    Ready = 2,
    /// The admitted constructor record has not initialized facility state.
    Unavailable = 0xffff,
}
impl CargoStatus {
    /// Construct the cargo status from the supplied word.
    ///
    /// - `word` The encoded 16-bit word.
    ///
    /// Returns the word if it is available.
    pub fn from_word(word: u16) -> Option<Self> {
        match word {
            0 => Some(Self::Empty),
            1 => Some(Self::Reserved),
            2 => Some(Self::Ready),
            0xffff => Some(Self::Unavailable),
            _ => None,
        }
    }
}

/// The refine batch used by the refinery module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefineBatch {
    /// The amount stored for this refine batch.
    pub amount: u8,
    /// The income stored for this refine batch.
    pub income: u16,
}

/// The refinery exit used by the refinery module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefineryExit {
    /// The field unit to inspect or update.
    pub unit: UnitId,
    /// The map cell to inspect or update.
    pub cell: Cell,
    /// Logical source sound cue; playback belongs to the audio host.
    pub sound: Option<u16>,
}

impl World {
    /// A facility status write also refreshes its registered map cells.
    /// Detached and already dismantled facilities have no cells to paint.
    ///
    /// - `id` The identity of the structure involved in the operation.
    /// - `status` Status returned by the operation being checked.
    pub(super) fn set_building_cargo_status(&mut self, id: BuildingId, status: CargoStatus) {
        let building = &mut self.buildings[id.0];
        building.cargo_status = status;
        // An overlapping construction may have replaced the registration
        // without retiring this building. Status writes repaint the entire
        // live footprint; only actual retirement or deferred admission gates it.
        if building.placed() && !building.construction.footprint_retired {
            self.map
                .paint_building_footprint(building, &self.field_allocations);
        }
    }

    /// Receive the refinery payload.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `building` The identity of the structure to inspect or update.
    ///
    /// Returns the resulting world-space position, or a live-world error if the action cannot be resolved.
    pub(super) fn receive_refinery_payload(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        building: BuildingId,
    ) -> Result<Position, LiveError> {
        let b = self
            .buildings
            .get(building.0)
            .ok_or(LiveError::InvalidPosition)?;
        let inner = Position {
            x: i32::from(b.origin.x) * 256 + 640,
            y: i32::from(b.origin.y) * 256 + 384,
        };
        let status = if assets.catalog.buildings[b.kind.id()].stats.flags & 16 != 0 {
            CargoStatus::Ready
        } else {
            CargoStatus::Reserved
        };
        self.suspend_for_facility(assets, id, building)?;
        let unit = self.unit_mut(id)?;
        unit.motion.primary = Orientation {
            current: Heading::from_byte(128),
            desired: Heading::from_byte(0),
            step: 0,
        };
        unit.transport.drop_candidate = Some(inner);
        unit.combat.body_hidden = false;
        // Refinery intake refreshes the turned body before revealing it
        // at the interior; the actor stays detached from map occupancy.
        self.refresh_unit_sprite(assets, id)?;
        self.buildings[building.0].prepend_cargo(id);
        self.set_building_cargo_status(building, status);
        Ok(inner)
    }

    /// One refinery callback. A final nonzero batch still returns Some;
    /// a later empty callback sets the ready state and returns None.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `building` The identity of the structure to inspect or update.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the refine spice if available, or an error if the operation fails.
    pub fn refine_spice(
        &mut self,
        assets: &GameAssets,
        building: BuildingId,
        random: &mut GameRandom,
    ) -> Result<Option<RefineBatch>, LiveError> {
        let b = self.building(building).ok_or(LiveError::InvalidPosition)?;
        if b.kind.id() != 12 {
            return Err(LiveError::Pending(PendingEffect::BuildingEntry));
        }
        let Some(id) = self.field_chain_link(super::traversal::Target::Building(building)) else {
            self.set_building_cargo_status(building, CargoStatus::Empty);
            return Ok(None);
        };
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.location != UnitLocation::InBuilding(building) {
            return Err(LiveError::Pending(PendingEffect::BuildingEntry));
        }
        if u.spice.load == 0 {
            self.set_building_cargo_status(building, CargoStatus::Ready);
            return Ok(None);
        }
        let max = assets.catalog.buildings[b.kind.id()].stats.max_health;
        let rate = (3 * u32::from(HealthRatio::scaled_fraction(max, b.health)) + 80) / 256;
        let amount = rate.max(1).min(u32::from(u.spice.load)) as u8;
        let selected = self.mission.house;
        let factor = if self.manual_owner(u.owner) {
            7
        } else {
            6 + u16::from(random.next_byte() & 3)
        };
        let income = factor * u16::from(amount);
        let owner = b.owner;
        let floor = if let Some(net) = self.skirmish.as_mut() {
            net.income[owner.id()] += u64::from(income);
            net.floors[owner.id()]
        } else {
            let group = usize::from(!assets.world_rules.related(selected, owner, selected));
            self.spice_income[group] = self.spice_income[group].wrapping_add(income).min(65000);
            self.credit_floor
        };
        let house = &mut self.houses[owner.id()];
        let cap = house.storage.max(floor).min(i32::MAX as u32);
        house.credits = (house.credits as u32)
            .wrapping_add(u32::from(income))
            .min(cap) as i32;
        let u = self.unit_mut(id)?;
        u.spice.load -= amount;
        if u.spice.load == 0 {
            u.spice.has_load = false;
        }
        if let Some(s) = self.scripts.buildings.get_mut(&building) {
            s.delay = 6;
        }
        Ok(Some(RefineBatch { amount, income }))
    }

    /// Source perimeter walk, including its alternating increment and
    /// reset rule. Restrict the cargo and footprint to the verified refinery.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `building` The identity of the structure to inspect or update.
    /// - `seek` Whether seek applies to this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the refinery exit cell if available, or an error if the operation fails.
    pub fn refinery_exit_cell(
        &mut self,
        assets: &GameAssets,
        building: BuildingId,
        seek: bool,
        random: &mut GameRandom,
    ) -> Result<Option<Cell>, LiveError> {
        let b = self.building(building).ok_or(LiveError::InvalidPosition)?;
        if b.kind.id() != 12 {
            return Err(LiveError::Pending(PendingEffect::BuildingEntry));
        }
        self.facility_exit_cell(assets, building, seek, random)
    }
    /// Obtain the facility exit cell for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `building` The identity of the structure to inspect or update.
    /// - `seek` Whether seek applies to this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the facility exit cell if available, or an error if the operation fails.
    pub fn facility_exit_cell(
        &mut self,
        assets: &GameAssets,
        building: BuildingId,
        seek: bool,
        random: &mut GameRandom,
    ) -> Result<Option<Cell>, LiveError> {
        let b = self.building(building).ok_or(LiveError::InvalidPosition)?;
        let Some(id) = b.access.occupant else {
            return Ok(None);
        };
        let u = self
            .field_operand_record(id)
            .ok_or(LiveError::MissingUnit)?;
        let id = u.id;
        let movement_class = assets.catalog.fields[u.kind.id()].movement_class;
        let origin = b.origin;
        let shape = usize::from(assets.catalog.buildings[b.kind.id()].footprint_id);
        let table = &assets.geometry.exit_offsets;
        if shape >= table.len() {
            return Err(LiveError::Pending(PendingEffect::BuildingEntry));
        }
        let spice = if seek {
            self.map.find_spice(assets, origin, 32)
        } else {
            None
        };
        if spice.is_some() {
            self.units[id.0].spice.search_failed = false;
        }
        let mut index = i16::from(random.next_byte() & 15);
        let mut remaining = 16i16;
        let mut best = None;
        let mut distance = 0;
        while remaining > 0 {
            let offset = if index == 16 {
                table.get(shape + 1).map_or(0, |v| v[0])
            } else {
                table[shape][index as usize]
            };
            if offset != 0 {
                if let Some(c) = packed_neighbor(origin, offset) {
                    let t = self.map.at(c);
                    let class = self.map.spice_class(assets, c);
                    if self.map.active(c)
                        && !t.has_field_registration()
                        && !t.has_building_registration()
                        && class != 11
                        && (!matches!(class, 6 | 7) || movement_class == 0)
                    {
                        if let Some(spice) = spice {
                            let d = cell_distance(c, spice);
                            if distance == 0 || d < distance {
                                best = Some(c);
                                distance = d;
                            }
                        } else {
                            return Ok(Some(c));
                        }
                    }
                }
            }
            index += 1;
            remaining -= 1;
            if index > 15 || table[shape][index as usize] == 0 {
                remaining -= 16 - index;
                index = 0;
            } else {
                index += 1;
            }
        }
        Ok(best)
    }

    /// Redeploy the refinery's current payload and return its delivery cue.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `building` The identity of the structure to inspect or update.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns the refinery if available, or an error if the operation fails.
    pub fn deliver_refinery(
        &mut self,
        assets: &GameAssets,
        building: BuildingId,
        random: &mut GameRandom,
    ) -> Result<Option<RefineryExit>, LiveError> {
        let b = self.building(building).ok_or(LiveError::InvalidPosition)?;
        let Some(id) = b.access.occupant else {
            return Ok(None);
        };
        let origin = b.origin;
        let owner = b.owner;
        let actor = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let kind = actor.kind.id();
        let harvester = kind == 16;
        let air = assets.catalog.fields[kind].movement_class == 4;
        let speed = actor.motion.speed;
        let direct_air = air && self.deploy_payload(assets, id, origin, actor.heading())?;
        let cell = if direct_air {
            self.unit_mut(id)?.motion.speed = speed;
            origin
        } else {
            let Some(cell) = self.refinery_exit_cell(assets, building, harvester, random)? else {
                return Ok(None);
            };
            let corner = Position {
                x: i32::from(origin.x) * 256,
                y: i32::from(origin.y) * 256,
            };
            let heading = Heading::from_byte(
                assets
                    .geometry
                    .bearing(corner, Position::center(cell))
                    .units()
                    & 0xe0,
            );
            self.merge_facility_visibility(id, building);
            if !self.deploy_payload(assets, id, cell, heading)? {
                return Ok(None);
            }
            self.unit_mut(id)?.motion.secondary.request(
                heading,
                true,
                assets.catalog.fields[kind].turn_rate_base,
            );
            cell
        };
        if let Some(carrier) = self.facility_link(building) {
            self.unlink_transport(assets, carrier);
        }
        let b = &mut self.buildings[building.0];
        b.advance_cargo_head();
        b.access.reserved_for = None;
        if b.access.occupant.is_none() {
            self.set_building_cargo_status(building, CargoStatus::Empty);
        }
        let sound = (owner == self.mission.house && !direct_air)
            .then_some(owner.id() as u16 + if harvester { 0x44 } else { 0x1e });
        Ok(Some(RefineryExit {
            unit: id,
            cell,
            sound,
        }))
    }
}
