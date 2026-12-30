//! Credit counters, portraits, and battlefield HUD sprite descriptors.

use super::*;

/// Obtain the credit tile for the HUD.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `glyph` The glyph used by this operation.
///
/// Returns the credit tile.
pub(in crate::presentation::live) fn credit_tile(
    assets: &GameAssets,
    glyph: u8,
) -> &[u8; TILE_BYTES] {
    let h = &assets.live;
    if glyph == b'-' {
        return h.minus.as_slice().try_into().unwrap();
    }
    let i = if glyph == b' ' {
        0
    } else {
        usize::from(glyph - b'0') + 1
    };
    h.credit[i * TILE_BYTES..(i + 1) * TILE_BYTES]
        .try_into()
        .unwrap()
}

/// Obtain the credit tiles for the HUD.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `credits` The current credit amount.
///
/// Returns the collection of credit tiles.
pub(in crate::presentation::live) fn credit_tiles(assets: &GameAssets, credits: u32) -> Vec<u8> {
    let value = format!("{:>6}", credits as i32);
    // The formatter specifies a minimum width; the resident sprite still
    // references the first six tiles when the text is wider.
    let mut bytes = Vec::with_capacity(6 * TILE_BYTES);
    for v in value.bytes().take(6) {
        bytes.extend_from_slice(credit_tile(assets, v));
    }
    bytes
}

/// Obtain the credit graphic for the HUD.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `credits` The current credit amount.
///
/// Returns the credit graphic.
pub(in crate::presentation::live) fn credit_graphic(
    assets: &GameAssets,
    credits: u32,
) -> TileChunk {
    local_graphic(&assets.live.credits_frame, credit_tiles(assets, credits)).into_owned()
}

/// Obtain the portrait slot for the HUD.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `image` The image, if supplied.
///
/// Returns the portrait slot if it is available.
pub(super) fn portrait_slot(assets: &GameAssets, image: Option<u16>) -> Option<&SpriteSlot> {
    image
        .and_then(|id| assets.battlefield.sprites.slots.get(usize::from(id)))
        .filter(|s| s.kind == SpriteKind::Portrait && s.graphic.is_some())
}

/// Obtain the portrait graphic for the HUD.
///
/// - `frame` The frame to render, decode, or advance.
/// - `slot` The slot index to inspect or use.
///
/// Returns the portrait graphic.
pub(super) fn portrait_graphic(frame: &SpriteFrame, slot: Option<&SpriteSlot>) -> TileChunk {
    local_graphic(
        frame,
        slot.and_then(|s| s.graphic.as_ref())
            .map_or_else(|| vec![0; 192 * 2], |g| g.bytes.clone()),
    )
    .into_owned()
}

/// Obtain the retained HUD graphic for the HUD.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `role` The role used by this operation.
/// - `history` The history used by this operation.
///
/// Returns the retained HUD graphic if it is available.
pub(in crate::presentation::live) fn retained_hud_graphic(
    assets: &GameAssets,
    role: UiRole,
    history: HudBarHistory,
) -> Option<TileChunk> {
    let h = &assets.live;
    match role {
        UiRole::Primary | UiRole::Secondary => {
            let second = role == UiRole::Secondary;
            let frame = if second { &h.secondary } else { &h.primary };
            Some(portrait_graphic(
                frame,
                portrait_slot(assets, history.portrait(second).0),
            ))
        }
        UiRole::PrimaryBar | UiRole::SecondaryBar => {
            let second = role == UiRole::SecondaryBar;
            let frame = if second {
                &h.secondary_bar
            } else {
                &h.primary_bar
            };
            let bar = history.last_bar(second)?;
            Some(local_graphic(frame, h.bar_graphic(bar).to_vec()).into_owned())
        }
        _ => None, // coverage-exclude: The callers supply only the four retained HUD image roles.
    }
}

/// Apply the HUD descriptors operation to the HUD.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `control` The player's selection and input state.
/// - `credits` The current credit amount.
/// - `pixels` Whether pixels applies to this operation.
/// - `history` The history, if supplied.
/// - `out` The out to update.
pub(in crate::presentation::live) fn hud_descriptors<'a>(
    assets: &'a GameAssets,
    world: &World,
    control: &Control,
    credits: u32,
    pixels: bool,
    history: Option<HudBarHistory>,
    out: &mut Vec<WorldDescriptor<'a>>,
) {
    let h = &assets.live;
    let mut hud = h.selected_hud(assets, world, control);
    if let Some(history) = history {
        [hud.health, hud.secondary_bar] = history.visible();
        hud.restricted = history.restricted();
    }
    let graphic = pixels.then(|| Cow::Owned(credit_graphic(assets, credits)));
    out.push(WorldDescriptor::ui(
        UiRole::Credits,
        &h.credits_frame,
        graphic,
        (272, 16),
        1,
        true,
    ));
    // The resident notice uses the original static art and its independent
    // display pulse. Hiding it suspends the pulse rather than reallocating it.
    let mut notice = WorldDescriptor::ui(
        UiRole::Notice,
        &h.notice_frame,
        None,
        (112, 112),
        0,
        world.credit_warning.visible(),
    );
    notice.pulse = Some(PulseSpec {
        initial_delay: 0,
        period: 8,
        toggle: false,
    });
    out.push(notice);
    let portrait = |role, frame: &'a SpriteFrame, xy, icon: Option<u16>| {
        let (image, shown) = history.map_or((icon, icon.is_some()), |history| {
            let (image, shown, _) = history.portrait(role == UiRole::Secondary);
            (image, shown)
        });
        let slot = portrait_slot(assets, image);
        let graphic = (pixels && shown).then(|| Cow::Owned(portrait_graphic(frame, slot)));
        WorldDescriptor::ui(
            role,
            frame,
            graphic,
            xy,
            if slot.is_some_and(|s| s.class == 0xfe) {
                1
            } else {
                3
            },
            shown,
        )
    };
    let bar = |role, frame: &'a SpriteFrame, value: Option<super::super::hud::Bar>, fallback| {
        let graphic = if pixels {
            value.map(|b| local_graphic(frame, h.bar_graphic(b).to_vec()))
        } else {
            None
        };
        WorldDescriptor::ui(
            role,
            frame,
            graphic,
            value.map_or(fallback, |b| b.position()),
            2,
            value.is_some(),
        )
    };
    out.push(portrait(
        UiRole::Primary,
        &h.primary,
        (272, 48),
        hud.primary_icon,
    ));
    out.push(bar(
        UiRole::PrimaryBar,
        &h.primary_bar,
        hud.health,
        (272, 72),
    ));
    out.push(WorldDescriptor::ui(
        UiRole::Status,
        &h.status,
        None,
        (272, 88),
        0,
        hud.restricted,
    ));
    out.push(portrait(
        UiRole::Secondary,
        &h.secondary,
        (272, 88),
        hud.secondary_icon,
    ));
    out.push(bar(
        UiRole::SecondaryBar,
        &h.secondary_bar,
        hud.secondary_bar,
        (272, 112),
    ));
}
