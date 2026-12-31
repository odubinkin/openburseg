//! Current terrain cells and image-bank phases captured at publication.
use super::{Camera, Raster};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{Atlas, BattlefieldAssets, TileChunk, TileRef, TILE_BYTES},
    mission::{Cell, House},
    world::{map::SIDE, World},
};
use std::{collections::BTreeMap, sync::Arc};

/// Owner marker radar tile used by terrain.
pub(super) const OWNER_MARKER_RADAR_TILE: u16 = 1727;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::live::{HEIGHT, WIDTH};

    #[test]
    fn a_shrouded_world_pixel_keeps_its_color_and_priority_across_every_classic_edge() {
        use crate::presentation::live::view::Capture;
        let mut assets = crate::test_fixtures::assets();
        let fog = assets.world_rules.fog;
        let cell = Cell { x: 31, y: 31 };
        let (x, y) = (i32::from(cell.x) * 32, i32::from(cell.y) * 32);
        let crop = Capture {
            start: (x, y),
            end: (x + 32, y + 32),
        };
        let inside = Camera {
            x: x - 16,
            y: y - 16,
        };
        let outside = [
            Camera {
                x: x + 32,
                ..inside
            },
            Camera {
                x: x - WIDTH as i32,
                ..inside
            },
            Camera {
                y: y + 32,
                ..inside
            },
            Camera {
                y: y - HEIGHT as i32,
                ..inside
            },
        ];
        for region in [
            crate::mission::Region::Full,
            crate::mission::Region::Centered,
        ] {
            for overlay in [fog[15], fog[3]] {
                assets.world_rules.fog[15] = overlay;
                let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
                world.map.region = region;
                assert_eq!(world.map.at(cell).overlay, overlay);
                let capture =
                    |camera| TerrainSnapshot::capture_view(&assets, &world, camera, Some(crop));
                let baseline = capture(outside[0]);
                let paint = |snapshot: &TerrainSnapshot| snapshot.raster(&assets).unwrap();
                let reference = paint(&baseline);
                for camera in outside.into_iter().chain([inside]).rev().chain([inside]) {
                    let snapshot = capture(camera);
                    assert_eq!(
                        snapshot.cell(cell),
                        Some((world.map.at(cell).ground, overlay))
                    );
                    let actual = paint(&snapshot);
                    assert!(
                        reference == actual,
                        "shroud color changed at the Classic edge"
                    );
                }
            }
        }
    }

    #[test]
    fn snapshot_uses_retained_radar_and_dust_images() {
        let assets = crate::test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let atlas = &assets.battlefield.atlas;
        let mut snapshot = TerrainSnapshot::capture(&assets, &world, Camera::new(&world));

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

    #[test]
    fn the_complete_owner_marker_survives_clipping_and_save_restore() {
        use crate::{
            presentation::live::{navigation::Navigation, view::Capture},
            save::Snapshot,
            world::{control::Control, scheduler::MissionSimulation, scripts::GameRandom},
        };

        let mut assets = crate::test_fixtures::mission_return_assets();
        let owner = House::Atreides;
        assets
            .live
            .relocate_synthetic_radar(OWNER_MARKER_RADAR_TILE - 15);
        assets.world_rules.building_marker_tiles[owner.id()][3] =
            TileRef(0x8000 | OWNER_MARKER_RADAR_TILE);
        let radar_ink: [u8; 32] = std::array::from_fn(|i| {
            let row = assets.radar.initial_row(owner, 24 + i / 4);
            let x = 24 + i % 4 * 2;
            row[x] << 4 | row[x + 1]
        });
        let mut world = World::from_assets(&assets, owner, 5).unwrap();
        let yard = Cell { x: 27, y: 24 };
        let marker = Cell {
            x: yard.x,
            y: yard.y + 1,
        };
        let (x, y) = (i32::from(marker.x) * 32, i32::from(marker.y) * 32);
        let building = world.map.building_at(yard).unwrap();
        let camera = Camera {
            x: x - 96,
            y: y - 215,
        };
        let mut random = GameRandom::new([38, 71, 231]);
        world
            .tick_building_visual(&assets, building, 95, camera.viewport(), &mut random)
            .unwrap();
        let crop = Capture {
            start: (x, y),
            end: (x + 32, y + 32),
        };
        let compare = |world: &World, camera: Camera| {
            let terrain = TerrainSnapshot::capture_view(&assets, world, camera, Some(crop));
            let pattern = terrain.pattern(marker).unwrap();
            assert_eq!(pattern.marker, Some(owner));
            assert!(
                terrain.marker_radar() == Some(&radar_ink),
                "missing lower-right marker source"
            );
            for (slot, tile) in [8, 9, 12, 13].into_iter().enumerate() {
                assert_eq!(
                    pattern.overlay_tile(&assets, tile, TileRef(0)),
                    assets.world_rules.building_marker_tiles[owner.id()][slot]
                );
            }
        };
        for other in [
            camera,
            Camera {
                x: x + 32,
                ..camera
            },
            Camera {
                x: x - WIDTH as i32,
                ..camera
            },
            Camera {
                y: y + 32,
                ..camera
            },
            Camera {
                y: y - HEIGHT as i32,
                ..camera
            },
        ] {
            compare(&world, other);
        }
        let save = Snapshot {
            simulation: MissionSimulation::new(world, random, 0, u64::MAX),
            control: Control::default(),
            camera,
            navigation: Navigation::new((0, 0)),
            tick: 0,
            selection: 0,
        };
        let restored = Snapshot::decode(&assets, &save.encode(0).unwrap()).unwrap();
        world = restored.simulation.world().clone();
        compare(&world, camera);
        world.demolish_building(&assets, building).unwrap();
        assert_eq!(
            TerrainSnapshot::capture_view(&assets, &world, camera, Some(crop))
                .pattern(marker)
                .unwrap()
                .marker,
            None
        );
    }

    #[test]
    fn retained_ground_detects_cell_edits_and_bank_changes_without_camera_motion() {
        use crate::presentation::live::view::Capture;
        let mut assets = crate::test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let camera = Camera { x: 640, y: 640 };
        let bounds = Capture::logical(camera);
        let mut old = TerrainSnapshot::capture(&assets, &world, camera);
        for pattern in &mut old.cells {
            pattern.ground = 0;
            pattern.overlay = 0;
            pattern.marker = None;
        }
        old.cells[0].overlay = 1;
        assets.battlefield.metatiles[1][0] = TileRef(1785);
        assets.battlefield.metatiles[1][1] = TileRef(OWNER_MARKER_RADAR_TILE);
        old.phases = [None; 2];
        old.marker_radar = Some([0; 32]);
        let mut next = old.clone();
        let changes = |snapshot: &TerrainSnapshot| {
            let mut positions = Vec::new();
            snapshot
                .ground_changes(&assets, Some(bounds), Some((&old, bounds)), |g| {
                    positions.push(g.position)
                })
                .unwrap();
            positions
        };
        assert!(changes(&next).is_empty());
        next.phases[0] = Some(1);
        next.marker_radar = Some([0xff; 32]);
        assert_eq!(changes(&next), [(0, 0), (8, 0)]);
        next.cells[1].overlay = 2;
        let dirty = changes(&next);
        assert_eq!(dirty.len(), 18);
        assert!(dirty.contains(&(56, 24)));
    }

    #[test]
    fn periodic_banks_keep_their_cycle_and_pinned_pixels() {
        use crate::presentation::live::{navigation::Navigation, MissionFrames};
        use crate::world::control::Control;
        let assets = crate::test_fixtures::mission_return_assets();
        let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let camera = Camera::new(&world);
        let nav = Navigation::new((64, 64));
        let mut frames = MissionFrames::default();
        frames.seed_battlefield(&assets, &world, camera, &Control::default(), &nav, 215, 0);
        let mut phases = Vec::new();
        let mut previous = None;
        let mut pinned = None;
        for tick in 1..=45 {
            world.advance_visual_animations(&assets, 1);
            frames.observe_battlefield(&assets, &mut world, 215);
            frames.prepare_observed_battlefield(
                &assets,
                &mut world,
                camera,
                &Control::default(),
                &nav,
                215,
                tick,
            );
            let scene = frames.scene(0).unwrap();
            let phase = scene.terrain().phases();
            if previous != Some(phase) {
                phases.push(phase);
                previous = Some(phase);
            }
            if tick == 1 {
                let bytes = scene.terrain().raster(&assets).unwrap().picture;
                pinned = Some((scene, bytes));
            }
        }
        assert_eq!(
            &phases[..4],
            &[[Some(2); 2], [Some(1); 2], [Some(0); 2], [Some(2); 2]]
        );
        let (pinned, bytes) = pinned.unwrap();
        for _ in 0..2 {
            assert!(pinned.terrain().raster(&assets).unwrap().picture == bytes);
        }
    }
}

/// The terrain pattern used by the terrain module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TerrainPattern {
    /// The ground stored for this terrain pattern.
    pub ground: u16,
    /// The overlay stored for this terrain pattern.
    pub overlay: u8,
    /// Accepted ownership marker at this cell, using its full two-by-two pattern.
    marker: Option<House>,
    /// Audit-only holes used to compare reused and rebuilt targets.
    #[cfg(feature = "test-support")]
    painted: u16,
}

impl TerrainPattern {
    /// Determine whether a tile is present in the captured plane.
    /// - `tile` Index in the cell's four-by-four pattern.
    ///
    /// Returns false only for holes deliberately constructed by the audit.
    pub fn tile_is_painted(self, tile: usize) -> bool {
        #[cfg(feature = "test-support")]
        {
            self.painted & (1 << tile) != 0
        }
        #[cfg(not(feature = "test-support"))]
        {
            let _ = tile;
            true
        }
    }

    /// Obtain the overlay tile for the terrain pattern.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `tile` The tile index or descriptor to inspect or draw.
    /// - `fallback` The fallback used by this operation.
    ///
    /// Returns the overlay tile.
    pub fn overlay_tile(self, assets: &GameAssets, tile: usize, fallback: TileRef) -> TileRef {
        if let Some(owner) = self.marker {
            if matches!(tile, 8 | 9 | 12 | 13) {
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
    pub(super) expanded: Option<super::view::Capture>,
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
    /// Can a fixed world view retain its pixels when only the Classic camera moved?
    /// Both captures must contain identical world cells and source images.
    ///
    /// - `previous` Last rendered snapshot.
    ///
    /// Returns whether the captured ground can be reused.
    pub fn same_ground(&self, previous: &Self) -> bool {
        self.expanded == previous.expanded
            && self.origin == previous.origin
            && self.size == previous.size
            && self.cells == previous.cells
            && self.same_sources(previous)
    }

    /// Audit holes require clearing the destination even for an exposed strip.
    ///
    /// Returns whether any cell has an unpainted tile.
    #[cfg(feature = "test-support")]
    pub fn has_unpainted_tiles(&self) -> bool {
        self.cells.iter().any(|cell| cell.painted != u16::MAX)
    }

    /// Compare animation and marker sources.
    ///
    /// - `previous` Snapshot supplying the retained pixels.
    ///
    /// Returns whether all changing tile sources match.
    pub(super) fn same_sources(&self, previous: &Self) -> bool {
        self.phases == previous.phases
            && self.marker_frame == previous.marker_frame
            && self.marker_image == previous.marker_image
            && self.marker_radar == previous.marker_radar
            && self.periodic_banks == previous.periodic_banks
    }

    /// Bytes reserved by the retained terrain cell vector for the audit.
    ///
    /// Returns the vector capacity multiplied by the size of a retained cell.
    #[cfg(feature = "test-support")]
    pub fn audit_cell_bytes(&self) -> usize {
        self.cells.capacity() * std::mem::size_of::<TerrainPattern>()
    }

    /// Leave alternating tiles in one interior cell unpainted for GPU tests.
    #[cfg(feature = "test-support")]
    pub fn audit_partial_cell(&mut self) {
        self.cells[self.size.0 + 1].painted = (0..16)
            .filter(|i| (i / 4 + i % 4) % 2 == 0)
            .fold(0, |mask, i| mask | (1 << i));
    }

    /// Capture the logical viewport from the current visual state.
    ///
    /// - `assets` Current marker and tile resources.
    /// - `world` Mission state at the observation boundary.
    /// - `camera` Published Classic camera.
    ///
    /// Returns the resolved terrain for the logical viewport.
    pub fn capture(assets: &GameAssets, world: &World, camera: Camera) -> Self {
        Self::capture_view(assets, world, camera, None)
    }

    /// Capture the union of the Classic and optional Extended rectangles.
    ///
    /// - `assets` Current marker and tile resources.
    /// - `world` Mission state at the observation boundary.
    /// - `camera` Published Classic camera.
    /// - `expanded` Additional world-pixel coverage requested by the host.
    ///
    /// Returns one immutable terrain snapshot for both views.
    pub(super) fn capture_view(
        assets: &GameAssets,
        world: &World,
        camera: Camera,
        expanded: Option<super::view::Capture>,
    ) -> Self {
        let logical = super::view::Capture::logical(camera);
        let capture = expanded.map_or(logical, |requested| logical.union(requested));
        let first = |p: i32| p.clamp(0, SIDE as i32 * 32) as usize / 32;
        let last = |p: i32| (p.clamp(0, SIDE as i32 * 32) as usize).div_ceil(32);
        let (x0, y0) = (first(capture.start.0), first(capture.start.1));
        let (x1, y1) = (last(capture.end.0), last(capture.end.1));
        let markers: BTreeMap<_, _> = world.visible_owner_markers(assets).collect();
        let mut cells = Vec::with_capacity((x1 - x0) * (y1 - y0));
        for y in y0..y1 {
            for x in x0..x1 {
                let cell = Cell {
                    x: x as u8,
                    y: y as u8,
                };
                let tile = world.map.at(cell);
                let marker = markers.get(&cell).copied();
                let overlay = if marker.is_none() && world.map.owner_marker_stamp(cell).is_some() {
                    0
                } else {
                    BattlefieldAssets::displayed_overlay(tile.overlay, world.hide_shroud)
                };
                cells.push(TerrainPattern {
                    ground: tile.ground,
                    overlay,
                    marker,
                    #[cfg(feature = "test-support")]
                    painted: u16::MAX,
                });
            }
        }
        let mut terrain = Self {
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
        };
        terrain.capture_marker_radar(assets, world);
        terrain
    }

    /// Capture the marker radar.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    pub(super) fn capture_marker_radar(&mut self, assets: &GameAssets, world: &World) {
        let uses_radar = |owner: House| {
            assets.world_rules.building_marker_tiles[owner.id()]
                .iter()
                .any(|tile| tile.id() == OWNER_MARKER_RADAR_TILE)
        };
        if self
            .cells
            .iter()
            .filter_map(|cell| cell.marker)
            .any(uses_radar)
        {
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
            banks
                .iter()
                .flatten()
                .find_map(|bank| bank.tile(id))
                .or_else(|| atlas.map_tile(id, [None; 2], self.marker_image))
        } else {
            atlas.map_tile(id, self.phases, self.marker_image)
        }
    }

    /// Check the dust image absent condition for the terrain snapshot.
    ///
    /// Returns whether the dust image absent test or action succeeded.
    pub(super) fn dust_image_absent(&self) -> bool {
        self.periodic_banks
            .as_ref()
            .map_or(self.phases[0].is_none(), |banks| banks[0].is_none())
    }

    /// Ground and already-selected overlay pattern at a captured world cell.
    ///
    /// - `cell` The map cell to inspect or update.
    ///
    /// Returns the cell if it is available.
    pub fn cell(&self, cell: Cell) -> Option<(u16, u8)> {
        self.pattern(cell)
            .map(|pattern| (pattern.ground, pattern.overlay))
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
        use crate::presentation::retained::Stamp;
        let mut out = Raster::new(320, 224);
        let list = out.record(&assets.battlefield.atlas.palette);
        list.backdrop = false;
        let shift = self.expanded.map_or((0, 0), |r| {
            (self.camera.x - r.start.0, self.camera.y - r.start.1)
        });
        self.ground(assets, |tile| {
            let at = (tile.position.0 + shift.0, tile.position.1 + shift.1);
            list.covered.push(at);
            for source in [Some(tile.base), tile.overlay].into_iter().flatten() {
                list.planes.push(Stamp {
                    at,
                    tile: source.attributes,
                    pixels: *source.pixels,
                });
            }
        })?;
        if let Some(r) = self.expanded {
            out.width = (r.end.0 - r.start.0) as u16;
            out.height = (r.end.1 - r.start.1) as u16;
        }
        Ok(out)
    }
}
