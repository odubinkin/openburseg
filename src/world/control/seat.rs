//! Adapt only the contacts and terrain disclosed to one seat to campaign UI queries.
//! This world has no scheduler. Never advance it or resolve gameplay orders here.
use super::*;
use crate::{
    assets::{AssetError, Result},
    battlefield::{sprites::FieldSprite, MapTemplate},
    mission::{
        Heading, HealthRatio, HouseSetup, MissionConditions, MissionDefinition, Order, Region,
        Setup, StructureMode, StructureSpawn, UnitSpawn,
    },
    network::{orders::Intent, Handle, PlayerWorldView, BUILDING, UNIT},
    world::{map::WorldMap, MotionState, UnitLocation},
};

/// Local arena indices are scoped to one visible roster. Only handles leave this adapter.
pub struct SeatScene {
    /// Pending purchase ID and the exact port whose panel issued it.
    purchase: Option<(u64, Handle)>,
    /// Local projection used for display and selection.
    world: World,
    /// Whether the projected structure pool is full.
    structures_full: bool,
    /// Visible unit handles indexed by local unit ID.
    units: Vec<Handle>,
    /// Visible structure handles indexed by local building ID.
    buildings: Vec<Handle>,
    /// Campaign selection and modal state.
    pub control: Control,
    /// Locally selected units.
    pub group: MouseGroup,
}

// One off-map actor must not invalidate the entire battlefield on a roster change.
/// Convert a contact position into an on-map cell.
/// - `p` Projected pose.
/// Returns the cell when the contact is on the map.
fn contact_cell(p: &crate::network::Pose) -> Option<Cell> {
    Position { x: p.x, y: p.y }.cell()
}

impl SeatScene {
    /// Build display records from a blank, fully shrouded map.
    /// - `assets` Loaded game assets.
    /// - `clock` Current simulation clock.
    /// - `v` Filtered player view.
    /// Returns the initialized state.
    pub fn new(assets: &GameAssets, v: &PlayerWorldView, clock: u64) -> Result<Self> {
        let house = House::from_id(v.house().into())?;
        let mut units = vec![];
        let mut buildings = vec![];
        let mut setup = vec![Setup::House(HouseSetup {
            house,
            human: true,
            initial_credits: 0,
            credit_goal: 0,
            unit_limit: v.economy.unit_limit,
        })];
        let mut focus = None;
        for (&h, e) in &v.entities {
            let Some(p) = &e.pose else { continue };
            if h.kind != UNIT && h.kind != BUILDING {
                continue;
            }
            let Some(cell) = contact_cell(p) else {
                continue;
            };
            let owner = House::from_id(e.owner.into())?;
            match h.kind {
                UNIT => {
                    units.push(h);
                    setup.push(Setup::Unit(UnitSpawn {
                        owner,
                        kind: FieldKind::from_id(e.model)?,
                        cell,
                        heading: Heading::from_byte(p.heading),
                        order: Order::Guard,
                        health: HealthRatio::from_raw(256),
                    }));
                }
                BUILDING => {
                    if owner == house {
                        focus.get_or_insert(cell);
                    }
                    buildings.push(h);
                    setup.push(Setup::Structure(StructureSpawn {
                        owner,
                        kind: BuildingKind::from_id(e.model)?,
                        cell,
                        mode: StructureMode::Direct,
                    }));
                }
                _ => {}
            }
        }
        let mission = MissionDefinition {
            house,
            stage: 9,
            region: Region::Full,
            map_id: crate::world::skirmish::NETWORK_MAP,
            initial_cells: [focus.unwrap_or(Cell { x: 32, y: 32 }); 2],
            legacy_labels: Default::default(),
            header_option: 0,
            conditions: MissionConditions {
                victory_flags: 0,
                ending_flags: 0,
            },
            setup,
        };
        let map = WorldMap::from_cells(
            &mission,
            &assets.world_rules,
            &MapTemplate {
                side: 64,
                cells: vec![0; 4096],
            },
        )?;
        let mut world = World::initialize_map(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
            &mut GameRandom::new([1, 2, 3]),
            map,
            None,
        )?;
        if world.units.len() != units.len() || world.buildings.len() != buildings.len() {
            return Err(AssetError::invalid("unrepresentable seat roster"));
        }
        // Scenario initialization reserves only the body, whereas a produced
        // harvester can also publish an animated collection sprite.
        for unit in world.units.iter().filter(|u| u.kind.id() == 16) {
            world.map.release_field_sprites(unit.id);
            world
                .map
                .admit_field_sprites(&assets.battlefield, &world.units, unit, true);
        }
        let mut scene = Self {
            purchase: None,
            control: Control::for_mission(&world),
            world,
            structures_full: v.economy.structures_full,
            units,
            buildings,
            group: Default::default(),
        };
        scene.update_records(assets, v, clock)?;
        Ok(scene)
    }

    /// Campaign status markers depend on the local selection and palace targeting.
    /// - `a` Loaded game assets.
    pub fn refresh_indicators(&mut self, a: &GameAssets) {
        self.control.sync_indicator_selection(&mut self.world);
        let mut capacity = self.world.production_capacity(a, self.world.mission.house);
        capacity.structures_full = self.structures_full;
        for i in 0..self.buildings.len() {
            self.world
                .update_building_indicator(a, BuildingId(i), Some(capacity));
        }
    }

    /// Immutable input to the campaign renderer.
    /// Returns the projected battlefield.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Refresh contacts, preserving selection by wire identity across roster changes.
    /// - `a` Loaded game assets.
    /// - `clock` Current simulation clock.
    /// - `v` Filtered player view.
    /// Returns success or a projection error.
    pub fn sync(&mut self, a: &GameAssets, v: &PlayerWorldView, clock: u64) -> Result<()> {
        let handles = |kind| {
            v.entities.iter().filter_map(move |(&h, e)| {
                (h.kind == kind && e.pose.as_ref().and_then(contact_cell).is_some()).then_some(h)
            })
        };
        if self
            .units
            .iter()
            .zip(self.world.units.iter())
            .any(|(h, u)| {
                v.entities.get(h).is_some_and(|e| {
                    usize::from(e.owner) != u.owner.id() || usize::from(e.model) != u.kind.id()
                })
            })
            || self
                .buildings
                .iter()
                .zip(self.world.buildings.iter())
                .any(|(h, b)| {
                    v.entities.get(h).is_some_and(|e| {
                        usize::from(e.owner) != b.owner.id() || usize::from(e.model) != b.kind.id()
                    })
                })
            || handles(UNIT).ne(self.units.iter().copied())
            || handles(BUILDING).ne(self.buildings.iter().copied())
        {
            let mut next = Self::new(a, v, clock)?;
            let building = |id: BuildingId| {
                next.buildings
                    .iter()
                    .position(|&h| h == self.buildings[id.0])
                    .map(BuildingId)
            };
            let unit = |id: UnitId| {
                next.units
                    .iter()
                    .position(|&h| h == self.units[id.0])
                    .map(UnitId)
            };
            next.control.selection = self.control.selection.and_then(|s| match s {
                Selection::Building(id) => building(id).map(Selection::Building),
                Selection::Unit(id) => unit(id).map(Selection::Unit),
            });
            next.control.retained_building = self.control.retained_building.and_then(building);
            next.control.previous_building = self.control.previous_building.and_then(building);
            let owned =
                |id: &BuildingId| next.world.buildings[id.0].owner == next.world.mission.house;
            next.control.panel = self.control.panel.and_then(building).filter(owned);
            next.purchase = self.purchase.filter(|&(_, h)| {
                next.control
                    .panel
                    .is_some_and(|id| next.buildings[id.0] == h)
            });
            next.world.palace.targeting =
                self.world.palace.targeting.and_then(building).filter(owned);
            next.group = self.group.remap(unit);
            if matches!(self.control.selection, Some(Selection::Unit(_)))
                && next.control.selection.is_none()
            {
                next.control.selection = next.group.members().first().copied().map(Selection::Unit);
            }
            next.group.reconcile(&next.world, &mut next.control);
            next.world.observe_selection_marker(next.control.selection);
            next.refresh_indicators(a);
            *self = next;
            return Ok(());
        }
        self.update_records(a, v, clock)
    }

    /// Refresh actor records from the latest projection.
    /// - `a` Loaded game assets.
    /// - `clock` Current simulation clock.
    /// - `v` Filtered player view.
    /// Returns success or an invalid actor error.
    fn update_records(&mut self, a: &GameAssets, v: &PlayerWorldView, clock: u64) -> Result<()> {
        let w = &mut self.world;
        w.sound_cues.clear();
        let e = &v.economy;
        let h = &mut w.houses[v.house() as usize];
        h.unit_limit = e.unit_limit;
        h.quota_used = e.quota_used;
        w.field_allocations.availability.ground_blocked = e.ground_full;
        w.field_allocations.availability.aircraft_open = !e.aircraft_full;
        self.structures_full = e.structures_full;
        h.credits = e.credits;
        h.storage = e.storage;
        h.power_produced = e.power;
        h.power_used = e.usage;
        h.technology = e.technology;
        w.map.seek_seat_display(clock);
        for i in 0..4096u16 {
            let cell = Cell {
                x: (i % 64) as u8,
                y: (i / 64) as u8,
            };
            let t = w.map.at_mut(cell);
            t.unit = None;
            let data = v.cells.get(&i);
            t.revealed = data.is_some();
            t.owner = data.and_then(|d| d.owner).map(|h| House::ALL[h as usize]);
            t.ground = data.map_or(0, |d| d.ground);
            t.overlay = data.map_or(a.world_rules.fog[15], |d| d.overlay);
            if let Some(h) = data.and_then(|d| d.marker) {
                w.map.paint_owner_marker(cell, House::ALL[h as usize]);
            }
        }
        // All marks must be installed before looking at neighboring cells.
        // Preserve actual overlays and never reveal a tile outside the seat.
        for (&index, tile) in &v.cells {
            if tile.overlay != 0 {
                continue;
            }
            let cell = Cell {
                x: (index % 64) as u8,
                y: (index / 64) as u8,
            };
            let mask = w.map.shroud_mask(cell, false);
            if mask != 0 {
                w.map.at_mut(cell).overlay = a.world_rules.fog[mask];
            }
        }
        for (i, h) in self.units.iter().enumerate() {
            let e = &v.entities[h];
            let p = e.pose.as_ref().unwrap();
            let (x, y) = p.sample(clock);
            let pos = Position {
                x: x.clamp(0, 16383),
                y: y.clamp(0, 16383),
            };
            // Only a harvester on the refinery pad has a pose while transported.
            // Keep it out of field selection and let the normal renderer draw it.
            let dock = if e.transported {
                Some(
                    pos.cell()
                        .and_then(|c| w.map.building_at(c))
                        .filter(|id| e.model == 16 && w.buildings[id.0].kind.id() == 12)
                        .ok_or_else(|| {
                            AssetError::invalid("missing refinery for docked harvester")
                        })?,
                )
            } else {
                None
            };
            let u = &mut w.units[i];
            u.location = dock.map_or(UnitLocation::Deployed(pos), UnitLocation::InBuilding);
            u.transport.drop_candidate = dock.map(|_| pos);
            u.health = e.health;
            u.animation_frame = e.animation;
            u.motion = MotionState::new(Heading::from_byte(p.heading));
            u.motion.secondary.current = Heading::from_byte(p.turret);
            u.spice.load = e.cargo.unwrap_or_default();
            let visual = e
                .visual
                .as_ref()
                .ok_or_else(|| AssetError::invalid("missing unit visual"))?;
            u.combat.body_hidden = visual.hidden;
            u.combat.effect.special = visual.armed;
            u.motion.rough_offset = visual.rough;
            let mut pose = u.visual_pose();
            pose.firing = visual.firing;
            pose.waiting = visual.waiting;
            pose.carrying = visual.carrying;
            u.sprite = FieldSprite::select(&a.battlefield, pose);
            w.map.refresh_field_graphic(u.id, u.sprite.image);
            if let Some(frame) = visual.harvest {
                u.spice.terrain_sprite.show(frame);
            } else {
                u.spice.terrain_sprite.hide();
            }

            if let Some(c) = u.cell() {
                w.map.at_mut(c).unit = Some(u.id);
            }
        }
        for (i, h) in self.buildings.iter().enumerate() {
            let e = &v.entities[h];
            let b = &mut w.buildings[i];
            b.health = e.health;
            let s = &mut b.construction;
            s.projected_upgrade = Some(e.facility.as_ref().is_some_and(|f| f.upgradable));
            s.visual.facility_frame = e.animation;
            s.turret_sector = e.pose.as_ref().unwrap().turret;
            if let Some(f) = &e.facility {
                s.faction = House::from_id(f.faction.into())?;
                s.upgrade_level = f.upgrade;
                s.choice = f.choice;
                s.upgrade = f
                    .upgrading
                    .map(|remaining| crate::world::construction::Upgrade {
                        remaining,
                        paid: 0,
                        prior_choice: f.choice,
                    });
                s.upgrade_available = f.upgradable;
                s.credit_blocked = f.blocked;
                s.palace.cooldown = f.cooldown;
                s.palace.ready = f.ready;
                s.production = if let Some(q) = &f.production {
                    let product = if q.structure {
                        Product::Structure(BuildingKind::from_id(q.product.into())?)
                    } else {
                        Product::Field(FieldKind::from_id(q.product.into())?)
                    };
                    Some(ProductionOrder {
                        product,
                        remaining: q.remaining,
                        fraction: q.fraction,
                        paused: q.paused,
                        unit: None,
                        structure: None,
                        dependency_managed: false,
                        completion_observed: q.remaining == 0,
                        pickup_dispatched: false,
                        paid: 0,
                    })
                } else {
                    None
                };
            }
        }
        w.map.refresh_field_keys(&a.battlefield, &w.units);
        for (i, h) in self.buildings.iter().enumerate() {
            let e = &v.entities[h];
            let repairing = e.health != 0 && e.facility.as_ref().is_some_and(|f| f.repairing);
            if w.buildings[i].construction.repairing != repairing {
                w.set_building_repair(a, BuildingId(i), repairing)
                    .map_err(|_| AssetError::invalid("invalid replicated repair state"))?;
            }
        }
        w.map.sync_seat_effects(&a.battlefield, v);
        w.starport.projected_pending = v.economy.pending_delivery > 0;
        w.starport.delivery_timer[v.house() as usize] = v.economy.delivery;
        w.starport.rows.clear();
        for q in &v.market.quotes {
            w.starport.rows.push(crate::world::starport::MarketRow {
                kind: FieldKind::from_id(q.product.into())?,
                stock: q.stock.min(255) as u8,
                price: q.price,
                ordered: 0,
            });
        }
        w.update_radar();
        w.refresh_radar(&a.radar);
        self.group.reconcile(w, &mut self.control);
        w.observe_selection_marker(self.control.selection);
        self.refresh_indicators(a);
        Ok(())
    }
}

impl SeatScene {
    /// Select through campaign controls and return only an order for the authority.
    /// - `a` Loaded game assets.
    /// - `c` Target map cell.
    /// - `v` Filtered player view.
    /// Returns the subjects and intent when a command is requested.
    pub fn click(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        c: Cell,
    ) -> Option<(Vec<Handle>, Intent)> {
        self.click_with_policy(a, v, c, false)
    }
    /// Resolve a primary click with the local friendly fire preference.
    /// - `a` Game definitions.
    /// - `v` Authorized contacts.
    /// - `c` Clicked position.
    /// - `attack_own_base` Allow contextual orders on friendly buildings.
    /// Returns a selection-ordered command when applicable.
    pub fn click_with_policy(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        c: Cell,
        attack_own_base: bool,
    ) -> Option<(Vec<Handle>, Intent)> {
        let w = &mut self.world;
        let cell = c.index() as u16;
        if let Some((id, _)) = self.control.ready_placement(w) {
            return Some((vec![self.buildings[id.0]], Intent::Place(cell)));
        }
        if let Some(id) = w.palace.targeting.take() {
            let ability = a.world_rules.palace_weapon[v.house() as usize].ability();
            return Some((
                vec![self.buildings[id.0]],
                Intent::Palace {
                    ability,
                    target: Some(cell),
                },
            ));
        }
        if !w.map.active(c) {
            return None;
        }
        self.group.remember(w, &self.control);
        let own_attack = attack_own_base
            && w.map
                .at(c)
                .building
                .and_then(|b| w.building(b))
                .is_some_and(|b| b.owner == w.mission.house);
        let action = if !own_attack
            && self
                .group
                .prepare_own_building_click(a, w, &mut self.control, c)
        {
            group::Primary::Building
        } else {
            self.group.primary(a, w, &mut self.control, c)
        };
        match action {
            group::Primary::Selected => {
                if let Some(Selection::Unit(id)) = self.control.selection {
                    w.sound_cues.push(crate::audio::dispatch::Cue::Effect(38));
                    Control::unit_selection_voice(a, w, id);
                }
                None
            }
            group::Primary::Building => {
                let id = w.map.at(c).building?;
                self.control.choose_building(a, w, c, id).ok()?;
                self.refresh_indicators(a);
                None
            }
            group::Primary::Order => {
                let Selection::Unit(id) = self.control.selection? else {
                    return None;
                };
                let t = w.map.at(c);
                let contact = t
                    .unit
                    .map(|i| self.units[i.0])
                    .or_else(|| t.building.map(|i| self.buildings[i.0]));
                let intent = if own_attack {
                    Intent::OwnBuilding(cell, self.buildings[t.building?.0])
                } else if v.visible(cell)
                    && t.building.is_none()
                    && t.unit.is_some()
                    && MouseGroup::hover(a, w, id, c, true, attack_own_base) == Hover::Attack
                    && snap_command(0, w.map.spice_class(a, c))
                {
                    let (pos, h) = scan_marker(a, c, |q| {
                        if !v.visible(q.index() as u16) {
                            return None;
                        }
                        let actor = w.map.at(q).unit?;
                        Some((q.index() as u16, self.units[actor.0]))
                    })
                    .unwrap_or((cell, contact?));
                    Intent::Click(pos, Some(h))
                } else {
                    Intent::Click(cell, contact)
                };
                let mut ids: Vec<_> = self
                    .group
                    .members()
                    .iter()
                    .map(|i| self.units[i.0])
                    .collect();
                if ids.is_empty() {
                    ids.push(self.units[id.0])
                }

                Some((ids, intent))
            }
        }
    }

    /// Drain local interaction sounds independently of replicated simulation events.
    /// Returns the pending local cues in playback order.
    pub fn take_sounds(&mut self) -> Vec<crate::audio::dispatch::Cue> {
        std::mem::take(&mut self.world.sound_cues)
    }

    /// Bind a submitted purchase to the open panel.
    /// - `id` Assigned command number.
    /// - `port` Observed port identity.
    pub fn pending_purchase(&mut self, id: u64, port: Handle) {
        if self
            .control
            .panel
            .is_some_and(|b| self.buildings[b.0] == port)
        {
            self.purchase = Some((id, port))
        }
    }

    /// Consume a purchase response only while the original panel is present.
    /// - `receipt` Final command result.
    /// Returns whether this panel handled the response.
    pub fn complete_purchase(&mut self, receipt: &crate::network::orders::Receipt) -> bool {
        let Some((id, h)) = self.purchase else {
            return false;
        };
        if receipt.id != id {
            return false;
        }
        self.purchase = None;
        if !self.control.panel.is_some_and(|b| self.buildings[b.0] == h) {
            return false;
        }
        if receipt.accepted {
            self.control.panel = None
        }
        self.world
            .sound_cues
            .push(crate::audio::dispatch::Cue::Effect(if receipt.accepted {
                38
            } else {
                47
            }));
        true
    }

    /// Complete a campaign panel choice without locally starting production.
    /// - `choice` Signed production card identifier.
    /// - `v` Filtered player view.
    /// Returns the production request when applicable.
    pub fn product(&mut self, v: &PlayerWorldView, choice: i16) -> Option<(Vec<Handle>, Intent)> {
        let id = self.control.panel?;
        let h = self.buildings[id.0];
        let e = v.entities.get(&h)?;
        let f = e.facility.as_ref()?;
        if e.model == 11 && (0..=26).contains(&choice) {
            if self.purchase.is_some() {
                return None;
            }
            let economy = &v.economy;
            let items = vec![(choice as u8, 1)];
            let revision = v.market.revision;
            if f.blocked
                || crate::world::starport::checkout(
                    v.market.revision,
                    |product| {
                        let row = v.market.quotes.iter().find(|row| row.product == product)?;
                        crate::world::starport::Offer::batch(product, row.stock, row.price)
                    },
                    revision,
                    &items,
                    economy.credits,
                    economy.unit_limit.saturating_sub(economy.quota_used),
                    !economy.aircraft_full,
                )
                .is_none()
            {
                self.world
                    .sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(47));
                return None;
            }
            return Some((vec![h], Intent::Purchase { revision, items }));
        }
        let sound = if matches!(choice, -4 | -5 | 31 | 32) {
            47
        } else {
            38
        };
        self.world
            .sound_cues
            .push(crate::audio::dispatch::Cue::Effect(sound));
        let action =
            FacilityAction::resolve(usize::from(e.model), choice, f.products, f.upgradable)?;
        let intent = match action {
            FacilityAction::Close => {
                self.purchase = None;
                self.control.panel = None;
                return None;
            }
            FacilityAction::Repair(on) => Intent::Repair(on),
            FacilityAction::Cancel => Intent::Cancel,
            FacilityAction::Upgrade => Intent::Upgrade,
            FacilityAction::Produce(k) => Intent::Produce(k),
        };
        self.purchase = None;
        self.control.panel = None;
        Some((vec![h], intent))
    }
    /// Drag selection uses the same world-pixel bounds as the campaign.
    /// - `a` First corner of the selection.
    /// - `b` Opposite corner of the selection.
    pub fn rectangle(&mut self, a: (i32, i32), b: (i32, i32)) {
        self.group.rectangle(&self.world, &mut self.control, a, b)
    }
    /// Classic secondary input repeats production from the selected facility.
    /// - `a` Loaded game assets.
    /// - `modern` Whether modern controls are enabled.
    /// Returns the secondary order when applicable.
    pub fn secondary(&mut self, a: &GameAssets, modern: bool) -> Option<(Vec<Handle>, Intent)> {
        if let Some(Selection::Unit(id)) = self.control.selection {
            if self.world.unit(id)?.combat.effect.armed() {
                return Some((vec![self.units[id.0]], Intent::FinishSpecial));
            }
        }
        if !modern
            && self.world.palace.targeting.is_none()
            && self.control.ready_placement(&self.world).is_none()
        {
            if let Some(Selection::Building(id)) = self.control.selection {
                let b = self.world.building(id)?;
                if b.owner == self.world.mission.house {
                    if b.can_repeat(a) {
                        if self.control.quick_production_blocked(a, &self.world, id) {
                            self.world
                                .sound_cues
                                .push(crate::audio::dispatch::Cue::Effect(47));
                        } else {
                            return Some((
                                vec![self.buildings[id.0]],
                                Intent::Repeat(b.construction.choice),
                            ));
                        }
                    }
                    return None;
                }
            }
        }
        self.cancel();
        None
    }

    /// Cancel targeting or drop the local selection.
    pub fn cancel(&mut self) {
        self.group.remember(&self.world, &self.control);
        if self.world.palace.targeting.take().is_none() {
            self.group.cancel(&mut self.world, &mut self.control);
        }
    }
}

impl SeatScene {
    /// Advance local panel animation and resolve the campaign grid selection.
    /// - `buttons` Sampled button mask.
    /// - `grid` Available production cards.
    /// - `market` Current Starport catalog.
    /// - `modal` Active panel state.
    /// - `positions` Screen coordinates of the cards.
    /// - `rng` Simulation random stream.
    /// Returns the resulting panel observation.
    pub fn step_panel(
        &mut self,
        modal: &mut product::ProductModal,
        buttons: u8,
        grid: &[i16],
        positions: &[(i32, i32)],
        rng: &mut GameRandom,
        market: bool,
    ) -> product::Observation {
        let event = if market {
            modal.step_market(
                buttons,
                grid,
                positions,
                rng,
                &mut self.world.starport.animation,
            )
        } else {
            modal.step(buttons, grid, positions, rng)
        };
        if event.settled && event.moved {
            self.world
                .sound_cues
                .push(crate::audio::dispatch::Cue::Direct(25));
        }
        event
    }
    /// Resolve camera shortcuts against the same visible actors as selection.
    /// - `a` Loaded game assets.
    /// - `cycle` Direction for cycling selection.
    /// - `recall` Selection to recall.
    /// Returns the selected actor when available.
    pub fn focus(
        &mut self,
        a: &GameAssets,
        cycle: Option<bool>,
        recall: bool,
    ) -> Option<Selection> {
        if recall {
            self.group
                .recall(a, &mut self.world, &mut self.control)
                .ok()?;
            self.control.selection
        } else {
            self.group.cycle(&mut self.world, &mut self.control, cycle?)
        }
    }
}
