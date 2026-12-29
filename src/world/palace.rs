//! Source special-weapon state shared by BUILD, HOUSE and player input.
//! Only logical identities and extracted gameplay metadata are retained.
use super::{
    allocation::{ActiveRosterCursor, BuildVisit, BuildingPresence, FieldPresence},
    combat::Shot,
    geometry::Position,
    live::LiveError,
    scripts::{GameRandom, Viewport},
    traversal::Target,
    Building, BuildingId, UnitId, UnitLocation, World,
};
use crate::{
    assets::GameAssets,
    mission::{Cell, FieldKind, Heading, House, Order},
};

/// Result of classifying a nonzero palace operand.
#[derive(Debug, PartialEq, Eq)]
enum FremenTarget {
    /// Track a known contact or retain a blind coordinate.
    Attack(Target),
    /// Missing registration uses the southeast destination.
    March,
    /// The registration exists but has no live operand.
    Unresolved,
}

impl World {
    /// Interpret a FIELD registration before considering BUILD admission.
    /// - `c` Nonzero target cell.
    /// - `observer` Issuer limited to disclosed contacts, or unrestricted campaign lookup.
    /// Returns the requested follow-up to the initial move order.
    fn fremen_target(&self, c: Cell, observer: Option<House>) -> FremenTarget {
        if observer.is_some_and(|h| {
            self.skirmish
                .as_ref()
                .is_some_and(|net| net.sight[c.index()] & (1 << h.id()) == 0)
        }) {
            return FremenTarget::Attack(Target::Cell(c));
        }
        let tile = self.map.at(c);
        let target = if tile.has_field_registration() {
            tile.unit.map(Target::Unit)
        } else {
            tile.building
                .or_else(|| self.structure_at_admission(tile.registration_index_without_class()?))
                .map(Target::Building)
        };
        match target {
            Some(t) if observer.is_none_or(|h| self.combat_visible(h, t)) => {
                FremenTarget::Attack(t)
            }
            Some(_) => FremenTarget::Attack(Target::Cell(c)),
            None if !tile.has_field_registration() && !tile.has_registration_target() => {
                FremenTarget::March
            }
            None => FremenTarget::Unresolved,
        }
    }
}

/// The possible weapon values used by palace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weapon {
    /// The missile alternative for weapon.
    Missile,
    /// The fremen alternative for weapon.
    Fremen,
    /// The saboteur alternative for weapon.
    Saboteur,
}
impl Weapon {
    /// Returns the ability identifier used for palace targeting.
    pub(super) fn ability(self) -> u8 {
        match self {
            Self::Missile => 1,
            Self::Fremen => 2,
            Self::Saboteur => 3,
        }
    }

    /// Construct the weapon from the supplied word.
    ///
    /// - `n` The number of items to process.
    ///
    /// Returns the word if it is available.
    pub(super) fn from_word(n: u16) -> Option<Self> {
        match n {
            1 => Some(Self::Missile),
            2 => Some(Self::Fremen),
            3 => Some(Self::Saboteur),
            _ => None,
        }
    }
    /// Obtain the field kind for the weapon.
    ///
    /// Returns the field kind.
    pub fn field_kind(self) -> u16 {
        match self {
            Self::Missile => 18,
            Self::Fremen => 3,
            Self::Saboteur => 6,
        }
    }
    /// Obtain the delay for the weapon.
    ///
    /// Returns the delay.
    pub fn delay(self) -> u16 {
        match self {
            Self::Missile => 300,
            Self::Fremen => 180,
            Self::Saboteur => 240,
        }
    }
}
/// The palace state maintained across observations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct PalaceState {
    /// The cooldown stored for this palace state.
    pub cooldown: u16,
    /// The delay stored for this palace state.
    pub delay: u16,
    /// Whether ready applies to this palace state.
    pub ready: bool,
}
/// The mission palace used by the palace module.
#[derive(Debug, Clone, Default, PartialEq, Eq, save_derive::Save)]
pub struct MissionPalace {
    /// The launch origin stored for this mission palace.
    pub launch_origin: [Position; 6],
    /// The missile associated with this mission palace, when present.
    pub missile: Option<UnitId>,
    /// The missile countdown stored for this mission palace.
    pub missile_countdown: u16,
    /// Mission-wide aim latch. The ID records which Palace armed it, but
    /// input and the cursor consult the currently selected Palace.
    pub targeting: Option<BuildingId>,
}

impl World {
    /// Initialize the palace origins.
    pub(super) fn initialize_palace_origins(&mut self) {
        // Source map refresh retains the first building origin, overridden
        // by every palace encountered. Dynamic palace placement also stores it.
        for b in self.buildings.iter() {
            let p = &mut self.palace.launch_origin[b.owner.id()];
            if b.kind.id() == 2 || *p == Position::default() {
                *p = Position {
                    x: i32::from(b.origin.x) * 256,
                    y: i32::from(b.origin.y) * 256,
                };
            }
        }
    }
    /// The placed record retains its charge across capture and lethal
    /// damage until BUILD removes the footprint.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the charged palace if it is available.
    pub(super) fn charged_palace(&self, id: BuildingId) -> Option<&Building> {
        self.building(id)
            .filter(|b| b.kind.id() == 2 && b.construction.palace.ready)
    }

    /// Check the palace ready condition for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the palace ready test or action succeeded.
    pub fn palace_ready(&self, id: BuildingId) -> bool {
        self.usable_palace_charge(id)
            .is_some_and(|b| b.owner == self.mission.house && !b.destroying)
    }

    /// Obtain the usable palace charge for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the usable palace charge if it is available.
    pub(crate) fn usable_palace_charge(&self, id: BuildingId) -> Option<&Building> {
        // 027CF6 and 027E66 read the placed record's charge, restriction
        // and cooldown. A reselected Palace can fire before demolition.
        self.charged_palace(id)
            .filter(|b| b.construction.palace.cooldown == 0 && b.construction.restriction.is_none())
    }

    /// Check the palace aim cursor condition for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the palace aim cursor test or action succeeded.
    pub(crate) fn palace_aim_cursor(&self, id: BuildingId) -> bool {
        self.palace.targeting.is_some()
            && self.charged_palace(id).is_some_and(|b| {
                b.owner == self.mission.house && b.construction.restriction.is_none()
            })
    }
    /// Arm the cooldown.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `weapon` The weapon used by this operation.
    fn arm_cooldown(&mut self, assets: &GameAssets, id: BuildingId, weapon: Weapon) {
        let b = &mut self.buildings[id.0];
        b.construction.palace.cooldown = assets.world_rules.palace_cooldown[b.owner.id()];
        b.construction.palace.delay = weapon.delay();
    }
    /// Obtain the deferred weapon for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `kind` The entity, resource, or operation type.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the deferred weapon if available, or an error if the operation fails.
    fn deferred_weapon(
        &mut self,
        assets: &GameAssets,
        house: House,
        kind: u16,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let direction = Heading::from_byte(rng.next_byte());
        self.create_transport_actor(
            assets,
            house,
            FieldKind::from_id(kind).map_err(|_| LiveError::InvalidPosition)?,
            UnitLocation::Reserve,
            direction,
            rng,
        )
    }
    /// 02313A: disperse a cell, release the reserved projectile before
    /// reallocation, then launch the ordinary live missile from owner origin.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the palace launch if available, or an error if the operation fails.
    pub fn palace_launch(
        &mut self,
        assets: &GameAssets,
        cell: Cell,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let mut w = self.clone();
        let mut random = *rng;
        let result = w.launch_inner(assets, cell, &mut random)?;
        *self = w;
        *rng = random;
        Ok(result)
    }
    /// Launch the inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the inner if available, or an error if the operation fails.
    fn launch_inner(
        &mut self,
        assets: &GameAssets,
        cell: Cell,
        rng: &mut GameRandom,
    ) -> Result<Option<UnitId>, LiveError> {
        let Some(id) = self.palace.missile else {
            return Ok(None);
        };
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.kind.id() != 18 || u.location != UnitLocation::Reserve {
            return Err(LiveError::InvalidPosition);
        }
        let owner = u.owner;
        let target = assets
            .geometry
            .random_motion(Position::center(cell), 160, false, rng)
            .cell()
            .ok_or(LiveError::InvalidPosition)?;
        self.release_unit_slot(assets, id)?;
        self.sound_cues.push(crate::audio::dispatch::Cue::Voice(-2));
        let shot = self.spawn_projectile(
            assets,
            Shot {
                origin: self.palace.launch_origin[owner.id()],
                kind: FieldKind::from_id(18).unwrap(),
                owner,
                strength: 500,
                target: Target::Cell(target),
                source: None,
                heavy_bullet: false,
            },
            rng,
        )?;
        if owner != self.mission.house {
            self.sound_cues
                .push(crate::audio::dispatch::Cue::Effect(27));
        }
        self.palace.missile = None;
        self.palace.missile_countdown = 0;
        if self.skirmish.is_none() && owner == self.mission.house {
            self.palace.targeting = None;
            self.change_control_mode(assets, super::control::ControlMode::Normal, None)?;
        }
        Ok(shot)
    }
    /// 022CC4: dispatch the weapon selected by the actual house table.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn palace_action(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        target: Option<Cell>,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        if self.building(id).is_some_and(|b| b.destroying)
            && (target.is_none() || self.usable_palace_charge(id).is_none())
        {
            return Err(LiveError::InvalidPosition);
        }
        let mut w = self.clone();
        let mut random = *rng;
        let result = w.action_inner(assets, id, target, viewport, &mut random)?;
        *self = w;
        *rng = random;
        Ok(result)
    }
    /// Obtain the action inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `target` The selected entity, cell, or other target.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    fn action_inner(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        target: Option<Cell>,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.kind.id() != 2 {
            return Err(LiveError::InvalidPosition);
        }
        let h = b.owner;
        let house = self.houses[h.id()];
        if !house.active {
            return Ok(false);
        }
        let weapon = assets.world_rules.palace_weapon[h.id()];
        match weapon {
            Weapon::Missile => {
                let q = self.deferred_weapon(assets, h, 18, rng)?;
                self.palace.missile = q;
                let Some(q) = q else {
                    return Ok(false);
                };
                self.arm_cooldown(assets, id, weapon);
                if self.skirmish.is_some() {
                    // The validated order carries its own target. No modal aiming.
                    return Ok(true);
                }
                if house.human {
                    self.palace.missile_countdown = 7;
                    self.change_control_mode(
                        assets,
                        super::control::ControlMode::CommandTarget,
                        None,
                    )?;
                } else {
                    let mut roster = ActiveRosterCursor::default();
                    let mut hostile = None;
                    while let Some(visit) =
                        roster.next_build_visit(self, BuildingPresence::Placed, None, None)
                    {
                        let (owner, origin) = match visit {
                            BuildVisit::Building(id) => {
                                let building = &self.buildings[id.0];
                                (building.owner, building.origin)
                            }
                            // Terrain products never receive positioned BUILD
                            // geometry, but a surviving roster entry can still
                            // be the first record in the source scan.
                            BuildVisit::RetainedTerrain { owner, .. } => {
                                (owner, Cell { x: 0, y: 0 })
                            }
                        };
                        if !assets.world_rules.related(self.mission.house, owner, h) {
                            hostile = Some(origin);
                            break;
                        }
                    }
                    if let Some(c) = hostile {
                        self.launch_inner(assets, c, rng)?;
                    } else {
                        self.release_unit_slot(assets, q)?;
                        self.palace.missile = None;
                    }
                }
            }
            Weapon::Fremen => {
                let observer = self.skirmish.as_ref().map(|_| h);
                let pos = self.fremen_spawn_origin(viewport, rng)?;
                // The source adds two signed owner counters, including
                // changes retained after a FIELD record has been released.
                let count_kind = |kind| {
                    let kind = FieldKind::from_id(kind).expect("Fremen infantry kind");
                    i16::from(self.owned_field_count(House::Fremen, kind) as i8)
                };
                let index = usize::try_from(count_kind(3) + count_kind(5))
                    .map_err(|_| LiveError::InvalidPosition)?;
                let count = *assets
                    .world_rules
                    .fremen_counts
                    .get(index)
                    .ok_or(LiveError::InvalidPosition)?;
                for _ in 0..count {
                    let heading = Heading::from_byte(rng.next_byte());
                    let spawn = assets
                        .geometry
                        .random_motion(pos, 30, true, rng)
                        .cell()
                        .ok_or(LiveError::InvalidPosition)?;
                    let k = assets.world_rules.fremen_types[usize::from(rng.range(0, 3))];
                    let Some(q) = self.create_positioned_ground(
                        assets,
                        House::Fremen,
                        FieldKind::from_id(k).unwrap(),
                        spawn,
                        heading,
                        FieldPresence::Allocated,
                        rng,
                    )?
                    else {
                        continue;
                    };
                    self.unit_mut(q)?.health = assets.catalog.fields[usize::from(k)]
                        .stats
                        .max_health
                        .wrapping_mul(2);
                    if let Some(c) = target.filter(|c| c.index() != 0) {
                        self.request_combat_order(assets, q, Order::Move as u16)?;
                        match self.fremen_target(c, observer) {
                            FremenTarget::Attack(target) => {
                                self.assign_combat_operand(assets, q, Some(target), false)?
                            }
                            FremenTarget::March => self.request_unit_destination(
                                assets,
                                q,
                                Some(Target::Cell(Cell { x: 63, y: 63 })),
                            )?,
                            FremenTarget::Unresolved => {}
                        }
                    }
                }
                self.arm_cooldown(assets, id, weapon);
            }
            Weapon::Saboteur => {
                let q = if let Some(q) = b.access.occupant {
                    q
                } else {
                    let Some(q) = self.deferred_weapon(assets, h, 6, rng)? else {
                        return Ok(false);
                    };
                    q
                };
                self.buildings[id.0].access.occupant = Some(q);
                let Some(exit) = self.facility_exit_cell(assets, id, false, rng)? else {
                    self.buildings[id.0].construction.palace.cooldown = 1;
                    return Ok(false);
                };
                self.buildings[id.0].access.occupant = None;
                self.arm_cooldown(assets, id, weapon);
                let heading = self.unit(q).ok_or(LiveError::MissingUnit)?.heading();
                self.deploy_payload(assets, q, exit, heading)?;
                self.request_combat_order(assets, q, Order::Die as u16)?; // source order 9, not a generic attack order
                self.assign_combat_target(
                    assets,
                    q,
                    Some(Target::Cell(target.unwrap_or(Cell { x: 0, y: 0 }))),
                )?;
            }
        }
        Ok(true)
    }
    /// 00BE08: independent delay/cooldown, previous saboteur explosion,
    /// and automated action. A failed allocation/exit is a real retry.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn palace_tick(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        let mut random = *rng;
        w.tick_inner(assets, id, viewport, &mut random)?;
        *self = w;
        *rng = random;
        Ok(())
    }
    /// Tick the inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn tick_inner(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        if b.kind.id() != 2 {
            return Ok(());
        }
        if b.construction.palace.delay != 0 {
            self.buildings[id.0].construction.palace.delay -= 1;
            return Ok(());
        }
        if b.construction.palace.cooldown != 0 && b.construction.restriction.is_none() {
            self.buildings[id.0].construction.palace.cooldown -= 1;
        }
        if self.buildings[id.0].construction.palace.cooldown != 0 {
            return Ok(());
        }
        if b.owner == House::Ordos {
            if let Some((q, pos)) = self
                .units
                .iter()
                .find(|u| u.owner == House::Ordos && u.kind.id() == 6 && u.position().is_some())
                .map(|u| (u.id, u.position().unwrap()))
            {
                self.impact_inner(assets, 4, pos, 500, None, rng)?;
                if self.unit(q).is_some() {
                    self.release_unit(assets, q)?;
                }
            }
        }
        if !self.houses[b.owner.id()].human && self.house_automation[b.owner.id()] {
            self.action_inner(assets, id, None, viewport, rng)?;
        }
        self.buildings[id.0].construction.palace.ready = true;
        Ok(())
    }
    /// The global HOUSE deadline is independent of the BUILD cooldown.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn palace_house_tick(
        &mut self,
        assets: &GameAssets,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        if self.palace.missile_countdown == 0 {
            return Ok(());
        }
        let mut w = self.clone();
        let mut random = *rng;
        w.palace.missile_countdown -= 1;
        if w.palace.missile_countdown == 0 {
            let c = w
                .spawn_cell(assets, 4, viewport, &mut random)?
                .ok_or(LiveError::InvalidPosition)?;
            w.launch_inner(assets, c, &mut random)?;
        }
        *self = w;
        *rng = random;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::BuildingKind,
        presentation::live::{self, Camera},
        world::{
            construction::PlacementResult,
            control::{Control, Input, InputResult, Selection},
            scheduler::{MissionSimulation, Progress},
        },
    };
    fn stock_assets() -> GameAssets {
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap()
    }

    fn fixture(assets: &GameAssets, house: House) -> (World, BuildingId) {
        let mut world = World::from_assets(assets, house, 9).unwrap();
        let id = if let Some(b) = world
            .buildings()
            .iter()
            .find(|b| b.kind.id() == 2 && b.owner == house)
        {
            b.id
        } else {
            let kind = BuildingKind::from_id(2).unwrap();
            let c = (1..4096)
                .map(|i| Cell {
                    x: (i % 64) as u8,
                    y: (i / 64) as u8,
                })
                .find(|&c| world.placement(assets, house, kind, c).valid)
                .unwrap();
            let PlacementResult::Building(id) = world.construct(assets, house, kind, c).unwrap()
            else {
                panic!("palace placement") // coverage-exclude: This fixture always places its Palace at a validated site.
            };
            id
        };
        (world, id)
    }

    #[test]
    fn palace_fixture_reuses_a_preplaced_campaign_palace() {
        let mut assets = crate::test_fixtures::assets();
        let house = House::Ordos;
        let site = Cell { x: 41, y: 31 };
        let scenario = crate::assets::scenario_name('O', 9).unwrap();
        assets.scenarios.get_mut(&scenario).unwrap().records.push(
            crate::resources::ScenarioRecord {
                key: 0x0949,
                values: vec![131, house.id() as u16, 2, 256, site.index() as u16],
            },
        );
        let (world, id) = fixture(&assets, house);
        assert_eq!(world.map.building_at(site), Some(id));
        assert_eq!(world.building_counts(house)[2], 1);
    }

    #[test]
    fn native_palace_fremen_use_retained_type_counts() {
        let assets = crate::test_fixtures::assets();
        let (mut world, palace) = fixture(&assets, House::Atreides);
        let viewport = Camera::new(&world).viewport();
        let seed = [0x93, 0x5b, 0x82];
        let troopers = FieldKind::from_id(3).unwrap();
        let survivors = FieldKind::from_id(5).unwrap();
        assert_eq!(world.owned_field_count(House::Fremen, troopers), 0);
        assert_eq!(world.owned_field_count(House::Fremen, survivors), 0);

        let mut baseline = world.clone();
        let mut random = GameRandom::new(seed);
        assert!(baseline
            .palace_action(&assets, palace, None, viewport, &mut random)
            .unwrap());
        assert!(baseline.units.len() > world.units.len());

        let mut signed = world.clone();
        signed.adjust_field_type_tally(House::Fremen, troopers, -1);
        signed.adjust_field_type_tally(House::Fremen, survivors, 1);
        let mut signed_random = GameRandom::new(seed);
        assert!(signed
            .palace_action(&assets, palace, None, viewport, &mut signed_random)
            .unwrap());
        assert_eq!(signed.units, baseline.units);
        assert_eq!(signed_random, random);

        // A post-release degradation can update the source type counters
        // without leaving a live actor of either type.
        world.adjust_field_type_tally(House::Fremen, troopers, 2);
        world.adjust_field_type_tally(House::Fremen, survivors, 5);
        assert_eq!(assets.world_rules.fremen_counts[7], 0);
        let before = world.units.len();
        assert!(world
            .palace_action(&assets, palace, None, viewport, &mut GameRandom::new(seed),)
            .unwrap());
        assert_eq!(world.units.len(), before);
        assert_eq!(
            world.building(palace).unwrap().construction.palace.delay,
            180
        );
        eprintln!("Fremen tally 2 + 5 suppresses births without suppressing recharge");
    }

    #[test]
    fn native_palace_missile_sees_retained_terrain_in_build_order() {
        let assets = crate::test_fixtures::assets();
        let (mut world, palace) = fixture(&assets, House::Harkonnen);
        world.houses[House::Harkonnen.id()].human = false;
        let viewport = Camera::new(&world).viewport();
        let enemy = world
            .buildings()
            .iter()
            .find(|b| {
                b.placed()
                    && !assets
                        .world_rules
                        .related(House::Harkonnen, b.owner, House::Harkonnen)
            })
            .unwrap();
        assert_ne!(enemy.origin.index(), 0);
        let enemy = enemy.owner;
        let wall = BuildingKind::from_id(14).unwrap();
        let health = assets.catalog.buildings[wall.id()].stats.max_health;
        let rank = world.begin_terrain_placement(enemy, wall, health);
        world.begin_terrain_placement(enemy, wall, health);
        world.release_terrain_admission(rank);
        assert_eq!(world.build_roster.pop(), Some(rank));
        // Keep the surviving visit before the later hostile structures.
        world.build_roster.insert(0, rank);
        let before = world.units.len();
        let mut random = GameRandom::new([0x93, 0x5b, 0x82]);
        assert!(world
            .palace_action(&assets, palace, None, viewport, &mut random)
            .unwrap());
        let missile = world
            .units
            .iter()
            .skip(before)
            .find(|unit| unit.kind.id() == 18 && unit.position().is_some())
            .unwrap();
        assert_eq!(
            missile.attack_target,
            Some(Target::Cell(Cell { x: 0, y: 0 }))
        );
    }

    #[test]
    #[ignore = "requires locally extracted stock assets"]
    fn native_palace_interactive_weapons() {
        let a = stock_assets();
        for house in [House::Atreides, House::Harkonnen, House::Ordos] {
            let (mut w, id) = fixture(&a, house);
            let camera = Camera::new(&w);
            let vp = camera.viewport();
            let mut random = GameRandom::new([0x93, 0x5b, 0x82]);
            w.palace_tick(&a, id, vp, &mut random).unwrap();
            assert!(w.palace_ready(id));
            let c = w.building(id).unwrap().origin;
            let target = w
                .buildings()
                .iter()
                .find(|b| !a.world_rules.related(house, b.owner, house))
                .unwrap()
                .origin;
            let mut sim = MissionSimulation::new(w, random, 0, u64::MAX);
            let mut ctl = Control::default();
            assert_eq!(
                sim.apply_input(&a, &mut ctl, Input::A(c), vp),
                Ok(InputResult::Changed)
            );
            assert_eq!(ctl.selection, Some(Selection::Building(id)));
            let before = live::render::render_battlefield(
                &a,
                sim.world(),
                camera,
                &ctl,
                (100, 100),
                sim.credit().displayed,
                None,
                None,
                None,
            )
            .unwrap();
            assert_eq!(
                sim.apply_input(&a, &mut ctl, Input::A(c), vp),
                Ok(InputResult::Changed)
            );
            assert_eq!(sim.world().palace.targeting, Some(id));
            assert_eq!(
                sim.apply_input(&a, &mut ctl, Input::B, vp),
                Ok(InputResult::Changed)
            );
            assert!(sim.world().palace.targeting.is_none());
            assert!(sim.world().palace_ready(id));
            assert_eq!(
                sim.apply_input(&a, &mut ctl, Input::A(c), vp),
                Ok(InputResult::Changed)
            );
            assert_eq!(
                sim.apply_input(&a, &mut ctl, Input::A(target), vp),
                Ok(InputResult::Changed)
            );
            assert!(sim.world().palace.targeting.is_none());
            assert!(sim.world().palace.missile.is_none());
            assert!(!sim.world().palace_ready(id));
            assert_eq!(
                sim.world()
                    .building(id)
                    .unwrap()
                    .construction
                    .palace
                    .cooldown,
                a.world_rules.palace_cooldown[house.id()]
            );
            let after = live::render::render_battlefield(
                &a,
                sim.world(),
                camera,
                &ctl,
                (100, 100),
                sim.credit().displayed,
                None,
                None,
                None,
            )
            .unwrap();
            assert_ne!(before, after);
            let mut blocked = None;
            for tick in 1..=1000 {
                match sim.advance(&a, tick, vp) {
                    Progress::Completed(_) => {}
                    // coverage-exclude-start: These diagnostics execute only when the timed Palace regression fails.
                    Progress::Blocked { at, .. } => {
                        println!("{house:?} activation blocked at {tick}: {at:?}");
                        blocked = Some(at.reason);
                        break;
                    }
                    other => panic!("unexpected progress after palace action: {other:?}"),
                    // coverage-exclude-end
                }
            }
            assert!(blocked.is_none(), "{house:?}: {blocked:?}");
            assert_eq!(sim.tick(), 1000);
            println!(
                "{house:?} completed {} ticks after player special weapon",
                sim.tick()
            );
        }
    }
    #[test]
    fn native_palace_confirmation_falls_through_to_field_selection() {
        let a = crate::test_fixtures::assets();
        for house in [House::Atreides, House::Harkonnen, House::Ordos] {
            let (mut w, id) = fixture(&a, house);
            let vp = Camera::new(&w).viewport();
            let mut rng = GameRandom::new([0x93, 0x5b, 0x82]);
            w.palace_tick(&a, id, vp, &mut rng).unwrap();
            assert!(w.palace_ready(id));
            let palace_cell = w.building(id).unwrap().origin;
            let (unit, target) = w
                .units()
                .iter()
                .find_map(|u| {
                    let c = u.cell()?;
                    (u.owner == house
                        && u.alive()
                        && u.kind.id() != 6
                        && w.map.at(c).unit == Some(u.id)
                        && w.map.at(c).building.is_none()
                        && crate::world::control::selectable(&a, &w, c))
                    .then_some((u.id, c))
                })
                .expect("stock own field unit");
            let mut ctl = Control::default();
            let mut sim = MissionSimulation::new(w, rng, 0, u64::MAX);
            for _ in 0..2 {
                assert_eq!(
                    sim.apply_input(&a, &mut ctl, Input::A(palace_cell), vp),
                    Ok(InputResult::Changed)
                );
            }
            assert_eq!(sim.world().palace.targeting, Some(id));
            assert_eq!(
                sim.apply_input(&a, &mut ctl, Input::A(target), vp),
                Ok(InputResult::Changed)
            );
            assert!(sim.world().palace.targeting.is_none());
            assert_eq!(ctl.selection, Some(Selection::Unit(unit)));
            assert_eq!(ctl.retained_building, Some(id));
            assert_eq!(ctl.previous_building, Some(id));
        }
    }

    #[test]
    fn native_palace_interior_missile_impact() {
        let mut a = crate::test_fixtures::assets();
        a.catalog.fields[18].attack_range = 8;
        a.world_rules.missile_offsets =
            std::array::from_fn(|i| crate::world::geometry::Displacement {
                x: (i as i32 % 5 - 2) * 26,
                y: (i as i32 / 5 - 1) * 23,
            });
        let (mut w, id) = fixture(&a, House::Harkonnen);
        let vp = Camera::new(&w).viewport();
        let mut rng = GameRandom::new([0x93, 0x5b, 0x82]);
        assert!(w.palace_action(&a, id, None, vp, &mut rng).unwrap());
        let c = Cell { x: 32, y: 32 };
        let rocket = w.palace_launch(&a, c, &mut rng).unwrap().unwrap();
        for _ in 0..1000 {
            if w.unit(rocket).is_none() {
                break;
            }
            w.tick_projectile(&a, rocket, &mut rng).unwrap();
        }
        assert!(w.unit(rocket).is_none());
        let effect = a.catalog.fields[18].impact_effect.unwrap();
        assert_eq!(
            w.impact_cues
                .iter()
                .filter(|cue| cue.effect == effect)
                .count(),
            17
        );
    }
    #[test]
    fn native_palace_retry_and_house_countdown() {
        let a = crate::test_fixtures::assets();
        let (mut w, id) = fixture(&a, House::Ordos);
        let vp = Camera::new(&w).viewport();
        let mut rng = GameRandom::new([0x93, 0x5b, 0x82]);
        let map = w.map.clone();
        let b = w.building(id).unwrap();
        let shape = usize::from(a.catalog.buildings[2].footprint_id);
        let c = b.origin;
        // The original may probe index 16 (first offset of the following row).
        let offsets = a.geometry.exit_offsets[shape]
            .into_iter()
            .filter(|&off| off != 0)
            .chain(a.geometry.exit_offsets.get(shape + 1).map(|row| row[0]));
        for q in offsets.filter_map(|off| super::super::map::packed_neighbor(c, off)) {
            w.map.at_mut(q).building = Some(id);
        }
        let n = w.units().len();
        assert!(!w.palace_action(&a, id, None, vp, &mut rng).unwrap());
        let q = w.building(id).unwrap().access.occupant.unwrap();
        assert_eq!(w.units().len(), n + 1);
        assert_eq!(w.unit(q).unwrap().location, UnitLocation::Reserve);
        assert_eq!(w.building(id).unwrap().construction.palace.cooldown, 1);
        w.map = map;
        assert!(w.palace_action(&a, id, None, vp, &mut rng).unwrap());
        assert_eq!(w.units().len(), n + 1);
        assert!(w.unit(q).unwrap().position().is_some());
        assert_eq!(
            w.building(id).unwrap().construction.palace.cooldown,
            a.world_rules.palace_cooldown[House::Ordos.id()]
        );
        w.buildings[id.0].construction.palace.delay = 1;
        w.buildings[id.0].construction.palace.cooldown = 1;
        w.palace_tick(&a, id, vp, &mut rng).unwrap();
        assert_eq!(w.building(id).unwrap().construction.palace.cooldown, 1);
        assert!(w.unit(q).is_some());
        w.palace_tick(&a, id, vp, &mut rng).unwrap();
        assert!(w.unit(q).is_none());
        assert!(w.palace_ready(id));
        assert!(w.impact_cues.iter().any(|cue| cue.effect == 4));
        let (mut w, id) = fixture(&a, House::Harkonnen);
        let vp = Camera::new(&w).viewport();
        assert!(w.palace_action(&a, id, None, vp, &mut rng).unwrap());
        let q = w.palace.missile.unwrap();
        let seed = rng.state();
        for i in (1..7).rev() {
            w.palace_house_tick(&a, vp, &mut rng).unwrap();
            assert_eq!(w.palace.missile_countdown, i);
            assert_eq!(w.palace.missile, Some(q));
            assert_eq!(rng.state(), seed);
        }
        w.palace_house_tick(&a, vp, &mut rng).unwrap();
        assert!(w.unit(q).is_none());
        assert!(w.palace.missile.is_none());
        assert_eq!(w.palace.missile_countdown, 0);
        assert!(w
            .units()
            .iter()
            .any(|u| u.kind.id() == 18 && u.position().is_some()));
    }

    mod target_tests;
}
