//! Typed projection of D656's selected-owner status and 012144's
//! production message. The raster consumes these predicates instead of
//! maintaining a second, inconsistent definition of readiness.
use super::super::{BuildingId, World};
use super::Product;
use crate::{
    assets::GameAssets,
    battlefield::sprites::{FieldSprite, SpritePriority},
    mission::{FieldKind, Heading, House},
};

/// The capacity used by the status module.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Capacity {
    /// Whether structures full applies to this capacity.
    pub structures_full: bool,
    /// Whether ground full applies to this capacity.
    pub ground_full: bool,
    /// Whether owner quota full applies to this capacity.
    pub owner_quota_full: bool,
    /// Whether aircraft full applies to this capacity.
    pub aircraft_full: bool,
}

/// The selected-owner restriction is separate from funds and from
/// whether an already allocated order can finish. No retroactive
/// cancellation of paid production is implied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Restriction {
    /// The structures alternative for restriction.
    Structures,
    /// The ground alternative for restriction.
    Ground,
    /// The owner quota alternative for restriction.
    OwnerQuota,
    /// The aircraft alternative for restriction.
    Aircraft,
}

/// Obtain the production restriction for the status.
///
/// - `kind` The entity, resource, or operation type.
/// - `owner` The house that owns or controls the entity.
/// - `upgrading` Whether upgrading applies to this operation.
/// - `capacity` The capacity used by this operation.
///
/// Returns the production restriction if it is available.
pub fn production_restriction(
    kind: usize,
    owner: House,
    upgrading: bool,
    capacity: Capacity,
) -> Option<Restriction> {
    match kind {
        8 if capacity.structures_full => Some(Restriction::Structures),
        2 if owner == House::Atreides && capacity.ground_full => Some(Restriction::Ground),
        3 | 4 | 7 | 10 | 11 if !upgrading => {
            if capacity.ground_full {
                Some(Restriction::Ground)
            } else if capacity.owner_quota_full {
                Some(Restriction::OwnerQuota)
            } else {
                None
            }
        }
        5 if !upgrading && capacity.aircraft_full => Some(Restriction::Aircraft),
        _ => None,
    }
}

/// The possible message values used by status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// No value has been selected.
    None,
    /// The choose product alternative for message.
    ChooseProduct,
    /// The insufficient credits alternative for message.
    InsufficientCredits,
    /// The producing alternative for message.
    Producing,
    /// The ready to place alternative for message.
    ReadyToPlace,
    /// The ready to deploy alternative for message.
    ReadyToDeploy,
    /// The upgrading alternative for message.
    Upgrading,
    /// The palace alternative for message.
    Palace(super::super::palace::Weapon),
}
impl Message {
    /// Check the shows production progress condition for the message.
    ///
    /// Returns whether the shows production progress test or action succeeded.
    pub fn shows_production_progress(self) -> bool {
        matches!(self, Self::Producing | Self::InsufficientCredits)
    }

    /// Original logical status identifier. The stock program stores it
    /// without drawing a text label.
    ///
    /// Returns the source ID.
    pub fn source_id(self) -> u16 {
        match self {
            Self::None => 0,
            Self::ChooseProduct => 41,
            Self::InsufficientCredits => 40,
            Self::Producing => 46,
            Self::ReadyToPlace => 38,
            Self::ReadyToDeploy => 39,
            Self::Upgrading => 0x90,
            Self::Palace(w) => {
                41 + match w {
                    super::super::palace::Weapon::Missile => 1,
                    super::super::palace::Weapon::Fremen => 2,
                    super::super::palace::Weapon::Saboteur => 3,
                }
            }
        }
    }
}

/// The status selector tests upgrade before link, funds and duration.
/// The input-tail observation commits a completed order separately from
/// calculating the status, so raster replay cannot announce it.
///
/// - `kind` The entity, resource, or operation type.
/// - `producer` The facility producing or offering the selected item.
/// - `upgrading` Whether upgrading applies to this operation.
/// - `linked` Whether linked applies to this operation.
/// - `blocked` Whether blocked applies to this operation.
/// - `remaining` The remaining used by this operation.
/// - `weapon` The weapon used by this operation.
///
/// Returns the production message.
pub fn production_message(
    kind: usize,
    producer: bool,
    upgrading: bool,
    linked: bool,
    blocked: bool,
    remaining: u16,
    weapon: super::super::palace::Weapon,
) -> Message {
    if producer {
        if upgrading {
            Message::Upgrading
        } else if !linked {
            Message::ChooseProduct
        } else if blocked {
            Message::InsufficientCredits
        } else if remaining != 0 {
            Message::Producing
        } else if kind == 8 {
            Message::ReadyToPlace
        } else {
            Message::ReadyToDeploy
        }
    } else if kind == 2 {
        Message::Palace(weapon)
    } else {
        Message::None
    }
}

/// The possible marker values used by status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Marker {
    /// The state is ready for the next operation.
    Ready(u16),
    /// The repair alternative for marker.
    Repair(u16),
    /// The power shortage alternative for marker.
    PowerShortage,
}

/// The source has three independent mode latches and only one drawable
/// indicator per building. Changing the image does not reset its pulse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndicatorMode {
    /// Use the power operating mode.
    Power,
    /// The state is ready for the next operation.
    Ready,
    /// Use the repair operating mode.
    Repair,
}
impl IndicatorMode {
    /// Obtain the index for the indicator mode.
    ///
    /// Returns the index.
    fn index(self) -> usize {
        match self {
            Self::Power => 0,
            Self::Ready => 1,
            Self::Repair => 2,
        }
    }
}
impl Marker {
    /// Obtain the mode for the marker.
    ///
    /// Returns the mode.
    pub fn mode(self) -> IndicatorMode {
        match self {
            Self::PowerShortage => IndicatorMode::Power,
            Self::Ready(_) => IndicatorMode::Ready,
            Self::Repair(_) => IndicatorMode::Repair,
        }
    }
    /// Obtain the period for the marker.
    ///
    /// Returns the period.
    pub fn period(self) -> u8 {
        match self.mode() {
            IndicatorMode::Power => 3,
            IndicatorMode::Ready => 6,
            IndicatorMode::Repair => 7,
        }
    }
}
/// The indicator state maintained across observations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct IndicatorState {
    /// The latches stored for this indicator state.
    latches: [bool; 3],
    /// A rejected source allocation still establishes a logical request.
    /// It has no drawable seat and must not retry until cleared.
    image: Option<Marker>,
    /// The restored sprite associated with this indicator state, when present.
    restored_sprite: Option<FieldSprite>,
    /// The period stored for this indicator state.
    period: u8,
}
impl IndicatorState {
    /// Check the latched condition for the indicator state.
    ///
    /// - `mode` The active mode that selects the processing rules.
    ///
    /// Returns whether the latched test or action succeeded.
    pub fn latched(self, mode: IndicatorMode) -> bool {
        self.latches[mode.index()]
    }
    /// Read the image recorded in the indicator state.
    ///
    /// Returns the image if it is available.
    pub fn image(self) -> Option<Marker> {
        self.image
    }
    /// Read the period recorded in the indicator state.
    ///
    /// Returns the period.
    pub fn period(self) -> u8 {
        self.period
    }
}
impl World {
    /// 9A62/9AD6/9B26: first show creates one resident descriptor;
    /// subsequent shows replace only the image, accumulating mode latches.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `marker` The marker used by this operation.
    pub fn show_building_indicator(&mut self, assets: &GameAssets, id: BuildingId, marker: Marker) {
        let Some(b) = self.building(id).filter(|b| !b.destroying && b.health != 0) else {
            return;
        };
        let Some(frame) = assets.live.indicator_frame(marker) else {
            return;
        };
        let key = SpritePriority::for_frame(3, i32::from(b.origin.y) * 256, frame);
        let state = &mut self.buildings[id.0].construction.indicator;
        if state.image.is_none() {
            self.map
                .refresh_field_keys(&assets.battlefield, &self.units);
            self.map.admit_building_marker(id, key);
            state.period = marker.period();
        } else {
            self.map.update_building_marker_key(id, key);
        }
        state.image = Some(marker);
        state.restored_sprite = None;
        state.latches[marker.mode().index()] = true;
    }

    /// 9A2E/9A32/9A36: only the cleared mode's old latch authorizes
    /// release of the shared descriptor. The other latches survive.
    ///
    /// - `id` The identity of the structure involved in the operation.
    /// - `mode` The active mode that selects the processing rules.
    pub fn clear_building_indicator_mode(&mut self, id: BuildingId, mode: IndicatorMode) {
        let Some(b) = self.buildings.get_mut(id.0) else {
            return;
        };
        let state = &mut b.construction.indicator;
        if std::mem::take(&mut state.latches[mode.index()]) {
            state.image = None;
            state.restored_sprite = None;
            state.period = 0;
            self.map.release_building_marker(id);
        }
    }

    /// 9A08: death/destruction clears every latch and retires the seat.
    ///
    /// - `id` The identity of the structure involved in the operation.
    pub fn clear_building_indicator(&mut self, id: BuildingId) {
        if let Some(b) = self.buildings.get_mut(id.0) {
            b.construction.indicator = IndicatorState::default();
            self.map.release_building_marker(id);
        }
    }

    /// A reset record has ordinal zero but no descriptor of its own.
    pub(in crate::world) fn clear_reset_building_indicator_latches(&mut self) {
        if let Some(id) = self.structure_at_admission(0) {
            self.buildings[id.0]
                .construction
                .indicator
                .latches
                .fill(false);
        }
    }

    /// Obtain the published building indicator for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the published building indicator if it is available.
    pub fn published_building_indicator(&self, id: BuildingId) -> Option<(Marker, u8, u64)> {
        let state = self.building(id)?.construction.indicator;
        let publication = self
            .map
            .sprite_publication(super::super::map::MissionSprite::Marker(id))?;
        Some((state.image?, state.period, publication))
    }

    /// Obtain the restored building indicator sprite for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the restored building indicator sprite if it is available.
    pub(crate) fn restored_building_indicator_sprite(&self, id: BuildingId) -> Option<FieldSprite> {
        self.building(id)?.construction.indicator.restored_sprite
    }

    /// A production menu returning during a delivery refreshes the selected
    /// building's resident marker using the field image for the same type.
    /// Changing that image must leave its marker latches and pulse intact.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    pub(in crate::world) fn refresh_panel_indicator(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) {
        // The neighboring BUILD admission's resident marker can suppress
        // this update; a released resident does not participate.
        if self
            .building(id)
            .and_then(|building| building.admission)
            .and_then(|rank| self.structure_at_admission(rank + 1))
            .is_some_and(|next| self.map.marker_blocks_adjacent_panel_refresh(next))
        {
            return;
        }
        self.refresh_resident_panel_marker(assets, id);
    }

    /// Refresh the resident marker's image, retaining its admission and latches.
    ///
    /// - `assets` The loaded game assets and tables.
    /// - `id` The producer whose panel is returning.
    fn refresh_resident_panel_marker(&mut self, assets: &GameAssets, id: BuildingId) {
        let Some(building) = self.building(id) else {
            return;
        };
        if self.published_building_indicator(id).is_none() {
            return;
        }
        let kind = FieldKind::from_id(building.kind.id() as u16).expect("stock building type");
        // All stock neighboring owner selectors quantize to the same
        // base orientation for this stationary indicator refresh.
        let sprite = FieldSprite::initial(
            &assets.battlefield,
            kind,
            building.owner,
            Heading::from_byte(0),
        );
        let Some((frame, _)) = assets.battlefield.sprites.field_frame(sprite) else {
            return;
        };
        let key = SpritePriority::for_frame(3, i32::from(building.origin.y) * 256, frame);
        self.map.update_building_marker_key(id, key);
        self.buildings[id.0].construction.indicator.restored_sprite = Some(sprite);
    }

    /// D656 selected-status tail precedes economy/script work. Repair
    /// commands on other building kinds allocate at the input boundary.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    pub fn tick_building_indicator(&mut self, assets: &GameAssets, id: BuildingId) {
        self.update_building_indicator(assets, id, None);
    }

    /// The authority checks every player. A projected world draws only local indicators.
    /// - `assets` Loaded game assets.
    /// - `id` Local actor identifier.
    /// - `projected_capacity` Capacity known to the seat.
    pub(in crate::world) fn update_building_indicator(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
        projected_capacity: Option<Capacity>,
    ) {
        let Some(b) = self.building(id) else { return };
        if b.destroying || b.health == 0 || !self.manual_owner(b.owner) {
            return;
        }
        let kind = b.kind.id();
        let repairing = b.construction.repairing;
        let capacity =
            projected_capacity.unwrap_or_else(|| self.production_capacity(assets, b.owner));
        let restriction =
            production_restriction(kind, b.owner, b.construction.upgrade.is_some(), capacity);
        if self.skirmish.is_some() {
            self.buildings[id.0].construction.restriction = restriction;
            return;
        }
        match kind {
            8 | 2 => {
                let ready = if kind == 8 {
                    self.indicator_selection != Some(id)
                        && b.construction.production.is_some_and(|p| {
                            matches!(p.product, Product::Structure(_)) && p.remaining == 0
                        })
                } else {
                    b.construction.palace.cooldown == 0
                        && self.palace.targeting.is_none()
                        && restriction.is_none()
                };
                // The source uses the specific ready/repair banks here.
                let shape = if kind == 8 { 3 } else { 6 };
                if ready {
                    self.show_building_indicator(assets, id, Marker::Ready(shape));
                } else if repairing {
                    self.show_building_indicator(assets, id, Marker::Repair(shape));
                } else {
                    self.clear_building_indicator_mode(id, IndicatorMode::Ready);
                }
            }
            9 if !repairing => {
                let owner = &self.houses[b.owner.id()];
                if (owner.power_used as u16 as i16) > (owner.power_produced as u16 as i16) {
                    self.show_building_indicator(assets, id, Marker::PowerShortage);
                } else {
                    self.clear_building_indicator_mode(id, IndicatorMode::Power);
                }
            }
            _ => {}
        }
        self.buildings[id.0].construction.restriction = restriction;
    }
}

/// The building status used by the status module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingStatus {
    /// The message stored for this building status.
    pub message: Message,
    /// The restriction associated with this building status, when present.
    pub restriction: Option<Restriction>,
    /// Whether HUD restricted applies to this building status.
    pub hud_restricted: bool,
    /// The marker associated with this building status, when present.
    pub marker: Option<Marker>,
}

impl World {
    /// Obtain the production capacity for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns the production capacity.
    pub fn production_capacity(&self, assets: &GameAssets, owner: House) -> Capacity {
        Capacity {
            structures_full: self.map_allocation_budget() == 0,
            ground_full: self.field_availability().ground_blocked,
            owner_quota_full: !self.ground_owner_has_quota(assets, owner),
            aircraft_full: !self.field_availability().aircraft_open,
        }
    }

    /// Obtain the building status for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `selected` Whether selected applies to this operation.
    ///
    /// Returns the building status if it is available.
    pub fn building_status(
        &self,
        assets: &GameAssets,
        id: BuildingId,
        selected: bool,
    ) -> Option<BuildingStatus> {
        let b = self.building(id)?;
        let k = b.kind.id();
        // The selected Palace's HUD reads its recharge delay until the
        // BUILD record is removed, including after firing at zero HP.
        if (b.destroying || b.health == 0) && !(selected && k == 2) {
            return None;
        }
        let s = &b.construction;
        let def = &assets.catalog.buildings[k];
        let producer = def.stats.flags & 2 != 0;
        let linked = s.production.is_some() || b.access.occupant.is_some();
        let message = production_message(
            k,
            producer,
            s.upgrade.is_some(),
            linked,
            s.credit_blocked,
            s.production.map_or(0, |p| p.remaining),
            assets.world_rules.palace_weapon[b.owner.id()],
        );
        if b.owner != self.mission.house {
            return Some(BuildingStatus {
                message,
                restriction: None,
                hud_restricted: false,
                marker: None,
            });
        }
        let restriction = s.restriction;
        let hud_restricted = if s.upgrade.is_some() {
            // The source hides the indicator when the selected status
            // flag is clear. Otherwise the input tail retains visibility,
            // including between an upgrade request and the next BUILD pass.
            restriction.is_some()
        } else if k == 2 {
            s.palace.delay != 0
        } else if k == 8 {
            restriction.is_some() && !matches!(s.choice, 1 | 14)
        } else {
            k != 11 && restriction.is_some() || k == 5 && !self.field_availability().aircraft_open
        };
        let marker = self.building_marker(id);
        Some(BuildingStatus {
            message,
            restriction,
            hud_restricted,
            marker,
        })
    }
    /// The published marker is not a derived predicate: BUILD and input
    /// events own its lifetime, including a failed graphics admission.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the building marker if it is available.
    pub fn building_marker(&self, id: BuildingId) -> Option<Marker> {
        self.published_building_indicator(id)
            .map(|(marker, _, _)| marker)
    }
}

#[cfg(test)]
mod tests;

// Source-visible HUD states through native command and economy transitions.
#[cfg(test)]
mod hud_lifecycle_tests;
