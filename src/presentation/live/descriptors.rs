//! Mission descriptor collection and a single source-order projection.
//! Geometry observations deliberately avoid generating dynamic tile images.
pub(super) mod hud;
pub(super) use hud::{
    credit_graphic, credit_tile, credit_tiles, hud_descriptors, retained_hud_graphic,
};
pub(super) mod radar;
pub(super) use radar::{radar_animation_frame, radar_descriptors, radar_graphic};

use super::hud::HudBarHistory;
use super::projection::{DescriptorId, DescriptorOrder, Priority, PulseSpec, SpritePass, UiRole};
use super::{bad, Camera, Point};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{
        sprites::{
            FieldImage, SharedSpriteBank, SharedSpriteImages, SpriteFrame, SpriteKind, SpritePiece,
            SpriteSlot,
        },
        TileChunk, TileRef, TILE_BYTES,
    },
    campaign::FlagMotion,
    mission::Cell,
    world::{
        combat::effect::FieldEffect,
        control::{Control, Selection},
        geometry::Position,
        map::MissionSprite,
        Unit, UnitId, UnitLocation, World,
    },
};
use std::{borrow::Cow, collections::BTreeMap};

/// The world descriptor used by the descriptors module.
pub(super) struct WorldDescriptor<'a> {
    /// The identifier of the object to find or update.
    pub(super) id: DescriptorId,
    /// The frame to render, decode, or advance.
    frame: &'a SpriteFrame,
    /// The graphic associated with this world descriptor, when present.
    pub(super) graphic: Option<Cow<'a, TileChunk>>,
    /// The shared bank associated with this world descriptor, when present.
    pub(super) shared_bank: Option<SharedSpriteBank>,
    /// The anchor stored for this world descriptor.
    anchor: Point,
    /// The priority stored for this world descriptor.
    priority: Priority,
    /// The color palette used for selection or rendering.
    palette: u8,
    /// The flips stored for this world descriptor.
    flips: u16,
    /// Whether visible applies to this world descriptor.
    visible: bool,
    /// The pulse associated with this world descriptor, when present.
    pulse: Option<PulseSpec>,
    /// The field effect associated with this world descriptor, when present.
    field_effect: Option<FieldEffect>,
    /// Whether screen space applies to this world descriptor.
    pub(super) screen_space: bool,
}

impl<'a> WorldDescriptor<'a> {
    /// Construct the world descriptor with the supplied initial state.
    ///
    /// - `id` The identifier of the object to find or update.
    /// - `frame` The frame to render, decode, or advance.
    /// - `graphic` The graphic, if supplied.
    /// - `anchor` The anchor used by this operation.
    /// - `coordinate` The coordinate used by this operation.
    /// - `class` The class used by this operation.
    /// - `palette` The color palette used for selection or rendering.
    /// - `flips` The flips used by this operation.
    /// - `visible` Whether visible applies to this operation.
    /// - `screen_space` Whether screen space applies to this operation.
    ///
    /// Returns the constructed world descriptor.
    pub(super) fn new(
        id: DescriptorId,
        frame: &'a SpriteFrame,
        graphic: Option<Cow<'a, TileChunk>>,
        anchor: Point,
        coordinate: i32,
        class: u8,
        palette: u8,
        flips: u16,
        visible: bool,
        screen_space: bool,
    ) -> Self {
        Self {
            id,
            frame,
            graphic,
            shared_bank: None,
            anchor,
            priority: Priority::for_frame(class, coordinate, frame),
            palette,
            flips,
            visible,
            pulse: None,
            field_effect: None,
            screen_space,
        }
    }
    /// Obtain the UI for the world descriptor.
    ///
    /// - `role` The role used by this operation.
    /// - `frame` The frame to render, decode, or advance.
    /// - `graphic` The graphic, if supplied.
    /// - `anchor` The anchor used by this operation.
    /// - `palette` The color palette used for selection or rendering.
    /// - `visible` Whether visible applies to this operation.
    ///
    /// Returns the constructed world descriptor.
    fn ui(
        role: UiRole,
        frame: &'a SpriteFrame,
        graphic: Option<Cow<'a, TileChunk>>,
        anchor: Point,
        palette: u8,
        visible: bool,
    ) -> Self {
        // Screen-coordinate payloads store X first; 12F6 uses that first
        // coordinate even though world-coordinate payloads store Y first.
        let mut descriptor = Self::new(
            DescriptorId::Ui(role),
            frame,
            graphic,
            anchor,
            anchor.0,
            role.class(),
            palette,
            0,
            visible,
            true,
        );
        if role == UiRole::Selection {
            descriptor.pulse = Some(PulseSpec {
                initial_delay: 0,
                period: 10,
                toggle: true,
            });
        }
        descriptor
    }
}

/// Obtain the local graphic for the descriptors.
///
/// - `frame` The frame to render, decode, or advance.
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the local graphic.
fn local_graphic(frame: &SpriteFrame, bytes: Vec<u8>) -> Cow<'_, TileChunk> {
    Cow::Owned(TileChunk {
        first: frame.pieces.iter().map(|p| p.tile.id()).min().unwrap_or(0),
        bytes,
    })
}

/// Apply the unit descriptors operation to the descriptors.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `u` The u used by this operation.
/// - `body_position` The body position, if supplied.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `shared_images` The shared images used by this operation.
/// - `out` The out to update.
pub(super) fn unit_descriptors<'a>(
    assets: &'a GameAssets,
    u: &Unit,
    body_position: Option<Position>,
    camera: Camera,
    shared_images: SharedSpriteImages,
    out: &mut Vec<WorldDescriptor<'a>>,
) {
    if !u.allocated() {
        return;
    }
    // FIELD sprites project unsigned coordinates. A tracked off-map
    // position must clip away even at the north-west camera limit.
    let sprite_position = |position: Position| Position {
        x: i32::from(position.x as u16),
        y: i32::from(position.y as u16),
    };
    let pos = sprite_position(body_position.unwrap_or(Position::OFF_MAP));
    let mut xy = camera.screen(pos);
    let b = &assets.battlefield;
    let class = u.sprite_priority_class;
    // Compositing clips deployed units against the shroud, including
    // sprites that straddle its edge.
    if u.kind.id() == 16 {
        let secondary = u.spice.terrain_sprite;
        // A hide suppresses pixels but retains the exact last image/key.
        let frame = secondary.frame(&b.sprites);
        if let Some(f) = frame {
            let secondary_position = sprite_position(u.script_position());
            out.push(WorldDescriptor::new(
                DescriptorId::UnitSecondary(u.id),
                f,
                None,
                camera.screen(secondary_position),
                secondary_position.y,
                class,
                0,
                0,
                secondary.visible_frame().is_some(),
                false,
            ));
        }
    }
    if u.sprite_rough_marker {
        let (dx, dy) = b.sprites.rough_offsets[usize::from(u.motion.rough_offset & 7)];
        xy.0 += dx;
        xy.1 += dy;
    }
    if let Some((frame, graphic)) = b.sprites.field_frame(u.sprite) {
        let shared_bank = match u.sprite.image {
            FieldImage::Slot(slot) => SharedSpriteBank::for_slot(slot),
            _ => None,
        };
        let graphic = shared_bank
            .and_then(|bank| shared_images.graphic(bank, &b.sprites))
            .or(graphic);
        let mut descriptor = WorldDescriptor::new(
            DescriptorId::UnitBody(u.id),
            frame,
            graphic.map(Cow::Borrowed),
            xy,
            pos.y,
            class,
            u.sprite.palette,
            u.sprite.flips,
            body_position.is_some() && !u.combat.body_hidden,
            false,
        );
        descriptor.shared_bank = shared_bank;
        let effect = u.combat.effect;
        descriptor.field_effect = effect.has_display_pulse().then_some(effect);
        out.push(descriptor);
    }
}

/// Apply the marker descriptors operation to the descriptors.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `_control` The player's selection and input state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `out` The out to update.
pub(super) fn marker_descriptors<'a>(
    assets: &'a GameAssets,
    world: &World,
    _control: &Control,
    camera: Camera,
    out: &mut Vec<WorldDescriptor<'a>>,
) {
    for b in world.buildings().iter().filter(|b| b.placed()) {
        let pos = Position {
            x: i32::from(b.origin.x) * 256,
            y: i32::from(b.origin.y) * 256,
        };
        if let Some((marker, period, publication)) = world.published_building_indicator(b.id) {
            let restored = world
                .restored_building_indicator_sprite(b.id)
                .and_then(|sprite| {
                    assets
                        .battlefield
                        .sprites
                        .field_frame(sprite)
                        .map(|(frame, graphic)| (frame, graphic, sprite.palette, sprite.flips))
                });
            let Some((frame, graphic, palette, flips)) = restored.or_else(|| {
                assets
                    .live
                    .indicator_frame(marker)
                    .map(|frame| (frame, None, 0, 0))
            }) else {
                continue;
            };
            let mut descriptor = WorldDescriptor::new(
                DescriptorId::BuildingMarker(b.id, publication),
                frame,
                graphic.map(Cow::Borrowed),
                camera.screen(pos),
                pos.y,
                3,
                palette,
                flips,
                true,
                false,
            );
            descriptor.pulse = Some(PulseSpec {
                initial_delay: period,
                period,
                toggle: false,
            });
            out.push(descriptor);
        }
    }
}

/// Obtain the cursor slot for the descriptors.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `id` The identifier of the object to find or update.
/// - `role` The role used by this operation.
/// - `xy` The xy used by this operation.
/// - `visible` Whether visible applies to this operation.
/// - `pixels` Whether pixels applies to this operation.
///
/// Returns the cursor slot if it is available.
fn cursor_slot<'a>(
    assets: &'a GameAssets,
    id: u16,
    role: UiRole,
    xy: Point,
    visible: bool,
    pixels: bool,
) -> Option<WorldDescriptor<'a>> {
    let s = assets.battlefield.sprites.slots.get(usize::from(id))?;
    let f = s.frame.as_ref()?;
    let graphic = if !pixels || !visible {
        None
    } else if s.kind == SpriteKind::Cursor {
        s.graphic
            .as_ref()
            .map(|g| local_graphic(f, g.bytes.clone()))
    } else {
        s.graphic.as_ref().map(Cow::Borrowed)
    };
    Some(WorldDescriptor::ui(role, f, graphic, xy, 0, visible))
}

/// Apply the cursor descriptors operation to the descriptors.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `control` The player's selection and input state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `cursor` The current pointer position or cursor state.
/// - `relative_grid` The relative grid, if supplied.
/// - `ceremony` Whether ceremony applies to this operation.
/// - `pixels` Whether pixels applies to this operation.
/// - `out` The out to update.
pub(super) fn cursor_descriptors<'a>(
    assets: &'a GameAssets,
    world: &World,
    control: &Control,
    camera: Camera,
    cursor: Point,
    relative_grid: Option<Cell>,
    ceremony: bool,
    pixels: bool,
    out: &mut Vec<WorldDescriptor<'a>>,
) {
    let b = &assets.battlefield;
    let sprites = &b.sprites;
    let mut main = None;
    let mut selection = None;
    if !ceremony {
        if let Some((_, kind)) = control.ready_placement(world) {
            if let Some(c) =
                relative_grid.or_else(|| camera.placement_cell(assets, world, control, cursor))
            {
                let shape = &b.animations.footprints
                    [usize::from(assets.catalog.buildings[kind.id()].footprint_id)];
                let placement = world.placement(assets, world.mission.house, kind, c);
                let parts = if placement.score >= 0 {
                    Some((
                        &sprites.placement_cursors[usize::from(placement.score.min(15) as u8)],
                        sprites.slots[1]
                            .graphic
                            .as_ref()
                            .expect("validated default cursor"),
                        &sprites.secondary_cursor,
                    ))
                } else {
                    let slot = &sprites.slots
                        [usize::from(shape.placement_selectors[usize::from(!placement.valid)])];
                    slot.frame
                        .as_ref()
                        .zip(slot.graphic.as_ref())
                        .map(|(f, g)| (f, g, g))
                };
                if let Some((frame, primary, secondary)) = parts {
                    let graphic = pixels.then(|| {
                        Cow::Owned(TileChunk {
                            first: 1980,
                            bytes: primary
                                .bytes
                                .iter()
                                .chain(&secondary.bytes)
                                .copied()
                                .collect(),
                        })
                    });
                    let anchor = if relative_grid.is_some() {
                        cursor
                    } else {
                        camera.screen(Position {
                            x: i32::from(c.x) * 256,
                            y: i32::from(c.y) * 256,
                        })
                    };
                    main = Some(WorldDescriptor::ui(
                        UiRole::Cursor,
                        frame,
                        graphic,
                        anchor,
                        0,
                        true,
                    ));
                } else {
                    main = cursor_slot(assets, 0, UiRole::Cursor, cursor, true, pixels);
                }
            }
        }
        if main.is_none() {
            let mut first = 0;
            match control.selection {
                Some(Selection::Unit(id)) => {
                    if let Some(u) = world.unit(id) {
                        if let Some(pos) = u.position() {
                            let own = u.owner == world.mission.house && u.kind.id() != 6;
                            first = if own { 5 } else { 0 };
                            selection = cursor_slot(
                                assets,
                                if own { 6 } else { 29 },
                                UiRole::Selection,
                                camera.screen(pos),
                                true,
                                pixels,
                            );
                        }
                    }
                }
                Some(Selection::Building(id)) => {
                    if let Some(building) = world.building(id) {
                        let shape = &b.animations.footprints[usize::from(
                            assets.catalog.buildings[building.kind.id()].footprint_id,
                        )];
                        let pos = Position {
                            x: i32::from(building.origin.x) * 256,
                            y: i32::from(building.origin.y) * 256,
                        };
                        if world.palace_aim_cursor(id) {
                            first = 5;
                        }
                        selection = cursor_slot(
                            assets,
                            shape.hover_selector,
                            UiRole::Selection,
                            camera.screen(pos),
                            true,
                            pixels,
                        );
                    }
                }
                None => {}
            }
            main = cursor_slot(assets, first, UiRole::Cursor, cursor, true, pixels);
        }
    }
    if let Some(d) = main.or_else(|| cursor_slot(assets, 1, UiRole::Cursor, cursor, false, pixels))
    {
        out.push(d);
    }
    if let Some(d) =
        selection.or_else(|| cursor_slot(assets, 6, UiRole::Selection, cursor, false, pixels))
    {
        out.push(d);
    }
}

/// Geometry follows the last input-tail request, and the selection
/// remains hidden until its independent image settles. Both banks are
/// sampled by the immutable publication, not by this geometry visitor.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `control` The player's selection and input state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `cursor` The current pointer position or cursor state.
/// - `relative_grid` The relative grid, if supplied.
/// - `request` The request used by this operation.
/// - `state` The state used by this operation.
/// - `ceremony` Whether ceremony applies to this operation.
/// - `out` The out to update.
pub(super) fn retained_cursor_descriptors<'a>(
    assets: &'a GameAssets,
    world: &World,
    control: &Control,
    camera: Camera,
    cursor: Point,
    relative_grid: Option<Cell>,
    request: super::cursor::CursorRequest,
    state: super::cursor::CursorPublication,
    ceremony: bool,
    out: &mut Vec<WorldDescriptor<'a>>,
) {
    let shapes = state.geometry();
    let anchor = if request.grid_limit.is_some() && relative_grid.is_none() {
        camera
            .placement_cell(assets, world, control, cursor)
            .map_or(cursor, |c| {
                camera.screen(Position {
                    x: i32::from(c.x) * 256,
                    y: i32::from(c.y) * 256,
                })
            })
    } else {
        cursor
    };
    if let Some(frame) = shapes[0].frame(assets) {
        out.push(WorldDescriptor::ui(
            UiRole::Cursor,
            frame,
            None,
            anchor,
            state.palette(),
            !ceremony && state.visible(0),
        ));
    }
    if let Some(frame) = shapes[1].frame(assets) {
        let position = request.selected_position(world).map(|p| camera.screen(p));
        out.push(WorldDescriptor::ui(
            UiRole::Selection,
            frame,
            None,
            position.unwrap_or(cursor),
            0,
            !ceremony && state.visible(1) && position.is_some(),
        ));
    }
}

/// The direct diagnostic raster uses the already displayed flag position;
/// the frame preparation callback instead projects the new position.
#[derive(Clone, Copy)]
pub(super) enum CeremonySprites<'a> {
    /// The published alternative for ceremony sprites.
    Published(Option<&'a FlagMotion>),
    /// The prepared alternative for ceremony sprites.
    Prepared(Option<&'a FlagMotion>),
}
impl CeremonySprites<'_> {
    /// Obtain the flag for the ceremony sprites.
    ///
    /// Returns the flag if it is available.
    fn flag(self) -> Option<(FlagMotion, [i16; 2], bool)> {
        match self {
            Self::Published(flag) => {
                flag.map(|f| (*f, f.published.unwrap_or(f.position), f.published.is_some()))
            }
            Self::Prepared(flag) => flag.map(|f| (*f, f.position, true)),
        }
    }
}

/// Obtain the mission descriptors for the descriptors.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `camera` The battlefield camera used for coordinate projection.
/// - `control` The player's selection and input state.
/// - `cursor` The current pointer position or cursor state.
/// - `credits` The current credit amount.
/// - `ceremony` The ceremony, if supplied.
/// - `relative_grid` The relative grid, if supplied.
/// - `pixels` Whether pixels applies to this operation.
/// - `radar_pixels` Whether a standalone radar image is needed.
/// - `history` The history, if supplied.
///
/// Returns the collection of mission descriptors.
pub(super) fn mission_descriptors<'a>(
    assets: &'a GameAssets,
    world: &World,
    camera: Camera,
    control: &Control,
    cursor: Point,
    credits: u32,
    ceremony: Option<CeremonySprites<'_>>,
    relative_grid: Option<Cell>,
    pixels: bool,
    radar_pixels: bool,
    history: Option<HudBarHistory>,
) -> Vec<WorldDescriptor<'a>> {
    let mut out = Vec::new();
    hud_descriptors(assets, world, control, credits, pixels, history, &mut out);
    radar_descriptors(assets, world, radar_pixels, &mut out);
    cursor_descriptors(
        assets,
        world,
        control,
        camera,
        cursor,
        relative_grid,
        ceremony.is_some(),
        pixels,
        &mut out,
    );
    let mut residents = Vec::new();
    let shared_images = world.map.shared_sprite_images();
    for u in world.units() {
        let body_position = match u.location {
            UnitLocation::InBuilding(id)
                if world
                    .allocated_building(id)
                    .is_some_and(|b| b.kind.id() == 12) =>
            {
                Some(u.script_position())
            }
            _ => u.position(),
        };
        unit_descriptors(
            assets,
            u,
            body_position,
            camera,
            shared_images,
            &mut residents,
        );
    }
    let sprites = &assets.battlefield.sprites;
    for a in world.map.sprite_animations() {
        if let Some(slot) = sprites.slots.get(usize::from(a.slot)) {
            if let Some(frame) = &slot.frame {
                let palette = if slot.class == 0x0b {
                    0
                } else {
                    sprites.owner_palettes[a.owner.id()]
                };
                let shared_bank = SharedSpriteBank::for_slot(a.slot);
                let graphic = shared_bank
                    .and_then(|bank| shared_images.graphic(bank, sprites))
                    .or(slot.graphic.as_ref());
                // Effect descriptors publish even over shroud. The two
                // position components are unsigned at projection, so
                // an offset across the north or west edge clips away.
                let position = Position {
                    x: i32::from(a.position.x as u16),
                    y: i32::from(a.position.y as u16),
                };
                let mut descriptor = WorldDescriptor::new(
                    DescriptorId::Effect(a.id, a.frame_index),
                    frame,
                    graphic.map(Cow::Borrowed),
                    camera.screen(position),
                    position.y,
                    slot.class,
                    palette,
                    0,
                    true,
                    false,
                );
                descriptor.shared_bank = shared_bank;
                residents.push(descriptor);
            }
        }
    }
    marker_descriptors(assets, world, control, camera, &mut residents);
    if let Some((flag, [x, y], visible)) = ceremony.and_then(CeremonySprites::flag) {
        let frame = &assets.campaign.flag.frames[usize::from(flag.selector)];
        let xy = (i32::from(x), i32::from(y));
        residents.push(WorldDescriptor::new(
            DescriptorId::Flag,
            frame,
            None,
            xy,
            xy.0,
            16,
            flag.palette,
            0,
            visible,
            true,
        ));
    }
    let rank: BTreeMap<_, _> = world
        .map
        .sprite_order()
        .iter()
        .copied()
        .enumerate()
        .map(|(rank, id)| (id, rank))
        .collect();
    let resident_id = |id| match id {
        DescriptorId::BuildingMarker(id, _) => MissionSprite::Marker(id),
        DescriptorId::UnitBody(id) => MissionSprite::Body(id),
        DescriptorId::UnitSecondary(id) => MissionSprite::Secondary(id),
        DescriptorId::Effect(id, _) => MissionSprite::Effect(id),
        DescriptorId::Flag => MissionSprite::ResultFlag,
        _ => unreachable!("non-world descriptor in resident list"), // coverage-exclude: Only the field, effect, building marker and ceremony flag constructors append to residents.
    };
    residents.retain(|d| rank.contains_key(&resident_id(d.id)));
    residents.sort_unstable_by_key(|d| rank[&resident_id(d.id)]);
    out.extend(residents);
    out
}

/// Mission and ceremony order is established by allocation/release,
/// before display observes it. The persistent UI is a higher-class prefix;
/// do not reinsert world identities against their later display-time keys.
///
/// - `descriptors` The descriptors used by this operation.
/// - `order` The order to assign or inspect.
pub(super) fn prepare_mission_order(
    descriptors: &[WorldDescriptor<'_>],
    order: &mut DescriptorOrder<DescriptorId>,
) {
    let ui: Vec<_> = descriptors
        .iter()
        .filter(|d| matches!(d.id, DescriptorId::Ui(_)))
        .map(|d| (d.id, d.priority))
        .collect();
    order.reconcile(&ui);
    order.append_preordered(
        descriptors
            .iter()
            .filter(|d| !matches!(d.id, DescriptorId::Ui(_)))
            .map(|d| d.id),
    );
}

/// Both geometry-only observations and actual raster publication use
/// this same visitor, with hidden nodes kept resident but not counted.
///
/// - `descriptors` The descriptors used by this operation.
/// - `order` The order to assign or inspect.
/// - `pass` The pass to update.
/// - `visited` The visited, if supplied.
/// - `emit` The emit used by this operation.
pub(super) fn project<'d, 'a>(
    descriptors: &'d [WorldDescriptor<'a>],
    order: &mut DescriptorOrder<DescriptorId>,
    pass: &mut SpritePass,
    visited: Option<&mut Vec<UnitId>>,
    emit: impl FnMut(&'d WorldDescriptor<'a>, SpritePiece, Point),
) {
    project_view(descriptors, order, pass, visited, None, &[], emit)
}

/// Visit the admitted list once, advancing effects before view clipping.
///
/// - `descriptors` Complete descriptor sources.
/// - `order` Retained ordering.
/// - `pass` Timeline observation.
/// - `visited` Optional body effect history.
/// - `bounds` Additional clip relative to the Classic camera.
/// - `markers` Other units sharing the primary marker and its blink phase.
/// - `emit` Accepted piece consumer.
pub(super) fn project_view<'d, 'a>(
    descriptors: &'d [WorldDescriptor<'a>],
    order: &mut DescriptorOrder<DescriptorId>,
    pass: &mut SpritePass,
    mut visited: Option<&mut Vec<UnitId>>,
    bounds: Option<[i32; 4]>,
    markers: &[Point],
    mut emit: impl FnMut(&'d WorldDescriptor<'a>, SpritePiece, Point),
) {
    let keys: Vec<_> = descriptors.iter().map(|d| (d.id, d.priority)).collect();
    let by_id: BTreeMap<_, _> = descriptors.iter().map(|d| (d.id, d)).collect();
    let admitted = order.reconcile(&keys);
    pass.retain_pulses(
        &admitted
            .iter()
            .filter_map(|id| by_id[id].pulse.map(|p| (*id, p)))
            .collect(),
    );
    for id in admitted {
        let d = by_id[id];
        if !pass.descriptor_visible(d.id, d.visible, d.pulse) {
            continue;
        }
        if let (DescriptorId::UnitBody(id), Some(mut effect)) = (d.id, d.field_effect) {
            // An admitted visible body advances its effect even if its
            // pieces later clip against the viewport.
            if let Some(visited) = visited.as_mut() {
                effect.advance_display(1);
                visited.push(id);
            }
            if !effect.visible() {
                continue;
            }
        }
        // Clip each marker independently, including when the primary is offscreen.
        let extra = if d.id == DescriptorId::Ui(UiRole::Selection) {
            markers
        } else {
            &[]
        };
        for anchor in std::iter::once(d.anchor).chain(extra.iter().copied()) {
            for piece in &d.frame.pieces {
                let Some(p) = piece.project_in(anchor, d.palette, d.flips, bounds) else {
                    continue;
                };
                let xy = (anchor.0 + i32::from(p.x), anchor.1 + i32::from(p.y));
                emit(d, p, xy);
            }
        }
    }
}

#[cfg(test)]
mod tests;
