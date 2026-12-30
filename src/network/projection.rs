//! Host-only contact table. Dropping a contact also drops its reverse mapping.
use super::*;
use crate::{
    assets::GameAssets,
    mission::House,
    world::{
        construction::Product, geometry::Position, BuildingId, Unit, UnitId, UnitLocation, World,
    },
};
use std::collections::BTreeMap;

/// Host-only identifier for an actor observed by a seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Actor {
    /// Unit indexed in the authoritative world.
    Unit(UnitId),
    /// Structure indexed in the authoritative world.
    Building(BuildingId),
}

/// Per-seat projection and host-private contact tracking.
pub struct Projection {
    /// Last complete view published for the seat.
    view: PlayerWorldView,
    /// Mapping from visible world actors to seat-local handles.
    contacts: BTreeMap<Actor, Handle>,
    /// Previous position and tick for sampled units.
    samples: BTreeMap<UnitId, (u64, Position)>,
    /// Host clip IDs stay private and are forgotten on loss of sight.
    effects: BTreeMap<u64, Handle>,
    /// Last allocated visible handle serial.
    serial: u32,
    /// Only the offline recorder can bypass seat vision.
    spectator: bool,
    /// A retired seat may finish its existing effects without observing further play.
    retired: bool,
}
/// Construct a stationary pose at an observed position.
///
/// - `heading` body facing.
/// - `p` fixed-point world position.
/// - `tick` observation tick.
/// - `turret` turret facing.
///
/// Returns a pose with zero velocity.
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
/// Collect economy and production information for one house.
///
/// - `house` house whose resources are visible.
/// - `world` authoritative simulation state.
/// - `assets` Loaded game assets.
///
/// Returns the house's economy snapshot with command counters unset.
fn economy(world: &World, assets: &GameAssets, house: House) -> Economy {
    let h = &world.houses[house.id()];
    let (income, unit_losses, structure_losses) = world.owner_totals(house);
    let capacity = world.production_capacity(assets, house);
    Economy {
        unit_limit: h.unit_limit,
        quota_used: h.quota_used,
        ground_full: capacity.ground_full,
        aircraft_full: capacity.aircraft_full,
        structures_full: capacity.structures_full,
        income,
        unit_losses,
        structure_losses,
        delivery: world.starport.delivery_timer[house.id()],
        pending_delivery: world.starport.pending[house.id()].len() as u16,
        finalized: 0,
        pending: 0,
        credits: h.credits,
        storage: h.storage,
        power: h.power_produced,
        usage: h.power_used,
        technology: h.technology,
        radar: h.technology & (1 << 18) != 0 && h.power_used <= h.power_produced,
    }
}
impl Projection {
    /// Initialize one seat's view and contact tracking.
    ///
    /// - `assets` game data used to interpret actors and map cells.
    /// - `identity` identity of the observing seat and stream.
    /// - `settings` agreed match settings.
    /// - `world` authoritative world from which to build the initial view.
    ///
    /// Returns the projection, or an error if the first observation is invalid.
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
                ending: None,
                winner: None,
                totals: None,
            },
            tick: 0,
            economy: economy(world, assets, *house),
            market: world.current_market(),
            cells: BTreeMap::new(),
            entities: BTreeMap::new(),
        };
        view.validate()?;
        let mut result = Self {
            view,
            contacts: BTreeMap::new(),
            samples: BTreeMap::new(),
            effects: BTreeMap::new(),
            serial: 0,
            spectator: false,
            retired: false,
        };
        result.observe(world, assets, 0, result.view.status.clone())?;
        Ok(result)
    }
    /// Enable full-map observation for a detached replay projection.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn spectator(&mut self) {
        self.spectator = true;
    }
    /// Borrow the current projected world.
    /// Returns the latest world view available to this seat.
    pub fn view(&self) -> &PlayerWorldView {
        &self.view
    }
    /// Publish the issuing seat's command queue progress.
    ///
    /// - `finalized` last finalized order ID.
    /// - `pending` number of orders waiting to execute.
    pub(super) fn commands(&mut self, finalized: u64, pending: u8) {
        self.view.economy.finalized = finalized;
        self.view.economy.pending = pending;
    }
    /// Resolve a seat-local contact handle to the host actor.
    ///
    /// - `id` handle seen by the local seat.
    ///
    /// Returns the corresponding actor while the contact is still tracked.
    pub fn resolve(&self, id: Handle) -> Option<Actor> {
        self.contacts
            .iter()
            .find_map(|(actor, &handle)| (id == handle).then_some(*actor))
    }
    /// Allocate a handle that has not been used in this projection.
    ///
    /// - `kind` wire kind for the visible actor.
    ///
    /// Returns the next handle, or a limit error if serials are exhausted.
    fn allocate(&mut self, kind: u8) -> Result<Handle> {
        self.serial = self.serial.checked_add(1).ok_or(Error::Limit)?;
        Ok(Handle {
            kind,
            serial: self.serial,
        })
    }
    /// Retrieve or register an observed actor's handle.
    ///
    /// - `actor` authoritative unit or structure being observed.
    ///
    /// Returns its existing or newly allocated handle.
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
    /// Update a unit pose from consecutive observations.
    ///
    /// - `id` replicated contact handle.
    /// - `unit` authoritative unit.
    /// - `tick` current simulation tick.
    /// - `p` current display position.
    ///
    /// Returns the previous usable pose or a new motion sample.
    fn motion(&mut self, id: Handle, unit: &Unit, tick: u64, p: Position) -> Pose {
        let heading = unit.heading().units();
        let turret = unit.motion.secondary.current.units();
        let mut next = anchor(tick, p, heading, turret);
        // Only consecutive field positions imply velocity. Entry and exit
        // must never extrapolate movement across the refinery pad.
        let previous = unit
            .position()
            .and_then(|pos| self.samples.insert(unit.id, (tick, pos)));
        if let Some((prev, at)) = previous {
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
    ///
    /// - `assets` actor and map definitions used to construct observations.
    /// - `status` authoritative match status.
    /// - `tick` tick being observed.
    /// - `world` committed world state.
    ///
    /// Returns sound cues visible to the seat, or an error if the projection could not be updated.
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
        if self.retired {
            self.view.status = status;
            self.view.tick = tick;
            let mut entities = std::mem::take(&mut self.view.entities);
            entities.retain(|handle, _| handle.kind != EFFECT);
            self.project_effects(world, tick, &mut entities)?;
            self.view.entities = entities;
            self.view.validate()?;
            return Ok(vec![]);
        }
        let house = House::ALL[self.view.house() as usize];
        self.view.tick = tick;
        self.view.status = status;
        self.view.economy = economy(world, assets, house);
        self.view.market = world.current_market();
        for terrain in self.view.cells.values_mut() {
            terrain.visible = false
        }
        let rules = &assets.world_rules;
        let mut reveal = |c: crate::mission::Cell| {
            let t = world.map.at(c);
            let overlay = if (rules.fog[0]..=rules.fog[15]).contains(&t.overlay) {
                0
            } else {
                t.overlay
            };
            self.view.cells.insert(
                c.index() as u16,
                Terrain {
                    owner: t.owner.map(|h| h.id() as u8),
                    marker: world
                        .map
                        .owner_marker_stamp(c)
                        .map(|m| m.owner.id() as u8)
                        .filter(|&h| overlay == 22 + h),
                    spice: matches!(world.map.spice_class(assets, c), 8 | 9),
                    visible: true,
                    ground: t.ground,
                    overlay,
                },
            );
        };
        if self.spectator {
            for y in 0..64 {
                for x in 0..64 {
                    reveal(crate::mission::Cell { x, y });
                }
            }
        } else {
            world.observe_sight(assets, house, reveal);
        }
        let mut entities = BTreeMap::new();
        for u in world.units().iter().filter(|u| u.allocated()) {
            let own = u.owner == house;
            // A docked harvester has a visible body but no field occupancy.
            // Other facility and carrier payloads have no public position.
            let position = match u.location {
                UnitLocation::InBuilding(b)
                    if u.kind.id() == 16
                        && world.building(b).is_some_and(|b| {
                            b.kind.id() == 12 && !b.construction.footprint_retired
                        }) =>
                {
                    u.transport.drop_candidate
                }
                _ => u.position(),
            };
            if !own
                && !position
                    .and_then(Position::cell)
                    .is_some_and(|c| self.view.visible(c.index() as u16))
            {
                continue;
            }
            let id = self.contact(Actor::Unit(u.id))?;
            let pose = position.map(|p| self.motion(id, u, tick, p));
            entities.insert(
                id,
                Entity {
                    visual: Some(UnitVisual {
                        firing: matches!(
                            u.sprite.image,
                            crate::battlefield::sprites::FieldImage::Tank { firing: true, .. }
                        ),
                        carrying: u.kind.id() == 0 && !u.transport.cargo.is_empty(),
                        waiting: u.kind.id() == 26 && u.transport.frigate_waiting,
                        rough: u.motion.rough_offset,
                        hidden: u.combat.body_hidden
                            || !u.combat.effect.visible()
                            || world.target_blink(house, u.id),
                        armed: own && matches!(u.kind.id(), 11 | 17) && u.combat.effect.armed(),
                        harvest: u.spice.terrain_sprite.visible_frame(),
                    }),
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
                faction: state.faction.id() as u8,
                products: if b.kind.id() == 11 {
                    0
                } else {
                    world.production_mask(assets, b.id).unwrap_or_default()
                },
                upgradable: world.panel_upgrade_product(assets, b.id).is_some(),
                production: state.production.map(|q| Production {
                    product: q.product.kind() as u8,
                    structure: matches!(q.product, Product::Structure(_)),
                    remaining: q.remaining,
                    fraction: q.fraction,
                    paused: q.paused,
                }),
                blocked: if b.kind.id() == 11 {
                    !world.starport_accepts_orders(b)
                } else {
                    state.credit_blocked
                },
                repairing: state.repairing,
                upgrade: state.upgrade_level,
                upgrading: state.upgrade.map(|q| q.remaining),
                choice: state.choice,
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
                    visual: None,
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
        self.project_effects(world, tick, &mut entities)?;
        if !self.spectator && self.view.defeated() && self.view.status.ending.is_none() {
            self.contacts.clear();
            self.retired = true;
        }
        let mut cues: Vec<_> = world.seat_feedback(house).collect();
        for impact in &world.impact_cues {
            let Some(c) = impact.position.cell() else {
                continue;
            };
            let cell = c.index() as u16;
            if !self.view.visible(cell) {
                continue;
            }
            cues.push(Cue::Impact {
                effect: impact.effect,
                cell,
            });
        }
        self.view.entities = entities;
        self.view.validate()?;
        Ok(cues)
    }

    /// Keep active clips alive independently of actor lifetimes.
    /// - `world` Source of active animation frames.
    /// - `tick` Authoritative frame time.
    /// - `entities` Destination for effect handles.
    /// Returns a handle or animation bounds error on invalid data.
    fn project_effects(
        &mut self,
        world: &World,
        tick: u64,
        entities: &mut BTreeMap<Handle, Entity>,
    ) -> Result<()> {
        // A sound cue is instantaneous. The drawable can survive many batches
        // and must also exist on a guest joining in the middle of a clip.
        for clip in world.map.sprite_animations() {
            // Campaign descriptors draw effects even over shroud. Publishing
            // the clip does not grant sight or create an actor contact.
            if self.retired && !self.effects.contains_key(&clip.id) {
                continue;
            }
            let handle = if let Some(&h) = self.effects.get(&clip.id) {
                h
            } else {
                let h = self.allocate(EFFECT)?;
                self.effects.insert(clip.id, h);
                h
            };
            let animation = u8::try_from(clip.frame_index).map_err(|_| Error::Limit)?;
            let expires = tick
                .checked_add(clip.remaining.max(1) as u64)
                .ok_or(Error::Limit)?;
            let pose = self
                .view
                .entities
                .get(&handle)
                .filter(|old| old.animation == animation)
                .and_then(|old| old.pose.clone())
                .unwrap_or_else(|| anchor(tick, clip.position, 0, 0));
            entities.insert(
                handle,
                Entity {
                    visual: None,
                    model: clip.effect,
                    owner: clip.owner.id() as u8,
                    health: 0,
                    pose: Some(pose),
                    transported: false,
                    animation,
                    cargo: None,
                    facility: None,
                    expires: Some(expires),
                },
            );
        }
        self.effects.retain(|_, h| entities.contains_key(h));
        Ok(())
    }
}
