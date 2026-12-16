//! Retained terrain projection. Equal-priority overlays are submitted last.
use super::device::{Atlas, Region, Surface};
use macroquad::prelude::Material;
use openburseg::{assets::GameAssets, presentation::live::TerrainSnapshot};

/// One pair of sources, in signed logical coordinates.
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
        })
    }
    /// Drop the cached projection when the shared view changes.
    pub fn invalidate(&mut self) {
        self.last = None;
    }

    /// Submit covered tiles with the opaque priority bit of the winning source.
    /// When either opaque input has high priority the winner is always high.
    ///
    /// - `atlas` Context-local tile storage.
    /// - `index` Shader discarding transparent ink.
    /// - `assets` Loaded resources.
    /// - `snapshot` Retained terrain and animation banks.
    ///
    /// Returns the submitted quad count, zero on reuse, or a resource error.
    pub fn render(
        &mut self,
        atlas: &mut Atlas,
        index: &Material,
        assets: &GameAssets,
        snapshot: &TerrainSnapshot,
    ) -> Result<usize, &'static str> {
        if self.last.as_ref() == Some(snapshot) {
            return Ok(0);
        }
        self.tiles.clear();
        let mut error = None;
        snapshot
            .ground(assets, |ground| {
                let mut append = || {
                    self.tiles.push(CellTile {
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
        let mut count = 0;
        self.surface.pass(Some(index), || {
            for tile in &self.tiles {
                atlas.draw(&tile.base, tile.at, true);
                count += 1;
                let mut draw = |source: &Region| {
                    atlas.draw(source, tile.at, false);
                    count += 1;
                };
                // A high base can only be obscured by a high overlay.
                if let Some(over) = &tile.overlay {
                    if tile.base.attributes.priority() && !over.attributes.priority() {
                        draw(over);
                        draw(&tile.base);
                    } else {
                        draw(&tile.base);
                        draw(over);
                    }
                } else {
                    draw(&tile.base);
                }
            }
        });
        self.last = Some(snapshot.clone());
        Ok(count)
    }
}
