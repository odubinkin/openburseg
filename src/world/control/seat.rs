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
        self.primary_input(a, v, c, attack_own_base, true)
    }

    /// Resolve a click using the configured campaign controls.
    /// - `a` Game definitions.
    /// - `v` Authorized contacts.
    /// - `c` Clicked position.
    /// - `attack_own_base` Allow attacks on friendly structures.
    /// - `modern` Use group gestures when available.
    /// Returns a command for the authority, if any.
    pub fn primary_input(
        &mut self,
        a: &GameAssets,
        v: &PlayerWorldView,
        c: Cell,
        attack_own_base: bool,
        modern: bool,
    ) -> Option<(Vec<Handle>, Intent)> {
        if self.identity != v.identity || self.tick != v.tick || !self.world.map.active(c) {
            return None;
        }
        let cell = c.index() as u16;
        let w = &mut self.world;
        let modern = modern && self.control.allows_gestures(w);
        self.group.remember(w, &self.control);
        let action = if modern {
            match self
                .group
                .primary(a, w, &mut self.control, c, attack_own_base)
            {
                group::Primary::Selected => return None,
                group::Primary::Order => {
                    let Selection::Unit(id) = self.control.selection? else {
                        return None;
                    };
                    input::PrimaryAction::Order(id)
                }
                group::Primary::Building => self.control.primary_action(a, w, c).ok()?,
            }
        } else {
            if !attack_own_base {
                self.group
                    .prepare_single_building_click(a, w, &mut self.control, c);
            }
            self.control.primary_action(a, w, c).ok()?
        };
        match action {
            input::PrimaryAction::Place(id) => {
                Some((vec![self.buildings[id.0]], Intent::Place(cell)))
            }
            input::PrimaryAction::Palace(id) => {
                w.palace.targeting = None;
                let ability = a.world_rules.palace_weapon[v.house() as usize].ability();
                Some((
                    vec![self.buildings[id.0]],
                    Intent::Palace {
                        ability,
                        target: Some(cell),
                    },
                ))
            }
            input::PrimaryAction::Local(_) => {
                self.refresh_indicators(a);
                None
            }
            input::PrimaryAction::Order(id) => {
                let site = self.sites.get(&c.index()).copied();
                let own_attack = attack_own_base
                    && site
                        .and_then(|h| v.entities.get(&h))
                        .is_some_and(|e| e.owner == v.house());
                let unit = self.contacts.get(&c.index()).copied();
                let contact = unit.or(site);
                let intent = if own_attack {
                    Intent::OwnBuilding(cell, site?)
                } else if v.visible(cell)
                    && site.is_none()
                    && unit.is_some()
                    && MouseGroup::hover(a, w, id, c, modern, attack_own_base) == Hover::Attack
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
                let ids = if modern {
                    self.group
                        .members()
                        .iter()
                        .map(|i| self.units[i.0])
                        .collect()
                } else {
                    self.control.restore_after_order(w, site.is_some());
                    self.group.reconcile(w, &mut self.control);
                    vec![self.units[id.0]]
                };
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
            self.control.panel = None;
            self.world.confirm_input();
        } else {
            self.world.reject_input();
        }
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
        if e.owner != v.house()
            || !FacilityAction::enabled(usize::from(e.model), choice, !v.economy.aircraft_full)
        {
            self.world.reject_input();
            return None;
        }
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
                self.world.reject_input();
                return None;
            }
            return Some((vec![h], Intent::Purchase { revision, items }));
        }
        let Some(action) =
            FacilityAction::resolve(usize::from(e.model), choice, f.products, f.upgradable)
        else {
            self.world.reject_input();
            return None;
        };
        self.world.confirm_input();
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
        self.group.remember(&self.world, &self.control);
        if modern
            && self
                .group
                .cancel(&mut self.world, &mut self.control)
                .is_none()
        {
            return None;
        }
        let action = self.control.secondary_action(a, &mut self.world).ok()?;
        self.group.reconcile(&self.world, &mut self.control);
        match action? {
            input::SecondaryAction::Finish(id) => {
                Some((vec![self.units[id.0]], Intent::FinishSpecial))
            }
            input::SecondaryAction::Repeat(id) => {
                if self.control.quick_production_blocked(a, &self.world, id) {
                    self.world.reject_input();
                    return None;
                }
                let choice = self.world.building(id)?.construction.choice;
                Some((vec![self.buildings[id.0]], Intent::Repeat(choice)))
            }
        }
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
    /// Returns a camera destination only when cycling to an actor.
    pub fn focus(
        &mut self,
        a: &GameAssets,
        cycle: Option<bool>,
        recall: bool,
    ) -> Option<Selection> {
        if !self.control.allows_gestures(&self.world) {
            return None;
        }
        if recall {
            self.group
                .recall(a, &mut self.world, &mut self.control)
                .ok()?;
            None
        } else {
            self.group.cycle(&mut self.world, &mut self.control, cycle?)
        }
    }
}
