//! Adapt only the contacts and terrain disclosed to one seat to campaign UI queries.
//! This world has no scheduler. Never advance it or resolve gameplay orders here.
mod display;
mod queries;
use super::read::Panels;
use super::*;
use crate::world::construction::status::Capacity;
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
    /// A new stream or match invalidates all local identities.
    identity: crate::network::Identity,
    /// Last accepted publication, independent of the animation clock.
    tick: u64,
    /// Aggregate gates refreshed on every publication.
    capacity: Capacity,
    /// Last disclosed field occupant per sampled cell, rebuilt each frame.
    contacts: std::collections::BTreeMap<usize, Handle>,
    /// Static footprints rebuilt with the roster.
    sites: std::collections::BTreeMap<usize, Handle>,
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
    /// Campaign status markers depend on the local selection and palace targeting.
    /// - `a` Loaded game assets.
    pub fn refresh_indicators(&mut self, a: &GameAssets) {
        self.control.sync_indicator_selection(&mut self.world);
        let capacity = self.capacity;
        for i in 0..self.buildings.len() {
            self.world
                .update_building_indicator(a, BuildingId(i), Some(capacity));
        }
    }

    /// Change local radar visibility without modifying authoritative match state.
    /// - `enabled` Whether to show local radar.
    pub fn set_radar_enabled(&mut self, enabled: bool) {
        self.world.set_radar_enabled(enabled);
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
        if self.identity != v.identity || v.tick < self.tick {
            *self = Self::new(a, v, clock)?;
            return Ok(());
        }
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
                        usize::from(e.owner) != b.owner.id()
                            || usize::from(e.model) != b.kind.id()
                            || e.pose.as_ref().and_then(contact_cell) != Some(b.origin)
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
                    .filter(|&i| {
                        let old = &self.world.buildings[id.0];
                        let new = &next.world.buildings[i];
                        (old.owner, old.kind, old.origin) == (new.owner, new.kind, new.origin)
                    })
                    .map(BuildingId)
            };
            let unit = |id: UnitId| {
                next.units
                    .iter()
                    .position(|&h| h == self.units[id.0])
                    .filter(|&i| {
                        let old = &self.world.units[id.0];
                        let new = &next.world.units[i];
                        (old.owner, old.kind) == (new.owner, new.kind)
                    })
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
        if self.identity != v.identity || self.tick != v.tick {
            return None;
        }
        let cell = c.index() as u16;
        if let Some(h) = self.ready_placement(v) {
            let (_, kind) = self.control.ready_placement(&self.world)?;
            if !self.world.check_control_placement(a, kind, c) {
                self.world
                    .sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(47));
                return None;
            }
            return Some((vec![h], Intent::Place(cell)));
        }
        let w = &mut self.world;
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
        let site = self.sites.get(&c.index()).copied();
        let own_attack = attack_own_base
            && site
                .and_then(|h| v.entities.get(&h))
                .is_some_and(|e| e.owner == v.house());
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
                let unit = self.contacts.get(&c.index()).copied();
                let contact = unit.or(site);
                let intent = if own_attack {
                    Intent::OwnBuilding(cell, site?)
                } else if v.visible(cell)
                    && site.is_none()
                    && unit.is_some()
                    && MouseGroup::hover(a, w, id, c, true, attack_own_base) == Hover::Attack
                    && snap_command(0, w.map.spice_class(a, c))
                {
                    let (pos, h) = scan_marker(a, c, |q| {
                        if !v.visible(q.index() as u16) {
                            return None;
                        }
                        let actor = *self.contacts.get(&q.index())?;
                        Some((q.index() as u16, actor))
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
        if self.identity != v.identity || self.tick != v.tick {
            return None;
        }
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
