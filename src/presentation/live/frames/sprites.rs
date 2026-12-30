//! Published sprite roles and group-count layout.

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
