//! Retained logical viewport surface. Cell patterns and image-bank phases
//! are captured at a display boundary, not at raster replay.
use super::{Camera, Raster, HEIGHT, WIDTH};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{Atlas, BattlefieldAssets, TileChunk, TileRef, TILE_BYTES},
    mission::{Cell, House},
    world::{map::{EdgeImpactRedraw, OwnerMarkerStamp, WorldMap, CELL_COUNT, SIDE}, World},
};
use std::{collections::BTreeMap, sync::Arc};

/// Owner marker radar tile used by terrain.
pub(super) const OWNER_MARKER_RADAR_TILE: u16 = 1727;

/// Scrolling paints strips of the initially empty terrain planes. Track
/// their coverage and any painting that differs from the current map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TerrainCoverage {
    /// The battlefield camera used for coordinate projection.
    camera: Camera,
    /// The full shroud stored for this terrain coverage.
    full_shroud: u8,
    /// The painted stored for this terrain coverage.
    painted: Box<[u16]>,
    /// The marker revision stored for this terrain coverage.
    marker_revision: u64,
    /// The markers stored for this terrain coverage.
    markers: BTreeMap<Cell, PublishedOwnerMarker>,
    /// The edge impacts stored for this terrain coverage.
    edge_impacts: BTreeMap<Cell, EdgeImpactPaint>,
    /// The retained ground stored for this terrain coverage.
    retained_ground: BTreeMap<Cell, RetainedGround>,
}

/// The retained ground used by the terrain module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RetainedGround {
    /// The previous stored for this retained ground.
    previous: u16,
    /// The logical stored for this retained ground.
    logical: (u16, u8),
    /// The tiles stored for this retained ground.
    tiles: u16,
}

/// The edge impact paint used by the terrain module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EdgeImpactPaint {
    /// The previous stored for this edge impact paint.
    previous: (u16, u8),
    /// The replacement stored for this edge impact paint.
    replacement: [(u16, u8); 2],
    /// The tiles stored for this edge impact paint.
    tiles: u16,
}

/// The published owner marker used by the terrain module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PublishedOwnerMarker {
    /// The stamp stored for this published owner marker.
    stamp: OwnerMarkerStamp,
    /// The tiles stored for this published owner marker.
    tiles: u16,
}

/// Marker top used by terrain.
const MARKER_TOP: u16 = (1 << 8) | (1 << 9);
/// Marker bottom used by terrain.
const MARKER_BOTTOM: u16 = (1 << 12) | (1 << 13);

impl TerrainCoverage {
    /// Construct the terrain coverage with the supplied initial state.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `full_shroud` The full shroud used by this operation.
    ///
    /// Returns the constructed terrain coverage.
    pub fn new(camera: Camera, full_shroud: u8) -> Self {
        Self {
            camera,
            full_shroud,
            painted: vec![0; CELL_COUNT].into_boxed_slice(),
            marker_revision: 0,
            markers: BTreeMap::new(),
            edge_impacts: BTreeMap::new(),
            retained_ground: BTreeMap::new(),
        }
    }

    /// Paint the initial yard viewport.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    pub(super) fn paint_initial_yard_viewport(&mut self, (x, y): (i32, i32)) {
        let camera = self.camera;
        // The loader walks consecutive map indices within each row.
        let base = (x | (y * SIDE as i32)).rem_euclid(CELL_COUNT as i32) as usize;
        for row in 0..7 {
            for column in 0..10 {
                let index = (base + row * SIDE + column) % CELL_COUNT;
                let x = (index % SIDE) as i32 * 32;
                let y = (index / SIDE) as i32 * 32;
                let left = x - camera.x.div_euclid(32) * 32;
                let top = y - camera.y.div_euclid(32) * 32;
                if (0..=WIDTH as i32).contains(&left) && (-7..=HEIGHT as i32).contains(&top) {
                    // A cell at the bottom of the display paints only its top half.
                    self.painted[index] = if y - camera.y < HEIGHT as i32 - 8 { u16::MAX } else { 0x00ff };
                }
            }
        }
    }

    /// Observe the map changes.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    pub fn observe_map_changes(&mut self, world: &World, camera: Camera) {
        self.retained_ground.retain(|&cell, paint| {
            let tile = world.map.at(cell);
            paint.tiles != 0 && paint.logical == (tile.ground, tile.overlay)
        });
        self.edge_impacts.retain(|&cell, paint| {
            let tile = world.map.at(cell);
            paint.tiles != 0 && paint.previous == (tile.ground, tile.overlay)
        });
        self.markers.retain(|&cell, marker| {
            marker.tiles != 0 && world.map.owner_marker_stamp(cell) == Some(marker.stamp)
        });
        let revision = world.map.owner_marker_revision();
        if self.marker_revision == revision {
            return;
        }
        for (cell, stamp) in world.map.owner_marker_stamps() {
            if stamp.revision <= self.marker_revision {
                continue;
            }
            // All live marker-producing footprints put the first row
            // in the lower half of their stored owner-overlay cell.
            let x = i32::from(cell.x) * 32;
            let y = i32::from(cell.y) * 32 + 16;
            if !(0..=WIDTH as i32).contains(&(x - camera.x.div_euclid(32) * 32))
                || !(0..=240).contains(&(y - camera.y.div_euclid(32) * 32))
            {
                continue;
            }
            let tiles = if y - camera.y < 232 {
                MARKER_TOP | MARKER_BOTTOM
            } else {
                MARKER_TOP
            };
            self.markers.insert(cell, PublishedOwnerMarker { stamp, tiles });
        }
        self.marker_revision = revision;
    }

    /// Clear the direct paints.
    pub fn clear_direct_paints(&mut self) {
        self.markers.clear();
        self.edge_impacts.clear();
        self.retained_ground.clear();
    }

    /// Retain the restored ground.
    ///
    /// - `cell` The map cell to inspect or update.
    /// - `previous` The previous used by this operation.
    /// - `restored` The restored used by this operation.
    /// - `overlay` The overlay used by this operation.
    pub fn retain_restored_ground(&mut self, cell: Cell, previous: u16, restored: u16, overlay: u8) {
        let logical = (restored, overlay);
        // An existing direct paint survives too: restoration never touches
        // the resident plane, even where an earlier impact repainted it.
        if let Some(paint) = self.edge_impacts.get_mut(&cell)
            .filter(|paint| paint.previous == (previous, overlay))
        {
            paint.previous = logical;
        }
        self.retained_ground.insert(cell, RetainedGround { previous, logical, tiles: u16::MAX });
    }

    /// Paint the edge impact.
    ///
    /// - `hide_shroud` Whether to hide shroud.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `redraw` The redraw used by this operation.
    pub fn paint_edge_impact(&mut self, hide_shroud: bool, camera: Camera, redraw: EdgeImpactRedraw) {
        let EdgeImpactRedraw { cell, previous, replacement: (ground, overlay) } = redraw;
        let x_in_view = (i32::from(cell.x) - camera.x.div_euclid(32)) * 32;
        let y_in_view = (i32::from(cell.y) - camera.y.div_euclid(32)) * 32;
        if !(0..=WIDTH as i32).contains(&x_in_view) || !(-7..=HEIGHT as i32).contains(&y_in_view) {
            return;
        }
        let replacement = (ground, BattlefieldAssets::displayed_overlay(overlay, hide_shroud));
        let paint = self.edge_impacts.entry(cell).or_insert(EdgeImpactPaint {
            previous,
            replacement: [replacement; 2],
            tiles: 0,
        });
        if paint.previous != previous {
            paint.previous = previous;
            paint.tiles = 0;
        }
        // At the bottom of the playfield the source writes only the top
        // two rows, keeping anything previously painted in the lower two.
        paint.replacement[0] = replacement;
        paint.tiles |= 0x00ff;
        let full_height = i32::from(cell.y) * 32 - camera.y < HEIGHT as i32 - 8;
        if full_height {
            paint.replacement[1] = replacement;
            paint.tiles = u16::MAX;
            self.markers.remove(&cell);
        }
        if let Some(retained) = self.retained_ground.get_mut(&cell) {
            retained.tiles &= if full_height { 0 } else { 0xff00 };
        }
    }

    /// Apply the paint operation to the terrain coverage.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    fn paint(&mut self, x: i32, y: i32) {
        let side = (SIDE * 4) as i32;
        if (0..side).contains(&x) && (0..side).contains(&y) {
            let cell = Cell { x: (x / 4) as u8, y: (y / 4) as u8 };
            let tile = 1 << ((y % 4) * 4 + x % 4);
            self.painted[cell.index()] |= tile;
            if let Some(paint) = self.edge_impacts.get_mut(&cell) {
                paint.tiles &= !tile;
            }
            if let Some(paint) = self.retained_ground.get_mut(&cell) {
                paint.tiles &= !tile;
            }
            if let Some(marker) = self.markers.get_mut(&cell) {
                marker.tiles &= !tile;
            }
        }
    }

    /// Observe the camera.
    ///
    /// - `camera` The battlefield camera used for coordinate projection.
    pub fn observe_camera(&mut self, camera: Camera) {
        let dx = (camera.x - self.camera.x).clamp(-7, 7);
        let dy = (camera.y - self.camera.y).clamp(-7, 7);
        let intermediate = Camera {
            x: self.camera.x + dx,
            y: self.camera.y + dy,
        };
        for next in [intermediate, camera] {
            let x = next.x.div_euclid(8);
            let y = next.y.div_euclid(8);
            if next.x < self.camera.x {
                for row in y - 1..y + 31 {
                    self.paint(x - 1, row);
                    self.paint(x, row);
                }
            } else if next.x > self.camera.x {
                for row in y - 1..y + 31 {
                    self.paint(x + WIDTH as i32 / 8, row);
                }
            }
            if next.y != self.camera.y {
                let row = if next.y < self.camera.y {
                    y
                } else {
                    y + HEIGHT as i32 / 8
                };
                // The horizontal refresh spans well past the visible width.
                for column in x - 1..x + 62 {
                    self.paint(column, row);
                }
            }
            self.camera = next;
        }
    }

    /// Obtain the mask for the terrain coverage.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the mask.
    fn mask(&self, world: &World, cell: Cell) -> u16 {
        let tile = world.map.at(cell);
        if tile.overlay != self.full_shroud || world.hide_shroud {
            return u16::MAX;
        }
        // Mission setup repaints the marked cells and their four neighbors.
        // A fully shrouded cell untouched by a redraw or scroll is still
        // transparent. Its black background doesn't occlude a low sprite.
        if WorldMap::shroud_refresh_cells(cell).any(|n| world.map.at(n).revealed) {
            u16::MAX
        } else {
            self.painted[cell.index()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_impact_at_bottom_replaces_only_the_first_two_rows() {
        let cell = Cell { x: 5, y: 12 };
        let mut camera = Camera { x: 32, y: 12 * 32 - 215 };
        let mut coverage = TerrainCoverage::new(camera, 123);
        let mut redraw = EdgeImpactRedraw {
            cell,
            previous: (40, 0),
            replacement: (33, 0),
        };
        coverage.paint_edge_impact(false, camera, redraw);
        assert_eq!(coverage.edge_impacts[&cell].tiles, u16::MAX);
        assert_eq!(coverage.edge_impacts[&cell].replacement, [(33, 0); 2]);

        camera.y -= 1;
        redraw.replacement = (40, 0);
        coverage.paint_edge_impact(false, camera, redraw);
        assert_eq!(coverage.edge_impacts[&cell].tiles, u16::MAX);
        assert_eq!(coverage.edge_impacts[&cell].replacement, [(40, 0), (33, 0)]);

        coverage.clear_direct_paints();
        coverage.paint_edge_impact(false, camera, redraw);
        assert_eq!(coverage.edge_impacts[&cell].tiles, 0x00ff);
    }

    #[test]
    fn viewport_scroll_displaces_direct_paint_one_tile_at_a_time() {
        let assets = crate::test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut camera = Camera {
            x: 12 * 32,
            y: 20 * 32 - 216,
        };
        let mut coverage = TerrainCoverage::new(camera, assets.world_rules.fog[15]);
        coverage.paint_initial_yard_viewport((12, 14));
        let upper = Cell { x: 12, y: 15 };
        let bottom = Cell { x: 12, y: 20 };
        assert_eq!(coverage.painted[upper.index()], u16::MAX);
        assert_eq!(coverage.painted[bottom.index()], 0x00ff);
        let ground = world.map.at(bottom);
        let earlier = ground.ground + 1;
        let redraw = EdgeImpactRedraw {
            cell: bottom,
            previous: (earlier, ground.overlay),
            replacement: (56, 3),
        };
        coverage.paint_edge_impact(false, camera, redraw);
        coverage.retain_restored_ground(bottom, earlier, ground.ground, ground.overlay);
        coverage.observe_map_changes(&world, camera);
        let capture = TerrainSnapshot::capture_with_coverage(&world, camera, Some(&coverage));
        let pattern = capture.pattern(bottom).unwrap();
        assert_eq!(pattern.metatiles(0), (56, 3));
        assert_eq!(pattern.metatiles(8).0, earlier);
        assert_eq!(capture.cell(Cell { x: 44, y: 20 }), None);

        camera.x -= 8;
        coverage.observe_camera(camera);
        assert_eq!(coverage.camera, camera);
        coverage.paint(i32::from(bottom.x) * 4, i32::from(bottom.y) * 4);
        let snapshot = TerrainSnapshot::capture_with_coverage(&world, camera, Some(&coverage));
        let pattern = snapshot.pattern(bottom).unwrap();
        assert!(pattern.tile_is_painted(0));
        assert_eq!(pattern.metatiles(0).0, ground.ground);
        assert_eq!(pattern.metatiles(1), (56, 3));

        let mut variant = redraw;
        variant.previous.0 = ground.ground + 3;
        coverage.paint_edge_impact(false, camera, variant);
        coverage.observe_map_changes(&world, camera);
        assert!(!coverage.edge_impacts.contains_key(&bottom));

        camera.x += 32;
        camera.y -= 32;
        coverage.observe_camera(camera);
        camera.y += 48;
        coverage.observe_camera(camera);
        assert_eq!(coverage.camera, camera);

        let origin = Camera { x: 0, y: 0 };
        let mut edge = TerrainCoverage::new(Camera { x: 8, y: 0 }, assets.world_rules.fog[15]);
        edge.observe_camera(origin);
        assert_ne!(edge.painted[Cell { x: 0, y: 0 }.index()], 0);
        assert_eq!(edge.painted[Cell { x: 63, y: 63 }.index()], 0);
    }

    #[test]
    fn building_owner_marker_is_clipped_at_the_bottom_and_published_with_its_tiles() {
        use crate::world::scripts::GameRandom;

        let mut assets = crate::test_fixtures::assets();
        let owner = House::Atreides;
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let yard = Cell { x: 27, y: 24 };
        let marker = Cell {
            x: yard.x,
            y: yard.y + 1,
        };
        let building = world.map.at(yard).building.unwrap();
        let camera = Camera {
            x: 20 * 32,
            y: i32::from(marker.y) * 32 - 216,
        };
        let mut coverage = TerrainCoverage::new(camera, assets.world_rules.fog[15]);
        coverage.observe_map_changes(&world, camera);
        assert!(coverage.markers.is_empty());
        world
            .tick_building_visual(
                &assets,
                building,
                95,
                camera.viewport(),
                &mut GameRandom::new([38, 71, 231]),
            )
            .unwrap();
        coverage.observe_map_changes(&world, camera);
        assert_eq!(coverage.markers[&marker].tiles, MARKER_TOP);
        let mut snapshot = TerrainSnapshot::capture_with_coverage(&world, camera, Some(&coverage));
        let pattern = snapshot.pattern(marker).unwrap();
        assert_eq!(
            pattern.overlay_tile(&assets, 8, TileRef(3)),
            assets.world_rules.building_marker_tiles[owner.id()][0]
        );
        assert_eq!(pattern.overlay_tile(&assets, 12, TileRef(3)), TileRef(3));

        assets.world_rules.building_marker_tiles[owner.id()][0] = TileRef(OWNER_MARKER_RADAR_TILE);
        snapshot.capture_marker_radar(&assets, &world);
        assert!(
            snapshot.marker_radar().is_none(),
            "the generated radar bank uses separate tile IDs" // coverage-exclude: This diagnostic runs only when the test fails.
        );
        assert_eq!(snapshot.marker_image(), world.map.building_marker_image());
        let centered = Camera { x: camera.x, y: i32::from(marker.y) * 32 - 96 };
        let mut snapshot = TerrainSnapshot::capture(&world, centered);
        let x = usize::from(marker.x) - snapshot.origin.0;
        let y = usize::from(marker.y) - snapshot.origin.1;
        snapshot.cells[y * snapshot.size.0 + x].marker = Some((owner, MARKER_TOP));
        let render = super::super::render::terrain_snapshot_projection;
        let error = render(&assets, &snapshot).err().unwrap();
        assert!(error.to_string().contains("missing owner marker radar tile"));
        snapshot.marker_radar = Some([0x23; 32]);
        assert!(render(&assets, &snapshot).is_ok());
        assets.world_rules.building_marker_tiles[owner.id()][0] = TileRef(1785);
        snapshot.set_periodic_banks([None, None, None, None]);
        assert!(render(&assets, &snapshot).is_ok());

        let far_camera = Camera { x: 0, y: 0 };
        let mut far = TerrainCoverage::new(far_camera, assets.world_rules.fog[15]);
        far.observe_map_changes(&world, far_camera);
        assert!(far.markers.is_empty());
        coverage.paint(i32::from(marker.x) * 4, i32::from(marker.y) * 4 + 2);
        assert_eq!(coverage.markers[&marker].tiles, 1 << 9);

        let previous_revision = coverage.marker_revision;
        let windtrap = world.map.building_at(Cell { x: 30, y: 27 }).unwrap();
        world
            .tick_building_visual(
                &assets,
                windtrap,
                95,
                camera.viewport(),
                &mut GameRandom::new([79, 194, 188]),
            )
            .unwrap();
        coverage.observe_map_changes(&world, camera);
        assert!(coverage.marker_revision > previous_revision);
        assert_eq!(coverage.markers[&marker].tiles, 1 << 9);
    }

    #[test]
    fn snapshot_uses_retained_radar_and_dust_images() {
        let assets = crate::test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let atlas = &assets.battlefield.atlas;
        let mut snapshot = TerrainSnapshot::capture(&world, Camera::new(&world));

        snapshot.set_marker_radar(&atlas.terrain);
        assert_eq!(snapshot.marker_radar(), None);
        snapshot.marker_radar = atlas.terrain.tile(OWNER_MARKER_RADAR_TILE - 1).copied();
        snapshot.set_marker_radar(&atlas.terrain);
        assert_eq!(
            snapshot.marker_radar(),
            atlas.terrain.tile(OWNER_MARKER_RADAR_TILE)
        );

        snapshot.phases[0] = None;
        assert!(snapshot.dust_image_absent());
        snapshot.phases[0] = Some(2);
        assert!(!snapshot.dust_image_absent());
        snapshot.set_periodic_banks([None, None, None, None]);
        assert!(snapshot.dust_image_absent());
        snapshot.set_periodic_banks([Some(Arc::new(atlas.terrain.clone())), None, None, None]);
        assert!(!snapshot.dust_image_absent());
    }
}

/// The terrain pattern used by the terrain module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TerrainPattern {
    /// The ground stored for this terrain pattern.
    pub ground: u16,
    /// The overlay stored for this terrain pattern.
    pub overlay: u8,
    /// The painted stored for this terrain pattern.
    painted: u16,
    /// The marker associated with this terrain pattern, when present.
    marker: Option<(House, u16)>,
    /// The edge impact associated with this terrain pattern, when present.
    edge_impact: Option<EdgeImpactPaint>,
    /// The retained ground associated with this terrain pattern, when present.
    retained_ground: Option<RetainedGround>,
}

impl TerrainPattern {
    /// An untouched portion of the plane is transparent, even when the
    /// underlying map cell already has a shroud metatile assigned.
    ///
    /// - `tile` The tile index or descriptor to inspect or draw.
    ///
    /// Returns whether the tile is painted test or action succeeded.
    pub fn tile_is_painted(self, tile: usize) -> bool {
        let impact_tiles = self.edge_impact.map_or(0, |paint| paint.tiles);
        (self.painted | impact_tiles) & (1 << tile) != 0
    }

    /// Obtain the metatiles for the terrain pattern.
    ///
    /// - `tile` The tile index or descriptor to inspect or draw.
    ///
    /// Returns the metatiles values in the order shown by the signature.
    pub fn metatiles(self, tile: usize) -> (u16, u8) {
        let ground = self.retained_ground.filter(|paint| paint.tiles & (1 << tile) != 0)
            .map_or(self.ground, |paint| paint.previous);
        self.edge_impact.filter(|paint| paint.tiles & (1 << tile) != 0)
            .map_or((ground, self.overlay), |paint| paint.replacement[tile / 8])
    }

    /// Obtain the overlay tile for the terrain pattern.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `tile` The tile index or descriptor to inspect or draw.
    /// - `fallback` The fallback used by this operation.
    ///
    /// Returns the overlay tile.
    pub fn overlay_tile(self, assets: &GameAssets, tile: usize, fallback: TileRef) -> TileRef {
        if let Some((owner, mask)) = self.marker {
            if mask & (1 << tile) != 0 {
                let index = (tile - 8) / 4 * 2 + tile % 4;
                return assets.world_rules.building_marker_tiles[owner.id()][index];
            }
        }
        fallback
    }
}

/// Only visible metatile identities are retained, not a second world,
/// a device tile map or a pre-rendered image. Both layers share one
/// published animation-bank state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainSnapshot {
    /// Extra view coverage captured at the same observation as the Classic plane.
    pub(super) expanded:Option<super::view::Capture>,
    /// The battlefield camera used for coordinate projection.
    pub camera: Camera,
    /// The origin relative to which coordinates are interpreted.
    origin: (usize, usize),
    /// The size stored for this terrain snapshot.
    size: (usize, usize),
    /// The cells stored for this terrain snapshot.
    cells: Vec<TerrainPattern>,
    /// The phases stored for this terrain snapshot.
    phases: [Option<usize>; 2],
    /// The marker frame stored for this terrain snapshot.
    marker_frame: usize,
    /// The marker image associated with this terrain snapshot, when present.
    marker_image: Option<usize>,
    /// The marker radar associated with this terrain snapshot, when present.
    marker_radar: Option<[u8; 32]>,
    /// The periodic banks associated with this terrain snapshot, when present.
    periodic_banks: Option<[Option<Arc<TileChunk>>; 4]>,
}

impl TerrainSnapshot {
    /// Leave alternating tiles in one interior cell unpainted for GPU tests.
    #[cfg(feature = "test-support")]
    pub fn audit_partial_cell(&mut self) {
        self.cells[self.size.0 + 1].painted =
            (0..16).filter(|i| (i / 4 + i % 4) % 2 == 0)
                .fold(0, |mask, i| mask | (1 << i));
    }


    /// Obtain the capture for the terrain snapshot.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    ///
    /// Returns the constructed terrain snapshot.
    pub fn capture(world: &World, camera: Camera) -> Self {
        Self::capture_with_coverage(world, camera, None)
    }

    /// Capture the with coverage.
    ///
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `coverage` The coverage, if supplied.
    ///
    /// Returns the constructed terrain snapshot.
    pub(super) fn capture_with_coverage(
        world: &World,
        camera: Camera,
        coverage: Option<&TerrainCoverage>,
    ) -> Self {
        Self::capture_view(world,camera,coverage,None)
    }

    /// Capture the union without extending the simulation's strip history.
    ///
    /// - `world` Published world observation.
    /// - `camera` Logical origin.
    /// - `coverage` Classic retained plane.
    /// - `expanded` Additional world coverage requested by the host.
    ///
    /// Returns terrain carrying the logical camera and optional extra cells.
    pub(super) fn capture_view(world:&World,camera:Camera,coverage:Option<&TerrainCoverage>,expanded:Option<super::view::Capture>)->Self{
        let span = |pixel: i32, extent: usize| {
            let first = pixel.div_euclid(32).clamp(0, SIDE as i32) as usize;
            let last = pixel.saturating_add(extent as i32 - 1).div_euclid(32)
                .saturating_add(1).clamp(0, SIDE as i32) as usize;
            (first, last)
        };
        let (x0, x1) = span(camera.x, WIDTH);
        let (y0, y1) = span(camera.y, HEIGHT);
        let classic=(x0..x1,y0..y1);
        let (x0,y0,x1,y1)=if let Some(rect)=expanded{
            let first=|n:i32|n.clamp(0,2048) as usize/32;
            let last=|n:i32|(n.clamp(0,2048) as usize).div_ceil(32);
            (x0.min(first(rect.start.0)),y0.min(first(rect.start.1)),
             x1.max(last(rect.end.0)),y1.max(last(rect.end.1)))
        }else{(x0,y0,x1,y1)};
        let mut cells = Vec::with_capacity((x1 - x0) * (y1 - y0));
        for y in y0..y1 {
            for x in x0..x1 {
                let cell = Cell { x: x as u8, y: y as u8 };
                let tile = world.map.at(cell);
                let coverage=coverage.filter(|_|classic.0.contains(&x)&&classic.1.contains(&y));
                cells.push(TerrainPattern {
                    ground: tile.ground,
                    overlay: BattlefieldAssets::displayed_overlay(tile.overlay, world.hide_shroud),
                    painted: coverage.map_or(u16::MAX, |coverage| coverage.mask(world, cell)),
                    marker: coverage.and_then(|coverage| coverage.markers.get(&cell))
                        .map(|marker| (marker.stamp.owner, marker.tiles)),
                    edge_impact: coverage.and_then(|coverage| coverage.edge_impacts.get(&cell).copied()),
                    retained_ground: coverage.and_then(|coverage| coverage.retained_ground.get(&cell).copied()),
                });
            }
        }
        Self {
            camera,
            expanded,
            origin: (x0, y0),
            size: (x1 - x0, y1 - y0),
            cells,
            phases: world.map.periodic_tile_phases(),
            marker_frame: world.map.building_marker_frame(),
            marker_image: world.map.building_marker_image(),
            marker_radar: None,
            periodic_banks: None,
        }
    }

    /// Capture the marker radar.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    pub(super) fn capture_marker_radar(&mut self, assets: &GameAssets, world: &World) {
        if self.cells.iter().any(|cell| {
            cell.overlay_tile(assets, 8, TileRef(0)).id() == OWNER_MARKER_RADAR_TILE
        }) {
            self.marker_radar = super::descriptors::radar_graphic(assets, world)
                .tile(OWNER_MARKER_RADAR_TILE)
                .copied();
        }
    }

    /// Obtain the marker radar for the terrain snapshot.
    ///
    /// Returns the marker radar if it is available.
    pub(super) fn marker_radar(&self) -> Option<&[u8; 32]> {
        self.marker_radar.as_ref()
    }

    /// Set the marker radar.
    ///
    /// - `graphic` The graphic used by this operation.
    pub(super) fn set_marker_radar(&mut self, graphic: &TileChunk) {
        if self.marker_radar.is_some() {
            self.marker_radar = graphic.tile(OWNER_MARKER_RADAR_TILE).copied();
        }
    }

    /// Set the periodic banks.
    ///
    /// - `banks` The banks used by this operation.
    pub(super) fn set_periodic_banks(&mut self, banks: [Option<Arc<TileChunk>>; 4]) {
        self.periodic_banks = Some(banks);
    }

    /// Obtain the tile for the terrain snapshot.
    ///
    /// - `atlas` The atlas used by this operation.
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the tile if it is available.
    pub(super) fn tile<'a>(&'a self, atlas: &'a Atlas, id: u16) -> Option<&'a [u8; TILE_BYTES]> {
        if let Some(banks) = &self.periodic_banks {
            banks.iter().flatten().find_map(|bank| bank.tile(id))
                .or_else(|| atlas.map_tile(id, [None; 2], self.marker_image))
        } else {
            atlas.map_tile(id, self.phases, self.marker_image)
        }
    }

    /// Check the dust image absent condition for the terrain snapshot.
    ///
    /// Returns whether the dust image absent test or action succeeded.
    pub(super) fn dust_image_absent(&self) -> bool {
        self.periodic_banks.as_ref().map_or(self.phases[0].is_none(), |banks| banks[0].is_none())
    }

    /// Ground and already-selected overlay pattern at a captured world cell.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the cell if it is available.
    pub fn cell(&self, cell: Cell) -> Option<(u16, u8)> {
        self.pattern(cell).map(|pattern| (pattern.ground, pattern.overlay))
    }

    /// Obtain the pattern for the terrain snapshot.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the pattern if it is available.
    pub(super) fn pattern(&self, cell: Cell) -> Option<TerrainPattern> {
        let x = usize::from(cell.x).checked_sub(self.origin.0)?;
        let y = usize::from(cell.y).checked_sub(self.origin.1)?;
        if x >= self.size.0 || y >= self.size.1 {
            return None;
        }
        self.cells.get(y * self.size.0 + x).copied()
    }

    /// Read the phases recorded in the terrain snapshot.
    ///
    /// Returns the phases values in the order shown by the signature.
    pub fn phases(&self) -> [Option<usize>; 2] {
        self.phases
    }

    /// Read the marker frame recorded in the terrain snapshot.
    ///
    /// Returns the marker frame.
    pub fn marker_frame(&self) -> usize {
        self.marker_frame
    }

    /// Read the marker image recorded in the terrain snapshot.
    ///
    /// Returns the marker image if it is available.
    pub fn marker_image(&self) -> Option<usize> {
        self.marker_image
    }

    /// Obtain the pixel buffer for the terrain snapshot.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
    pub fn raster(&self, assets: &GameAssets) -> Result<Raster> {
        Ok(super::terrain_snapshot_projection(assets, self)?.raster)
    }
}
