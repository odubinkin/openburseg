//! Borrow a single publication. Missing facilities cannot advertise a card.
use super::super::read::PanelFacts;
use super::*;

impl Panels for PlayerWorldView {
    /// Wire identity in this stream.
    type Key = Handle;

    /// Read the host's published menu without reconstructing prerequisites.
    /// - `assets` Building health limits.
    /// - `key` Current wire identity.
    /// Returns facts only for a disclosed, owned facility.
    fn panel_facts(&self, assets: &GameAssets, key: Handle) -> Option<PanelFacts> {
        let e = self.entities.get(&key)?;
        if key.kind != BUILDING || e.owner != self.house() {
            return None;
        }
        let f = e.facility.as_ref()?;
        let kind = usize::from(e.model);
        let panel = panel_kind(kind)?;
        let producer = matches!(panel, PanelKind::Yard | PanelKind::Factory);
        Some(PanelFacts {
            kind,
            damaged: e.health < assets.catalog.buildings[kind].stats.max_health,
            repairing: e.health != 0 && f.repairing,
            cancellable: producer
                && (f.upgrading.is_some()
                    || f.production
                        .as_ref()
                        .is_some_and(|q| panel == PanelKind::Yard || q.remaining != 0)),
            products: f.products,
            upgrade: producer && f.upgradable,
        })
    }

    /// Read aggregate limits independently of the disclosed roster.
    /// - `_assets` Unused for host-supplied capacity.
    /// Returns the latest published production gates.
    fn capacity(&self, _assets: &GameAssets) -> Capacity {
        let e = &self.economy;
        Capacity {
            structures_full: e.structures_full,
            ground_full: e.ground_full,
            aircraft_full: e.aircraft_full,
            owner_quota_full: e.quota_used >= e.unit_limit,
        }
    }
}

impl SeatScene {
    /// Resolve the local modal against this publication.
    /// - `a` Catalog and product ordering.
    /// - `v` Seat publication used to synchronize this frame.
    /// - `id` Display index in this roster.
    /// Returns the market layout flag and card identifiers if still available.
    pub fn panel_cards(
        &self,
        a: &GameAssets,
        v: &PlayerWorldView,
        id: BuildingId,
    ) -> Option<(bool, Vec<i16>)> {
        if self.identity != v.identity || self.tick != v.tick {
            return None;
        }
        let facts = v.panel_facts(a, *self.buildings.get(id.0)?)?;
        Some((
            facts.kind == 11,
            facts.cards(a, v.market.quotes.iter().map(|q| i16::from(q.product))),
        ))
    }

    /// Look up the selected yard in the current publication.
    /// - `v` Synchronized seat view.
    /// Returns the issuer of a completed structure, if any.
    pub fn ready_placement(&self, v: &PlayerWorldView) -> Option<Handle> {
        if self.identity != v.identity || self.tick != v.tick {
            return None;
        }
        let Selection::Building(id) = self.control.selection? else {
            return None;
        };
        let h = *self.buildings.get(id.0)?;
        let e = v.entities.get(&h)?;
        let q = e.facility.as_ref()?.production.as_ref()?;
        (e.owner == v.house() && e.model == 8 && q.structure && q.remaining == 0).then_some(h)
    }
}

/// One radar refresh. The map supplies local fog edges, the view supplies owners.
pub(super) struct SeatRadar<'a> {
    /// Synchronized public records.
    pub view: &'a PlayerWorldView,
    /// Frame-local terrain after the shroud pass.
    pub map: &'a WorldMap,
    /// Field handles in the current display roster.
    pub units: &'a [Handle],
    /// Structure handles in the current display roster.
    pub buildings: &'a [Handle],
}

impl super::super::read::RadarRead for SeatRadar<'_> {
    /// Returns the observing house.
    fn radar_house(&self) -> House {
        House::ALL[self.view.house() as usize]
    }

    /// Returns the margin and scale of the current map.
    fn radar_grid(&self) -> (usize, usize) {
        self.map.region.radar_grid()
    }

    /// Sample a disclosed tile after interpolation and fog decoration.
    /// - `cell` Map location.
    /// Returns the published colors and identities if known.
    fn radar_cell(&self, cell: Cell) -> Option<super::super::read::RadarCell> {
        let owner = |h: &Handle| {
            self.view
                .entities
                .get(h)
                .map(|e| House::ALL[e.owner as usize])
        };
        // The display pass installs an opaque fog tile for unknown terrain.
        // Keep its palette entry even when there is no disclosed map record.
        let tile = self.map.at(cell);
        // Reuse the indices populated for this frame. Resolve ownership only
        // for occupied cells, always against the same disclosed publication.
        let building = tile
            .building
            .and_then(|id| self.buildings.get(id.0))
            .and_then(owner);
        let marker = tile
            .unit
            .and_then(|id| self.units.get(id.0))
            .and_then(owner)
            .or(building);
        Some(super::super::read::RadarCell {
            ground: tile.ground,
            overlay: tile.overlay,
            building,
            marker,
        })
    }
}
