//! Selection markers, placement state, and command-mode changes.

use super::*;

impl World {
    /// Obtain the selection marker origin for the mission world.
    ///
    /// - `selection` The selection used by this operation.
    ///
    /// Returns the selection marker origin if it is available.
    pub(super) fn selection_marker_origin(&self, selection: Selection) -> Option<Position> {
        match selection {
            Selection::Unit(id) => self.unit(id)?.position(),
            Selection::Building(id) => {
                let b = self.building(id)?;
                Some(Position {
                    x: i32::from(b.origin.x) * 256,
                    y: i32::from(b.origin.y) * 256,
                })
            }
        }
    }

    /// Observe the selection marker.
    ///
    /// - `selection` The selection, if supplied.
    pub fn observe_selection_marker(&mut self, selection: Option<Selection>) {
        if let Some(marker) = selection.and_then(|selection| {
            self.selection_marker_origin(selection)
                .map(|position| (selection, position))
        }) {
            self.selection_marker = Some(marker);
        }
        self.observe_selection_marker_motion(selection);
    }

    /// Observe the selection marker motion.
    ///
    /// - `selection` The selection, if supplied.
    pub(in crate::world) fn observe_selection_marker_motion(
        &mut self,
        selection: Option<Selection>,
    ) {
        self.selection_marker_motion = match selection {
            Some(Selection::Unit(id)) => Some(id),
            _ => None,
        };
    }

    /// Check the selection marker motion held condition for the mission world.
    ///
    /// Returns whether the selection marker motion held test or action succeeded.
    pub fn selection_marker_motion_held(&self) -> bool {
        self.selection_marker_motion_held
    }

    /// Release the selection marker motion.
    pub(crate) fn release_selection_marker_motion(&mut self) {
        self.selection_marker_motion_held = false;
    }

    /// Obtain the selection marker position for the mission world.
    ///
    /// - `selection` The selection used by this operation.
    ///
    /// Returns the selection marker position if it is available.
    pub fn selection_marker_position(&self, selection: Selection) -> Option<Position> {
        let origin = self.selection_marker_origin(selection)?;
        Some(
            self.selection_marker
                .filter(|(current, _)| *current == selection)
                .map_or(origin, |(_, position)| position),
        )
    }

    /// The interaction phase is independent of the hovered or selected entity.
    ///
    /// Returns the control mode.
    pub fn control_mode(&self) -> ControlMode {
        self.control_mode
    }

    /// Obtain the clicked cell for the mission world.
    ///
    /// Returns the clicked cell.
    pub fn clicked_cell(&self) -> Cell {
        self.control_cells.clicked
    }

    /// Obtain the selected cell for the mission world.
    ///
    /// Returns the selected cell.
    pub fn selected_cell(&self) -> Cell {
        self.control_cells.selected
    }

    /// Obtain the control anchor for the mission world.
    ///
    /// Returns the control anchor.
    pub fn control_anchor(&self) -> Cell {
        self.control_cells.anchor
    }

    /// Obtain the checked placement for the mission world.
    ///
    /// Returns the checked placement if it is available.
    pub fn checked_placement(&self) -> Option<(BuildingKind, Placement)> {
        self.control_cells.placement
    }

    /// Initialize the selection cell.
    ///
    /// - `rules` The world rules that govern this operation.
    pub(in crate::world) fn initialize_selection_cell(&mut self, rules: &WorldRules) {
        self.control_cells.selected = self.selection_origin(rules, self.control_cells.clicked);
    }

    /// Obtain the selection origin for the mission world.
    ///
    /// - `rules` The world rules that govern this operation.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the selection origin.
    pub(super) fn selection_origin(&self, rules: &WorldRules, cell: Cell) -> Cell {
        if self.map.at(cell).overlay == rules.fog[15] {
            return cell;
        }
        self.building_marker_origin(cell).unwrap_or(cell)
    }

    /// Resolve a requested cell without changing the selected unit or
    /// facility. The map anchor and the clicked cell are independent.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cell` The map cell to inspect or update.
    pub fn select_control_cell(&mut self, assets: &GameAssets, cell: Cell) {
        if cell.x >= 64 || cell.y >= 64 {
            return;
        }
        self.control_cells.selected = match self.control_mode {
            ControlMode::CommandTarget => return,
            ControlMode::BuildingPlacement => {
                if let Some((kind, _)) = self.control_cells.placement {
                    self.check_control_placement(assets, kind, cell);
                }
                cell
            }
            _ => self.selection_origin(&assets.world_rules, cell),
        };
    }

    /// Check the control placement.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `kind` The entity, resource, or operation type.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns whether the control placement test or action succeeded.
    pub(super) fn check_control_placement(
        &mut self,
        assets: &GameAssets,
        kind: BuildingKind,
        cell: Cell,
    ) -> bool {
        let result = self.placement(assets, self.mission.house, kind, cell);
        self.control_cells.placement = Some((kind, result));
        result.valid
    }

    /// Apply mode and anchor changes before an outgoing FIELD observation.
    /// Return whether the caller should hide and clear its field selection.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `requested` The requested used by this operation.
    /// - `field` The field, if supplied.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn change_control_mode(
        &mut self,
        assets: &GameAssets,
        requested: ControlMode,
        field: Option<UnitId>,
    ) -> Result<bool, LiveError> {
        use ControlMode::*;
        let next = if requested == AfterCommand && field.is_none() {
            Normal
        } else {
            requested
        };
        let old = self.control_mode;
        let observe_field = field.filter(|_| {
            old != next
                && matches!(old, CommandTarget | BuildingPlacement | AfterCommand)
                && matches!(next, Inactive | BuildingPlacement)
        });
        let mut trial = observe_field.map(|_| self.clone());
        let state = trial.as_mut().unwrap_or(self);
        if old != next {
            state.control_mode = next;
            if matches!(old, CommandTarget | BuildingPlacement) {
                state.select_control_cell(assets, state.control_cells.anchor);
            }
            if let Some(id) = observe_field {
                state.refresh_field_visibility(assets, id)?;
            }
            if next == CommandTarget {
                state.control_cells.anchor = state.control_cells.selected;
            }
        }
        state.command_unit = field.filter(|_| next == CommandTarget);
        if let Some(trial) = trial {
            *self = trial;
        }
        Ok(field.is_some() && (next == Normal || observe_field.is_some()))
    }

    /// Cancel the dead unit command.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn cancel_dead_unit_command(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        if self.command_unit == Some(id) {
            self.change_control_mode(assets, ControlMode::Normal, Some(id))?;
            self.command_death_selection = Some(id);
            self.invalidate_field_selection(id);
        }
        Ok(())
    }

    /// Check the command death cleared selection condition for the mission world.
    ///
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns whether the command death cleared selection test or action succeeded.
    pub(crate) fn command_death_cleared_selection(&self, id: UnitId) -> bool {
        self.command_death_selection == Some(id)
    }

    /// Refresh the control placement.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(super) fn refresh_control_placement(&mut self, assets: &GameAssets) {
        if self.control_mode == ControlMode::BuildingPlacement {
            self.select_control_cell(assets, self.control_cells.clicked);
        }
    }
}
