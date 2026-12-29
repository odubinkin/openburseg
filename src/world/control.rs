//! Logical gameplay input: ordinary source A/B selection and confirmation.
//! Modern mouse selection shares the same unit command resolver.
mod click;
mod commit;
pub(in crate::world) use commit::{DirectOrder, ResolvedOrder};
mod group;
pub(crate) use group::Hover;
pub use group::MouseGroup;
mod input;
mod seat;
mod selection;
pub use seat::SeatScene;

pub mod product;
use super::{
    combat::effect::EffectPurpose,
    construction::{Placement, PlacementResult, Product, ProductionOrder},
    geometry::Position,
    live::LiveError,
    rules::WorldRules,
    scripts::{GameRandom, Viewport},
    traversal::{Entry, Target},
    Building, BuildingId, UnitId, World,
};
use crate::{
    assets::GameAssets,
    catalog::{panel::ProductDetail, Family},
    mission::{BuildingKind, Cell, FieldKind, House},
};

/// The possible selection values used by control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Selection {
    /// The unit alternative for selection.
    Unit(UnitId),
    /// The building alternative for selection.
    Building(BuildingId),
}

/// Operating modes for control.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub enum ControlMode {
    /// Use the inactive operating mode.
    Inactive,
    /// Use the command target operating mode.
    CommandTarget,
    /// Use the building placement operating mode.
    BuildingPlacement,
    /// Use the after command operating mode.
    AfterCommand,
    /// Use the normal operating mode.
    #[default]
    Normal,
}

/// The control cells used by the control module.
#[derive(Debug, Clone, Copy, save_derive::Save)]
pub(super) struct ControlCells {
    /// The clicked stored for this control cells.
    clicked: Cell,
    /// The selected stored for this control cells.
    selected: Cell,
    /// The anchor stored for this control cells.
    anchor: Cell,
    /// The placement associated with this control cells, when present.
    placement: Option<(BuildingKind, Placement)>,
}

impl ControlCells {
    /// Construct the control cells with the supplied initial state.
    ///
    /// - `focus` The focus used by this operation.
    ///
    /// Returns the constructed control cells.
    pub(super) fn new(focus: Cell) -> Self {
        Self {
            clicked: focus,
            selected: focus,
            anchor: Cell { x: 0, y: 0 },
            placement: None,
        }
    }
}

/// The control used by the control module.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, save_derive::Save)]
pub struct Control {
    /// The selection associated with this control, when present.
    pub selection: Option<Selection>,
    /// The current map object remains remembered while a field unit is
    /// selected or its command is being confirmed. It is not a HUD selection.
    pub retained_building: Option<BuildingId>,
    /// Last map object explicitly selected while it was owned. Its identity
    /// can be restored even after capture, until its footprint is released.
    pub previous_building: Option<BuildingId>,
    /// An owned building can be selected again after lethal damage and
    /// remains selected until its BUILD record is removed.
    pub reselected_destroying_building: Option<BuildingId>,
    /// The panel associated with this control, when present.
    pub panel: Option<BuildingId>,
    /// Last published input-tail production restriction. Direct callers
    /// without an observed HUD use the stateless selection predicate.
    pub production_gate: Option<bool>,
    /// The input tail must hide the secondary HUD pair before refreshing it.
    pub clear_secondary_hud: bool,
}

/// The possible input values used by control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Input {
    /// The a alternative for input.
    A(Cell),
    /// The b alternative for input.
    B,
    /// The product alternative for input.
    Product(i16),
}

/// The possible input result values used by control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputResult {
    /// The changed alternative for input result.
    Changed,
    /// The rejected alternative for input result.
    Rejected,
    /// The yard accepted the confirmation and detached its child, but
    /// positioning that child did not put anything on the map.
    PlacementRejected,
    /// The panel alternative for input result.
    Panel,
    /// The unavailable alternative for input result.
    Unavailable,
}

/// Source E312/E31A: only the relevant typed facility blocks confirmation.
///
/// - `kind` The entity, resource, or operation type.
/// - `facility` The facility, if supplied.
///
/// Returns whether the linked confirmation blocks test or action succeeded.
pub fn linked_confirmation_blocks(kind: FieldKind, facility: Option<BuildingKind>) -> bool {
    let k = kind.id();
    let facility = facility.map(|f| f.id());
    (k == 16 && facility == Some(12)) || ((7..=17).contains(&k) && facility == Some(13))
}

/// Check whether the fog overlay permits selecting the cell.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `c` The relevant map cell.
///
/// Returns whether the selectable test or action succeeded.
pub fn selectable(assets: &GameAssets, world: &World, c: Cell) -> bool {
    let v = world.map.at(c).overlay;
    let upper = *assets.world_rules.fog.iter().max().unwrap();
    v == 0
        || v > upper
        || v < upper - 15
        || assets.geometry.selection.overlay[(v - (upper - 15)) as usize]
}

/// Resolve the first nearby target or keep the clicked cell.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `c` The relevant map cell.
///
/// Returns the nearest.
pub fn nearest(assets: &GameAssets, world: &World, c: Cell) -> Cell {
    nearest_target_cell(assets, world, c).unwrap_or(c)
}

/// A marker for a detached actor can resolve outside the battlefield.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `c` The relevant map cell.
///
/// Returns the nearest target cell if it is available.
pub fn nearest_target_cell(assets: &GameAssets, world: &World, c: Cell) -> Option<Cell> {
    nearest_position(assets, world, c).impact_cell()
}

/// Obtain the nearest position for the control.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `c` The relevant map cell.
///
/// Returns the nearest position.
fn nearest_position(assets: &GameAssets, world: &World, c: Cell) -> Position {
    if world.control_mode() == ControlMode::BuildingPlacement
        || world.map.at(c).has_building_object()
        || world.map.spice_class(assets, c) == 14
    {
        return Position::center(c);
    }
    scan_marker(assets, c, |q| world.field_marker_position(q)).unwrap_or(Position::center(c))
}

/// Decide whether confirmation searches nearby markers.
/// - `command` Script order.
/// - `class` Terrain classification.
/// Returns whether snapping is enabled.
fn snap_command(command: u16, class: i8) -> bool {
    !matches!(command, 1 | 5) && class < 11
}

/// Search only the marker source provided by the observer.
/// - `assets` Ordered packed offsets.
/// - `c` Click position.
/// - `marker` Authorized marker lookup.
/// Returns the first match.
fn scan_marker<T>(assets: &GameAssets, c: Cell, marker: impl Fn(Cell) -> Option<T>) -> Option<T> {
    // Preserve the pack's priority order and packed row stride at map edges.
    for delta in assets.geometry.selection.neighbors {
        let index = c.index() as i32 + i32::from(delta);
        if !(0..4096).contains(&index) {
            continue;
        }
        let q = Cell {
            x: (index % 64) as u8,
            y: (index / 64) as u8,
        };
        if let Some(position) = marker(q) {
            return Some(position);
        }
    }
    None
}

/// Obtain the product for the control.
///
/// - `world` The mission world with the current entity and terrain state.
/// - `id` The identity of the structure involved in the operation.
/// - `choice` The choice used by this operation.
///
/// Returns the product if it is available.
fn product(world: &World, id: BuildingId, choice: u16) -> Option<Product> {
    if world.building(id)?.kind.id() == 8 {
        Some(Product::Structure(BuildingKind::from_id(choice).ok()?))
    } else {
        Some(Product::Field(FieldKind::from_id(choice).ok()?))
    }
}

/// Logical dispatch families of the source 028F38 table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelKind {
    /// The yard alternative for panel kind.
    Yard,
    /// The factory alternative for panel kind.
    Factory,
    /// The building alternative for panel kind.
    Building,
    /// The starport alternative for panel kind.
    Starport,
}
/// Obtain the panel kind for the control.
///
/// - `kind` The entity, resource, or operation type.
///
/// Returns the panel kind if it is available.
pub fn panel_kind(kind: usize) -> Option<PanelKind> {
    match kind {
        8 => Some(PanelKind::Yard),
        3 | 4 | 5 | 7 | 10 => Some(PanelKind::Factory),
        11 => Some(PanelKind::Starport),
        2 | 9 | 12 | 13 | 15 | 16 | 17 | 18 => Some(PanelKind::Building),
        _ => None,
    }
}
impl World {
    /// The selected HUD publishes progress until the status pass clears the
    /// active order flag. Replaying a raster cannot advance this flag.
    ///
    /// - `control` The player's selection and input state.
    ///
    /// Returns the selected active production if it is available.
    pub(crate) fn selected_active_production(
        &self,
        control: &Control,
    ) -> Option<(&Building, ProductionOrder)> {
        let Some(Selection::Building(id)) = control.selection else {
            return None;
        };
        let building = self.building(id)?;
        let order = building.construction.production?;
        (building.owner == self.mission.house
            && !building.destroying
            && building.health != 0
            && building.construction.upgrade.is_none()
            && !order.completion_observed)
            .then_some((building, order))
    }

    /// A captured producer with a retained foreign catalog reads its
    /// current choice from the allocated child, not the menu selection.
    ///
    /// - `building` The structure to inspect or update.
    ///
    /// Returns the captured product kind if it is available.
    pub(crate) fn captured_product_kind(&self, building: &Building) -> Option<u16> {
        if building.owner != self.mission.house
            || building.construction.faction == self.mission.house
            || building.construction.upgrade.is_some()
        {
            return None;
        }
        match building.kind.id() {
            8 => self
                .structure_child(building.id)
                .and_then(|id| self.allocated_building(id))
                .map(|child| child.kind.id() as u16),
            3..=5 | 7 | 10 => self
                .field_chain_link(Target::Building(building.id))
                .and_then(|id| self.unit(id))
                .map(|child| child.kind.id() as u16),
            _ => None,
        }
    }

    /// The HUD draws the selected producer's progress, but status is
    /// resolved through the BUILD registration at that producer's origin.
    ///
    /// - `control` The player's selection and input state.
    pub fn observe_selected_production_status(&mut self, control: &Control) {
        if let Some(Selection::Building(id)) = control.selection {
            if let Some(choice) = self
                .building(id)
                .filter(|b| !b.destroying && b.health != 0)
                .and_then(|b| self.captured_product_kind(b))
            {
                self.buildings[id.0].construction.choice = choice;
            }
        }
        let Some((selected, _)) = self.selected_active_production(control) else {
            return;
        };
        let Some(id) = self.building_marker_target(selected.origin) else {
            return;
        };
        let Some(b) = self.buildings.get_mut(id.0) else {
            return;
        };
        if b.construction.upgrade.is_none() && !b.construction.credit_blocked {
            if let Some(order) = b
                .construction
                .production
                .as_mut()
                .filter(|order| order.remaining == 0)
            {
                order.completion_observed = true;
            }
        }
    }

    /// Source 81C8 / 28DF6: stable signed sort, then the three fixed
    /// commands and at most fifteen products. Trailing blanks are not
    /// selectable; disabled repair/cancel remain visible signed cards.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the collection of ordinary product grid.
    pub fn ordinary_product_grid(&self, assets: &GameAssets, id: BuildingId) -> Vec<i16> {
        let Some(b) = self.building(id) else {
            return vec![];
        };
        let Some(kind) = panel_kind(b.kind.id()) else {
            return vec![];
        };
        if kind == PanelKind::Starport {
            return vec![];
        }
        let producer = matches!(kind, PanelKind::Yard | PanelKind::Factory);
        let mut grid = vec![
            -1,
            if b.health < assets.catalog.buildings[b.kind.id()].stats.max_health {
                -2
            } else {
                -4
            },
            if b.construction.repairing
                || (producer
                    && (b.construction.production.is_some_and(|order| {
                        kind == PanelKind::Yard || !order.completion_observed
                    }) || b.construction.upgrade.is_some()))
            {
                -3
            } else {
                -5
            },
        ];
        if producer {
            let (family, count) = if kind == PanelKind::Yard {
                (Family::Building, 19)
            } else {
                (Family::Field, 27)
            };
            let mask = self.production_mask(assets, id).unwrap_or(0);
            let mut products: Vec<_> = (0..count).filter(|&i| mask & (1 << i) != 0).collect();
            products.sort_by_key(|&i| {
                assets
                    .production
                    .metadata(family, i as u16)
                    .expect("validated metadata")
                    .sort
            });
            if self.panel_upgrade_product(assets, id).is_some() {
                products.push(count);
            }
            grid.extend(products.into_iter().take(15).map(|v| v as i16));
        }
        grid
    }

    /// Obtain the product detail for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `selection` The selection used by this operation.
    ///
    /// Returns the product detail if it is available.
    pub fn product_detail(
        &self,
        assets: &GameAssets,
        id: BuildingId,
        selection: i16,
    ) -> Option<ProductDetail> {
        let b = self.building(id)?;
        let kind = panel_kind(b.kind.id())?;
        if kind == PanelKind::Starport {
            return None;
        }
        let family = if kind == PanelKind::Factory {
            Family::Field
        } else {
            Family::Building
        };
        let pending = if kind == PanelKind::Building {
            b.kind.id() as u16
        } else {
            b.construction.choice
        };
        ProductDetail::resolve(
            &assets.catalog,
            &assets.production,
            family,
            b.kind.id() as u16,
            pending,
            self.panel_upgrade_product(assets, id),
            selection,
        )
    }
    /// Check the product accepts condition for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `choice` The choice used by this operation.
    ///
    /// Returns whether the product accepts test or action succeeded.
    pub fn product_accepts(&self, assets: &GameAssets, id: BuildingId, choice: i16) -> bool {
        let Some(b) = self.building(id) else {
            return false;
        };
        self.manual_owner(b.owner) && !matches!(choice, -4 | -5)
            && self.ordinary_product_grid(assets,id).contains(&choice)
            // The source menu tests the last aircraft allocation signal,
            // not actual capacity; constructor admission is separate.
            && !(b.kind.id()==5 && matches!(choice,0|1)
                && !self.field_availability().aircraft_open)
    }
}
impl Control {
    /// Obtain the for mission for the control.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    ///
    /// Returns the constructed control.
    pub fn for_mission(world: &World) -> Self {
        Self {
            previous_building: world.initial_previous_building,
            ..Self::default()
        }
    }

    /// A control-mode transition may observe the selected field before
    /// releasing it. Ordinary deselection does not run this observation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `requested` The requested used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn change_mode(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        requested: ControlMode,
    ) -> Result<(), LiveError> {
        let field = match self.selection {
            Some(Selection::Unit(id)) => Some(id),
            _ => None,
        };
        if world.change_control_mode(assets, requested, field)? {
            self.selection = None;
        }
        self.sync_indicator_selection(world);
        Ok(())
    }

    /// Remove stale identities without manufacturing a neutral input
    /// observation. Selection restoration has its own source branches.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    pub fn reconcile(&mut self, world: &World) {
        self.reselected_destroying_building = self
            .reselected_destroying_building
            .filter(|&id| world.building(id).is_some());
        let reselected = self.reselected_destroying_building;
        let retain_selection = |id| {
            world.building(id).is_some_and(|b| {
                b.owner != world.mission.house
                    || reselected == Some(id)
                    || (!b.destroying && b.health != 0)
            })
        };
        if let Some(Selection::Building(id)) = self.selection {
            self.retained_building = Some(id);
        }
        // Outside command targeting, an owned dying FIELD can stay selected.
        // Capture does not clear the previously saved BUILD identity.
        self.retained_building = self.retained_building.filter(|&id| retain_selection(id));
        self.previous_building = self
            .previous_building
            .filter(|&id| world.building(id).is_some());
        if self.selection.is_some_and(|s| match s {
            Selection::Unit(id) => !Self::unit_selection_is_live(world, id),
            Selection::Building(id) => !retain_selection(id),
        }) {
            self.selection = None;
        }
        if self.panel.is_some_and(|id| {
            world
                .building(id)
                .is_none_or(|b| b.owner != world.mission.house || b.destroying || b.health == 0)
        }) {
            self.panel = None;
        }
    }

    /// Check the unit selection is live condition for the control.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns whether the unit selection is live test or action succeeded.
    pub(crate) fn unit_selection_is_live(world: &World, id: UnitId) -> bool {
        // Damage can disable script targeting before FIELD releases the
        // deployed actor. Only command-targeting death clears an owned
        // actor's selection at that earlier boundary.
        world.unit(id).is_some_and(|u| {
            u.position().is_some()
                && !world.command_death_cleared_selection(id)
                && (u.owner == world.mission.house
                    || world.combat_visible(world.mission.house, Target::Unit(id)))
        })
    }

    /// Publish the paired status indicator and quick-production gate.
    /// A restricted upgrade intentionally preserves the preceding value.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    pub fn refresh_production_gate(&mut self, assets: &GameAssets, world: &World) {
        let selected = match self.selection {
            Some(Selection::Building(id)) => world
                .building_status(assets, id, true)
                .map(|status| (id, status.hud_restricted)),
            _ => None,
        };
        if let Some((id, true)) = selected {
            if world
                .building(id)
                .is_some_and(|b| b.owner == world.mission.house && b.construction.upgrade.is_some())
            {
                self.production_gate = Some(self.production_gate.unwrap_or(false));
                return;
            }
        }
        self.set_production_gate(selected.is_some_and(|(_, restricted)| restricted));
    }

    /// Set the logical indicator and its B-input gate together.
    ///
    /// - `blocked` Whether blocked applies to this operation.
    pub fn set_production_gate(&mut self, blocked: bool) {
        self.production_gate = Some(blocked);
    }

    /// Check the quick production blocked condition for the control.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns whether the quick production blocked test or action succeeded.
    pub fn quick_production_blocked(
        &self,
        assets: &GameAssets,
        world: &World,
        id: BuildingId,
    ) -> bool {
        let Some(b) = world.building(id) else {
            return false;
        };
        // The source tests these exceptions before reading the retained gate.
        if b.kind.id() == 8 && matches!(b.construction.choice, 1 | 14) {
            return false;
        }
        self.production_gate.unwrap_or_else(|| {
            world
                .building_status(assets, id, true)
                .is_some_and(|s| s.hud_restricted)
        })
    }

    /// Neutral 27B4C hover activates the retained map object without
    /// switching its owner or replaying a selection sound.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    pub fn observe_neutral(&mut self, world: &mut World) {
        self.reconcile(world);
        if self.panel.is_none() && self.selection.is_none() {
            self.selection = self.retained_building.map(Selection::Building);
        }
        self.sync_indicator_selection(world);
    }

    /// Observe the idle gameplay.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    pub fn observe_idle_gameplay(&mut self, assets: &GameAssets, world: &mut World) {
        self.observe_neutral(world);
        world.refresh_control_placement(assets);
        if self.ready_placement(world).is_none() {
            world.observe_selection_marker(self.selection);
        }
    }

    /// Sync the indicator selection.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    fn sync_indicator_selection(&self, world: &mut World) {
        world.indicator_selection = match self.selection {
            Some(Selection::Building(id)) => Some(id),
            _ => None,
        };
        world.command_unit = match (world.control_mode, self.selection) {
            (ControlMode::CommandTarget, Some(Selection::Unit(id))) => Some(id),
            _ => None,
        };
    }

    /// Apply the restore operation to the control.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    fn restore(&mut self, world: &World) {
        if let Some(id) = self.retained_building {
            if world
                .building(id)
                .is_some_and(|b| b.owner != world.mission.house)
            {
                self.retained_building = self.previous_building;
            }
        }
        self.selection = self.retained_building.map(Selection::Building);
        // Restoring a saved building selection uses the same destruction flag
        // as clicking the building while it is still registered after a lethal hit.
        self.reselected_destroying_building = self.retained_building.filter(|&id| {
            world
                .building(id)
                .is_some_and(|b| b.owner == world.mission.house && b.destroying)
        });
    }

    /// The source initial field selection snaps to a nearby unit. An
    /// already selected inspect-only unit instead uses the exact tile;
    /// switching inspection has just the selection cue, not an order ack.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `c` The relevant map cell.
    /// - `inspect` Whether inspect applies to this operation.
    fn choose_unit(&mut self, assets: &GameAssets, world: &mut World, c: Cell, inspect: bool) {
        let hit = if inspect {
            Some(c)
        } else {
            nearest_target_cell(assets, world, c)
        };
        let target = hit.and_then(|hit| {
            world.map.at(hit).unit.filter(|&id| {
                world.unit(id).is_some_and(|u| {
                    u.cell()
                        .is_some_and(|at| selectable(assets, world, if inspect { hit } else { at }))
                })
            })
        });
        if inspect && self.selection == target.map(Selection::Unit) {
            return;
        }
        if let Some(id) = target {
            world.command_death_selection = None;
            self.selection = Some(Selection::Unit(id));
            world
                .sound_cues
                .push(crate::audio::dispatch::Cue::Effect(38));
            if !inspect {
                // Even an already installed secondary key leaves this
                // latched until a later secondary image is accepted.
                world.selection_marker_motion_held = true;
                Self::unit_selection_voice(assets, world, id);
            }
        } else {
            // For an initial empty click on a suppressed map object
            // (palace targeting), the old active selection is untouched.
            if inspect || world.map.at(c).building.is_none() {
                self.restore(world);
            }
        }
    }

    /// Play selection feedback for the active unit.
    /// - `assets` Loaded game assets.
    /// - `id` Local actor identifier.
    /// - `world` Current battlefield state.
    fn unit_selection_voice(assets: &GameAssets, world: &mut World, id: UnitId) {
        let u = world.unit(id).unwrap();
        if u.owner == world.mission.house && u.kind.id() != 6 {
            let cue = if assets.catalog.fields[u.kind.id()].movement_class == 0 {
                17
            } else {
                15
            };
            world
                .sound_cues
                .push(crate::audio::dispatch::Cue::Effect(cue));
        }
    }

    /// Choose the building.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `c` The relevant map cell.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the logical outcome of the input action, or a live-world error if the action cannot be resolved.
    fn choose_building(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        c: Cell,
        id: BuildingId,
    ) -> Result<InputResult, LiveError> {
        if matches!(self.selection, Some(Selection::Unit(_))) {
            self.selection = None;
        }
        let building = world
            .building(id)
            .ok_or(LiveError::InvalidPosition)?
            .clone();
        let owner = building.owner;
        let kind = building.kind.id();
        if self.retained_building == Some(id) {
            if self.selection == Some(Selection::Building(id)) {
                if world.palace.targeting.is_none() && world.usable_palace_charge(id).is_some() {
                    world.palace.targeting = Some(id);
                    world.clear_building_indicator_mode(
                        id,
                        super::construction::status::IndicatorMode::Ready,
                    );
                    return Ok(InputResult::Changed);
                }
                if owner != world.mission.house {
                    return Ok(InputResult::Changed);
                }
                world.refresh_owner_technology(assets, owner);
                if panel_kind(kind).is_none() {
                    self.clear_secondary_hud = true;
                    return Ok(InputResult::Changed);
                }
                // FA84 clears the retained choice when a producer has no
                // available entries, even if the player then simply exits.
                if matches!(kind, 3 | 4 | 5 | 7 | 8 | 10)
                    && world.production_mask(assets, id) == Some(0)
                {
                    world.buildings[id.0].construction.choice = 0;
                }
                if kind == 11 && building.destroying {
                    return Err(LiveError::InvalidPosition);
                }
                self.panel = Some(id);
                return Ok(InputResult::Panel);
            }
            // Re-activate the same retained object, rather than opening
            // its panel or testing the new-object fog gate.
        } else {
            if !selectable(assets, world, c) {
                return Ok(InputResult::Rejected);
            }
            self.retained_building = Some(id);
            if owner == world.mission.house {
                self.previous_building = Some(id);
                self.reselected_destroying_building = building.destroying.then_some(id);
                // Source 27C18 reads the owner/type count when selecting
                // a different idle Yard. Reserved products already count.
                if kind == 8
                    && building.construction.production.is_none()
                    && building.construction.upgrade.is_none()
                    && matches!(building.construction.choice, 2 | 11)
                    && world.building_counts(owner)[usize::from(building.construction.choice)] != 0
                {
                    world.buildings[id.0].construction.choice = 1;
                }
            }
        }
        self.selection = Some(Selection::Building(id));
        world
            .sound_cues
            .push(crate::audio::dispatch::Cue::Effect(38));
        Ok(InputResult::Changed)
    }

    /// Obtain the ready placement for the control.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    ///
    /// Returns the ready placement if it is available.
    pub fn ready_placement(&self, world: &World) -> Option<(BuildingId, BuildingKind)> {
        let Some(Selection::Building(id)) = self.selection else {
            return None;
        };
        Self::ready_yard_product(world, id).map(|kind| (id, kind))
    }

    /// Obtain the ready yard product for the control.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the ready yard product if it is available.
    fn ready_yard_product(world: &World, id: BuildingId) -> Option<BuildingKind> {
        let b = world.building(id)?;
        let p = b.construction.production?;
        if b.owner == world.mission.house && b.kind.id() == 8 && p.remaining == 0 {
            if let Product::Structure(kind) = p.product {
                return Some(kind);
                // coverage-exclude-start: request_production is the sole order constructor and rejects field products for a construction yard.
            }
            // coverage-exclude-end
        }
        None
    }
}

#[cfg(test)]
mod tests;
