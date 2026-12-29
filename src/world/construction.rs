//! Typed construction yard/factory state. Both reserved structures and
//! deferred field actors retain stable logical identities until retirement.
mod animation;
mod catalog;
mod defense;
mod lifecycle;
mod placement;
mod production;
pub mod status;
mod technology;
pub(super) use catalog::placed_constructor_choice;
pub use catalog::{
    availability_mask, enemy_upgrade_level, factory_default, placed_defaults, upgrade_eligible,
    CatalogAvailability, PlacedDefaults,
};
pub use technology::{dependency_transition, DependencyTransition};

use super::{traversal::Target, BuildingId, UnitId};
use crate::mission::{BuildingKind, Cell, FieldKind, House};

/// The possible product values used by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Product {
    /// The structure alternative for product.
    Structure(BuildingKind),
    /// The field alternative for product.
    Field(FieldKind),
}
impl Product {
    /// Obtain the kind for the product.
    ///
    /// Returns the kind.
    pub fn kind(self) -> usize {
        match self {
            Self::Structure(k) => k.id(),
            Self::Field(k) => k.id(),
        }
    }
}

/// Constructor state of a reserved map product, captured when the order
/// is accepted rather than recomputed after production finishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct DeferredStructure {
    /// The upgrade level stored for this deferred structure.
    pub upgrade_level: u8,
    /// Constructor-time eligibility, before later infrastructure or level changes.
    pub upgrade_available: bool,
    /// The choice stored for this deferred structure.
    pub choice: u16,
    /// Stable object identity reserved by a production order.
    pub identity: Option<BuildingId>,
    /// Admission reserved when production begins, before placement.
    pub(crate) admission: Option<usize>,
}

/// The production order used by the construction module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct ProductionOrder {
    /// The unit, structure, or terrain product under production.
    pub product: Product,
    /// The field unit to inspect or update.
    pub unit: Option<UnitId>,
    /// The structure associated with this production order, when present.
    pub structure: Option<DeferredStructure>,
    /// Technology loss cancels player-managed orders, not an AI rebuild.
    pub dependency_managed: bool,
    /// The remaining stored for this production order.
    pub remaining: u16,
    /// The selected-object status has announced this completed order.
    pub completion_observed: bool,
    /// BUILD has assigned the pickup and cleared the ready-order gate.
    pub pickup_dispatched: bool,
    /// The fraction stored for this production order.
    pub fraction: u8,
    /// The paid stored for this production order.
    pub paid: u16,
    /// Whether paused applies to this production order.
    pub paused: bool,
}
/// The upgrade used by the construction module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct Upgrade {
    /// The remaining stored for this upgrade.
    pub remaining: u8,
    /// The paid stored for this upgrade.
    pub paid: u16,
    /// The prior choice stored for this upgrade.
    pub prior_choice: u16,
}
/// Timers advance on BUILD actor passes, not render frames. The common
/// marker timer shares initialization ordering with special facility art.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct BuildingVisual {
    /// Whether initialized applies to this building visual.
    pub initialized: bool,
    /// The facility timer stored for this building visual.
    pub facility_timer: u8,
    /// The facility frame stored for this building visual.
    pub facility_frame: u8,
    /// The marker timer stored for this building visual.
    pub marker_timer: u8,
    /// Whether marker painted applies to this building visual.
    pub marker_painted: bool,
}

/// The building state maintained across observations.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct BuildingState {
    /// The faction stored for this building state.
    pub faction: House,
    /// The choice stored for this building state.
    pub choice: u16,
    /// The upgrade level stored for this building state.
    pub upgrade_level: u8,
    /// Retained idle upgrade latch. The live menu independently evaluates
    /// current eligibility; an active upgrade stores its progress in Upgrade.
    pub upgrade_available: bool,
    /// Seat-only panel decision. Live producers always evaluate prerequisites.
    #[transient]
    pub(super) projected_upgrade: Option<bool>,
    /// Host-disclosed card mask for the compatibility renderer only.
    #[transient]
    pub(super) projected_products: Option<u32>,
    /// The upgrade associated with this building state, when present.
    pub upgrade: Option<Upgrade>,
    /// The production associated with this building state, when present.
    pub production: Option<ProductionOrder>,
    /// Fractional payment carried across cancellation and new requests.
    pub retained_production_fraction: u8,
    /// Whether repairing applies to this building state.
    pub repairing: bool,
    /// The repair remaining stored for this building state.
    pub repair_remaining: u16,
    /// Original repair duration retained for the selected-unit progress bar.
    pub repair_total: u16,
    /// The repair saved target associated with this building state, when present.
    pub repair_saved_target: Option<Target>,
    /// Whether credit blocked applies to this building state.
    pub credit_blocked: bool,
    /// Whether foundation damage applies to this building state.
    pub foundation_damage: bool,
    /// The health limit stored for this building state.
    pub health_limit: u16,
    /// Whether released applies to this building state.
    pub released: bool,
    /// Final demolition has removed the footprint. Link cleanup may still
    /// access this record, but must not publish it on the map again.
    pub(crate) footprint_retired: bool,
    /// Allocated constructor record, not a physical map object yet.
    pub deferred: bool,
    /// The turret sector stored for this building state.
    pub turret_sector: u8,
    /// The turret target associated with this building state, when present.
    pub turret_target: Option<Target>,
    /// Acquisition latch: suppresses idle rotation until the source target
    /// scan or rejected shot clears it. It is independent of the VM target.
    pub turret_engaged: bool,
    /// The turret idle stored for this building state.
    pub turret_idle: u8,
    /// The visual stored for this building state.
    pub visual: BuildingVisual,
    /// The indicator stored for this building state.
    pub indicator: status::IndicatorState,
    /// Last admission restriction published by an eligible BUILD pass.
    pub(super) restriction: Option<status::Restriction>,
    /// The palace stored for this building state.
    pub palace: super::palace::PalaceState,
    /// Ordered facility cargo after the head stored in access.occupant.
    pub cargo_tail: Vec<UnitId>,
}
impl BuildingState {
    /// Construct the building state with the supplied initial state.
    ///
    /// - `faction` The faction used by this operation.
    /// - `health` The health value to set or compare.
    ///
    /// Returns the constructed building state.
    pub(super) fn new(faction: House, health: u16) -> Self {
        Self {
            faction,
            choice: 0,
            upgrade_level: 0,
            upgrade_available: false,
            projected_upgrade: None,
            projected_products: None,
            upgrade: None,
            production: None,
            retained_production_fraction: 0,
            repairing: false,
            repair_remaining: 0,
            repair_total: 0,
            repair_saved_target: None,
            credit_blocked: false,
            foundation_damage: false,
            health_limit: health,
            released: false,
            footprint_retired: false,
            deferred: false,
            turret_sector: 0,
            turret_target: None,
            turret_engaged: false,
            turret_idle: 127,
            visual: BuildingVisual::default(),
            indicator: Default::default(),
            restriction: None,
            palace: Default::default(),
            cargo_tail: Vec::new(),
        }
    }
}
/// The rebuild order used by the construction module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct RebuildOrder {
    /// The entity, resource, or operation type.
    pub kind: BuildingKind,
    /// The map cell to inspect or update.
    pub cell: Cell,
}
/// The placement used by the construction module.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct Placement {
    /// Whether valid applies to this placement.
    pub valid: bool,
    /// The missing foundation stored for this placement.
    pub missing_foundation: u16,
    /// The score stored for this placement.
    pub score: i16,
}
/// Scenario loading bypasses terrain permissions and adjacency, but the
/// validator still reports occupancy, foreign foundation and border failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementContext {
    /// The gameplay alternative for placement context.
    Gameplay,
    /// The scenario alternative for placement context.
    Scenario,
}
impl Placement {
    /// Obtain the source word for the placement.
    ///
    /// Returns the source word.
    pub fn source_word(self) -> i16 {
        if !self.valid {
            0
        } else if self.missing_foundation == 0 {
            1
        } else {
            -(self.missing_foundation as i16)
        }
    }
    /// Obtain the foundation health for the placement.
    ///
    /// - `maximum` The maximum used by this operation.
    /// - `cells` The cells used by this operation.
    ///
    /// Returns the foundation health.
    pub(crate) fn foundation_health(self, maximum: u16, cells: usize) -> u16 {
        if !self.valid || self.missing_foundation == 0 {
            return maximum;
        }
        let ratio =
            crate::mission::HealthRatio::scaled_fraction(cells as u16, self.missing_foundation);
        maximum.saturating_sub(
            crate::mission::HealthRatio::from_raw(ratio).initial_health(maximum / 2),
        )
    }
}
/// The possible placement result values used by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementResult {
    /// The rejected alternative for placement result.
    Rejected,
    /// The terrain alternative for placement result.
    Terrain,
    /// The building alternative for placement result.
    Building(BuildingId),
}
/// The possible economy tick values used by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EconomyTick {
    /// No operation is active.
    Idle,
    /// The operation cannot continue at this boundary.
    Blocked,
    /// The repair alternative for economy tick.
    Repair {
        /// The amount to debit or test for affordability.
        cost: u16,
    },
    /// The upgrade alternative for economy tick.
    Upgrade {
        /// The amount to debit or test for affordability.
        cost: u16,
        /// Whether complete applies to this upgrade.
        complete: bool,
    },
    /// The production alternative for economy tick.
    Production {
        /// The amount to debit or test for affordability.
        cost: u16,
        /// Whether complete applies to this production.
        complete: bool,
    },
}
