//! Retained terrain projection. Equal-priority overlays are submitted last.
use super::device::{Atlas, Region, Surface};
use macroquad::prelude::Material;
use openburseg::{assets::GameAssets, presentation::live::{view::Capture, TerrainSnapshot}};

/// One pair of sources, in signed logical coordinates.
#[derive(PartialEq, Eq)]
struct CellTile {
    /// Tile position relative to the current projection.
    at: (i32, i32),
    /// Ground image.
    base: Region,
    /// Overlay image if published.
    overlay: Option<Region>,
}

/// Reusable index and priority target, owned by one device generation.
pub struct Land {
    /// Packed output of the last complete pass.
    pub surface: Surface,
    /// Content key independent of palette and host refresh count.
    last: Option<TerrainSnapshot>,
    /// Resident handles retained until a new observation replaces them.
    tiles: Vec<CellTile>,
    /// Resolve the next publication before dropping the previous handles.
    pending: Vec<CellTile>,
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
            tiles: Vec::new(),
            pending: Vec::new(),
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
        let clip = if std::mem::take(&mut self.full_redraw) { None } else { clip };
        let mut count = 0;
        self.surface.pass(Some(index), || {
            for tile in &self.tiles {
                let (x, y) = tile.at;
                if clip.is_some_and(|r| x >= r.end.0 || y >= r.end.1 || x + 8 <= r.start.0 || y + 8 <= r.start.1) {
                    continue;
                }
                // The first tile also writes the backdrop for transparent ink.
                let (first, last) = match &tile.overlay {
                    Some(over)
                        if tile.base.attributes.priority() && !over.attributes.priority() =>
                    {
                        (over, Some(&tile.base))
                    }
                    over => (&tile.base, over.as_ref()),
                };
                atlas.draw(first, tile.at, true);
                count += 1;
                if let Some(top) = last {
                    atlas.draw(top, tile.at, false);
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
    fn prepare(&mut self, atlas: &mut Atlas, assets: &GameAssets, snapshot: &TerrainSnapshot) -> Result<bool, &'static str> {
        self.pending.clear();
        let mut error = None;
        snapshot
            .ground(assets, |ground| {
                #[cfg(feature = "test-support")]
                super::device::METRICS.with_borrow_mut(|stats| stats.ground_cells += 1);
                let mut append = || {
                    self.pending.push(CellTile {
                        at: ground.position,
                        base: atlas.region(ground.base)?,
                        overlay: ground.overlay.map(|tile| atlas.region(tile)).transpose()?,
                    });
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
        self.pending.clear();
        self.last = Some(snapshot.clone());
        Ok(changed)
    }
}
