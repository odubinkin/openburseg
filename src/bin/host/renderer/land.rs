//! Retained terrain projection. Equal-priority overlays are submitted last.
use super::device::{Atlas, Region, Surface, PAGES};
use macroquad::prelude::Material;
use openburseg::{
    assets::GameAssets,
    presentation::live::{scene::Tile, view::Capture, TerrainSnapshot},
};

/// Positions within a layer never overlap. Group by texture page while
/// keeping every opaque backdrop ahead of its transparent foreground.
type Layer = [Vec<(Region, (i32, i32))>; PAGES];

/// Resolve priority before batching. A blank overlay contributes no ink,
/// so the base alone can supply both its pixels and the backdrop.
///
/// - `base` Ground tile at this position.
/// - `overlay` Optional tile covering the same pixels.
///
/// Returns the backdrop tile and the optional foreground tile in draw order.
fn layers<'a>(base: Tile<'a>, overlay: Option<Tile<'a>>) -> (Tile<'a>, Option<Tile<'a>>) {
    match overlay {
        Some(over) if *over.pixels == [0; 32] => (base, None),
        Some(over) if base.attributes.priority() && !over.attributes.priority() => {
            (over, Some(base))
        }
        _ => (base, overlay),
    }
}

/// Reusable index and priority target, owned by one device generation.
pub struct Land {
    /// Packed output of the last complete pass.
    pub surface: Surface,
    /// Content key independent of palette and host refresh count.
    last: Option<TerrainSnapshot>,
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
            tiles: Default::default(),
            pending: Default::default(),
            dirty: true,
            #[cfg(feature = "test-support")]
            full_redraw: false,
        })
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

    /// Submit covered tiles with the opaque priority bit of the winning source.
    /// When either opaque input has high priority the winner is always high.
    ///
    /// - `atlas` Context-local tile storage.
    /// - `index` Shader discarding transparent ink.
    /// - `assets` Loaded resources.
    /// - `snapshot` Retained terrain and animation banks.
    /// - `clip` Smaller visible bounds within the captured world batch, when present.
    ///
    /// Returns the submitted quad count when the target changed, or a resource error.
    pub fn render(
        &mut self,
        atlas: &mut Atlas,
        index: &Material,
        assets: &GameAssets,
        snapshot: &TerrainSnapshot,
        clip: Option<Capture>,
    ) -> Result<Option<usize>, &'static str> {
        if self.last.as_ref() != Some(snapshot) {
            self.dirty |= self.prepare(atlas, assets, snapshot)?;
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
        self.surface.pass(Some(index), || {
            for (layer, pages) in self.tiles.iter().enumerate() {
                for (region, at) in pages.iter().flatten() {
                    let (x, y) = *at;
                    if clip.is_some_and(|r| {
                        x >= r.end.0 || y >= r.end.1 || x + 8 <= r.start.0 || y + 8 <= r.start.1
                    }) {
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
    /// Returns whether the tile batch changed, or a resource error.
    fn prepare(
        &mut self,
        atlas: &mut Atlas,
        assets: &GameAssets,
        snapshot: &TerrainSnapshot,
    ) -> Result<bool, &'static str> {
        self.pending.iter_mut().flatten().for_each(Vec::clear);
        let mut error = None;
        snapshot
            .ground(assets, |ground| {
                #[cfg(feature = "test-support")]
                super::device::METRICS.with_borrow_mut(|stats| stats.ground_cells += 1);
                let mut append = || {
                    let (first, last) = layers(ground.base, ground.overlay);
                    let first = atlas.region(first)?;
                    self.pending[0][first.page()].push((first, ground.position));
                    if let Some(top) = last {
                        let top = atlas.region(top)?;
                        self.pending[1][top.page()].push((top, ground.position));
                    }
                    Ok::<_, &'static str>(())
                };
                if error.is_none() {
                    error = append().err();
                }
            })
            .map_err(|_| "invalid published terrain")?;
        if let Some(reason) = error {
            return Err(reason);
        }
        let changed = self.last.is_none() || self.pending != self.tiles;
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
    fn terrain_layers_skip_only_blank_overlays_and_preserve_priority() {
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
        let order = |overlay| {
            let (first, last) = layers(base, overlay);
            (first.attributes.0, last.map(|tile| tile.attributes.0))
        };
        assert_eq!(order(None), (0x8001, None));
        assert_eq!(order(Some(blank)), (0x8001, None));
        assert_eq!(order(Some(partial)), (2, Some(0x8001)));
        let high = Tile {
            attributes: TileRef(0x8002),
            ..partial
        };
        assert_eq!(order(Some(high)), (0x8001, Some(0x8002)));
    }
}
