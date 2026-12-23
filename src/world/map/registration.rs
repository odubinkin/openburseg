//! Registration of live world objects on the terrain grid.

use super::*;

impl WorldMap {
    /// Register the unit.
    ///
    /// - `u` The u used by this operation.
    /// - `catalog` The catalog of field and structure types.
    /// - `rules` The world rules that govern this operation.
    /// - `exterior` The exterior used by this operation.
    pub(super) fn register_unit(
        &mut self,
        u: &Unit,
        catalog: &TypeCatalog,
        rules: &WorldRules,
        exterior: &ShroudExterior,
    ) {
        let Some(c) = u.cell() else {
            return;
        };
        let field = rules.fields[u.kind.id()];
        if field.sight > 0 {
            self.reveal(c, field.sight, rules, Some(exterior));
        }
        if catalog.fields[u.kind.id()].movement_class == 4 {
            return;
        }
        if !self.at(c).is_exposed(rules) && u.kind.id() != 25 {
            self.reveal(c, 1, rules, Some(exterior));
        }
        self.place_field_marker(c, u.id, None);
        // The original small-footprint callback visits the cells overlapped by
        // the unit's logical bounds. Stock units are initially at cell centers.
        if field.width >= 14 {
            // provenance: The reveal footprint visits corners, axial neighbors, then the center.
            for (dx, dy) in [
                (-1, -1),
                (-1, 1),
                (1, -1),
                (1, 1),
                (0, -1),
                (0, 1),
                (-1, 0),
                (1, 0),
                (0, 0),
            ] {
                if let Some(p) = offset(c, dx, dy) {
                    if !self.at(p).revealed {
                        self.reveal_cell(p, rules, Some(exterior));
                    }
                }
            }
        } else if !self.at(c).revealed {
            self.reveal_cell(c, rules, Some(exterior));
        }
    }

    /// The original field callback clears only its own occupancy, retaining
    /// a reserved destination until the motion has completed or is canceled.
    ///
    /// - `cell` The map cell to inspect or update.
    /// - `unit` The identity of the field unit to inspect or update.
    /// - `retain` The retain, if supplied.
    pub fn clear_unit_cell(&mut self, cell: Cell, unit: UnitId, retain: Option<Cell>) {
        if Some(cell) != retain && self.at(cell).unit == Some(unit) {
            self.at_mut(cell).clear_field_registration();
        }
    }

    /// Unregister the live.
    ///
    /// - `unit` The field unit to inspect or update.
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(in crate::world) fn unregister_live(
        &mut self,
        unit: &Unit,
        assets: &crate::assets::GameAssets,
    ) {
        self.unregister_field(unit, assets, unit.motion.destination.and_then(|p| p.cell()));
    }

    /// Unregister the for release.
    ///
    /// - `unit` The field unit to inspect or update.
    /// - `assets` The loaded game assets and tables used for this operation.
    pub(in crate::world) fn unregister_for_release(
        &mut self,
        unit: &Unit,
        assets: &crate::assets::GameAssets,
    ) {
        self.unregister_field(unit, assets, None);
    }

    /// Unregister the field.
    ///
    /// - `unit` The field unit to inspect or update.
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `retain` The retain, if supplied.
    pub(super) fn unregister_field(
        &mut self,
        unit: &Unit,
        assets: &crate::assets::GameAssets,
        retain: Option<Cell>,
    ) {
        let meta = &assets.catalog.fields[unit.kind.id()];
        if meta.movement_class == 4 {
            return;
        }
        let Some(pos) = unit.position() else {
            return;
        };
        let width = u16::from(assets.world_rules.fields[unit.kind.id()].width)
            .saturating_add(3)
            .min(32);
        let trail = if unit.kind.id() == 25 {
            unit.motion.history
        } else {
            [None; 2]
        };
        for p in std::iter::once(pos).chain(trail.into_iter().flatten()) {
            for c in assets.geometry.field_region_cells(p, width) {
                self.clear_unit_cell(c, unit.id, retain);
            }
        }
    }

    /// MCV validation clears the target but not the registration classes.
    ///
    /// - `c` The relevant map cell.
    pub fn clear_registration_target(&mut self, c: Cell) {
        self.at_mut(c).clear_shared_target();
    }

    /// Restore the registration target.
    ///
    /// - `c` The relevant map cell.
    /// - `rank` The rank used by this operation.
    /// - `unit` The identity of the field unit to inspect or update.
    /// - `building` The identity of the structure to inspect or update.
    pub(in crate::world) fn restore_registration_target(
        &mut self,
        c: Cell,
        rank: usize,
        unit: UnitId,
        building: Option<BuildingId>,
    ) {
        let t = self.at_mut(c);
        match (t.has_field_registration(), t.has_building_registration()) {
            (true, true) => {
                t.shared = Some(SharedRegistration::Both(rank));
                t.unit = Some(unit);
                t.building = building;
            }
            (true, false) => {
                t.shared = None;
                t.unit = Some(unit);
            }
            (false, true) => {
                t.shared = Some(SharedRegistration::BuildingAtAdmission(rank));
                t.building = building;
            }
            (false, false) => t.shared = Some(SharedRegistration::IndexWithoutClass(rank)),
        }
    }

    /// Successful MCV conversion removes just FIELD from the new footprint.
    ///
    /// - `c` The relevant map cell.
    pub(in crate::world) fn finish_mcv_registration(&mut self, c: Cell) {
        let t = self.at_mut(c);
        t.unit = None;
        t.shared = None;
    }

    /// Clear the building cell.
    ///
    /// - `c` The relevant map cell.
    pub(in crate::world) fn clear_building_cell(&mut self, c: Cell) {
        self.at_mut(c).clear_building_registration();
    }

    /// Rebind the field markers.
    ///
    /// - `previous` The previous, if supplied.
    /// - `rank` The rank used by this operation.
    /// - `current` The current used by this operation.
    pub(in crate::world) fn rebind_field_markers(
        &mut self,
        previous: Option<UnitId>,
        rank: usize,
        current: UnitId,
    ) {
        let matches = |tile: &TerrainCell| {
            tile.unit != Some(current)
                && (tile.shared == Some(SharedRegistration::Both(rank))
                    || previous.is_some_and(|id| tile.unit == Some(id)))
        };
        let Some(first) = self.cells.iter().position(matches) else {
            return;
        };
        for tile in &mut Arc::make_mut(&mut self.cells)[first..] {
            if matches(tile) {
                tile.unit = Some(current);
            }
        }
    }

    /// Rebind the structure markers.
    ///
    /// - `rank` The rank used by this operation.
    /// - `current` The current, if supplied.
    pub(in crate::world) fn rebind_structure_markers(
        &mut self,
        rank: usize,
        current: Option<BuildingId>,
    ) {
        let matches = |tile: &TerrainCell| {
            tile.building != current
                && matches!(tile.shared, Some(SharedRegistration::Both(r) | SharedRegistration::BuildingAtAdmission(r)) if r == rank)
        };
        let Some(first) = self.cells.iter().position(matches) else {
            return;
        };
        for tile in &mut Arc::make_mut(&mut self.cells)[first..] {
            if matches(tile) {
                tile.building = current;
            }
        }
    }

    /// Apply the place field marker operation to the world map.
    ///
    /// - `c` The relevant map cell.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `admission` The admission, if supplied.
    pub(in crate::world) fn place_field_marker(
        &mut self,
        c: Cell,
        id: UnitId,
        admission: Option<(usize, Option<BuildingId>)>,
    ) {
        if self.at(c).has_registered_object() {
            return;
        }
        let t = self.at_mut(c);
        if let Some((rank, building)) = admission.filter(|_| t.has_building_registration()) {
            t.shared = Some(SharedRegistration::Both(rank));
            t.building = building;
        } else {
            t.shared = None;
            t.building = None;
        }
        t.unit = Some(id);
    }
}
