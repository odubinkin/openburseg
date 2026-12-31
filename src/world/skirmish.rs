//! Campaign terrain with independent multiplayer starts and session-scoped authority. Campaign resources
//! are borrowed exclusively and their relation matrix is restored on exit.
use super::*;
mod execute;
pub(crate) mod maps;
use crate::{
    battlefield::MapTemplate,
    mission::{HealthRatio, MissionConditions, Region, StructureSpawn, UnitSpawn},
    network::{lobby::RoomState, Status, DRAW, EMPTY},
};
use scheduler::{MissionSimulation, Progress};
use scripts::{GameRandom, Viewport};
use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;

/// Campaign map selectors start at one. Host and projected seat worlds
/// supply their terrain directly and reserve zero for the multiplayer panel.
pub(super) const NETWORK_MAP: u8 = 0;

/// Skirmish simulation never depends on a player's camera.
const HOST_VIEWPORT: Viewport = Viewport {
    origin: Cell { x: 1, y: 1 },
};

/// Historical discovery bits shared by transaction snapshots.
#[derive(Debug, Clone)]
pub(super) struct Sight(Arc<[u8; 4096]>);

impl Sight {
    /// Reveal a cell for one house. Overlapping visits keep the shared array.
    ///
    /// - `cell` Newly explored location.
    /// - `house` House discovering the cell.
    pub(super) fn reveal(&mut self, cell: Cell, house: House) {
        let bit = 1 << house.id();
        let index = cell.index();
        if self[index] & bit == 0 {
            self[index] |= bit;
        }
    }
}

impl std::ops::Deref for Sight {
    /// Shared exploration mask.
    type Target = [u8; 4096];

    /// Borrow the exploration mask.
    ///
    /// Returns the current shared data.
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Sight {
    /// Detach shared data before writing.
    ///
    /// Returns exclusive access to the exploration mask.
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.0)
    }
}

/// World state used by multiplayer skirmish rules.
#[derive(Debug, Clone)]
pub(super) struct MatchRules {
    /// Credit storage floors indexed by house.
    pub floors: [u32; 6],
    /// Accumulated income indexed by house.
    pub income: [u64; 6],
    /// Accumulated unit kills indexed by house.
    pub unit_kills: [u32; 6],
    /// Accumulated structure kills indexed by house.
    pub structure_kills: [u32; 6],
    /// Target acknowledgment belongs to the issuing seat. Targeting another
    /// player's armed unit must never replace its special action timer.
    pub(super) targets: [std::collections::BTreeMap<UnitId, combat::effect::FieldEffect>; 6],
    /// Recipient masks are captured at emission, before actors can disappear.
    pub(super) feedback: Vec<(u8, crate::network::Cue)>,
    /// Independent random state for cosmetic effects.
    pub cosmetic: GameRandom,
    /// Stale-order guard for the shared Starport inventory.
    pub market_revision: u64,
    /// Destination of the pending order and current flight, independently per house.
    pub preferred_ports: [Option<BuildingId>; 6],
    /// Active frigate and destination for each house.
    pub deliveries: [Option<(UnitId, BuildingId)>; 6],
    /// Hostile observers from the preceding sight pass, by live unit.
    contacts: std::collections::BTreeMap<UnitId, u8>,
    /// Per-cell mask of houses that have explored that cell.
    pub sight: Sight,
}
impl World {
    /// Bind camera-dependent rules at the start of a spatial operation.
    /// - `viewport` Campaign logical view.
    /// Returns no exclusion or reveal rectangle for a match.
    pub(super) fn local_viewport(&self, viewport: Viewport) -> Option<Viewport> {
        self.skirmish.is_none().then_some(viewport)
    }

    /// Emit one voice event per observing house, excluding the owner.
    /// - `owner` Recipient of the independent owner announcement.
    /// - `footprint` Structure cells at the time of destruction.
    /// - `voice` Witness announcement.
    pub(super) fn witness_voice(&mut self, owner: House, footprint: &[Cell], voice: i16) {
        if let Some(net) = self.skirmish.as_mut() {
            let witnesses = footprint
                .iter()
                .fold(0u8, |mask, c| mask | net.sight[c.index()])
                & !(1 << owner.id());
            if witnesses != 0 {
                net.feedback
                    .push((witnesses, crate::network::Cue::Voice(voice)));
            }
        }
    }

    /// Check the hidden phase of a target pulse.
    /// - `house` House whose state is queried.
    /// - `id` Local actor identifier.
    /// Returns whether the pulse currently hides the target.
    pub(crate) fn target_blink(&self, house: House, id: UnitId) -> bool {
        self.skirmish
            .as_ref()
            .and_then(|net| net.targets[house.id()].get(&id))
            .is_some_and(|pulse| !pulse.visible())
    }

    /// Filter pending events for the observing house.
    /// - `house` House whose state is queried.
    /// Returns the events visible to this house.
    pub(crate) fn seat_feedback(
        &self,
        house: House,
    ) -> impl Iterator<Item = crate::network::Cue> + '_ {
        self.skirmish
            .iter()
            .flat_map(|s| &s.feedback)
            .filter_map(move |&(mask, cue)| (mask & (1 << house.id()) != 0).then_some(cue))
    }

    /// Authorize the owner and any witnesses at the time of the event.
    /// - `at` Optional location used for visibility filtering.
    /// - `cue` Event to deliver.
    /// - `owner` Acting or observing house.
    pub(super) fn feedback(
        &mut self,
        owner: Option<House>,
        at: Option<Cell>,
        cue: crate::network::Cue,
    ) {
        if let Some(net) = self.skirmish.as_mut() {
            let mask = owner.map_or(0, |h| 1 << h.id()) | at.map_or(0, |c| net.sight[c.index()]);
            if mask != 0 {
                net.feedback.push((mask, cue));
            }
        }
    }

    /// Queue a sound effect for the owning player.
    /// - `owner` Acting or observing house.
    /// - `sound` Effect identifier.
    pub(super) fn owner_effect(&mut self, owner: House, sound: u16) {
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Effect(sound));
        self.feedback(Some(owner), None, crate::network::Cue::Effect(sound));
    }

    /// Queue a voice cue for the owning player.
    /// - `owner` Acting or observing house.
    /// - `voice` Voice cue identifier.
    pub(super) fn owner_voice(&mut self, owner: House, voice: i16) {
        self.sound_cues
            .push(crate::audio::dispatch::Cue::Voice(voice));
        self.feedback(Some(owner), None, crate::network::Cue::Voice(voice));
    }

    /// Check whether a house is its own manual command issuer.
    ///
    /// - `owner` house whose command ownership is being checked.
    ///
    /// Returns whether orders for the owner use that same house identity.
    pub(super) fn manual_owner(&self, owner: House) -> bool {
        self.issuer_house(owner) == owner
    }
    /// Resolve the house under which an order will be issued.
    ///
    /// - `owner` actor or structure owner.
    ///
    /// Returns the participating owner in a skirmish, or the mission house otherwise.
    pub(super) fn issuer_house(&self, owner: House) -> House {
        if self.skirmish.is_some() && self.house_setup[owner.id()].is_some() {
            owner
        } else {
            self.mission.house
        }
    }
    /// Rebuild a house's technology mask from its surviving structures.
    ///
    /// - `owner` house whose technology is refreshed.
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
    /// Set skirmish participation and technology without campaign automation.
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
    /// Projection and order validation use the same committed discovery mask.
    /// - `assets` Loaded game assets.
    /// - `house` House whose state is queried.
    /// - `reveal` Visibility update.
    pub(crate) fn observe_sight(
        &self,
        assets: &GameAssets,
        house: House,
        mut reveal: impl FnMut(Cell),
    ) {
        let Some(net) = &self.skirmish else {
            return self.observe_radius(assets, house, reveal);
        };
        let bit = 1 << house.id();
        for (index, &mask) in net.sight.iter().enumerate() {
            if mask & bit != 0 {
                reveal(Cell {
                    x: (index % 64) as u8,
                    y: (index / 64) as u8,
                });
            }
        }
    }

    /// Visit active cells covered by the house's current units and structures.
    ///
    /// - `assets` definitions that supply sight radii and footprints.
    /// - `house` house whose vision is being calculated.
    /// - `reveal` callback invoked with each covered map cell.
    fn observe_radius(&self, assets: &GameAssets, house: House, mut reveal: impl FnMut(Cell)) {
        let rules = &assets.world_rules;
        let mut area = |center: Cell, radius: u8| {
            for c in WorldMap::radius_cells(center, radius).filter(|&c| self.map.active(c)) {
                reveal(c)
            }
        };
        for u in self.units.iter().filter(|u| {
            u.alive()
                && (u.owner == house
                    || (self.skirmish.is_some() && rules.related(house, u.owner, house)))
        }) {
            if let Some((c, radius)) = Self::unit_sight(assets, u) {
                area(c, radius)
            }
        }
        for b in self
            .buildings
            .iter()
            .filter(|b| b.owner == house && b.placed() && !b.destroying)
        {
            if let Some((center, radius)) = Self::building_sight(assets, b.kind, b.origin) {
                area(center, radius)
            }
        }
    }
    /// Read the house's accumulated skirmish counters.
    ///
    /// - `owner` house whose counters are requested.
    ///
    /// Returns income, unit kills, and structure kills, or zeroes outside skirmish.
    pub(crate) fn owner_totals(&self, owner: House) -> (u64, u32, u32) {
        let i = owner.id();
        self.skirmish.as_ref().map_or((0, 0, 0), |s| {
            (s.income[i], s.unit_kills[i], s.structure_kills[i])
        })
    }
    /// Dispatch the enemy contact warning.
    /// - `owner` Acting or observing house.
    pub(super) fn warn_contact(&mut self, owner: House) {
        if self.houses[owner.id()].contact_warning == 0 {
            self.owner_voice(owner, 1);
        }
        self.houses[owner.id()].contact_warning = 8;
    }

    /// Add discoveries without losing sight when a scout moves or dies.
    ///
    /// - `assets` battlefield and actor definitions used to calculate sight.
    pub(super) fn refresh_sight(&mut self, assets: &GameAssets) {
        let mut sight = self.skirmish.as_ref().unwrap().sight.clone();
        for h in House::ALL {
            self.observe_radius(assets, h, |c| sight.reveal(c, h));
        }
        let net = self.skirmish.as_mut().unwrap();
        if !Arc::ptr_eq(&net.sight.0, &sight.0) {
            net.sight = sight;
        }
        let mut discovered = 0u8;
        let mut contacts = std::collections::BTreeMap::new();
        for u in self.units.iter().filter(|u| u.alive()) {
            let Some(cell) = u.cell().filter(|&c| self.map.active(c)) else {
                continue;
            };
            let kind = u.kind.id();
            if !super::visibility::contact_eligible(&assets.catalog, kind) {
                continue;
            }
            let mut observers = net.sight[cell.index()];
            for house in House::ALL {
                if assets
                    .world_rules
                    .related(self.mission.house, u.owner, house)
                {
                    observers &= !(1 << house.id());
                }
            }
            if observers != 0 {
                discovered |= observers & !net.contacts.get(&u.id).copied().unwrap_or_default();
                contacts.insert(u.id, observers);
            }
        }
        net.contacts = contacts;
        for (house, targets) in net.targets.iter_mut().enumerate() {
            targets.retain(|id, effect| {
                self.units.get(id.0).is_some_and(|u| {
                    u.alive()
                        && effect.targeted()
                        && u.cell()
                            .is_some_and(|c| net.sight[c.index()] & (1 << house) != 0)
                })
            });
        }
        for house in House::ALL {
            if discovered & (1 << house.id()) != 0 {
                self.warn_contact(house);
            }
        }
    }
    /// Apply the campaign base census to one independent house.
    /// - `h` Owner being checked.
    /// Returns whether the house still has a qualifying placed structure.
    fn survives(&self, h: House) -> bool {
        self.buildings.iter().any(|b| {
            b.owner == h
                && b.placed()
                && b.kind.counts_for_defeat()
                && !b.construction.footprint_retired
                && b.health != 0
        })
    }

    /// Install demolition rubble and visual blast waves without inflicting
    /// new damage on a surviving house after the outcome has been decided.
    /// - `assets` Terrain and effect definitions.
    /// - `id` Structure being retired.
    /// Returns a demolition error if the footprint could not be released.
    fn explode_structure(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> std::result::Result<(), live::LiveError> {
        let b = &self.buildings[id.0];
        let (owner, origin, footprint) = (b.owner, b.origin, b.footprint.clone());
        self.demolish_building(assets, id)?;
        for (n, cell) in footprint.into_iter().enumerate() {
            self.emit_impact(assets, 6, Position::center(cell), 1 + 4 * n as u16);
        }
        self.feedback(Some(owner), Some(origin), crate::network::Cue::Shake(60));
        self.feedback(Some(owner), Some(origin), crate::network::Cue::Effect(51));
        Ok(())
    }
    /// Remove defeated-house actors and clear its outstanding activity.
    ///
    /// - `assets` definitions used by the teardown operations.
    /// - `h` eliminated house whose state is being retired.
    ///
    /// Returns success or an error releasing an actor or structure.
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
            self.explode_structure(assets, id)?
        }
        let units: Vec<_> = self
            .units
            .iter()
            .filter(|u| u.allocated() && u.permanent_owner == h)
            .map(|u| u.id)
            .collect();
        for id in units {
            if let Some(unit) = self.unit(id) {
                if let Some(pos) = unit.position() {
                    self.emit_impact(assets, 6, pos, 4);
                    self.feedback(Some(h), pos.cell(), crate::network::Cue::Effect(30));
                }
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

/// Authored skirmish layout and starting positions for a roster size.
#[derive(Debug)]
pub struct Preset {
    /// Full-size campaign terrain ID.
    pub id: u8,
    /// Revision of the authored map layout.
    pub revision: u16,
    /// Terrain and dimensions used to construct the world.
    pub template: MapTemplate,
    /// Starting cells and headings in roster order.
    pub starts: Vec<(Cell, Heading)>,
    /// Cells designated as starting spice deposits.
    pub spice: Vec<Cell>,
}
/// Identify a skirmish setup error in asset diagnostics.
///
/// - `reason` details describing the failed validation.
///
/// Returns an invalid-data error marked as skirmish-related.
fn invalid(reason: &str) -> AssetError {
    AssetError::invalid(format!("skirmish: {reason}"))
}
impl Preset {
    /// Build an authored skirmish layout using the installed assets.
    ///
    /// - `assets` terrain and layout definitions.
    /// - `id` campaign terrain identifier.
    ///
    /// Returns the map and starting positions, or an error constructing the preset.
    pub fn authored(assets: &GameAssets, id: u8) -> Result<Self> {
        let (_, origins) = maps::MAPS
            .iter()
            .find(|m| m.0 == id)
            .ok_or_else(|| invalid("unsupported map"))?;
        let starts = origins
            .iter()
            .map(|&(x, y)| {
                let heading = match (x < 30, y < 30) {
                    (true, true) => 96,
                    (false, true) => 160,
                    (true, false) => 32,
                    (false, false) => 224,
                };
                (Cell { x, y }, Heading::from_byte(heading))
            })
            .collect();
        let template = assets
            .battlefield
            .map(id as usize)
            .filter(|t| t.side == 64 && t.cells.len() == 4096)
            .ok_or_else(|| invalid("missing campaign map"))?
            .clone();
        let mut ground = [0; 4096];
        template.apply(&mut ground);
        let spice = ground
            .iter()
            .enumerate()
            .filter_map(|(i, &tile)| {
                matches!(assets.battlefield.classes.get(tile as usize), Some(8 | 9)).then_some(
                    Cell {
                        x: (i % 64) as u8,
                        y: (i / 64) as u8,
                    },
                )
            })
            .collect();
        Ok(Self {
            id,
            revision: 3,
            template,
            starts,
            spice,
        })
    }
    /// Compute the preset fingerprint used in room setup.
    /// Returns the digest of preset ID, revision, terrain cells, and starting positions.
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
    /// Verify that the initialized world fits the authored preset.
    ///
    /// - `assets` definitions for footprint and terrain checks.
    /// - `world` initialized world to validate.
    ///
    /// Returns success or an error for invalid placements, overlaps, or bounds.
    fn validate(&self, assets: &GameAssets, world: &World) -> Result<()> {
        let mut taken = BTreeSet::new();
        for b in world.buildings.iter() {
            if b.footprint
                .iter()
                .any(|&c| !world.map.active(c) || !taken.insert(c))
            {
                return Err(invalid("overlapping footprints"));
            }
            let power = BuildingKind::from_id(9)?;
            if !WorldMap::radius_cells(b.origin, 9)
                .any(|p| world.placement(assets, b.owner, power, p).valid)
            {
                return Err(invalid("no space for power"));
            }
        }
        let mut starts = Vec::new();
        for u in world.units.iter() {
            let c = u.cell().ok_or_else(|| invalid("missing Quad"))?;
            if !taken.insert(c) {
                return Err(invalid("occupied start"));
            }
            starts.push(c);
        }
        if starts.len() != self.starts.len() * 3 || world.buildings.len() != self.starts.len() {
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
    /// Construct a world for the selected roster using this preset.
    ///
    /// - `assets` definitions and scripts used to build the match.
    /// - `rng` authoritative roster and settings.
    /// - `room` simulation random state used during setup.
    ///
    /// Returns the initial validated world or an error loading or placing its state.
    fn construct(
        &self,
        assets: &GameAssets,
        room: &RoomState,
        rng: &mut GameRandom,
    ) -> Result<World> {
        let mut setup = Vec::new();
        let mut roster = Vec::new();
        for (i, &id) in room.houses.iter().filter(|&&id| id != EMPTY).enumerate() {
            let (cell, heading) = self.starts[i];
            let owner = House::from_id(id.into())?;
            roster.push((owner, cell, heading));
            setup.push(Setup::House(HouseSetup {
                house: owner,
                human: true,
                initial_credits: i32::from(room.credits),
                credit_goal: 0,
                unit_limit: 60 / self.starts.len() as u16,
            }));
            setup.push(Setup::Structure(StructureSpawn {
                owner,
                kind: BuildingKind::from_id(8)?,
                cell,
                mode: StructureMode::FindOrCreate {
                    scenario_id: i as u16,
                    declared_health: HealthRatio::from_raw(256),
                },
            }));
        }
        for dx in [0, 2, 4] {
            for &(owner, cell, heading) in &roster {
                setup.push(Setup::Unit(UnitSpawn {
                    owner,
                    kind: FieldKind::from_id(15)?,
                    cell: Cell {
                        x: cell.x + dx,
                        y: cell.y + 4,
                    },
                    heading,
                    order: Order::Guard,
                    health: HealthRatio::from_raw(256),
                }));
            }
        }
        let mission = MissionDefinition {
            house: roster[0].0,
            stage: 9,
            region: Region::Full,
            map_id: NETWORK_MAP,
            initial_cells: [roster[0].1; 2],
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
            targets: Default::default(),
            feedback: Vec::new(),
            floors: [room.credits.into(); 6],
            income: [0; 6],
            unit_kills: [0; 6],
            structure_kills: [0; 6],
            preferred_ports: [None; 6],
            deliveries: [None; 6],
            contacts: Default::default(),
            sight: Sight(Arc::new([0; 4096])),
            market_revision: 0,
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

/// Owner of the host-side skirmish world and simulation clock.
pub struct Host<'a> {
    /// Game assets borrowed for the lifetime of the match.
    assets: &'a mut GameAssets,
    /// Original house relations restored when the host is dropped.
    relations: [[[bool; 6]; 6]; 6],
    /// Authoritative mission simulation carrying the world and random state.
    pub(crate) simulation: MissionSimulation,
    /// Validated room configuration used to start the match.
    room: RoomState,
    /// Last committed elimination mask and winner.
    status: Status,
    /// Mask of surrender requests awaiting the next tick.
    surrendered: u8,
    /// Visual observations after the final simulation boundary.
    ending_ticks: u64,
}
impl Drop for Host<'_> {
    /// Restore the asset relation table saved before the match.
    fn drop(&mut self) {
        self.assets.world_rules.relations = self.relations;
    }
}
impl<'a> Host<'a> {
    /// Initialize the host world, diplomacy, and first observation state.
    ///
    /// - `assets` game assets borrowed by the host.
    /// - `room` validated lobby roster and match settings.
    /// - `seed` initial random seed for the simulation.
    ///
    /// Returns the initialized host or a roster or world setup error.
    pub fn new(assets: &'a mut GameAssets, room: RoomState, seed: [u8; 3]) -> Result<Self> {
        room.validate().map_err(|_| invalid("room"))?;
        if room.occupied.count_ones() < 2
            || room.houses.iter().filter(|&&h| h != EMPTY).count()
                != room.occupied.count_ones() as usize
        {
            return Err(invalid("roster"));
        }
        let mut preset = Preset::authored(assets, room.map_id)?;
        preset.draw(room.occupied.count_ones() as usize, seed)?;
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
        for product in [2, 3, 7, 9, 10, 13, 14, 15, 16] {
            world.starport_stock[product] = Some(5);
        }
        if world.reprice(assets, &mut random).is_err() {
            assets.world_rules.relations = relations;
            return Err(invalid("market"));
        }
        world.refresh_sight(assets);
        let simulation = MissionSimulation::new(world, random, 0, u64::MAX);
        Ok(Self {
            assets,
            relations,
            simulation,
            room,
            status: Status {
                eliminated: 0,
                ending: None,
                winner: None,
                totals: None,
            },
            surrendered: 0,
            ending_ticks: 0,
        })
    }
    /// Borrow the assets used by the host simulation.
    /// Returns active game assets and rules.
    pub fn assets(&self) -> &GameAssets {
        self.assets
    }
    /// Inspect the committed simulation state.
    /// Returns the current authoritative world.
    pub fn world(&self) -> &World {
        self.simulation.world()
    }
    /// Read the match's starting room configuration.
    /// Returns the roster and settings this host uses.
    pub fn room(&self) -> &RoomState {
        &self.room
    }
    /// Inspect the current match result.
    /// Returns the elimination mask and optional winner.
    pub fn status(&self) -> &Status {
        &self.status
    }
    /// Read the current simulation position.
    /// Returns the last committed tick.
    pub fn tick(&self) -> u64 {
        self.simulation.tick() + self.ending_ticks
    }
    /// Mark a participating seat as surrendered.
    ///
    /// - `seat` numeric seat to retire during the next tick.
    pub fn surrender(&mut self, seat: u8) {
        if seat < 3 {
            self.surrendered |= self.room.occupied & (1 << seat)
        }
    }
    /// Advance the world, refresh vision, and resolve elimination.
    /// Returns true after a completed tick, false after a resolved match, or a simulation error.
    pub fn step(&mut self) -> Result<bool> {
        if self.status.winner.is_some() {
            return Ok(false);
        }
        if let Some(frame) = self.status.ending {
            self.ending_ticks += 1;
            let world = self
                .simulation
                .world_mut()
                .ok_or_else(|| invalid("active pass"))?;
            world.advance_visual_animations(self.assets, 1);
            if frame == crate::campaign::Ceremony::DURATION {
                let live = self.room.occupied & !self.status.eliminated;
                self.status.ending = None;
                self.status.winner = Some(if live == 0 {
                    DRAW
                } else {
                    live.trailing_zeros() as u8
                });
                self.status.totals = Some(std::array::from_fn(|i| {
                    let (income, unit_kills, structure_kills) = world.owner_totals(House::ALL[i]);
                    crate::network::HouseTotals {
                        income,
                        unit_kills,
                        structure_kills,
                    }
                }));
            } else if frame != 0 || !world.map.demolition_active(self.assets) {
                self.status.ending = Some(frame + 1);
            }
            return Ok(true);
        }
        let next = self.tick() + 1;
        let viewport = HOST_VIEWPORT;
        let Progress::Completed(_) = self.simulation.advance(self.assets, next, viewport) else {
            return Err(invalid("incomplete host pass"));
        };
        if self.world().starport.price_timer == 0 {
            self.simulation
                .transaction(|w, rng| {
                    w.reprice(self.assets, rng)?;
                    Ok(())
                })
                .map_err(|_| invalid("market"))?;
        }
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
        let live = self.room.occupied & !eliminated;
        if live.count_ones() <= 1 {
            // Preserve all survivors, including units of the losing house.
            // Only already lethal strikes are allowed to finish here.
            let dying: Vec<_> = world
                .buildings
                .iter()
                .filter(|b| {
                    b.placed()
                        && !b.construction.footprint_retired
                        && (b.destroying || b.health == 0)
                })
                .map(|b| b.id)
                .collect();
            for id in dying {
                world
                    .explode_structure(self.assets, id)
                    .map_err(|_| invalid("final demolition"))?;
            }
            self.status.ending = Some(u16::from(!world.map.demolition_active(self.assets)));
        } else {
            for (seat, &id) in self.room.houses.iter().enumerate() {
                if (eliminated ^ old) & (1 << seat) != 0 {
                    world
                        .retire_house(self.assets, House::ALL[id as usize])
                        .map_err(|_| invalid("seat retirement"))?;
                }
            }
        }
        world.refresh_sight(self.assets);
        self.status.eliminated = eliminated;
        Ok(true)
    }
}
