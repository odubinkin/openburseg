//! Device-independent access to one immutable battlefield publication.
use super::super::{bad, terrain};
use super::*;
use crate::battlefield::{TileRef, TILE_BYTES};

/// Retained content identity. Cloning pins exactly one pair of layers.
#[derive(Clone, Debug)]
pub struct Scene {
    /// Captured terrain and sprites from the same observation.
    frame: Arc<PublishedFrame>,
    /// Host-assigned asset generation.
    pub generation: u64,
}

/// A borrowed source tile and its palette, priority and reflection bits.
#[derive(Clone, Copy)]
pub struct Tile<'a> {
    /// Original tile attributes.
    pub attributes: TileRef,
    /// Packed indices borrowed from the retained bank.
    pub pixels: &'a [u8; TILE_BYTES],
}

/// Two independently transparent layers at one tile origin.
pub struct Ground<'a> {
    /// Signed location relative to the clip origin.
    pub position: Point,
    /// Ground layer.
    pub base: Tile<'a>,
    /// Optional overlay, absent when its animation has no current image.
    pub overlay: Option<Tile<'a>>,
}

/// CPU samples of the pinned world before compositing the screen HUD.
#[cfg(feature = "test-support")]
pub struct WorldReference {
    /// Resolved colors including selection and effects.
    pub raster: Raster,
    /// Terrain priority at each pixel, independently of sprite occlusion.
    pub priority: Vec<bool>,
    /// First opaque world sprite at each pixel, even behind high terrain.
    pub occupied: Vec<bool>,
}

impl MissionFrames {
    /// Pin the last published picture, ignoring any newer preparation.
    ///
    /// - `generation` Identity of the loaded resources.
    ///
    /// Returns the captured scene or an error for absent or mismatched layers.
    pub fn scene(&self, generation: u64) -> Result<Scene> {
        let frame = self
            .published
            .as_ref()
            .ok_or_else(|| bad("mission frame not published"))?;
        if frame.terrain.camera != frame.sprites.camera {
            return Err(bad("sprite and terrain viewport mismatch"));
        }
        Ok(Scene {
            frame: Arc::clone(frame),
            generation,
        })
    }
}

impl Scene {
    /// Check for complete captured terrain and sprites in a proposed view.
    /// - `view` Projection requested for this pinned observation.
    ///
    /// Returns whether the view can be drawn without exposing uncaptured data.
    pub fn supports(&self, view: super::super::view::View) -> bool {
        self.sprites().region == view.region && self.capture().contains(view.capture())
    }

    /// Returns the captured bounds shared by world terrain and sprites.
    pub fn capture(&self) -> super::super::view::Capture {
        let sprites = self.sprites();
        sprites
            .capture
            .unwrap_or_else(|| super::super::view::Capture::logical(sprites.camera))
    }

    /// Returns the exact projection supplied to prepare this publication.
    pub fn coverage_view(&self) -> Option<super::super::view::ViewPreferences> {
        self.frame.coverage_view
    }

    /// Force an omitted role on the device path to test the audit's detection.
    ///
    /// - `role` HUD role to omit.
    ///
    /// Returns a separate synthetic test publication.
    #[cfg(feature = "test-support")]
    pub fn audit_without_role(&self, role: UiRole) -> Self {
        self.clone().without_role(role)
    }

    /// Hide the baked Classic cursor while the host draws a free pointer.
    /// Returns a display-only scene without changing the published observation.
    pub fn without_cursor(self) -> Self {
        self.without_role(UiRole::Cursor)
    }

    /// Remove one HUD role from the display copy.
    /// - `role` Pieces to omit.
    /// Returns the original scene when the role is already absent.
    fn without_role(mut self, role: UiRole) -> Self {
        let id = DescriptorId::Ui(role);
        if self.sprites().pieces.iter().any(|piece| piece.id == id) {
            let frame = Arc::make_mut(&mut self.frame);
            Arc::make_mut(&mut frame.sprites)
                .pieces
                .retain(|piece| piece.id != id);
        }
        self
    }

    /// Install authored diagnostic UI shapes while keeping the pinned world.
    ///
    /// - `pieces` Synthetic UI roles, descriptors, positions and indexed tile chunks.
    ///
    /// Returns a separate publication with the replacement HUD and the same world.
    #[cfg(feature = "test-support")]
    pub fn audit_ui(
        &self,
        pieces: impl IntoIterator<Item = (UiRole, SpritePiece, Point, TileChunk)>,
    ) -> Self {
        let mut frame = (*self.frame).clone();
        let sprites = Arc::make_mut(&mut frame.sprites);
        sprites
            .pieces
            .retain(|p| !matches!(p.id, DescriptorId::Ui(_)));
        sprites.cursor_banks = None;
        sprites.pieces.splice(
            0..0,
            pieces
                .into_iter()
                .map(|(role, piece, position, chunk)| FramePiece {
                    id: DescriptorId::Ui(role),
                    piece,
                    position,
                    graphic: Some(PieceGraphic::Private(Arc::new(chunk))),
                }),
        );
        Self {
            frame: Arc::new(frame),
            generation: self.generation,
        }
    }

    /// Anchor the synthetic cursor shape as a published placement footprint.
    ///
    /// - `cell` Battlefield cell used to anchor the synthetic footprint.
    ///
    /// Returns a separate publication with the cursor shapes moved to the placement anchor.
    #[cfg(feature = "test-support")]
    pub fn audit_placement(&self, cell: Cell) -> Self {
        let mut frame = (*self.frame).clone();
        let sprites = Arc::make_mut(&mut frame.sprites);
        sprites.placement_mode = true;
        sprites.placement = Some(cell);
        for item in sprites
            .pieces
            .iter_mut()
            .filter(|item| item.id == DescriptorId::Ui(UiRole::Cursor))
        {
            item.position = (
                i32::from(cell.x) * 32 - sprites.camera.x,
                i32::from(cell.y) * 32 - sprites.camera.y,
            );
        }
        Self {
            frame: Arc::new(frame),
            generation: self.generation,
        }
    }

    /// Compare retained identities without comparing pixels or simulation ticks.
    ///
    /// - `other` Previously presented scene.
    ///
    /// Returns whether both scenes hold the same publication and resources.
    pub fn same(&self, other: &Self) -> bool {
        self.generation == other.generation && Arc::ptr_eq(&self.frame, &other.frame)
    }
    /// Pin all source tiles needed for an outgoing battlefield or ceremony.
    ///
    /// - `assets` Original resources.
    ///
    /// Returns a device-independent screen description or a projection error.
    pub fn picture(&self, assets: &GameAssets) -> Result<Raster> {
        use crate::presentation::retained::Stamp;
        let mut out = Raster::new(WIDTH as u16, HEIGHT as u16);
        let Some(list) = out.record(&assets.battlefield.atlas.palette) else {
            return self.sprites().raster(assets, self.terrain());
        };
        list.backdrop = false;
        let mut terrain = self.terrain().clone();
        terrain.expanded = None;
        terrain.ground(assets, |tile| {
            list.covered.push(tile.position);
            for source in [Some(tile.base), tile.overlay].into_iter().flatten() {
                list.planes.push(Stamp {
                    at: tile.position,
                    tile: source.attributes,
                    pixels: *source.pixels,
                });
            }
        })?;
        let outline = self.sprites().radar_outline();
        let order = self.sprites().radar_order();
        for (i, item) in self.sprites().pieces.iter().enumerate().rev() {
            if i + 1 == order {
                list.radar = outline.map(|outline| (list.sprites.len(), outline));
            }
            list.piece(item.piece, item.position, |id| {
                self.sprite_tile(assets, i, (id - item.piece.tile.id()) as usize)
                    .map(|t| t.pixels)
            });
        }
        if order == 0 {
            list.radar = outline.map(|outline| (list.sprites.len(), outline));
        }
        Ok(out)
    }

    /// Returns the ordered pieces, logical camera and display tick.
    pub fn sprites(&self) -> &SpriteFrameSnapshot {
        &self.frame.sprites
    }
    /// Build the software overlap oracle before relocated HUD elements.
    ///
    /// - `assets` Original resources.
    ///
    /// Returns Classic world pixels excluding independently positioned HUD pieces.
    #[cfg(feature = "test-support")]
    pub fn world_reference(&self, assets: &GameAssets) -> Result<Raster> {
        let camera = self.sprites().camera;
        let crop = super::super::view::Capture {
            start: (camera.x, camera.y),
            end: (camera.x + WIDTH as i32, camera.y + HEIGHT as i32),
        };
        self.world_reference_crop(assets, crop)
            .map(|world| world.raster)
    }

    /// Compose an arbitrary captured world rectangle using software pixels.
    ///
    /// - `assets` The pinned resource generation.
    /// - `crop` Half-open absolute world bounds.
    ///
    /// Returns software colors and both comparison masks for this crop.
    #[cfg(feature = "test-support")]
    pub fn world_reference_crop(
        &self,
        assets: &GameAssets,
        crop: super::super::view::Capture,
    ) -> Result<WorldReference> {
        let sprites = self.sprites();
        let pieces = sprites.pieces.iter().filter(|item| match item.id {
            DescriptorId::Ui(UiRole::Selection) => true,
            DescriptorId::Ui(UiRole::Cursor) => sprites.world_placement_visible(),
            DescriptorId::Ui(_) => false,
            _ => true,
        });
        let mut painter =
            super::super::render::terrain_snapshot_crop(assets, self.terrain(), crop, Vec::new())?;
        let mut occupied = Vec::new();
        sprites.paint_pieces(
            assets,
            self.terrain(),
            &mut painter,
            &mut occupied,
            (
                sprites.camera.x - crop.start.0,
                sprites.camera.y - crop.start.1,
            ),
            pieces,
            None,
        );
        Ok(WorldReference {
            raster: painter.raster,
            priority: painter.priority,
            occupied,
        })
    }

    /// Returns captured coverage, animation phases and retained terrain state.
    pub fn terrain(&self) -> &TerrainSnapshot {
        &self.frame.terrain
    }
    /// Resolve one accepted sprite tile using the publication's graphics banks.
    ///
    /// - `assets` Resources of this generation.
    /// - `piece` Index in the ordered publication.
    /// - `offset` Column-major source tile offset before reflection.
    ///
    /// Returns packed indices or no image when the source is missing.
    pub fn sprite_tile<'a>(
        &'a self,
        assets: &'a GameAssets,
        piece: usize,
        offset: usize,
    ) -> Option<Tile<'a>> {
        let sprites = self.sprites();
        let item = sprites.pieces.get(piece)?;
        let p = item.piece;
        if offset >= p.columns() * p.rows() {
            return None;
        }
        let id = p.tile.id() + offset as u16;
        let banks = &assets.battlefield.sprites;
        let graphic = match &item.graphic {
            Some(PieceGraphic::Private(image)) => Some(image.as_ref()),
            Some(PieceGraphic::FrigateBank) => banks
                .frigate_variants
                .get(usize::from(sprites.frigate_variant?)),
            Some(PieceGraphic::SharedBank(bank)) => {
                sprites.shared_sprite_images.graphic(*bank, banks)
            }
            None => None,
        };
        let pixels = match (&item.id, &sprites.cursor_banks) {
            (DescriptorId::Ui(UiRole::Cursor | UiRole::Selection), Some(cursor)) => {
                cursor.tile(assets, id)
            }
            _ => graphic
                .and_then(|image| image.tile(id))
                .or_else(|| self.terrain().tile(&assets.battlefield.atlas, id)),
        }?;
        Some(Tile {
            attributes: p.tile,
            pixels,
        })
    }
}

impl TerrainSnapshot {
    /// Return independently composited terrain and priority for in-memory audits.
    ///
    /// - `assets` Original resources.
    ///
    /// Returns the software reference and opaque priority mask.
    #[cfg(any(test, feature = "test-support"))]
    pub fn reference(&self, assets: &GameAssets) -> Result<(Raster, Vec<bool>)> {
        let painter = super::super::terrain_snapshot_projection(assets, self)?;
        Ok((painter.raster, painter.priority))
    }

    /// Visit intersecting painted tiles in row order without copying the map.
    ///
    /// - `assets` Resources of this generation.
    /// - `visit` Consumer of resolved tile pairs, including partial edge tiles.
    ///
    /// Returns an error for invalid coverage or a missing required image.
    pub fn ground<'a>(
        &'a self,
        assets: &'a GameAssets,
        mut visit: impl FnMut(Ground<'a>),
    ) -> Result<()> {
        let terrain = self;
        let camera = terrain.camera;
        let (left, top) = (camera.x, camera.y);
        if !(0..=2048 - WIDTH as i32).contains(&left) || !(0..=2048 - HEIGHT as i32).contains(&top)
        {
            return Err(bad("terrain viewport outside map"));
        }
        let field = &assets.battlefield;
        let resolve = |attributes: TileRef| {
            terrain
                .tile(&field.atlas, attributes.id())
                .map(|pixels| Tile { attributes, pixels })
                .ok_or_else(|| bad("missing animated battlefield tile"))
        };
        let (start, end) = terrain
            .expanded
            .map(|v| (v.start, v.end))
            .unwrap_or(((left, top), (left + WIDTH as i32, top + HEIGHT as i32)));
        for y in (start.1 & !7..end.1).step_by(8) {
            for x in (start.0 & !7..end.0).step_by(8) {
                let cell = Cell {
                    x: (x / 32) as u8,
                    y: (y / 32) as u8,
                };
                let i = ((y % 32 / 8) * 4 + x % 32 / 8) as usize;
                let pattern = terrain
                    .pattern(cell)
                    .ok_or_else(|| bad("uncaptured terrain cell"))?;
                if !pattern.tile_is_painted(i) {
                    continue;
                }
                let (base, over) = (pattern.ground, pattern.overlay);
                let (base, over) = field
                    .cell_patterns(base, over)
                    .ok_or_else(|| bad("unknown cell pattern"))?;
                let attributes = pattern.overlay_tile(assets, i, over[i]);
                let overlay = match attributes.id() {
                    terrain::OWNER_MARKER_RADAR_TILE => Some(Tile {
                        attributes,
                        pixels: terrain
                            .marker_radar()
                            .ok_or_else(|| bad("missing owner marker radar tile"))?,
                    }),
                    1785 if terrain.dust_image_absent() => None,
                    _ => Some(resolve(attributes)?),
                };
                visit(Ground {
                    position: (x - left, y - top),
                    base: resolve(base[i])?,
                    overlay,
                });
            }
        }
        Ok(())
    }
}

impl BattlefieldPaint {
    /// Render a pinned scene with the independent software compositor.
    ///
    /// - `assets` Original resources.
    /// - `scene` Immutable publication.
    /// - `current` Whether the destination still holds the preceding picture.
    ///
    /// Returns a replacement raster if needed, or a projection error.
    pub fn paint(
        &mut self,
        assets: &GameAssets,
        scene: &Scene,
        current: bool,
    ) -> Result<Option<Raster>> {
        self.paint_faded(assets, scene, current, 0)
    }

    /// Repaint the pinned observation under its published blackening step.
    /// - `assets` Current resource generation.
    /// - `scene` Immutable publication to recover or display.
    /// - `current` Whether the texture still holds the last software picture.
    /// - `steps` Completed blackening passes.
    ///
    /// Returns a new raster when the publication or palette requires it.
    pub fn paint_faded(
        &mut self,
        assets: &GameAssets,
        scene: &Scene,
        current: bool,
        steps: u8,
    ) -> Result<Option<Raster>> {
        if current
            && self.fade == steps
            && self.publication.as_ref().is_some_and(|old| old.same(scene))
        {
            return Ok(None);
        }
        let raster = if crate::presentation::retained::enabled() {
            scene.picture(assets)?
        } else {
            scene.sprites().raster_using(
                assets,
                scene.terrain(),
                &mut self.priority,
                &mut self.occupied,
            )?
        };
        self.publication = Some(scene.clone());
        self.fade = steps;
        if steps == 0 {
            Ok(Some(raster))
        } else {
            Ok(Some(crate::presentation::palette::blacken(
                raster,
                u32::from(steps),
            )))
        }
    }
}
