//! Materialize only disclosed records for legacy drawing and local UI helpers.
//! Never run the scheduler, admit commands or consult the host from this adapter.
use super::*;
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
        let mut sites = std::collections::BTreeMap::new();
        for (b, &handle) in world.buildings.iter().zip(&buildings) {
            for cell in &b.footprint {
                sites.insert(cell.index(), handle);
            }
        }
        let mut scene = Self {
            purchase: None,
            control: Control::for_mission(&world),
            world,
            identity: v.identity.clone(),
            tick: v.tick,
            capacity: v.capacity(assets),
            contacts: Default::default(),
            sites,
            units,
            buildings,
            group: Default::default(),
        };
        scene.update_records(assets, v, clock)?;
        Ok(scene)
    }

    /// Refresh actor records from the latest projection.
    /// - `a` Loaded game assets.
    /// - `clock` Current simulation clock.
    /// - `v` Filtered player view.
    /// Returns success or an invalid actor error.
    pub(super) fn update_records(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        clock: u64,
    ) -> Result<()> {
        let w = &mut self.world;
        w.sound_cues.clear();
        let e = &v.economy;
        let h = &mut w.houses[v.house() as usize];
        h.unit_limit = e.unit_limit;
        h.quota_used = e.quota_used;
        w.field_allocations.availability.ground_blocked = e.ground_full;
        w.field_allocations.availability.aircraft_open = !e.aircraft_full;
        self.capacity = v.capacity(a);
        self.tick = v.tick;
        self.contacts.clear();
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
                self.contacts.insert(c.index(), *h);
                w.map.at_mut(c).unit = Some(u.id);
            }
        }
        for (i, h) in self.buildings.iter().enumerate() {
            let e = &v.entities[h];
            let b = &mut w.buildings[i];
            b.health = e.health;
            let s = &mut b.construction;
            s.projected_products = Some(e.facility.as_ref().map_or(0, |f| f.products));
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
        w.radar.refresh(
            &a.radar,
            &queries::SeatRadar {
                view: v,
                map: &w.map,
                units: &self.units,
                buildings: &self.buildings,
            },
        );
        self.group.reconcile(w, &mut self.control);
        w.observe_selection_marker(self.control.selection);
        self.refresh_indicators(a);
        Ok(())
    }
}

impl SeatScene {
    /// Reconstruct the campaign flag from an absolute observation, including after seeks.
    /// - `assets` Campaign flag graphics and velocities.
    /// - `view` Live or recorded match observation.
    /// - `frames` Current presentation buffer.
    /// - `camera` Local viewport.
    /// - `credits` Displayed credit count.
    /// Returns whether the ceremony replaced the normal battlefield.
    pub fn prepare_match_ceremony(
        &mut self,
        assets: &GameAssets,
        view: &PlayerWorldView,
        frames: &mut crate::presentation::live::MissionFrames,
        camera: crate::presentation::live::Camera,
        credits: u32,
    ) -> Result<bool> {
        self.world.release_result_flag();
        let Some(frame) = view.status.ending.filter(|&n| n > 0) else {
            return Ok(false);
        };
        let mut flag = None;
        for (seat, &house) in view.settings.houses.iter().enumerate() {
            if house == crate::network::EMPTY || view.status.eliminated & (1 << seat) != 0 {
                continue;
            }
            let mut motion = crate::campaign::FlagMotion::new(
                &assets.campaign.flag,
                House::from_id(house.into())?,
                (view.identity.match_id % 4) as u8,
            )?;
            self.world.admit_result_flag(assets, &motion);
            for _ in 0..frame {
                motion.step();
            }
            self.world.update_result_flag(assets, &motion);
            flag = Some(motion);
            break;
        }
        frames.prepare_ceremony(
            assets,
            &self.world,
            camera,
            credits,
            flag.as_ref(),
            view.tick as u32,
        );
        frames.publish_prepared(assets, &self.world, credits);
        Ok(true)
    }
}
