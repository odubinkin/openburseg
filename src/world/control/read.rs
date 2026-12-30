//! Read-only battlefield facts. Queries borrow one publication and never advance a clock.
//! The caller keeps local focus, cursor, pending commands and animation state.
use super::*;
use crate::world::construction::status::Capacity;

/// Input to a panel, independent of the roster used to obtain it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PanelFacts {
    /// Catalog index of the structure.
    pub kind: usize,
    /// Repair is available.
    pub damaged: bool,
    /// Current repair latch.
    pub repairing: bool,
    /// A job can be cancelled.
    pub cancellable: bool,
    /// Offered product bits.
    pub products: u32,
    /// Published upgrade availability.
    pub upgrade: bool,
}

impl PanelFacts {
    /// Build signed cards in the original metadata order.
    /// - `assets` Product ordering metadata.
    /// - `market` Product identifiers in published row order.
    /// Returns the visible cards, including disabled controls.
    pub(super) fn cards(self, assets: &GameAssets, market: impl Iterator<Item = i16>) -> Vec<i16> {
        let Some(panel) = panel_kind(self.kind) else {
            return vec![];
        };
        if panel == PanelKind::Starport {
            let mut grid = vec![
                28,
                if self.damaged { 29 } else { 31 },
                if self.repairing { 30 } else { 32 },
            ];
            grid.extend(market.take(9));
            return grid;
        }
        let mut grid = vec![
            -1,
            if self.damaged { -2 } else { -4 },
            if self.repairing || self.cancellable {
                -3
            } else {
                -5
            },
        ];
        if matches!(panel, PanelKind::Yard | PanelKind::Factory) {
            let count = FacilityAction::limit(self.kind);
            let family = if panel == PanelKind::Yard {
                Family::Building
            } else {
                Family::Field
            };
            let mut products: Vec<_> = (0..count)
                .filter(|&i| self.products & (1 << i) != 0)
                .collect();
            products.sort_by_key(|&i| {
                assets
                    .production
                    .metadata(family, i as u16)
                    .expect("validated metadata")
                    .sort
            });
            if self.upgrade {
                products.push(count);
            }
            grid.extend(products.into_iter().take(15));
        }
        grid
    }
}

/// A consumer receives no facts for a missing or undisclosed producer.
pub(super) trait Panels {
    /// Identifier tied to the source's roster.
    type Key;
    /// Query a producer at the current publication.
    /// - `assets` Catalog and production rules.
    /// - `key` Producer identity.
    /// Returns none if the panel cannot be observed.
    fn panel_facts(&self, assets: &GameAssets, key: Self::Key) -> Option<PanelFacts>;
    /// Read the issuing house's allocation signals.
    /// - `assets` Capacity rules.
    /// Returns the published allocation signals.
    fn capacity(&self, assets: &GameAssets) -> Capacity;
}

impl Panels for World {
    /// Stable campaign identifier.
    type Key = BuildingId;
    /// Read a live campaign producer.
    /// - `assets` Catalog and rules.
    /// - `id` Selected building.
    /// Returns its admitted cards and repair state.
    fn panel_facts(&self, assets: &GameAssets, id: BuildingId) -> Option<PanelFacts> {
        let b = self.building(id)?;
        let kind = b.kind.id();
        let panel = panel_kind(kind)?;
        let producer = matches!(panel, PanelKind::Yard | PanelKind::Factory);
        let state = &b.construction;
        Some(PanelFacts {
            kind,
            damaged: b.needs_repair(assets),
            repairing: state.repairing,
            cancellable: producer
                && (state
                    .production
                    .is_some_and(|q| panel == PanelKind::Yard || !q.completion_observed)
                    || state.upgrade.is_some()),
            products: if producer {
                self.production_mask(assets, id).unwrap_or(0)
            } else {
                0
            },
            upgrade: producer && self.panel_upgrade_product(assets, id).is_some(),
        })
    }

    /// Read local capacity at the current frame.
    /// - `assets` Allocation rules.
    /// Returns the controller's allocation signals.
    fn capacity(&self, assets: &GameAssets) -> Capacity {
        self.production_capacity(assets, self.mission.house)
    }
}

/// One published radar sample. A missing cell is distinct from an empty cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RadarCell {
    /// Terrain graphic.
    pub ground: u16,
    /// Shroud or structure overlay.
    pub overlay: u8,
    /// Building owner visible even during a radar outage.
    pub building: Option<House>,
    /// Registered owner with FIELD priority.
    pub marker: Option<House>,
}

/// Read map markers without granting access to simulation state.
pub(crate) trait RadarRead {
    /// Returns the observing house.
    fn radar_house(&self) -> House;
    /// Returns the map margin and scale.
    fn radar_grid(&self) -> (usize, usize);
    /// Read the published radar sample.
    /// - `cell` Sample location.
    /// Returns the observed cell, or none for unknown terrain.
    fn radar_cell(&self, cell: Cell) -> Option<RadarCell>;
}

impl RadarRead for World {
    /// Returns the observing house.
    fn radar_house(&self) -> House {
        self.mission.house
    }
    /// Returns the map margin and scale.
    fn radar_grid(&self) -> (usize, usize) {
        self.map.region.radar_grid()
    }
    /// Resolve campaign registration precedence.
    /// - `cell` Published map coordinate.
    /// Returns the ground and registered owners.
    fn radar_cell(&self, cell: Cell) -> Option<RadarCell> {
        let tile = self.map.at(cell);
        let building = self.building_marker_owner(cell);
        Some(RadarCell {
            ground: tile.ground,
            overlay: tile.overlay,
            building,
            marker: if tile.has_field_registration() {
                self.field_marker_owner(cell)
            } else {
                building
            },
        })
    }
}

impl World {
    /// Resolve an ordinary or market panel without changing the producer.
    /// - `assets` Catalog and ordering metadata.
    /// - `id` Selected structure.
    /// Returns the ordered signed cards for this publication.
    pub(crate) fn published_cards(&self, assets: &GameAssets, id: BuildingId) -> Vec<i16> {
        self.panel_facts(assets, id).map_or_else(Vec::new, |panel| {
            panel.cards(
                assets,
                self.starport.rows.iter().map(|r| r.kind.id() as i16),
            )
        })
    }

    /// Query placement for the displayed controller without reserving a footprint.
    /// - `assets` Terrain and footprint rules.
    /// - `kind` Selected ready product.
    /// - `cell` Cursor location.
    /// Returns the placement score and validity at the published frame.
    pub(crate) fn preview_placement(
        &self,
        assets: &GameAssets,
        kind: BuildingKind,
        cell: Cell,
    ) -> Placement {
        self.placement(assets, self.mission.house, kind, cell)
    }
}

#[cfg(test)]
impl World {
    fn original_cards(&self, assets: &GameAssets, id: BuildingId) -> Vec<i16> {
        if self.building(id).is_some_and(|b| b.kind.id() == 11) {
            let Some(b) = self.building(id) else {
                return vec![];
            };
            if b.kind.id() != 11 {
                return vec![];
            }
            let mut out = vec![
                28,
                if b.health < assets.catalog.buildings[11].stats.max_health {
                    29
                } else {
                    31
                },
                if b.construction.repairing { 30 } else { 32 },
            ];
            out.extend(
                self.starport
                    .rows
                    .iter()
                    .take(9)
                    .map(|r| r.kind.id() as i16),
            );
            return out;
        }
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
            if b.needs_repair(assets) { -2 } else { -4 },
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
            let count = FacilityAction::limit(b.kind.id());
            let family = if kind == PanelKind::Yard {
                Family::Building
            } else {
                Family::Field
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
            grid.extend(products.into_iter().take(15));
        }
        grid
    }
}

#[cfg(test)]
#[test]
fn published_queries_match_previous_cards_and_leave_campaign_bytes_untouched() {
    use crate::save::Save;
    let a = crate::test_fixtures::assets();
    let mut world = World::from_assets(&a, House::Atreides, 5).unwrap();
    let id = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    for k in [2, 4, 5, 8, 11, 12, 13] {
        for busy in [true, false] {
            let b = &mut world.buildings[id.0];
            b.kind = BuildingKind::from_id(k).unwrap();
            b.health = if busy {
                1
            } else {
                a.catalog.buildings[b.kind.id()].stats.max_health
            };
            b.construction.repairing = busy;
            let mut before = Vec::new();
            world.write(&mut before);
            let cues = world.sound_cues.clone();
            let expected = world.original_cards(&a, id);
            for _ in 0..2 {
                assert_eq!(world.published_cards(&a, id), expected);
                assert_eq!(
                    world.capacity(&a),
                    world.production_capacity(&a, House::Atreides)
                );
                for c in [
                    Cell { x: 0, y: 0 },
                    Cell { x: 63, y: 63 },
                    Cell { x: 27, y: 24 },
                    Cell { x: 23, y: 26 },
                ] {
                    let kind = BuildingKind::from_id(8).unwrap();
                    assert_eq!(
                        world.preview_placement(&a, kind, c),
                        world.placement(&a, House::Atreides, kind, c)
                    );
                    let radar = world.radar_cell(c).unwrap();
                    let tile = world.map.at(c);
                    assert_eq!((radar.ground, radar.overlay), (tile.ground, tile.overlay));
                    assert_eq!(
                        radar.marker,
                        if tile.has_field_registration() {
                            world.field_marker_owner(c)
                        } else {
                            world.building_marker_owner(c)
                        }
                    );
                }
            }
            let mut after = Vec::new();
            world.write(&mut after);
            assert!(before == after);
            assert_eq!(cues, world.sound_cues);
        }
    }
}
