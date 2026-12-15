use super::product_icon_palette;
use crate::{
    battlefield::{sprites::SpritePiece, TileRef},
    catalog::panel::Panel,
};

#[test]
fn product_palette_defaults_follow_panel_family_and_selector() {
    for entry in -5..=32 {
        assert_eq!(product_icon_palette(Panel::Building, entry), 1);
        assert_eq!(
            product_icon_palette(Panel::Field, entry),
            if entry == 12 { 1 } else { 3 }
        );
        assert_eq!(product_icon_palette(Panel::Starport, entry), 3);
    }
}

#[test]
fn product_palette_explicit_piece_overrides_inherited_bank() {
    for default in 0..=3 {
        for bank in 0..=3u8 {
            let piece = SpritePiece {
                cull_width: 8,
                cull_height: 8,
                x: -2,
                y: 3,
                size: 0,
                tile: TileRef(0x9c42 | (u16::from(bank) << 13)),
            };
            let projected = piece.project_world((10, 10), default, 0).unwrap();
            assert_eq!(
                projected.tile.palette(),
                if bank == 0 { default } else { bank }
            );
        }
    }
}
