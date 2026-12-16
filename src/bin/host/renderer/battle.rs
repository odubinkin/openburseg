//! Ordered sprite occupancy and final indexed battlefield composition.
use super::{device::*, land::Land};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    presentation::live::{scene::Scene, HEIGHT, WIDTH},
};

/// Device objects retained across publication and presentation boundaries.
pub struct Battle {
    /// One generation of decoded graphics.
    pub atlas: Atlas,
    /// Terrain and opaque priority.
    land: Land,
    /// First opaque sprite and priority.
    sprites: Surface,
    /// Unfiltered composite.
    pub color: Surface,
    /// Indexed quad program.
    index: Material,
    /// Priority resolve program.
    resolve: Material,
    /// Pinned publication represented by the targets.
    pub last: Option<Scene>,
    /// Scratch list of accepted tiles in back-to-front order.
    pieces: Vec<(Region, (i32, i32))>,
}

impl Battle {
    /// Initialize the three single-sample pass targets.
    ///
    /// - `assets` Current resource pack.
    ///
    /// Returns a complete renderer or the reason to recover in software.
    pub fn new(assets: &GameAssets) -> Result<Self, &'static str> {
        let size = (WIDTH as u32, HEIGHT as u32);
        footprint(size, 3, 4096)?;
        Ok(Self {
            index: shader(INDEX, &[])?,
            resolve: shader(RESOLVE, &["Sprites", "Palette"])?,
            atlas: Atlas::new(assets.battlefield.atlas.palette),
            land: Land::new(size)?,
            sprites: Surface::new(size)?,
            color: Surface::new(size)?,
            last: None,
            pieces: Vec::new(),
        })
    }

    /// Resolve every tile of an accepted piece before admitting any of it.
    ///
    /// - `assets` Current resources.
    /// - `scene` Pinned display observation.
    ///
    /// Returns a capacity error if the published graphics cannot fit.
    fn collect(&mut self, assets: &GameAssets, scene: &Scene) -> Result<(), &'static str> {
        self.pieces.clear();
        for (i, item) in scene.sprites().pieces().iter().enumerate().rev() {
            let p = item.piece;
            let start = self.pieces.len();
            for offset in 0..p.rows() * p.columns() {
                let Some(tile) = scene.sprite_tile(assets, i, offset) else {
                    self.pieces.truncate(start);
                    break;
                };
                let (col, row) = (offset / p.rows(), offset % p.rows());
                let x = if p.tile.flip_x() {
                    p.columns() - 1 - col
                } else {
                    col
                };
                let y = if p.tile.flip_y() {
                    p.rows() - 1 - row
                } else {
                    row
                };
                let at = (
                    item.position.0 + 8 * x as i32,
                    item.position.1 + 8 * y as i32,
                );
                self.pieces.push((self.atlas.region(tile)?, at));
            }
        }
        Ok(())
    }

    /// Composite the highest-ranked opaque sprite before terrain occlusion.
    ///
    /// - `assets` Resources used for the pinned generation.
    /// - `scene` Retained observation, never a mutable world.
    ///
    /// Returns the number of submitted quads or a failure before presentation.
    pub fn render(&mut self, assets: &GameAssets, scene: &Scene) -> Result<usize, &'static str> {
        let before = self.atlas.transfers;
        self.atlas.recolor(assets.battlefield.atlas.palette);
        let same = self.last.as_ref().is_some_and(|last| last.same(scene));
        if same && before == self.atlas.transfers {
            return Ok(0);
        }
        let mut draws = 0;
        if !same {
            self.collect(assets, scene)?;
            draws += self
                .land
                .render(&mut self.atlas, &self.index, assets, scene.terrain())?;
            self.sprites.pass(Some(&self.index), || {
                for (region, at) in &self.pieces {
                    self.atlas.draw(region, *at, false);
                }
            });
            draws += self.pieces.len();
        }
        self.atlas.resolve(
            &self.resolve,
            &self.land.surface,
            &self.sprites,
            &self.color,
        );
        self.last = Some(scene.clone());
        Ok(draws + 1)
    }
}
