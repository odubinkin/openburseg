//! Host-only contact table. Dropping a contact also drops its reverse mapping.
use super::*;
use crate::{
    assets::GameAssets,
    mission::{Cell, House},
    world::{
        construction::Product, geometry::Position, map::WorldMap, BuildingId, UnitId, UnitLocation,
        World,
    },
};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Actor {
    Unit(UnitId),
    Building(BuildingId),
}

pub struct Projection {
    view: PlayerWorldView,
    contacts: BTreeMap<Actor, Handle>,
    samples: BTreeMap<UnitId, (u64, Position)>,
    serial: u32,
}
fn anchor(tick: u64, p: Position, heading: u8, turret: u8) -> Pose {
    Pose {
        tick,
        x: p.x,
        y: p.y,
        dx: 0,
        dy: 0,
        heading,
        turret,
    }
}
fn cell_of(pose: &Pose, tick: u64) -> Option<u16> {
    let (x, y) = pose.sample(tick);
    Position { x, y }.cell().map(|c| c.index() as u16)
}
fn economy(world: &World, house: House) -> Economy {
    let h = &world.houses[house.id()];
    Economy {
        credits: h.credits,
        storage: h.storage,
        power: h.power_produced,
        usage: h.power_used,
        technology: h.technology,
        radar: h.technology & (1 << 18) != 0 && h.power_used <= h.power_produced,
    }
}
impl Projection {
    pub fn new(
        identity: Identity,
        settings: Settings,
        world: &World,
        assets: &GameAssets,
    ) -> Result<Self> {
        let house = settings
            .houses
            .get(identity.seat as usize)
            .and_then(|&h| House::ALL.get(h as usize))
            .ok_or(Error::Identity)?;
        let view = PlayerWorldView {
            identity,
            settings,
            status: Status {
                eliminated: 0,
                winner: None,
            },
            tick: 0,
            economy: economy(world, *house),
            cells: BTreeMap::new(),
            entities: BTreeMap::new(),
        };
        view.validate()?;
        let mut result = Self {
            view,
            contacts: BTreeMap::new(),
            samples: BTreeMap::new(),
            serial: 0,
        };
        result.observe(world, assets, 0, result.view.status.clone())?;
        Ok(result)
    }
    pub fn view(&self) -> &PlayerWorldView {
        &self.view
    }
    pub fn resolve(&self, id: Handle) -> Option<Actor> {
        self.contacts
            .iter()
            .find_map(|(actor, &handle)| (id == handle).then_some(*actor))
    }
    fn allocate(&mut self, kind: u8) -> Result<Handle> {
        self.serial = self.serial.checked_add(1).ok_or(Error::Limit)?;
        Ok(Handle {
            kind,
            serial: self.serial,
        })
    }
    fn contact(&mut self, actor: Actor) -> Result<Handle> {
        if let Some(&handle) = self.contacts.get(&actor) {
            return Ok(handle);
        }
        let handle = self.allocate(match actor {
            Actor::Unit(_) => UNIT,
            Actor::Building(_) => BUILDING,
        })?;
        self.contacts.insert(actor, handle);
        Ok(handle)
    }
    fn motion(
        &mut self,
        id: Handle,
        unit: UnitId,
        tick: u64,
        p: Position,
        heading: u8,
        turret: u8,
    ) -> Pose {
        let mut next = anchor(tick, p, heading, turret);
        if let Some((prev, at)) = self.samples.insert(unit, (tick, p)) {
            if prev.checked_add(1) == Some(tick)
                && p.x.abs_diff(at.x) <= 256
                && p.y.abs_diff(at.y) <= 256
            {
                next.dx = (p.x - at.x) as i16;
                next.dy = (p.y - at.y) as i16;
            }
        }
        if let Some(old) = self.view.entities.get(&id).and_then(|e| e.pose.as_ref()) {
            let (x, y) = old.sample(tick);
            let moving = next.dx != 0 || next.dy != 0;
            let tolerance = if moving { 8 } else { 0 };
            if (!moving || tick - old.tick < 5)
                && (old.heading, old.turret, old.dx, old.dy) == (heading, turret, next.dx, next.dy)
                && x.abs_diff(p.x) <= tolerance
                && y.abs_diff(p.y) <= tolerance
            {
                return old.clone();
            }
        }
        next
    }
    /// Observe once after each committed tick, before the host drains impact cues.
    pub fn observe(
        &mut self,
        world: &World,
        assets: &GameAssets,
        tick: u64,
        status: Status,
    ) -> Result<Vec<Cue>> {
        if tick < self.view.tick {
            return Err(Error::Gap);
        }
        if self.view.defeated() || status.eliminated & (1 << self.view.identity.seat) != 0 {
            self.contacts.clear();
            self.view.status = status;
            self.view.tick = tick;
            return Ok(Vec::new());
        }
        let house = House::ALL[self.view.house() as usize];
        self.view.tick = tick;
        self.view.status = status;
        self.view.economy = economy(world, house);
        for terrain in self.view.cells.values_mut() {
            terrain.visible = false
        }
        let rules = &assets.world_rules;
        let mut reveal = |center: Cell, radius: u8| {
            for c in WorldMap::radius_cells(center, radius).filter(|&c| world.map.active(c)) {
                let t = world.map.at(c);
                let overlay = if (rules.fog[0]..=rules.fog[15]).contains(&t.overlay) {
                    0
                } else {
                    t.overlay
                };
                self.view.cells.insert(
                    c.index() as u16,
                    Terrain {
                        visible: true,
                        ground: t.ground,
                        overlay,
                    },
                );
            }
        };
        for u in world
            .units()
            .iter()
            .filter(|u| u.owner == house && u.alive())
        {
            if let Some(c) = u.cell() {
                reveal(c, rules.fields[u.kind.id()].sight)
            }
        }
        for b in world
            .buildings()
            .iter()
            .filter(|b| b.owner == house && b.placed() && !b.destroying)
        {
            let shape = &assets.battlefield.animations.footprints
                [usize::from(assets.catalog.buildings[b.kind.id()].footprint_id)];
            if let Some(center) = WorldMap::building_sight_center(b.origin, shape) {
                reveal(center, rules.buildings[b.kind.id()].sight)
            }
        }
        let mut entities = BTreeMap::new();
        for u in world.units().iter().filter(|u| u.allocated()) {
            let own = u.owner == house;
            if !own
                && !u
                    .cell()
                    .is_some_and(|c| self.view.visible(c.index() as u16))
            {
                continue;
            }
            let id = self.contact(Actor::Unit(u.id))?;
            let pose = u.position().map(|p| {
                self.motion(
                    id,
                    u.id,
                    tick,
                    p,
                    u.heading().units(),
                    u.motion.secondary.current.units(),
                )
            });
            entities.insert(
                id,
                Entity {
                    model: u.kind.id() as u16,
                    owner: u.owner.id() as u8,
                    health: u.health,
                    pose,
                    transported: matches!(
                        u.location,
                        UnitLocation::InCarrier(_) | UnitLocation::InBuilding(_)
                    ),
                    animation: u.animation_frame,
                    cargo: own.then_some(u.spice.load),
                    facility: None,
                    expires: None,
                },
            );
        }
        for b in world
            .buildings()
            .iter()
            .filter(|b| b.placed() && !b.construction.footprint_retired)
        {
            let own = b.owner == house;
            if !own
                && !b
                    .footprint
                    .iter()
                    .any(|c| self.view.visible(c.index() as u16))
            {
                continue;
            }
            let id = self.contact(Actor::Building(b.id))?;
            let state = &b.construction;
            let facility = own.then(|| Facility {
                production: state.production.map(|q| Production {
                    product: q.product.kind() as u8,
                    structure: matches!(q.product, Product::Structure(_)),
                    remaining: q.remaining,
                    fraction: q.fraction,
                    paused: q.paused,
                }),
                blocked: state.credit_blocked,
                repairing: state.repairing,
                upgrade: state.upgrade_level,
                cooldown: state.palace.cooldown,
                ready: state.palace.ready,
            });
            let pose = anchor(tick, Position::center(b.origin), 0, state.turret_sector);
            let pose = self
                .view
                .entities
                .get(&id)
                .and_then(|e| e.pose.clone())
                .filter(|old| (old.x, old.y, old.turret) == (pose.x, pose.y, pose.turret))
                .unwrap_or(pose);
            entities.insert(
                id,
                Entity {
                    model: b.kind.id() as u16,
                    owner: b.owner.id() as u8,
                    health: b.health,
                    pose: Some(pose),
                    transported: false,
                    animation: state.visual.facility_frame,
                    cargo: None,
                    facility,
                    expires: None,
                },
            );
        }
        self.contacts.retain(|_, id| entities.contains_key(id));
        self.samples
            .retain(|unit, _| self.contacts.contains_key(&Actor::Unit(*unit)));
        for (&id, e) in &self.view.entities {
            if id.kind == EFFECT
                && e.expires.is_some_and(|end| end > tick)
                && e.pose
                    .as_ref()
                    .and_then(|p| cell_of(p, tick))
                    .is_some_and(|c| self.view.visible(c))
            {
                entities.insert(id, e.clone());
            }
        }
        let mut cues = Vec::new();
        for impact in &world.impact_cues {
            let Some(c) = impact.position.cell() else {
                continue;
            };
            let cell = c.index() as u16;
            if !self.view.visible(cell) {
                continue;
            }
            cues.push(Cue {
                effect: impact.effect,
                cell,
            });
            let expires = tick
                .checked_add(u64::from(impact.duration.unwrap_or(1).max(1)))
                .ok_or(Error::Limit)?;
            entities.insert(
                self.allocate(EFFECT)?,
                Entity {
                    model: impact.effect,
                    owner: house.id() as u8,
                    health: 0,
                    pose: Some(anchor(tick, impact.position, 0, 0)),
                    transported: false,
                    animation: 0,
                    cargo: None,
                    facility: None,
                    expires: Some(expires),
                },
            );
        }
        self.view.entities = entities;
        self.view.validate()?;
        Ok(cues)
    }
}
