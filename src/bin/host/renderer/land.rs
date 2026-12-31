//! Retained terrain projection. Equal-priority overlays are submitted last.
use super::device::{Atlas, Region, Surface, PAGES};
use macroquad::prelude::{vec2, vec4, Material, Vec4};
use openburseg::{
    assets::GameAssets,
    battlefield::TileChunk,
    presentation::live::{
        scene::Tile,
        view::{Capture, View},
        TerrainSnapshot,
    },
};

/// Positions within a layer never overlap. Group by texture page while
/// keeping every opaque backdrop ahead of its transparent foreground.
type Layer = [Vec<(Region, (i32, i32))>; PAGES];

/// A world tile always maps to the same physical 8x8 slot. At integral
/// magnification the existing target has space for both partially visible
/// edges. Store one texel per source pixel and magnify only at resolve.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Ring {
    /// World pixel rectangle covered by this capture.
    bounds: Capture,
    /// Physical target dimensions in texels.
    size: (i32, i32),
}

impl Ring {
    /// Check that a wrapped capture fits at integral magnification.
    ///
    /// - `view` Requested world projection.
    /// - `size` Available target dimensions.
    ///
    /// Returns the mapping or None when a full redraw is required.
    pub(super) fn new(view: View, size: (u32, u32)) -> Option<Self> {
        let bounds = view.capture();
        let (w, h) = (bounds.end.0 - bounds.start.0, bounds.end.1 - bounds.start.1);
        let size = (size.0 as i32, size.1 as i32);
        if view.origin != (bounds.start.0 as f64, bounds.start.1 as f64)
            || (view.size.0 / view.scale, view.size.1 / view.scale) != (w as f64, h as f64)
            || w <= 0
            || h <= 0
            || size.0 % 8 != 0
            || size.1 % 8 != 0
            || size.0 % w != 0
            || size.1 % h != 0
            || size.0 / w != size.1 / h
            || size.0 < w + 7
            || size.1 < h + 7
        {
            return None;
        }
        Some(Self { bounds, size })
    }

    /// Jumps and scale changes start a fresh pass even at equal target sizes.
    ///
    /// - `old` Mapping used by the previous capture.
    ///
    /// Returns whether both views share pixels at the same scale.
    fn overlaps(self, old: Self) -> bool {
        let (a, b) = (self.bounds, old.bounds);
        self.size == old.size
            && a.end.0 - a.start.0 == b.end.0 - b.start.0
            && a.end.1 - a.start.1 == b.end.1 - b.start.1
            && a.start.0 < b.end.0
            && b.start.0 < a.end.0
            && a.start.1 < b.end.1
            && b.start.1 < a.end.1
    }

    /// Wrap a world pixel into the target.
    ///
    /// - `x` Horizontal world coordinate.
    /// - `y` Vertical world coordinate.
    ///
    /// Returns the physical texel coordinates.
    fn slot(self, x: i32, y: i32) -> (i32, i32) {
        (x.rem_euclid(self.size.0), y.rem_euclid(self.size.1))
    }

    /// Normalize the capture for shader sampling.
    ///
    /// Returns its scale followed by the wrapped origin.
    fn uv(self) -> Vec4 {
        let (x, y) = self.bounds.start;
        let (u, v) = self.slot(x, y);
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        vec4(
            (self.bounds.end.0 - x) as f32 / w,
            (self.bounds.end.1 - y) as f32 / h,
            u as f32 / w,
            v as f32 / h,
        )
    }
}

/// Cache only within a single immutable snapshot traversal. The same tile ID
/// may resolve to different storage for an animated bank or a marker.
struct Opacity<'a> {
    /// Last resolved pixels and classification for each 11-bit tile ID.
    slots: [Option<(&'a [u8; 32], bool)>; 2048],
}

impl<'a> Opacity<'a> {
    /// Both packed pixels must contain ink for every byte of the tile.
    ///
    /// - `tile` Packed source pixels and tile attributes.
    ///
    /// Returns whether every pixel is opaque.
    fn opaque(&mut self, tile: Tile<'a>) -> bool {
        let id = usize::from(tile.attributes.id());
        if let Some((source, opaque)) = self.slots[id] {
            if std::ptr::eq(source, tile.pixels) {
                return opaque;
            }
        }
        let opaque = tile.pixels.iter().all(|&byte| byte > 15 && byte & 15 != 0);
        self.slots[id] = Some((tile.pixels, opaque));
        opaque
    }
}

/// Resolve only the immutable source bank by ID. Periodic banks, radar and
/// marker images with the same ID still use the content lookup.
///
/// - `tile` Requested terrain graphic.
/// - `bank` Immutable source tiles.
/// - `regions` Resolved atlas entries for this batch.
/// - `resolve` Lookup for uncached pixels.
///
/// Returns the atlas region with current attributes or a lookup error.
fn terrain_region(
    tile: Tile<'_>,
    bank: &TileChunk,
    regions: &mut [Option<Region>; 2048],
    resolve: impl FnOnce(Tile<'_>) -> Result<Region, &'static str>,
) -> Result<Region, &'static str> {
    let id = tile.attributes.id();
    if !bank
        .tile(id)
        .is_some_and(|pixels| std::ptr::eq(pixels, tile.pixels))
    {
        return resolve(tile);
    }
    let slot = &mut regions[usize::from(id)];
    if let Some(region) = slot {
        let mut reused = region.clone();
        reused.attributes = tile.attributes;
        return Ok(reused);
    }
    let region = resolve(tile)?;
    *slot = Some(region.clone());
    Ok(region)
}

/// Resolve priority first. A foreground with no transparent ink covers the
/// entire backdrop even after flipping. Equal priorities favor the overlay.
///
/// - `base` Ground tile.
/// - `overlay` Optional second tile.
/// - `opaque` Test for complete coverage.
///
/// Returns tiles in draw order with hidden tiles omitted.
fn layers<'a>(
    base: Tile<'a>,
    overlay: Option<Tile<'a>>,
    opaque: impl FnOnce(Tile<'a>) -> bool,
) -> (Tile<'a>, Option<Tile<'a>>) {
    let Some(over) = overlay.filter(|tile| *tile.pixels != [0; 32]) else {
        return (base, None);
    };
    let (back, front) = if base.attributes.priority() && !over.attributes.priority() {
        (over, base)
    } else {
        (base, over)
    };
    if opaque(front) {
        (front, None)
    } else {
        (back, Some(front))
    }
}

/// Reusable index and priority target, owned by one device generation.
pub struct Land {
    /// Packed output of the last complete pass.
    pub surface: Surface,
    /// Content key independent of palette and host refresh count.
    last: Option<TerrainSnapshot>,
    /// Addressing used by the last successful pass.
    ring: Option<Ring>,
    /// Also key the fallback batch when a projection change clears Battle.last.
    generation: Option<u64>,
    /// Resident handles retained until a new observation replaces them.
    tiles: [Layer; 2],
    /// Resolve the next publication before dropping the previous handles.
    pending: [Layer; 2],
    /// The target must be redrawn after a resize or projection change.
    dirty: bool,
    /// Disable submission culling for the independent full redraw.
    #[cfg(feature = "test-support")]
    full_redraw: bool,
}

impl Land {
    /// Allocate an empty projection.
    ///
    /// - `size` Requested target extent.
    ///
    /// Returns the terrain pass or a resource failure.
    pub fn new(size: (u32, u32)) -> Result<Self, &'static str> {
        Ok(Self {
            surface: Surface::new(size)?,
            last: None,
            ring: None,
            generation: None,
            tiles: Default::default(),
            pending: Default::default(),
            dirty: true,
            #[cfg(feature = "test-support")]
            full_redraw: false,
        })
    }
    /// No handles or indexed pixels survive replacement of the asset pack.
    ///
    /// - `generation` Identity of the active asset pack.
    pub(super) fn select_generation(&mut self, generation: u64) {
        if self.generation != Some(generation) {
            self.generation = Some(generation);
            self.last = None;
            self.ring = None;
            self.tiles.iter_mut().flatten().for_each(Vec::clear);
            self.invalidate();
        }
    }

    /// Invalidate projected pixels while keeping the world tile handles.
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// Replace window-dependent storage while preserving the world tile batch.
    /// - `size` Target extent for the new projection.
    /// Returns success or the device allocation failure.
    pub fn resize(&mut self, size: (u32, u32)) -> Result<(), &'static str> {
        self.surface = Surface::new(size)?;
        // The fallback batch holds the whole publication in camera space.
        // A ring batch holds only the last patch and cannot be replayed.
        if self.ring.take().is_some() {
            self.last = None;
        }
        self.invalidate();
        Ok(())
    }

    /// Discard the world tile batch so the next audit draw recomputes it.
    #[cfg(feature = "test-support")]
    pub fn reset(&mut self) {
        self.last = None;
        self.invalidate();
        self.full_redraw = true;
    }

    /// Normalized address transform for the current indexed surface.
    ///
    /// Returns the scale and offset for sampling terrain.
    pub(super) fn uv(&self) -> Vec4 {
        self.ring.map_or(vec4(1., 1., 0., 0.), Ring::uv)
    }

    /// Return the logical indexed layer independently of the shader.
    ///
    /// Returns the unwrapped terrain image at display resolution.
    #[cfg(feature = "test-support")]
    pub(super) fn pixels(&self) -> macroquad::prelude::Image {
        let mut image = self.surface.target.texture.get_texture_data();
        if let Some(r) = self.ring {
            let raw = image.bytes.clone();
            let width = r.size.0;
            let zoom = width / (r.bounds.end.0 - r.bounds.start.0);
            for (i, pixel) in image.bytes.chunks_exact_mut(4).enumerate() {
                let (u, v) = r.slot(
                    r.bounds.start.0 + (i as i32 % width) / zoom,
                    r.bounds.start.1 + (i as i32 / width) / zoom,
                );
                let j = ((v * width + u) * 4) as usize;
                pixel.copy_from_slice(&raw[j..j + 4]);
            }
        }
        image
    }

    /// Submit covered tiles with the opaque priority bit of the winning source.
    /// When either opaque input has high priority the winner is always high.
    ///
    /// - `atlas` Context-local tile storage.
    /// - `index` Shader discarding transparent ink.
    /// - `assets` Loaded resources.
    /// - `snapshot` Retained terrain and animation banks.
    /// - `clip` Smaller visible bounds within the captured world batch, when present.
    /// - `ring` Exact integer projection with enough storage for edge tiles.
    ///
    /// Returns the submitted quad count when the target changed, or a resource error.
    pub fn render(
        &mut self,
        atlas: &mut Atlas,
        index: &Material,
        assets: &GameAssets,
        snapshot: &TerrainSnapshot,
        clip: Option<Capture>,
        ring: Option<Ring>,
    ) -> Result<Option<usize>, &'static str> {
        #[cfg(feature = "test-support")]
        let ring = ring.filter(|_| !self.full_redraw && !snapshot.has_unpainted_tiles());
        // Keep the full batch comparison for stationary combat. It can
        // discard map edits completely hidden behind opaque foreground.
        // Once panning begins, preserve the ring through short stops.
        let ring = ring.filter(|_| {
            self.ring.is_some()
                || self
                    .last
                    .as_ref()
                    .is_some_and(|old| old.camera != snapshot.camera)
        });
        let mut retained = None;
        if self.ring != ring
            || self.last.as_ref() != Some(snapshot)
            || (self.dirty && ring.is_some())
        {
            if let (Some(next), Some(old), Some(_)) = (ring, self.ring, &self.last) {
                if next.overlaps(old) {
                    retained = Some(old);
                }
            }
            let changed = self.prepare(atlas, assets, snapshot, ring, retained)?;
            self.dirty |= changed || self.ring != ring;
            self.ring = ring;
        }
        if !self.dirty {
            return Ok(None);
        }
        #[cfg(feature = "test-support")]
        let clip = if std::mem::take(&mut self.full_redraw) {
            None
        } else {
            clip
        };
        let mut count = 0;
        if let Some(r) = ring {
            let extent = vec2(r.size.0 as f32, r.size.1 as f32);
            self.surface.project(extent * 0.5, extent);
        }
        self.surface.update(Some(index), retained.is_none(), || {
            for (layer, pages) in self.tiles.iter().enumerate() {
                for (region, at) in pages.iter().flatten() {
                    let (x, y) = *at;
                    if ring.is_none()
                        && clip.is_some_and(|r| {
                            x >= r.end.0 || y >= r.end.1 || x + 8 <= r.start.0 || y + 8 <= r.start.1
                        })
                    {
                        continue;
                    }
                    atlas.draw(region, (x, y), layer == 0);
                    count += 1;
                }
            }
        });
        self.dirty = false;
        #[cfg(feature = "test-support")]
        super::device::METRICS.with_borrow_mut(|stats| stats.indexed[0] += count);
        Ok(Some(count))
    }

    /// Resolve the new world batch before dropping handles referenced by the old one.
    /// - `atlas` Device tile storage.
    /// - `assets` Original terrain resources.
    /// - `snapshot` Retained terrain sources.
    /// - `ring` Mapping for the new capture.
    /// - `retained` Previous mapping whose overlapping pixels can be reused.
    ///
    /// Returns whether the tile batch changed, or a resource error.
    fn prepare(
        &mut self,
        atlas: &mut Atlas,
        assets: &GameAssets,
        snapshot: &TerrainSnapshot,
        ring: Option<Ring>,
        retained: Option<Ring>,
    ) -> Result<bool, &'static str> {
        self.pending.iter_mut().flatten().for_each(Vec::clear);
        let mut error = None;
        let mut opacity = Opacity {
            slots: [None; 2048],
        };
        #[cfg(feature = "test-support")]
        let cull = !self.full_redraw;
        #[cfg(not(feature = "test-support"))]
        let cull = true;
        // These handles already belong to the pending batch. Drop the lookup
        // table at the end of this traversal, before any later asset or device
        // generation can reuse a slot. Full redraw audits bypass both caches.
        let mut regions = [const { None }; 2048];
        let mut resolve = |tile| {
            if cull {
                terrain_region(tile, &assets.battlefield.atlas.terrain, &mut regions, |t| {
                    atlas.region(t)
                })
            } else {
                atlas.region(tile)
            }
        };
        snapshot
            .ground_changes(
                assets,
                ring.map(|r| r.bounds),
                self.last.as_ref().zip(retained.map(|r| r.bounds)),
                |ground| {
                    let at = ring.map_or(ground.position, |r| {
                        r.slot(
                            ground.position.0 + snapshot.camera.x,
                            ground.position.1 + snapshot.camera.y,
                        )
                    });
                    #[cfg(feature = "test-support")]
                    super::device::METRICS.with_borrow_mut(|stats| stats.ground_cells += 1);
                    let mut append = || {
                        let (first, last) = layers(ground.base, ground.overlay, |tile| {
                            cull && opacity.opaque(tile)
                        });
                        let first = resolve(first)?;
                        self.pending[0][first.page()].push((first, at));
                        if let Some(top) = last {
                            let top = resolve(top)?;
                            self.pending[1][top.page()].push((top, at));
                        }
                        Ok::<_, &'static str>(())
                    };
                    if error.is_none() {
                        error = append().err();
                    }
                },
            )
            .map_err(|_| "invalid published terrain")?;
        if let Some(reason) = error {
            return Err(reason);
        }
        // A partial batch describes writes, not the complete surface. An
        // identical batch can still need to overwrite an older ring slot.
        let changed = if retained.is_some() {
            self.pending.iter().flatten().any(|page| !page.is_empty())
        } else {
            self.last.is_none() || self.pending != self.tiles
        };
        std::mem::swap(&mut self.pending, &mut self.tiles);
        self.pending.iter_mut().flatten().for_each(Vec::clear);
        self.last = Some(snapshot.clone());
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openburseg::battlefield::TileRef;

    #[test]
    fn ring_rejects_fractional_and_undersized_views_and_disjoint_reuse() {
        let view = View {
            region: openburseg::mission::Region::Full,
            origin: (959., 671.),
            size: (960., 672.),
            offset: (0., 0.),
            scale: 2.,
            dpi: 1.,
            ui: 1.,
        };
        let make = |v| Ring::new(v, (960, 672));
        let ring = make(view).unwrap();
        assert_eq!(ring.slot(960, 672), (0, 0));
        assert_eq!(ring.slot(952, 664), (952, 664));
        assert!(make(View {
            origin: (959.5, 671.),
            ..view
        })
        .is_none());
        assert!(Ring::new(view, (480, 336)).is_none());
        assert!(make(View {
            origin: (960., 672.),
            ..view
        })
        .unwrap()
        .overlaps(ring));
        assert!(!make(View {
            origin: (1439., 671.),
            ..view
        })
        .unwrap()
        .overlaps(ring));
        assert!(!make(View { scale: 3., ..view }).unwrap().overlaps(ring));
    }

    #[test]
    fn terrain_layers_resolve_priority_before_culling() {
        let base = Tile {
            attributes: TileRef(0x8001),
            pixels: &[0x11; 32],
        };
        let blank = Tile {
            attributes: TileRef(2),
            pixels: &[0; 32],
        };
        let mut pixels = [0; 32];
        pixels[31] = 1;
        let partial = Tile {
            pixels: &pixels,
            ..blank
        };
        let mut opacity = Opacity {
            slots: [None; 2048],
        };
        let mut order = |overlay| {
            let (first, last) = layers(base, overlay, |tile| opacity.opaque(tile));
            (first.attributes.0, last.map(|tile| tile.attributes.0))
        };
        assert_eq!(order(None), (0x8001, None));
        assert_eq!(order(Some(blank)), (0x8001, None));
        assert_eq!(order(Some(partial)), (0x8001, None));
        let high = Tile {
            attributes: TileRef(0x8002),
            ..partial
        };
        assert_eq!(order(Some(high)), (0x8001, Some(0x8002)));
    }

    #[test]
    fn opacity_respects_both_nibbles_changed_banks_and_flips() {
        let mut cache = Opacity {
            slots: [None; 2048],
        };
        let base = Tile {
            attributes: TileRef(1),
            pixels: &[0x11; 32],
        };
        let pixels = [[0x22; 32], [0x02; 32], [0x20; 32], [0x33; 32]];
        for (n, image) in pixels.iter().enumerate() {
            let over = Tile {
                attributes: TileRef(0x1802),
                pixels: image,
            };
            let (back, front) = layers(base, Some(over), |tile| cache.opaque(tile));
            if n == 0 || n == 3 {
                assert_eq!(back.attributes, over.attributes);
                assert!(front.is_none());
            } else {
                assert_eq!(back.attributes, base.attributes);
                assert_eq!(front.unwrap().attributes, over.attributes);
            }
        }
    }

    #[test]
    fn only_the_immutable_bank_reuses_regions_and_attributes_are_per_draw() {
        let bank = TileChunk {
            first: 3,
            bytes: vec![17; 32],
        };
        let tile = Tile {
            attributes: TileRef(3),
            pixels: bank.tile(3).unwrap(),
        };
        let mut cache = [const { None }; 2048];
        let mut calls = 0;
        let mut lookup = |t: Tile<'_>| {
            calls += 1;
            Ok(Region::for_test(t.attributes))
        };
        terrain_region(tile, &bank, &mut cache, &mut lookup).unwrap();
        let flipped = Tile {
            attributes: TileRef(0xb803),
            ..tile
        };
        let hit = terrain_region(flipped, &bank, &mut cache, &mut lookup).unwrap();
        assert_eq!(hit.attributes, flipped.attributes);
        let marker = Tile {
            pixels: &[17; 32],
            ..tile
        };
        terrain_region(marker, &bank, &mut cache, &mut lookup).unwrap();
        let animation = Tile {
            pixels: &[99; 32],
            ..tile
        };
        terrain_region(animation, &bank, &mut cache, &mut lookup).unwrap();
        assert_eq!(calls, 3);
    }
}
