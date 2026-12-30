//! Visibility changes, shroud edge refresh, and reveal geometry.

use super::*;

impl WorldMap {
    /// Compute the campaign edge without queuing contacts on a display-only map.
    /// - `c` Target map cell.
    /// - `exterior_row_revealed` Visibility outside the map edge.
    /// Returns the mask of concealed terrain edges.
    pub(in crate::world) fn shroud_mask(&self, c: Cell, exterior_row_revealed: bool) -> usize {
        if !self.at(c).revealed {
            15
        } else {
            // East and west can cross rows. At the two linear endpoints
            // their probes land in padding, so only north/south can use
            // a mark from the exterior rows.
            Direction::CARDINAL
                .into_iter()
                .enumerate()
                .fold(0, |mask, (i, direction)| {
                    let revealed = packed_neighbor(c, direction.packed_step(SIDE as i16))
                        .map(|p| self.at(p).revealed)
                        .unwrap_or(
                            exterior_row_revealed
                                && matches!(direction, Direction::North | Direction::South),
                        );
                    mask | (usize::from(!revealed) << i)
                })
        }
    }

    /// Resolve the next shroud tile and queue the field contact on a partial edge.
    ///
    /// - `c` Cell whose overlay is being recomputed.
    /// - `rules` Fog tile table for neighbor visibility masks.
    /// - `loading` Bypass the live overlay-preservation rule while loading the map.
    /// - `exterior_row_revealed` Visibility to use when a vertical neighbor lies just outside the map.
    ///
    /// Returns the overlay tile, or `None` when the live overlay must be preserved.
    pub(in crate::world) fn plan_shroud_refresh(
        &mut self,
        c: Cell,
        rules: &WorldRules,
        loading: bool,
        exterior_row_revealed: bool,
    ) -> Option<u8> {
        let t = *self.at(c);
        let shroud_overlay = (rules.fog[0]..=rules.fog[15]).contains(&t.overlay);
        // The live pass preserves a marked non-shroud overlay, even if the
        // enclosing reveal just set its mark. Loading bypasses this gate.
        if !loading && t.revealed && !shroud_overlay {
            return None;
        }
        let mask = self.shroud_mask(c, exterior_row_revealed);
        // 01AADC observes only a field occupant on a marked shroud edge.
        // The zero and all-hidden masks do not run the contact callback.
        if (1..15).contains(&mask) {
            if let Some(marker) = t.field_marker() {
                self.pending_contacts.push(MapContact::Field(marker));
            }
        }
        Some(if mask == 0 { 0 } else { rules.fog[mask] })
    }

    /// Mark the cell as revealed and queue direct field and building contacts in source order.
    ///
    /// - `c` Cell receiving the initial reveal mark.
    /// - `rules` Fog tile range used to identify an existing non-shroud overlay.
    ///
    /// Returns true if the reveal started and the neighboring shroud can be recomputed.
    pub(in crate::world) fn begin_reveal(&mut self, c: Cell, rules: &WorldRules) -> bool {
        let previous = *self.at(c);
        if previous.revealed && !(rules.fog[0] - 1..=rules.fog[15]).contains(&previous.overlay) {
            return false;
        }
        if !previous.revealed {
            self.at_mut(c).revealed = true;
        }
        // 01A9A8: direct field observation precedes the structure mask
        // update, then center/east/west/north/south edge refreshes.
        // Do not deduplicate: the source applies its own observer gates.
        if let Some(marker) = previous.field_marker() {
            self.pending_contacts.push(MapContact::Field(marker));
        }
        // Source resolves the BUILD selector after the FIELD callback.
        if previous.has_building_object() || previous.has_field_object() {
            self.pending_contacts.push(MapContact::BuildingAt(c));
        }
        true
    }

    /// Enumerate the center and four packed neighbor cells used by a shroud refresh.
    ///
    /// - `c` Center of the cross-shaped refresh.
    ///
    /// Returns the center, east, west, north, and south cells with packed map wrapping.
    pub(crate) fn shroud_refresh_cells(c: Cell) -> impl Iterator<Item = Cell> {
        // Unlike the linear mask probes, each refresh target is reduced
        // to a battlefield cell, including above row 0 and below row 63.
        let neighbors = [
            Direction::East,
            Direction::West,
            Direction::North,
            Direction::South,
        ];
        let offsets = neighbors.map(|direction| direction.packed_step(SIDE as i16));
        std::iter::once(0).chain(offsets).map(move |delta| {
            let delta = i32::from(delta);
            let index = (c.index() as i32 + delta).rem_euclid(CELL_COUNT as i32) as usize;
            Cell {
                x: (index % SIDE) as u8,
                y: (index / SIDE) as u8,
            }
        })
    }

    /// Reveal one cell and update the adjoining shroud edges.
    ///
    /// - `c` The relevant map cell.
    /// - `rules` The world rules that govern this operation.
    /// - `exterior` The exterior, if supplied.
    pub(super) fn reveal_cell(
        &mut self,
        c: Cell,
        rules: &WorldRules,
        exterior: Option<&ShroudExterior>,
    ) {
        if self.begin_reveal(c, rules) {
            for n in Self::shroud_refresh_cells(c) {
                let marked = exterior.is_some_and(|rows| match n.y {
                    0 => rows[0][usize::from(n.x)],
                    63 => rows[1][usize::from(n.x)],
                    _ => false,
                });
                if let Some(overlay) = self
                    .plan_shroud_refresh(n, rules, exterior.is_some(), marked)
                    .filter(|&overlay| overlay != self.at(n).overlay)
                {
                    self.at_mut(n).overlay = overlay;
                }
            }
        }
    }

    /// Enumerate in-bounds cells within the game's rounded tile distance.
    ///
    /// - `center` Center of the reveal area.
    /// - `radius` Maximum game distance in cells.
    ///
    /// Returns the matching cells in row order.
    pub(crate) fn radius_cells(center: Cell, radius: u8) -> impl Iterator<Item = Cell> {
        let r = i32::from(radius);
        (-r..=r)
            .flat_map(move |y| (-r..=r).filter_map(move |x| offset(center, x, y)))
            .filter(move |&c| tile_distance(center, c) <= u16::from(radius))
    }

    /// Expose unrevealed cells in range and update their neighboring shroud tiles.
    ///
    /// - `center` Center cell, which must be in the active map region.
    /// - `radius` Maximum reveal radius in game tile distance.
    /// - `rules` Visibility rules and mask-to-overlay lookup table.
    /// - `exterior` Optional exterior-row visibility marks supplied while loading.
    pub(in crate::world) fn reveal(
        &mut self,
        center: Cell,
        radius: u8,
        rules: &WorldRules,
        exterior: Option<&ShroudExterior>,
    ) {
        if !self.active(center) {
            return;
        }
        for c in Self::radius_cells(center, radius) {
            if !self.at(c).revealed {
                self.reveal_cell(c, rules, exterior);
            }
        }
    }
}
