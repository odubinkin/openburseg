//! Product and Starport modal display publication. The modal owns its
//! retained descriptor order, not the suspended mission's object list.
use super::{
    bad, blit_world_piece,
    descriptors::{credit_tiles, project, WorldDescriptor},
    hud::HudBarHistory,
    product_icon_palette,
    projection::{DescriptorId, ModalRole, SpriteTimeline},
    MissionFrames, Point, Raster, TerrainSnapshot, HEIGHT, WIDTH,
};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{color_rgb, sprites::SpriteFrame, TileChunk},
    catalog::{
        panel::{CardArt, Panel, PowerIndicator},
        Family,
    },
    world::{
        control::{panel_kind, product::ProductModal, Control, PanelKind, Selection},
        BuildingId, World,
    },
};
use std::borrow::Cow;

/// The damage mosaic used by the modal module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamageMosaic {
    /// The tiles stored for this damage mosaic.
    pub tiles: [u8; 256],
    /// The color palette used for selection or rendering.
    pub palette: u8,
}

impl DamageMosaic {
    /// 007E8E samples four groups of eight words at stride 22 words,
    /// starting sixteen bytes into the primary HUD image. Two adjacent
    /// four-tile bar images suffice; no emulated address space is needed.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `starport` Whether starport applies to this operation.
    /// - `primary` The primary used by this operation.
    /// - `secondary` The secondary used by this operation.
    ///
    /// Returns the constructed damage mosaic.
    pub fn from_bars(
        assets: &GameAssets,
        starport: bool,
        primary: &[u8; 128],
        secondary: &[u8; 128],
    ) -> Self {
        let colors = &assets.live.damage_colors[usize::from(starport)];
        let word = |at: usize| {
            let buffer = if at < 128 { primary } else { secondary };
            let at = at % 128;
            u16::from_be_bytes([buffer[at], buffer[at + 1]])
        };
        let mut tiles = [0; 256];
        for y in 0..4 {
            for x in 0..2 {
                let row = std::array::from_fn::<_, 4, _>(|i| {
                    let v = word(16 + y * 44 + x * 8 + i * 2);
                    colors[usize::from(v >> 12)] * 17
                });
                let start = (y * 2 + x) * 32;
                for tile_row in tiles[start..start + 32].chunks_exact_mut(4) {
                    tile_row.copy_from_slice(&row);
                }
            }
        }
        Self {
            tiles,
            palette: if word(16) & 15 == 2 { 1 } else { 2 },
        }
    }

    /// Obtain the capture for the damage mosaic.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the structure involved in the operation.
    /// - `starport` Whether starport applies to this operation.
    /// - `history` The history, if supplied.
    ///
    /// Returns the constructed damage mosaic.
    fn capture(
        assets: &GameAssets,
        world: &World,
        id: BuildingId,
        starport: bool,
        history: Option<HudBarHistory>,
    ) -> Self {
        // Input suspends for the modal before the source HUD refresh tail.
        // Sample the retained mission images, not the producer's new values.
        if let Some(history) = history {
            let [primary, secondary] = history.images(&assets.live);
            return Self::from_bars(assets, starport, &primary, &secondary);
        }
        // A standalone preview has no preceding mission observation.
        let control = Control {
            selection: Some(Selection::Building(id)),
            ..Default::default()
        };
        let hud = assets.live.selected_hud(assets, world, &control);
        let primary = hud
            .health
            .map(|b| assets.live.bar_graphic(b))
            .unwrap_or([0; 128]);
        let secondary = hud
            .secondary_bar
            .map(|b| assets.live.bar_graphic(b))
            .unwrap_or([0; 128]);
        Self::from_bars(assets, starport, &primary, &secondary)
    }
}

/// Separate state for a single open product or market window. The
/// mission's retained identities/pulses remain suspended on the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModalProjection {
    /// The facility producing or offering the selected item.
    producer: BuildingId,
    /// The timeline stored for this modal projection.
    timeline: SpriteTimeline,
    /// The amount of damage to apply.
    damage: DamageMosaic,
    /// The card tail stored for this modal projection.
    card_tail: [u8; CardArt::SHARED_TAIL_BYTES],
    /// The ground associated with this modal projection, when present.
    ground: Option<TerrainSnapshot>,
}

/// Obtain the initial card tail for the modal.
///
/// - `assets` The loaded game assets and tables used for this operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
pub(super) fn initial_card_tail(assets: &GameAssets) -> Result<[u8; CardArt::SHARED_TAIL_BYTES]> {
    // The shared battlefield image occupies the last card tile until a
    // larger card publishes over it. Mission restoration reloads this art.
    /// Shared card tile used by initial card tail.
    const SHARED_CARD_TILE: u16 = 980;
    let tile = assets.battlefield.atlas.tile(SHARED_CARD_TILE, None)
        .ok_or_else(|| bad("shared card tile"))?;
    Ok(tile[12..].try_into().unwrap())
}

impl ModalProjection {
    /// Construct the modal projection with the supplied initial state.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the structure involved in the operation.
    /// - `mission` The scenario definition or mission state to use.
    ///
    /// Returns the modal projection on success, or the error that prevented it from being created.
    pub fn new(
        assets: &GameAssets,
        world: &World,
        id: BuildingId,
        mission: &SpriteTimeline,
    ) -> Result<Self> {
        let starport = world
            .building(id)
            .ok_or_else(|| bad("modal producer"))?
            .kind
            .id()
            == 11;
        Ok(Self {
            producer: id,
            timeline: mission.enter_modal(),
            damage: DamageMosaic::capture(assets, world, id, starport, mission.hud_history()),
            card_tail: initial_card_tail(assets)?,
            ground: None,
        })
    }

    /// Construct the modal projection from the supplied mission frame.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the structure involved in the operation.
    /// - `mission` The scenario definition or mission state to use.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_mission_frame(
        assets: &GameAssets,
        world: &World,
        id: BuildingId,
        mission: &MissionFrames,
    ) -> Result<Self> {
        let mut modal = Self::new(assets, world, id, mission.history())?;
        modal.ground = mission.published_terrain().cloned();
        Ok(modal)
    }

    /// Read the producer recorded in the modal projection.
    ///
    /// Returns the producer.
    pub fn producer(&self) -> BuildingId {
        self.producer
    }
    /// Obtain the damage for the modal projection.
    ///
    /// Returns the damage.
    pub fn damage(&self) -> &DamageMosaic {
        &self.damage
    }
    /// Obtain the card tiles for the modal projection.
    ///
    /// - `card` The card used by this operation.
    ///
    /// Returns the card tiles.
    pub(super) fn card_tiles<'a>(&mut self, card: &'a CardArt) -> Cow<'a, [u8]> {
        card.retain_shared_pixels(&mut self.card_tail);
        card.modal_tiles(&self.card_tail)
    }

    /// Obtain the retained ground for the modal projection.
    ///
    /// Returns the retained ground if it is available.
    pub(super) fn retained_ground(&self) -> Option<&TerrainSnapshot> {
        self.ground.as_ref()
    }
    /// Obtain the observe for the modal projection.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `selected` The selected used by this operation.
    /// - `credits` The current credit amount.
    /// - `modal` The modal used by this operation.
    /// - `tick` The logical tick at which to perform the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn observe(
        &mut self,
        assets: &GameAssets,
        world: &World,
        selected: usize,
        credits: u32,
        modal: &ProductModal,
        tick: u32,
    ) -> Result<()> {
        if self.timeline.has_observed(tick) {
            return Ok(());
        }
        let descriptors = collect(
            assets,
            world,
            self.producer,
            selected,
            credits,
            None,
            Some(modal),
            &self.damage,
            false,
        )?;
        // Only the construction yard can visit the Barracks card before
        // the shorter refinery card. Observe every card even when the host
        // renders only the last of several display steps.
        if world.building(self.producer).is_some_and(|b| b.kind.id() == 8) {
            let slot = world.ordinary_product_grid(assets, self.producer)[selected];
            let detail = world.product_detail(assets, self.producer, slot)
                .ok_or_else(|| bad("product card detail"))?;
            if let Some(card) = assets.production.card(detail.family, detail.picture) {
                card.retain_shared_pixels(&mut self.card_tail);
            }
        }
        let mut order = self.timeline.retained_order();
        let mut pass = self.timeline.begin(tick);
        project(
            &descriptors,
            &mut order,
            &mut pass,
            None,
            |_, _, _| {},
        );
        self.timeline.commit_order(tick, pass, order);
        Ok(())
    }
}

/// Obtain the descriptor for the modal.
///
/// - `role` The role used by this operation.
/// - `frame` The frame to render, decode, or advance.
/// - `xy` The xy used by this operation.
/// - `bank` The resource or memory bank to use.
/// - `flips` The flips used by this operation.
/// - `visible` Whether visible applies to this operation.
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the descriptor.
fn descriptor<'a>(
    role: ModalRole,
    frame: &'a SpriteFrame,
    xy: Point,
    bank: u8,
    flips: u16,
    visible: bool,
    bytes: Option<Vec<u8>>,
) -> WorldDescriptor<'a> {
    let graphic = bytes.map(|bytes| {
        Cow::Owned(TileChunk {
            first: frame.pieces.iter().map(|p| p.tile.id()).min().unwrap_or(0),
            bytes,
        })
    });
    WorldDescriptor::new(
        DescriptorId::Modal(role),
        frame,
        graphic,
        xy,
        xy.0,
        role.class(),
        bank,
        flips,
        visible,
        true,
    )
}

/// Obtain the collect for the modal.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `id` The identity of the structure involved in the operation.
/// - `selected` The selected used by this operation.
/// - `credits` The current credit amount.
/// - `animated_cursor` The animated cursor, if supplied.
/// - `modal` The modal, if supplied.
/// - `damage` The amount of damage to apply.
/// - `pixels` Whether pixels applies to this operation.
///
/// Returns the computed value, or an error if the operation cannot complete.
pub(super) fn collect<'a>(
    assets: &'a GameAssets,
    world: &World,
    id: BuildingId,
    selected: usize,
    credits: u32,
    animated_cursor: Option<Point>,
    modal: Option<&ProductModal>,
    damage: &DamageMosaic,
    pixels: bool,
) -> Result<Vec<WorldDescriptor<'a>>> {
    let h = &assets.live;
    let b = world
        .building(id)
        .ok_or_else(|| bad("selected producer disappeared"))?;
    let kind = panel_kind(b.kind.id()).ok_or_else(|| bad("unsupported product panel"))?;
    let starport = kind == PanelKind::Starport;
    let family = if matches!(kind, PanelKind::Factory | PanelKind::Starport) {
        Family::Field
    } else {
        Family::Building
    };
    let panel = if starport {
        Panel::Starport
    } else if family == Family::Building {
        Panel::Building
    } else {
        Panel::Field
    };
    let slots = if starport {
        &h.starport_slots
    } else {
        &h.panel_slots
    };
    let grid = h.product_grid(assets, world, id);
    let v = *grid
        .get(selected)
        .ok_or_else(|| bad("product grid selection"))?;
    if grid.len() > slots.len() {
        return Err(bad("modal grid capacity")); // coverage-exclude: The grids cap entries at the fixed number of slots required by the loader.
    }
    let mut out = Vec::new();
    // Original allocation order: credit, cursor, ordinary power, icons,
    // labels, Starport animation pair, and the hidden damage mosaic.
    out.push(descriptor(
        ModalRole::Credits,
        &h.credits_frame,
        (264, 16),
        1,
        0,
        true,
        pixels.then(|| credit_tiles(assets, credits)),
    ));
    let xy = modal
        .map(|m| m.cursor)
        .or(animated_cursor)
        .unwrap_or(slots[selected].0);
    let blink = modal.and_then(|m| m.blink_frame);
    out.push(descriptor(
        ModalRole::Cursor,
        &h.panel_cursor,
        xy,
        0,
        0,
        true,
        pixels.then(|| h.modal_cursor_graphic(starport, blink)),
    ));
    if !starport {
        let detail = world
            .product_detail(assets, id, v)
            .ok_or_else(|| bad("product card detail"))?;
        let shape = if let Some(m) = modal {
            m.power
        } else {
            match detail.power {
                PowerIndicator::Shape(s) => Some(s),
                _ => None,
            }
        };
        // Hidden indicator stays allocated. Its fallback frame is never emitted.
        let frame = h
            .product_power_shapes
            .get(usize::from(shape.unwrap_or(0)))
            .and_then(|&i| h.product_power_frames.get(usize::from(i)))
            .ok_or_else(|| bad("power frame selector"))?;
        let mut power = descriptor(
            ModalRole::Power,
            frame,
            h.product_power_position,
            0,
            0,
            shape.is_some(),
            None,
        );
        if pixels {
            power.graphic = Some(Cow::Owned(TileChunk {
                first: 748,
                bytes: h.product_power_tiles.clone(),
            }));
        }
        out.push(power);
    }
    for (i, &entry) in grid.iter().enumerate() {
        let Some(tiles) = assets.production.icon(panel, entry) else {
            return Err(bad("missing modal icon"));
        };
        let (xy, frame) = &slots[i];
        out.push(descriptor(
            ModalRole::Slot(i as u8),
            frame,
            *xy,
            product_icon_palette(panel, entry),
            0,
            true,
            pixels.then(|| tiles.to_vec()),
        ));
    }
    for (i, (xy, frame)) in h.panel_labels.iter().enumerate() {
        let tiles = assets
            .production
            .label_icon(family, i)
            .ok_or_else(|| bad("missing modal label"))?;
        out.push(descriptor(
            ModalRole::Label(i as u8),
            frame,
            *xy,
            0,
            0,
            true,
            pixels.then(|| tiles.to_vec()),
        ));
    }
    if starport {
        let anim = &world.starport.animation;
        let (_, frame) = h
            .starport_crane
            .get(anim.crane)
            .ok_or_else(|| bad("crane frame"))?;
        let (xy, _) = h
            .starport_crane
            .get(anim.crane_position)
            .ok_or_else(|| bad("crane position"))?;
        // These are views of named extracted background art, not shared
        // simulated tile memory. The motion changes the same descriptor.
        let data = |frame: &SpriteFrame| {
            let start = frame.pieces.iter().map(|p| p.tile.id()).min().unwrap_or(0) as usize * 32;
            let end = frame
                .pieces
                .iter()
                .map(|p| usize::from(p.tile.id()) + p.columns() * p.rows())
                .max()
                .unwrap_or(0)
                * 32;
            assets
                .production
                .starport
                .tiles
                .get(start..end)
                .map(|v| v.to_vec())
        };
        out.push(descriptor(
            ModalRole::Crane,
            frame,
            if anim.motion_positioned { *xy } else { (0, 0) },
            0,
            0,
            true,
            if pixels { data(frame) } else { None },
        ));
        let xy = *h
            .starport_flight_positions
            .get(anim.flight)
            .ok_or_else(|| bad("flight frame"))?;
        out.push(descriptor(
            ModalRole::Flight,
            &h.starport_flight,
            if anim.motion_positioned { xy } else { (0, 0) },
            0,
            u16::from(anim.flight_flip),
            true,
            if pixels {
                data(&h.starport_flight)
            } else {
                None
            },
        ));
    }
    let visible = modal.map_or(
        if starport {
            matches!(v, 29 | 31)
        } else {
            selected == 1
        },
        |m| m.damage_visible,
    );
    out.push(descriptor(
        ModalRole::Damage,
        &h.damage_frame,
        (192, 104),
        damage.palette,
        0,
        visible,
        pixels.then(|| damage.tiles.to_vec()),
    ));
    Ok(out)
}

/// Logical emitted piece record for source comparisons and headless tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModalPiece {
    /// The role stored for this modal piece.
    pub role: ModalRole,
    /// The horizontal coordinate.
    pub x: i32,
    /// The vertical coordinate.
    pub y: i32,
    /// The size stored for this modal piece.
    pub size: u16,
    /// The attribute stored for this modal piece.
    pub attribute: u16,
}
/// Obtain the modal piece trace for the modal.
///
/// - `assets` The loaded game assets and tables used for this operation.
/// - `world` The mission world with the current entity and terrain state.
/// - `id` The identity of the structure involved in the operation.
/// - `selected` The selected used by this operation.
/// - `credits` The current credit amount.
/// - `modal` The modal used by this operation.
/// - `projection` The projection to update.
/// - `tick` The logical tick at which to perform the operation.
///
/// Returns the resulting collection of `ModalPiece` records, or an error if the operation cannot complete.
pub fn modal_piece_trace(
    assets: &GameAssets,
    world: &World,
    id: BuildingId,
    selected: usize,
    credits: u32,
    modal: &ProductModal,
    projection: &mut ModalProjection,
    tick: u32,
) -> Result<Vec<ModalPiece>> {
    if projection.producer != id {
        return Err(bad("stale modal projection"));
    }
    let descriptors = collect(
        assets,
        world,
        id,
        selected,
        credits,
        None,
        Some(modal),
        &projection.damage,
        false,
    )?;
    let mut order = projection.timeline.retained_order();
    let mut pass = projection.timeline.begin(tick);
    let mut pieces = Vec::new();
    project(
        &descriptors,
        &mut order,
        &mut pass,
        None,
        |d, p, xy| {
            let DescriptorId::Modal(role) = d.id else {
                unreachable!() // coverage-exclude: The modal collector constructs every descriptor with a modal role.
            };
            pieces.push(ModalPiece {
                role,
                x: xy.0,
                y: xy.1,
                size: p.size,
                attribute: p.tile.0,
            });
        },
    );
    projection.timeline.commit_order(tick, pass, order);
    Ok(pieces)
}

/// Apply the paint operation to the modal.
///
/// - `descriptors` The descriptors used by this operation.
/// - `out` The out to update.
/// - `priority` The priority used by this operation.
/// - `palette` The color palette used for selection or rendering.
/// - `state` The state to update.
/// - `tick` The logical tick at which to perform the operation.
pub(super) fn paint(
    descriptors: &[WorldDescriptor<'_>],
    out: &mut Raster,
    priority: &[bool],
    palette: &[u16; 64],
    state: &mut ModalProjection,
    tick: u32,
) {
    let mut order = state.timeline.retained_order();
    let mut pass = state.timeline.begin(tick);
    let mut occupied = vec![false; WIDTH * HEIGHT];
    project(
        descriptors,
        &mut order,
        &mut pass,
        None,
        |d, p, xy| {
            if let Some(g) = d.graphic.as_deref() {
                if let Some(list)=out.record(palette){
                    list.piece(p,xy,|id|g.tile(id));
                    return;
                }
                if let Some(rgba) = p.rgba_with(
                    |id| g.tile(id),
                    |c| color_rgb(palette[usize::from(p.tile.palette()) * 16 + usize::from(c)]),
                ) {
                    blit_world_piece(
                        out,
                        xy,
                        &rgba,
                        p.columns() * 8,
                        p.rows() * 8,
                        priority,
                        &mut occupied,
                        p.tile.priority(),
                    );
                }
            }
        },
    );
    if let Some(list)=out.record(palette){list.sprites.reverse();}
    state.timeline.commit_order(tick, pass, order);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{Cell, House},
        test_fixtures,
    };

    #[test]
    fn factory_panel_publishes_power_geometry_and_skips_unavailable_pixel_data() {
        use crate::mission::{BuildingKind, HealthRatio, Setup, StructureMode, StructureSpawn};

        let assets = test_fixtures::mission_return_assets();
        let owner = House::Atreides;
        let cell = Cell { x: 31, y: 33 };
        let mission = test_fixtures::mission(
            owner,
            5,
            vec![Setup::Structure(StructureSpawn {
                owner,
                kind: BuildingKind::from_id(4).unwrap(),
                cell,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 91,
                    declared_health: HealthRatio::from_raw(256),
                },
            })],
        );
        let world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let factory = world.map.building_at(cell).unwrap();
        let selected = world
            .ordinary_product_grid(&assets, factory)
            .iter()
            .position(|&item| item >= 0)
            .unwrap();
        let mut projection =
            ModalProjection::new(&assets, &world, factory, &SpriteTimeline::default()).unwrap();
        let mut descriptors = collect(
            &assets,
            &world,
            factory,
            selected,
            31,
            None,
            None,
            &projection.damage,
            false,
        )
        .unwrap();
        let power = descriptors
            .iter_mut()
            .find(|descriptor| descriptor.id == DescriptorId::Modal(ModalRole::Power))
            .unwrap();
        power.graphic = Some(Cow::Owned(TileChunk {
            first: 748,
            bytes: Vec::new(),
        }));
        let mut raster = Raster::new(WIDTH as u16, HEIGHT as u16);
        let initial = raster.clone();
        paint(
            &descriptors,
            &mut raster,
            &vec![false; WIDTH * HEIGHT],
            &assets.battlefield.atlas.palette,
            &mut projection,
            27,
        );
        assert_eq!(raster, initial);
        assert!(projection.timeline.has_observed(27));
    }

    #[test]
    fn modal_trace_preserves_roles_across_observations_and_rejects_stale_producers() {
        let assets = test_fixtures::mission_return_assets();
        let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
        let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
        let power = world.map.at(Cell { x: 30, y: 27 }).building.unwrap();
        let mut projection =
            ModalProjection::new(&assets, &world, yard, &SpriteTimeline::default()).unwrap();
        let first = assets.live.modal_positions(false)[0];
        let mut modal = ProductModal::new(8, 0, first);
        let frame =
            modal_piece_trace(&assets, &world, yard, 0, 94, &modal, &mut projection, 8).unwrap();
        assert!(frame.iter().any(|piece| piece.role == ModalRole::Credits));
        assert!(frame.iter().any(|piece| piece.role == ModalRole::Slot(0)));
        let place = |trace: &[ModalPiece]| {
            trace
                .iter()
                .find(|piece| piece.role == ModalRole::Cursor)
                .map(|piece| (piece.x, piece.y))
                .unwrap()
        };
        let initial = place(&frame);
        modal.cursor.0 += 5;
        modal.cursor.1 += 3;
        let frame =
            modal_piece_trace(&assets, &world, yard, 0, 94, &modal, &mut projection, 9).unwrap();
        assert_eq!(place(&frame), (initial.0 + 5, initial.1 + 3));
        assert!(projection
            .observe(&assets, &world, usize::MAX, 94, &modal, 9)
            .is_ok());
        let missing = modal_piece_trace(&assets, &world, power, 0, 94, &modal, &mut projection, 10)
            .unwrap_err();
        assert!(missing.to_string().contains("stale modal projection"));
        let selection = modal_piece_trace(
            &assets,
            &world,
            yard,
            usize::MAX,
            94,
            &modal,
            &mut projection,
            10,
        )
        .unwrap_err();
        assert!(selection.to_string().contains("product grid selection"));
    }
}
