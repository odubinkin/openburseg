//! Independent software composition of the published sprite list.

use super::super::{render, view};
use super::*;

impl SpriteFrameSnapshot {
    /// Obtain the pieces for the sprite frame snapshot.
    ///
    /// Returns the pieces.
    pub fn pieces(&self) -> &[FramePiece] {
        &self.pieces
    }

    /// Radar visibility comes from the accepted publication.
    ///
    /// Returns whether the published list contains the radar image.
    pub fn radar_visible(&self) -> bool {
        self.pieces
            .iter()
            .any(|p| p.id == DescriptorId::Ui(UiRole::Radar))
    }

    /// Whether the placement footprint has a world anchor in this publication.
    ///
    /// Returns whether the snapshot contains an anchored placement footprint.
    pub fn world_placement_visible(&self) -> bool {
        self.placement_mode && (self.placement.is_some() || self.relative_cursor.is_some())
    }

    /// The Classic outline on the logical HUD before window fit.
    ///
    /// Returns the procedural outline when the radar is visible.
    pub fn radar_outline(&self) -> Option<view::RadarOutline> {
        view::View::logical(self.camera, self.region).radar_outline(self.radar_visible())
    }

    /// Number of front-to-back pieces drawn ahead of the Classic outline.
    ///
    /// Returns the insertion point behind the published pointer.
    pub fn radar_order(&self) -> usize {
        render::after_pointer(self.pieces.iter().map(|p| p.id))
    }

    /// Read the cursor banks recorded in the sprite frame snapshot.
    ///
    /// Returns the cursor banks if it is available.
    pub fn cursor_banks(&self) -> Option<CursorBanks> {
        self.cursor_banks
    }

    /// Composite only retained state. The surface was sampled at publication,
    /// after the preceding actor pass, using this prepared list's camera.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `terrain` The terrain used by this operation.
    ///
    /// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
    pub fn raster(&self, assets: &GameAssets, terrain: &TerrainSnapshot) -> Result<Raster> {
        self.raster_using(assets, terrain, &mut Vec::new(), &mut Vec::new())
    }

    /// Render with reusable pixel masks.
    ///
    /// - `assets` The loaded game resources.
    /// - `terrain` The captured terrain for this sprite list.
    /// - `priority` Scratch storage for terrain pixel priority.
    /// - `occupied` Scratch storage for pixels already painted by sprites.
    ///
    /// Returns the composited raster or a projection error.
    pub(super) fn raster_using(
        &self,
        assets: &GameAssets,
        terrain: &TerrainSnapshot,
        priority: &mut Vec<bool>,
        occupied: &mut Vec<bool>,
    ) -> Result<Raster> {
        if terrain.camera != self.camera {
            return Err(super::super::bad("sprite and terrain viewport mismatch"));
        }
        let mut painter =
            render::terrain_snapshot_projection_using(assets, terrain, std::mem::take(priority))?;
        let outline = self
            .radar_outline()
            .map(|outline| (self.radar_order(), outline));
        self.paint_pieces(
            assets,
            terrain,
            &mut painter,
            occupied,
            (0, 0),
            &self.pieces,
            outline,
        );
        *priority = painter.priority;
        Ok(painter.raster)
    }

    /// Draw accepted pieces relative to the destination crop using CPU pixels.
    ///
    /// - `assets` Pinned resource generation.
    /// - `terrain` Published terrain banks.
    /// - `painter` Destination raster and terrain priority.
    /// - `occupied` Reusable sprite occupancy mask.
    /// - `offset` Translation from logical camera to destination origin.
    /// - `pieces` Ordered accepted pieces.
    /// - `outline` Optional procedural ink and its list position.
    pub(super) fn paint_pieces<'a>(
        &self,
        assets: &GameAssets,
        terrain: &TerrainSnapshot,
        painter: &mut render::Painter<'_>,
        occupied: &mut Vec<bool>,
        offset: Point,
        pieces: impl IntoIterator<Item = &'a FramePiece>,
        mut outline: Option<(usize, view::RadarOutline)>,
    ) {
        let atlas = &assets.battlefield.atlas;
        occupied.resize(painter.priority.len(), false);
        occupied.fill(false);
        let mut piece_pixels = [0; SpritePiece::MAX_RGBA_BYTES];
        for (i, item) in pieces.into_iter().enumerate() {
            if outline.is_some_and(|(at, _)| i == at) {
                painter.paint_radar(outline.take().unwrap().1, occupied);
            }
            let p = item.piece;
            let graphic = match &item.graphic {
                Some(PieceGraphic::Private(graphic)) => Some(graphic.as_ref()),
                Some(PieceGraphic::FrigateBank) => self.frigate_variant.and_then(|variant| {
                    assets
                        .battlefield
                        .sprites
                        .frigate_variants
                        .get(usize::from(variant))
                }),
                Some(PieceGraphic::SharedBank(bank)) => self
                    .shared_sprite_images
                    .graphic(*bank, &assets.battlefield.sprites),
                None => None,
            };
            // Static atlas references resolve at publication, not at
            // geometry preparation. Private descriptor graphics stay owned.
            if let Some(rgba) = p.rgba_into(
                &mut piece_pixels,
                |id| {
                    if matches!(
                        item.id,
                        DescriptorId::Ui(UiRole::Cursor | UiRole::Selection)
                    ) {
                        if let Some(banks) = &self.cursor_banks {
                            return banks.tile(assets, id);
                        }
                    }
                    graphic
                        .and_then(|g| g.tile(id))
                        .or_else(|| terrain.tile(atlas, id))
                },
                |color| {
                    crate::battlefield::color_rgb(
                        atlas.palette[usize::from(p.tile.palette()) * 16 + usize::from(color)],
                    )
                },
            ) {
                blit_world_piece(
                    &mut painter.raster,
                    (item.position.0 + offset.0, item.position.1 + offset.1),
                    rgba,
                    p.columns() * 8,
                    p.rows() * 8,
                    &painter.priority,
                    occupied,
                    p.tile.priority(),
                );
            }
        }
        if let Some((_, outline)) = outline {
            painter.paint_radar(outline, occupied);
        }
    }
}

/// Keep the count in the same HUD projection as the portrait, even at fractional zoom.
///
/// - `pieces` Frame pieces that receive the group count.
/// - `assets` Game assets containing the HUD digit art.
/// - `count` Number of selected units.
pub(super) fn append_group_count(pieces: &mut Vec<FramePiece>, assets: &GameAssets, count: usize) {
    let mut portrait = pieces
        .iter()
        .enumerate()
        .filter(|(_, p)| p.id == DescriptorId::Ui(UiRole::Primary));
    let Some((index, first)) = portrait.next() else {
        return;
    };
    let mut right = first.position.0 + first.piece.columns() as i32 * 8;
    let mut top = first.position.1;
    let mut bottom = top + first.piece.rows() as i32 * 8;
    for (_, part) in portrait {
        right = right.max(part.position.0 + part.piece.columns() as i32 * 8);
        top = top.min(part.position.1);
        bottom = bottom.max(part.position.1 + part.piece.rows() as i32 * 8);
    }
    let text = count.to_string();
    let width = text.len() as i32 * 8;
    let x = right + 2;
    let shift = (x + width + 2 - WIDTH as i32).max(0);
    if shift > 0 {
        for part in pieces.iter_mut() {
            if matches!(
                part.id,
                DescriptorId::Ui(UiRole::Primary | UiRole::PrimaryBar)
            ) {
                part.position.0 -= shift;
            }
        }
    }
    let mut bytes = Vec::with_capacity(text.len() * crate::battlefield::TILE_BYTES);
    for digit in text.bytes() {
        bytes.extend_from_slice(super::super::descriptors::credit_tile(assets, digit));
    }
    let graphic = Arc::new(TileChunk { first: 0, bytes });
    // The list paints front to back. Keep digits at portrait depth, above units.
    pieces.insert(
        index,
        FramePiece {
            id: DescriptorId::Ui(UiRole::GroupCount),
            position: (x - shift, (top + bottom - 8) / 2),
            piece: SpritePiece {
                x: 0,
                y: 0,
                cull_width: width as i16,
                cull_height: 8,
                size: (text.len() as u16 - 1) << 10,
                // High-priority tile zero, with the credits palette.
                tile: crate::battlefield::TileRef(0xa000),
            },
            graphic: Some(PieceGraphic::Private(graphic)),
        },
    );
}
