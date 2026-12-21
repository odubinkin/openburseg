//! Independent authored layouts and session-scoped authority. Campaign resources
//! are borrowed exclusively and their relation matrix is restored on exit.
use super::*;
mod execute;
use crate::{
    battlefield::MapTemplate,
    mission::{HealthRatio, MissionConditions, Region, StructureSpawn, UnitSpawn},
    network::{lobby::RoomState, Status, DRAW, EMPTY},
};
use scheduler::{MissionSimulation, Progress};
use scripts::{GameRandom, Viewport};
use std::collections::{BTreeSet, VecDeque};

#[derive(Debug, Clone)]
pub(super) struct MatchRules {
    pub floors: [u32; 6],
    pub income: [u64; 6],
    pub unit_losses: [u32; 6],
    pub structure_losses: [u32; 6],
    pub cosmetic: GameRandom,
    pub market: crate::network::Market,
    pub sight: Box<[u8; 4096]>,
}
impl World {
    pub(super) fn manual_owner(&self, owner: House) -> bool {
        self.issuer_house(owner) == owner
    }
    pub(super) fn issuer_house(&self, owner: House) -> House {
        if self.skirmish.is_some() && self.house_setup[owner.id()].is_some() {
            owner
        } else {
            self.mission.house
        }
    }
    pub(super) fn refresh_skirmish_technology(&mut self, owner: House) {
        let mut mask = self
            .buildings
            .iter()
            .filter(|b| b.owner == owner && b.placed() && !b.destroying && b.health > 0)
            .fold(0, |m, b| m | 1u32 << b.kind.id());
        if mask & (1 << 4) != 0 {
            mask |= 1 << 3
        }
        self.houses[owner.id()].technology = mask
    }
    pub(super) fn initialize_skirmish_houses(&mut self) {
        if self.skirmish.is_none() {
            return;
        }
        self.house_automation.fill(false);
        for house in House::ALL {
            let h = &mut self.houses[house.id()];
            h.active = self.house_setup[house.id()].is_some();
            h.harvester_retry = 0;
            self.refresh_skirmish_technology(house)
        }
    }
    pub(crate) fn observe_sight(
        &self,
        assets: &GameAssets,
        house: House,
        mut reveal: impl FnMut(Cell),
    ) {
        let rules = &assets.world_rules;
        let mut area = |center: Cell, radius: u8| {
            for c in WorldMap::radius_cells(center, radius).filter(|&c| self.map.active(c)) {
                reveal(c)
            }
        };
        for u in self.units.iter().filter(|u| u.owner == house && u.alive()) {
            if let Some(c) = u.cell() {
                area(c, rules.fields[u.kind.id()].sight)
            }
        }
        for b in self
            .buildings
            .iter()
            .filter(|b| b.owner == house && b.placed() && !b.destroying)
        {
            let shape = &assets.battlefield.animations.footprints
                [usize::from(assets.catalog.buildings[b.kind.id()].footprint_id)];
            if let Some(center) = WorldMap::building_sight_center(b.origin, shape) {
                area(center, rules.buildings[b.kind.id()].sight)
            }
        }
    }
    pub(crate) fn owner_totals(&self, owner: House) -> (u64, u32, u32) {
        let i = owner.id();
        self.skirmish.as_ref().map_or((0, 0, 0), |s| {
            (s.income[i], s.unit_losses[i], s.structure_losses[i])
        })
    }
    fn refresh_sight(&mut self, assets: &GameAssets) {
        let mut sight = [0u8; 4096];
        for h in House::ALL {
            self.observe_sight(assets, h, |c| sight[c.index()] |= 1 << h.id());
        }
        *self.skirmish.as_mut().unwrap().sight = sight;
    }
    fn survives(&self, h: House) -> bool {
        self.buildings.iter().any(|b| {
            b.owner == h
                && b.placed()
                && !b.kind.is_terrain()
                && !b.destroying
                && !b.construction.footprint_retired
                && b.health != 0
        }) || self.units.iter().any(|u| {
            u.permanent_owner == h
                && u.kind.id() == 17
                && u.alive()
                && match u.location {
                    UnitLocation::Deployed(_) => true,
                    UnitLocation::InCarrier(id) => self.unit(id).is_some_and(Unit::alive),
                    UnitLocation::InBuilding(id) => {
                        self.building(id).is_some_and(|b| !b.destroying)
                    }
                    _ => false,
                }
        })
    }
    fn retire_house(
        &mut self,
        assets: &GameAssets,
        h: House,
    ) -> std::result::Result<(), live::LiveError> {
        let controlled: Vec<_> = self
            .units
            .iter()
            .filter(|u| u.allocated() && u.controlled() && (u.owner == h || u.permanent_owner == h))
            .map(|u| u.id)
            .collect();
        for id in controlled {
            self.expire_control(assets, id, 255)?;
        }
        let buildings: Vec<_> = self
            .buildings
            .iter()
            .filter(|b| b.placed() && b.owner == h)
            .map(|b| b.id)
            .collect();
        for id in buildings {
            self.demolish_building(assets, id)?
        }
        let units: Vec<_> = self
            .units
            .iter()
            .filter(|u| u.allocated() && u.permanent_owner == h)
            .map(|u| u.id)
            .collect();
        for id in units {
            if self.unit(id).is_some() {
                self.release_unit(assets, id)?
            }
        }
        self.starport.pending[h.id()].clear();
        self.starport.delivery_timer[h.id()] = 0;
        self.houses[h.id()].active = false;
        self.rebuild_orders[h.id()].fill(None);
        Ok(())
    }
}

#[derive(Debug)]
pub struct Preset {
    pub id: u16,
    pub revision: u16,
    pub template: MapTemplate,
    pub starts: Vec<(Cell, Heading)>,
    pub spice: Vec<Cell>,
}
fn invalid(reason: &str) -> AssetError {
    AssetError::invalid(format!("skirmish: {reason}"))
}
impl Preset {
    pub fn authored(assets: &GameAssets, id: u16) -> Result<Self> {
        let starts = match id {
            2 => vec![
                (Cell { x: 10, y: 27 }, Heading::from_byte(64)),
                (Cell { x: 48, y: 27 }, Heading::from_byte(192)),
            ],
            3 => vec![
                (Cell { x: 10, y: 10 }, Heading::from_byte(96)),
                (Cell { x: 48, y: 10 }, Heading::from_byte(160)),
                (Cell { x: 29, y: 48 }, Heading::from_byte(0)),
            ],
            _ => return Err(invalid("unsupported layout")),
        };
        let tile = |accept: fn(i8) -> bool| -> Result<u8> {
            (1..=255u8)
                .find(|&t| {
                    !matches!(t, 176 | 192)
                        && assets
                            .battlefield
                            .classes
                            .get(t as usize)
                            .is_some_and(|&class| accept(class))
                })
                .ok_or_else(|| invalid("terrain catalog"))
        };
        let sand = tile(|c| c == 0)?;
        let rock = tile(|c| matches!(c, 4 | 5)).or_else(|_| tile(|c| c == 0))?;
        let resource = tile(|c| c == 8)?;
        let mut cells = vec![sand; 4096];
        let mut spice = Vec::new();
        for &(start, _) in &starts {
            for y in start.y - 4..=start.y + 6 {
                for x in start.x - 4..=start.x + 9 {
                    cells[Cell { x, y }.index()] = rock
                }
            }
            let sy = if start.y > 32 {
                start.y - 9
            } else {
                start.y + 10
            };
            for y in sy..sy + 3 {
                for x in start.x..start.x + 6 {
                    spice.push(Cell { x, y })
                }
            }
        }
        for y in 29..=33 {
            for x in 29..=33 {
                spice.push(Cell { x, y })
            }
        }
        for &c in &spice {
            cells[c.index()] = resource
        }
        Ok(Self {
            id,
            revision: 1,
            template: MapTemplate { side: 64, cells },
            starts,
            spice,
        })
    }
    pub fn digest(&self) -> [u8; 32] {
        let mut hash = blake3::Hasher::new();
        hash.update(&self.id.to_le_bytes());
        hash.update(&self.revision.to_le_bytes());
        hash.update(&self.template.cells);
        for (c, h) in &self.starts {
            hash.update(&[c.x, c.y, h.units()]);
        }
        *hash.finalize().as_bytes()
    }
    fn validate(&self, assets: &GameAssets, world: &World) -> Result<()> {
        let mut taken = BTreeSet::new();
        for b in world.buildings.iter() {
            if b.footprint
                .iter()
                .any(|&c| !world.map.active(c) || !taken.insert(c))
            {
                return Err(invalid("overlapping footprints"));
            }
        }
        let mut starts = Vec::new();
        for u in world.units.iter() {
            let c = u.cell().ok_or_else(|| invalid("missing harvester"))?;
            if !taken.insert(c) {
                return Err(invalid("occupied start"));
            }
            starts.push(c);
            let power = BuildingKind::from_id(9)?;
            if !WorldMap::radius_cells(c, 9)
                .any(|p| world.placement(assets, u.owner, power, p).valid)
            {
                return Err(invalid("no space for power"));
            }
        }
        if starts.len() != self.starts.len() || world.buildings.len() != starts.len() * 2 {
            return Err(invalid("incomplete bases"));
        }
        let mut queue = VecDeque::from([starts[0]]);
        let mut seen = [false; 4096];
        while let Some(c) = queue.pop_front() {
            if seen[c.index()] {
                continue;
            }
            seen[c.index()] = true;
            for n in [
                Cell { x: c.x - 1, ..c },
                Cell { x: c.x + 1, ..c },
                Cell { y: c.y - 1, ..c },
                Cell { y: c.y + 1, ..c },
            ] {
                if !world.map.active(n) || seen[n.index()] || world.map.building_at(n).is_some() {
                    continue;
                }
                let class = world.map.spice_class(assets, n);
                if assets
                    .world_rules
                    .terrain
                    .get(class as usize)
                    .is_some_and(|t| t.speed[2] != 0)
                {
                    queue.push_back(n)
                }
            }
        }
        if starts.iter().any(|c| !seen[c.index()]) || !self.spice.iter().any(|c| seen[c.index()]) {
            return Err(invalid("unreachable start or spice"));
        }
        Ok(())
    }
    fn construct(
        &self,
        assets: &GameAssets,
        room: &RoomState,
        rng: &mut GameRandom,
    ) -> Result<World> {
        let mut setup = Vec::new();
        let mut focus = None;
        for (i, &id) in room.houses.iter().filter(|&&id| id != EMPTY).enumerate() {
            let (cell, heading) = self.starts[(i + room.rotation as usize) % self.starts.len()];
            focus.get_or_insert(cell);
            let owner = House::from_id(id.into())?;
            setup.push(Setup::House(HouseSetup {
                house: owner,
                human: true,
                initial_credits: i32::from(room.credits),
                credit_goal: 0,
                unit_limit: 60 / self.id,
            }));
            for (kind, x) in [(8, cell.x), (12, cell.x + 4)] {
                setup.push(Setup::Structure(StructureSpawn {
                    owner,
                    kind: BuildingKind::from_id(kind)?,
                    cell: Cell { x, ..cell },
                    mode: StructureMode::Direct,
                }));
            }
            setup.push(Setup::Unit(UnitSpawn {
                owner,
                kind: FieldKind::from_id(16)?,
                cell: Cell {
                    x: cell.x + 5,
                    y: cell.y + 4,
                },
                heading,
                order: Order::Harvest,
                health: HealthRatio::from_raw(256),
            }));
        }
        let mission = MissionDefinition {
            house: House::from_id(room.houses[0].into())?,
            stage: 9,
            region: Region::Full,
            map_id: 0,
            initial_cells: [focus.ok_or_else(|| invalid("empty roster"))?; 2],
            legacy_labels: Default::default(),
            header_option: 0,
            conditions: MissionConditions {
                victory_flags: 0,
                ending_flags: 0,
            },
            setup,
        };
        let map = WorldMap::from_cells(&mission, &assets.world_rules, &self.template)?;
        let rules = MatchRules {
            floors: [room.credits.into(); 6],
            income: [0; 6],
            unit_losses: [0; 6],
            structure_losses: [0; 6],
            sight: Box::new([0; 4096]),
            market: Default::default(),
            cosmetic: GameRandom::new([2, 3, 4]),
        };
        let world = World::initialize_map(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
            rng,
            map,
            Some(Box::new(rules)),
        )?;
        self.validate(assets, &world)?;
        Ok(world)
    }
}

pub struct Host<'a> {
    assets: &'a mut GameAssets,
    relations: [[[bool; 6]; 6]; 6],
    pub(crate) simulation: MissionSimulation,
    room: RoomState,
    status: Status,
    surrendered: u8,
}
impl Drop for Host<'_> {
    fn drop(&mut self) {
        self.assets.world_rules.relations = self.relations;
    }
}
impl<'a> Host<'a> {
    pub fn new(assets: &'a mut GameAssets, room: RoomState, seed: [u8; 3]) -> Result<Self> {
        room.validate().map_err(|_| invalid("room"))?;
        if room.humans().count_ones() < 2
            || room.houses.iter().filter(|&&h| h != EMPTY).count() != room.preset() as usize
        {
            return Err(invalid("roster"));
        }
        let preset = Preset::authored(assets, room.preset())?;
        let relations = assets.world_rules.relations;
        assets.world_rules.relations = std::array::from_fn(|_| {
            std::array::from_fn(|a| {
                std::array::from_fn(|b| {
                    // Palace auxiliaries fight for Atreides. Other non-seat owners
                    // have no controller or shared team with a playable house.
                    a == b
                        || matches!(
                            (House::ALL[a], House::ALL[b]),
                            (House::Fremen, House::Atreides) | (House::Atreides, House::Fremen)
                        )
                })
            })
        });
        let mut random = GameRandom::new(seed);
        let mut world = match preset.construct(assets, &room, &mut random) {
            Ok(world) => world,
            Err(error) => {
                assets.world_rules.relations = relations;
                return Err(error);
            }
        };
        world.reprice(assets, &mut random);
        world.refresh_sight(assets);
        let simulation = MissionSimulation::new(world, random, 0, u64::MAX);
        Ok(Self {
            assets,
            relations,
            simulation,
            room,
            status: Status {
                eliminated: 0,
                winner: None,
            },
            surrendered: 0,
        })
    }
    pub fn assets(&self) -> &GameAssets {
        self.assets
    }
    pub fn world(&self) -> &World {
        self.simulation.world()
    }
    pub fn room(&self) -> &RoomState {
        &self.room
    }
    pub fn status(&self) -> &Status {
        &self.status
    }
    pub fn tick(&self) -> u64 {
        self.simulation.tick()
    }
    pub fn surrender(&mut self, seat: u8) {
        if seat < 3 {
            self.surrendered |= self.room.occupied & (1 << seat)
        }
    }
    pub fn step(&mut self) -> Result<bool> {
        if self.status.winner.is_some() {
            return Ok(false);
        }
        let next = self.tick() + 1;
        if next.is_multiple_of(1500) {
            self.simulation
                .transaction(|world, rng| {
                    world.reprice(self.assets, rng);
                    Ok(())
                })
                .map_err(|_| invalid("market"))?;
        }
        let viewport = Viewport {
            origin: Cell { x: 1, y: 1 },
        };
        let Progress::Completed(_) = self.simulation.advance(self.assets, next, viewport) else {
            return Err(invalid("incomplete host pass"));
        };
        let world = self
            .simulation
            .world_mut()
            .ok_or_else(|| invalid("active pass"))?;
        let old = self.status.eliminated;
        let mut eliminated = old | self.surrendered;
        for (seat, &id) in self.room.houses.iter().enumerate() {
            if id == EMPTY || old & (1 << seat) != 0 {
                continue;
            }
            let house = House::ALL[id as usize];
            world.refresh_skirmish_technology(house);
            if !world.survives(house) {
                eliminated |= 1 << seat
            }
        }
        for (seat, &id) in self.room.houses.iter().enumerate() {
            if (eliminated ^ old) & (1 << seat) != 0 {
                world
                    .retire_house(self.assets, House::ALL[id as usize])
                    .map_err(|_| invalid("seat retirement"))?;
            }
        }
        world.refresh_sight(self.assets);
        let live = self.room.occupied & !eliminated;
        self.status = Status {
            eliminated,
            winner: match live.count_ones() {
                0 => Some(DRAW),
                1 => Some(live.trailing_zeros() as u8),
                _ => None,
            },
        };
        Ok(true)
    }
}
