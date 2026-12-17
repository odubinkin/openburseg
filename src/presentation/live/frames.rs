//! Logical mission display pipeline. A prepared list is independent of the
//! simulation that generated it; a display tick publishes that list before
//! preparing the next one. No physical sprite table or device is modeled.
mod modal;
pub mod scene;

use super::{
    blit_world_piece,
    cursor::{CursorBanks, CursorPublication, CursorRequest},
    descriptors::{credit_graphic, mission_descriptors, prepare_mission_order, project_view, radar_graphic, retained_cursor_descriptors, retained_hud_graphic, CeremonySprites},
    images::{ImageBank, ImagePublication, HUD_IMAGES},
    navigation::{CursorMode, Navigation},
    projection::{DescriptorId, SpriteTimeline, UiRole},
    terrain::TerrainCoverage,
    Camera, Point, Raster, TerrainSnapshot, HEIGHT, WIDTH,
};
use crate::{
    assets::{GameAssets, Result},
    battlefield::{
        sprites::{FieldImage, SharedSpriteBank, SharedSpriteImages, SpritePiece},
        TileChunk,
    },
    campaign::{BannerTransition, CampaignEnding, FlagMotion},
    mission::Cell,
    pause::{Outcome, PauseMenu},
    presentation::palette::{MissionReturnLoading, RasterFade},
    world::{
        control::{Control, Selection},
        map::TerrainDisplayChange,
        scheduler::MissionSimulation,
        UnitId, UnitLocation, World,
    },
};
use std::{collections::BTreeMap, sync::Arc};

/// The possible piece graphic values used by frames.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PieceGraphic {
    /// The private alternative for piece graphic.
    Private(Arc<TileChunk>),
    /// The frigate bank alternative for piece graphic.
    FrigateBank,
    /// The shared bank alternative for piece graphic.
    SharedBank(SharedSpriteBank),
}

/// An accepted piece retains its projected geometry and palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FramePiece {
    /// The identifier of the object to find or update.
    pub id: DescriptorId,
    /// The piece stored for this frame piece.
    pub piece: SpritePiece,
    /// The position at which to perform the operation.
    pub position: Point,
    /// The graphic associated with this frame piece, when present.
    graphic: Option<PieceGraphic>,
}

impl FramePiece {
    /// The immutable image bank carried by this projected piece, if any.
    ///
    /// Returns the private graphic if it is available.
    pub fn private_graphic(&self) -> Option<&TileChunk> {
        match &self.graphic {
            Some(PieceGraphic::Private(graphic)) => Some(graphic),
            _ => None,
        }
    }
}

/// The sprite frame snapshot used by the frames module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteFrameSnapshot {
    /// The logical tick at which to perform the operation.
    pub tick: u32,
    /// The battlefield camera used for coordinate projection.
    pub camera: Camera,
    /// Absolute pointer cell that supplied the placement score, when extended.
    pub placement: Option<Cell>,
    /// The pieces stored for this sprite frame snapshot.
    pieces: Vec<FramePiece>,
    /// The cursor banks associated with this sprite frame snapshot, when present.
    cursor_banks: Option<CursorBanks>,
    /// The frigate variant associated with this sprite frame snapshot, when present.
    frigate_variant: Option<u8>,
    /// The shared sprite images stored for this sprite frame snapshot.
    shared_sprite_images: SharedSpriteImages,
}
impl SpriteFrameSnapshot {
    /// Obtain the pieces for the sprite frame snapshot.
    ///
    /// Returns the pieces.
    pub fn pieces(&self) -> &[FramePiece] {
        &self.pieces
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
    fn raster_using(
        &self,
        assets: &GameAssets,
        terrain: &TerrainSnapshot,
        priority: &mut Vec<bool>,
        occupied: &mut Vec<bool>,
    ) -> Result<Raster> {
        if terrain.camera != self.camera {
            return Err(super::bad("sprite and terrain viewport mismatch"));
        }
        let mut painter = super::render::terrain_snapshot_projection_using(
            assets, terrain, std::mem::take(priority),
        )?;
        self.paint_pieces(assets, terrain, &mut painter, occupied, (0, 0), &self.pieces);
        *priority = painter.priority;
        Ok(painter.raster)
    }

    /// Draw accepted pieces relative to the destination crop using CPU pixels.
    fn paint_pieces<'a>(
        &self,
        assets: &GameAssets,
        terrain: &TerrainSnapshot,
        painter: &mut super::render::Painter<'_>,
        occupied: &mut Vec<bool>,
        offset: Point,
        pieces: impl IntoIterator<Item = &'a FramePiece>,
    ) {
        let atlas = &assets.battlefield.atlas;
        occupied.resize(painter.priority.len(), false);
        occupied.fill(false);
        let mut piece_pixels = [0; SpritePiece::MAX_RGBA_BYTES];
        for item in pieces {
            let p = item.piece;
            let graphic = match &item.graphic {
                Some(PieceGraphic::Private(graphic)) => Some(graphic.as_ref()),
                Some(PieceGraphic::FrigateBank) => self.frigate_variant.and_then(|variant| {
                    assets.battlefield.sprites.frigate_variants.get(usize::from(variant))
                }),
                Some(PieceGraphic::SharedBank(bank)) => self.shared_sprite_images
                    .graphic(*bank, &assets.battlefield.sprites),
                None => None,
            };
            // Static atlas references resolve at publication, not at
            // geometry preparation. Private descriptor graphics stay owned.
            if let Some(rgba) = p.rgba_into(
                &mut piece_pixels,
                |id| {
                    if matches!(item.id, DescriptorId::Ui(UiRole::Cursor | UiRole::Selection)) {
                        if let Some(banks) = &self.cursor_banks {
                            return banks.tile(assets, id);
                        }
                    }
                    graphic.and_then(|g| g.tile(id))
                        .or_else(|| terrain.tile(atlas, id))
                },
                |color| crate::battlefield::color_rgb(atlas.palette[usize::from(p.tile.palette()) * 16 + usize::from(color)]),
            ) {
                blit_world_piece(
                    &mut painter.raster, (item.position.0 + offset.0, item.position.1 + offset.1),
                    rgba, p.columns() * 8, p.rows() * 8,
                    &painter.priority, occupied, p.tile.priority(),
                );
            }
        }
    }
}

/// The published frame used by the frames module.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PublishedFrame {
    /// The sprites stored for this published frame.
    sprites: Arc<SpriteFrameSnapshot>,
    /// The terrain stored for this published frame.
    terrain: TerrainSnapshot,
}

/// Tracks the host's most recently rasterized battlefield publication.
#[derive(Default)]
pub struct BattlefieldPaint {
    /// The publication used to draw the host's current picture.
    publication: Option<scene::Scene>,
    /// Terrain pixel priority mask reused between paints.
    priority: Vec<bool>,
    /// Sprite pixel occupancy mask reused between paints.
    occupied: Vec<bool>,
}

impl BattlefieldPaint {
    /// Repaint only when a publication or the host's texture contents change.
    ///
    /// - `assets` The same asset set used to publish the frame.
    /// - `frames` The current mission's frame publications.
    /// - `texture_current` Whether the host still displays the previous raster.
    ///
    /// Returns a new raster if needed, or an error if projection fails.
    pub fn update(
        &mut self,
        assets: &GameAssets,
        frames: &MissionFrames,
        texture_current: bool,
    ) -> Result<Option<Raster>> {
        self.paint(assets, &frames.scene(0)?, texture_current)
    }
}

/// Projection history belongs to preparation, not publication or raster.
/// Keeping the two immutable frames separately also handles multiple
/// observed ticks between host paints without re-reading the later world.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MissionFrames {
    /// Optional extra capture, never used for logical camera decisions.
    expanded:Option<super::view::Capture>,
    /// Mouse hit after filtering the HUD, independent of logical navigation.
    pointer_cell: Option<Cell>,
    /// World anchor sampled together with the last placement request.
    placement: Option<Cell>,
    /// The history stored for this mission frames.
    history: SpriteTimeline,
    /// The prepared associated with this mission frames, when present.
    prepared: Option<Arc<SpriteFrameSnapshot>>,
    /// The published associated with this mission frames, when present.
    published: Option<Arc<PublishedFrame>>,
    /// The radar anchor associated with this mission frames, when present.
    radar_anchor: Option<Option<Point>>,
    /// The cursor state stored for this mission frames.
    cursor_state: CursorPublication,
    /// The cursor request associated with this mission frames, when present.
    cursor_request: Option<CursorRequest>,
    /// Whether placement return applies to this mission frames.
    placement_return: bool,
    /// The credit text stored for this mission frames.
    credit_text: [u8; 11],
    /// The images associated with this mission frames, when present.
    images: Option<ImagePublication>,
    /// Whether reload cursor applies to this mission frames.
    reload_cursor: bool,
    /// Whether panel reveal applies to this mission frames.
    panel_reveal: bool,
    /// The terrain coverage associated with this mission frames, when present.
    terrain_coverage: Option<TerrainCoverage>,
}
impl MissionFrames {
    /// Request coverage for future observations without republishing old content.
    ///
    /// - `view` Optional extended projection.
    pub fn request_view(&mut self,view:Option<super::view::View>){
        self.expanded=view.map(|v|v.capture());
        self.pointer_cell = None;
        if view.is_none() { self.placement = None; }
    }

    /// Sample the same world cell used by pointer commands.
    ///
    /// - `cell` Absolute Extended hit, absent for HUD and margin positions.
    pub fn request_pointer(&mut self, cell: Option<Cell>) {
        self.pointer_cell = cell.filter(|_| self.expanded.is_some());
    }

    /// Returns the Extended target for both pointer clicks and absolute confirmation.
    pub fn pointer_cell(&self) -> Option<Cell> {
        self.pointer_cell
    }

    /// Obtain the history for the mission frames.
    ///
    /// Returns the history.
    pub fn history(&self) -> &SpriteTimeline {
        &self.history
    }

    /// Refresh the HUD.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    pub fn refresh_hud(&mut self, assets: &GameAssets, world: &World, control: &Control) {
        let previous = self.history.hud_history();
        self.history.refresh_hud(assets, world, control);
        if let (Some(images), Some(history)) = (&mut self.images, self.history.hud_history()) {
            let after = world.map.pending_sprite_images();
            let previous = previous.map_or([0; 4], |hud| hud.image_writes());
            for (index, count) in history.image_writes().into_iter().enumerate() {
                if count != previous[index] {
                    let role = HUD_IMAGES[index];
                    let graphic = retained_hud_graphic(assets, role, history)
                        .expect("a HUD image write has a retained graphic");
                    images.stage_hud(after, role, graphic);
                }
            }
        }
        if let Some(Selection::Unit(id)) = control.selection {
            if let Some(unit) = world.unit(id).filter(|unit| unit.position().is_some()) {
                if unit.health == 0 {
                    // The HUD hides the marker without clearing the selected actor.
                    self.cursor_state.hide(1);
                } else if unit.owner != world.mission.house {
                    // Inspection can show the retained marker before a neutral
                    // input observation sets its new shape and position.
                    self.cursor_state.show(1);
                }
            }
        }
    }

    /// Finish the input HUD.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    pub fn finish_input_hud(&mut self, assets: &GameAssets, world: &World, control: &mut Control) {
        if std::mem::take(&mut control.clear_secondary_hud) {
            self.history.hide_secondary_hud();
        }
        self.refresh_hud(assets, world, control);
    }

    /// Source hover runs in the input tail, not when a raster is requested.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `control` The player's selection and input state.
    /// - `navigation` The current cursor and navigation state.
    pub fn refresh_cursor(
        &mut self, assets: &GameAssets, world: &World, camera: Camera,
        control: &Control, navigation: &Navigation,
    ) {
        if self.placement_return {
            return;
        }
        let pointer = self.pointer_cell.filter(|_| !navigation.relative());
        let request = CursorRequest::for_world(assets, world, control, camera,
            navigation.point(), navigation.relative_grid().or(pointer));
        self.placement = pointer.filter(|_| request.grid_limit.is_some());
        // The only stock nonzero offset is consumed synchronously by
        // finish_placement before this neutral/selected hover.
        debug_assert_eq!(self.cursor_state.pending_offset(), (0, 0));
        let _ = request.update(&mut self.cursor_state, assets, world.mission.house);
        self.cursor_request = Some(request);
    }

    /// An action can hide a FIELD marker immediately. Drawing the newly
    /// selected object belongs to the next neutral input dispatch.
    ///
    /// - `before` The before, if supplied.
    /// - `after` The after, if supplied.
    pub fn observe_cursor_action(&mut self, before: Option<Selection>, after: Option<Selection>) {
        let was_field = matches!(before, Some(Selection::Unit(_)));
        let is_field = matches!(after, Some(Selection::Unit(_)));
        if was_field != is_field {
            self.cursor_state.hide(1);
        }
    }

    /// Apply FIELD removal or observation loss before the next display
    /// advances either cursor image. The prepared sprite list is already fixed.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    pub fn apply_field_selection_loss(
        &mut self,
        assets: &GameAssets,
        world: &World,
        control: &mut Control,
    ) {
        let Some(mut previous) = self.cursor_request else {
            return;
        };
        let Some(Selection::Unit(id)) = previous.selected else { return };
        let unit = world.unit(id);
        if unit.is_some() && !previous.lost_field_selection(world) {
            return;
        }
        if control.selection == previous.selected {
            control.selection = None;
        }
        if world.command_death_cleared_selection(id)
            || unit.is_none_or(|unit| matches!(unit.location, UnitLocation::InBuilding(_)))
        {
            // The source hides the lost selection without replacing
            // the primary cursor image.
            self.cursor_state.hide(1);
            previous.selected = None;
            self.cursor_request = Some(previous);
            return;
        }
        let neutral = CursorRequest::default();
        neutral.update(&mut self.cursor_state, assets, world.mission.house);
        self.cursor_request = Some(neutral);
    }

    /// The confirmed yard input queues a half-cell displacement and
    /// requests the ordinary image before actual placement can fail.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `navigation` The current cursor and navigation state.
    pub fn finish_placement(
        &mut self, assets: &GameAssets, world: &World, navigation: &mut Navigation,
    ) {
        self.cursor_state.queue_offset((16, 16));
        let request = CursorRequest::default();
        let offset = request.update(&mut self.cursor_state, assets, world.mission.house)
            .expect("ordinary cursor consumes queued offset");
        navigation.finish_placement_with_offset(offset);
        self.cursor_request = Some(request);
        self.placement = None;
        self.placement_return = true;
    }

    /// Obtain the navigation mode for the mission frames.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `control` The player's selection and input state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    ///
    /// Returns the navigation mode.
    pub fn navigation_mode(
        &self, assets: &GameAssets, world: &World, control: &Control,
        camera: Camera, navigation: &Navigation,
    ) -> CursorMode {
        // Successful placement updates the image immediately. The next
        // input tail, after one more grid callback, restores normal motion.
        if self.placement_return {
            let extent = self.cursor_state.geometry()[0].frame(assets)
                .and_then(|frame| assets.battlefield.sprites.cursor_extent(frame.source_header))
                .unwrap_or((16, 16));
            return navigation.placement_return_mode(extent);
        }
        // The input tail installs the movement bounds. Production can
        // complete after that tail, and B can clear a ready selection
        // without running hover. Neither changes the next callback.
        let Some(request) = self.cursor_request else {
            return navigation.mode(assets, world, control, camera);
        };
        let Some(limit) = request.grid_limit else {
            return CursorMode::Ordinary;
        };
        let extent = self.cursor_state.geometry()[0].frame(assets)
            .and_then(|frame| assets.battlefield.sprites.cursor_extent(frame.source_header))
            .unwrap_or((16, 16));
        CursorMode::Grid { limit, extent }
    }

    /// Read the cursor state recorded in the mission frames.
    ///
    /// Returns the cursor state.
    pub fn cursor_state(&self) -> CursorPublication {
        self.cursor_state
    }

    /// Obtain the prepared for the mission frames.
    ///
    /// Returns the prepared if it is available.
    pub fn prepared(&self) -> Option<&SpriteFrameSnapshot> {
        self.prepared.as_deref()
    }

    /// Obtain the published for the mission frames.
    ///
    /// Returns the published if it is available.
    pub fn published(&self) -> Option<&SpriteFrameSnapshot> {
        self.published.as_ref().map(|frame| frame.sprites.as_ref())
    }

    /// Obtain the published terrain for the mission frames.
    ///
    /// Returns the published terrain if it is available.
    pub fn published_terrain(&self) -> Option<&TerrainSnapshot> {
        self.published.as_ref().map(|frame| &frame.terrain)
    }

    /// Credit uploads replace the changed suffix. A shorter number leaves
    /// any glyphs beyond its end untouched, including in the cursor image.
    ///
    /// - `credits` The current credit amount.
    pub fn observe_credit_glyphs(&mut self, credits: u32) {
        for (tile, glyph) in Self::credit_suffix(&mut self.credit_text, credits) {
            if tile >= 6 {
                self.cursor_state.overwrite_credit_tile(tile - 6, glyph);
            }
        }
    }

    /// Obtain the credit suffix for the mission frames.
    ///
    /// - `cache` The cache to update.
    /// - `credits` The current credit amount.
    ///
    /// Returns the collection of credit suffix.
    fn credit_suffix(cache: &mut [u8; 11], credits: u32) -> Vec<(usize, u8)> {
        let value = format!("{:>6}", credits as i32);
        let text = value.as_bytes();
        let len = text.len();
        let Some(first) = cache[..len].iter().zip(text).position(|(old, new)| old != new)
        else {
            return Vec::new();
        };
        cache[first..len].copy_from_slice(&text[first..]);
        text.iter().copied().enumerate().skip(first).collect()
    }

    /// The old sprite list and camera are retained, but terrain mutations
    /// and periodic-bank changes from the preceding actor pass are now
    /// available. Capture them once, at this callback's publication.
    /// Pulses advance during preparation.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    pub fn publish_prepared(&mut self, assets: &GameAssets, world: &World, credits: u32) {
        self.observe_credit_glyphs(credits);
        self.publish_snapshot(assets, world, credits, false);
    }

    /// Publish the snapshot.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    /// - `observed` Whether observed applies to this operation.
    fn publish_snapshot(&mut self, assets: &GameAssets, world: &World, credits: u32, observed: bool) {
        if let (Some(coverage), Some(sprites)) = (&mut self.terrain_coverage, &self.prepared) {
            coverage.observe_map_changes(world, sprites.camera);
        }
        self.published = self.prepared.as_ref().map(|sprites| {
            let mut sprites = Arc::clone(sprites);
            if sprites.cursor_banks.is_some() && sprites.cursor_banks != Some(self.cursor_state.banks()) {
                Arc::make_mut(&mut sprites).cursor_banks = Some(self.cursor_state.banks());
            }
            let images = self.images.as_ref().filter(|_| observed);
            if let Some(images) = images {
                let sprites = Arc::make_mut(&mut sprites);
                sprites.frigate_variant = None;
                sprites.shared_sprite_images = SharedSpriteImages::default();
                for piece in &mut sprites.pieces {
                    let bank = match piece.graphic {
                        Some(PieceGraphic::FrigateBank) => ImageBank::Frigate,
                        Some(PieceGraphic::SharedBank(bank)) => ImageBank::Shared(bank),
                        _ => continue,
                    };
                    piece.graphic = images.bank(bank).cloned().map(PieceGraphic::Private);
                }
            } else {
                let frigate_variant = world.map.frigate_variant();
                if sprites.frigate_variant.is_some() && sprites.frigate_variant != frigate_variant {
                    Arc::make_mut(&mut sprites).frigate_variant = frigate_variant;
                }
                let shared_images = world.map.shared_sprite_images();
                if sprites.shared_sprite_images != shared_images {
                    Arc::make_mut(&mut sprites).shared_sprite_images = shared_images;
                }
            }
            // HUD image writes are independent of the sprite list. Preserve
            // its prior geometry and visibility, but capture the graphic
            // banks available at this display observation. In particular a
            // normal radar list must retain its four distinct quadrants
            // even when a new animation has started in the first quadrant.
            for role in [
                UiRole::Credits,
                UiRole::Radar,
                UiRole::Primary,
                UiRole::Secondary,
                UiRole::PrimaryBar,
                UiRole::SecondaryBar,
            ] {
                let id = DescriptorId::Ui(role);
                if !sprites.pieces.iter().any(|p| p.id == id) { continue; }
                let graphic = if let Some(images) = images {
                    images.bank(ImageBank::Hud(role)).cloned()
                } else {
                    match role {
                        UiRole::Credits => Some(credit_graphic(assets, credits)),
                        UiRole::Radar => Some(radar_graphic(assets, world)),
                        _ => self.history.hud_history()
                            .and_then(|history| retained_hud_graphic(assets, role, history)),
                    }.map(Arc::new)
                };
                if let Some(graphic) = graphic {
                    let graphic = Some(PieceGraphic::Private(graphic));
                    if sprites.pieces.iter().any(|p| p.id == id && p.graphic != graphic) {
                        for piece in &mut Arc::make_mut(&mut sprites).pieces {
                            if piece.id == id { piece.graphic = graphic.clone(); }
                        }
                    }
                }
            }
            let mut terrain = self.capture_terrain(assets, world, sprites.camera);
            if let Some(images) = images {
                terrain.set_periodic_banks(images.terrain_banks());
                if let Some(radar) = images.bank(ImageBank::Hud(UiRole::Radar)) {
                    terrain.set_marker_radar(radar);
                }
            }
            Arc::new(PublishedFrame { terrain, sprites })
        });
    }

    /// Capture the terrain.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    ///
    /// Returns the terrain.
    fn capture_terrain(&self, assets: &GameAssets, world: &World, camera: Camera) -> TerrainSnapshot {
        let mut terrain = TerrainSnapshot::capture_view(world, camera, self.terrain_coverage.as_ref(), self.expanded);
        terrain.capture_marker_radar(assets, world);
        terrain
    }

    /// Unlike the stopped ceremony callback, ordinary/grid publication
    /// settles cursor images before preparing the next geometry.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    pub fn publish_battlefield(&mut self, assets: &GameAssets, world: &World, credits: u32) {
        self.placement_return = false;
        // Glyph uploads precede the callback's pending cursor image.
        self.observe_credit_glyphs(credits);
        self.cursor_state.advance();
        self.publish_snapshot(assets, world, credits, false);
    }

    /// Actual gameplay observation. Deferred image writes settle before
    /// direct cursor writes and the publication of the prepared list.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    pub fn observe_battlefield(&mut self, assets: &GameAssets, world: &mut World, credits: u32) {
        self.placement_return = false;
        self.observe_suspended_battlefield(assets, world, credits);
    }

    /// Settings publishes the battlefield without running the input tail.
    /// The grid callback can outlive the request for the ordinary cursor.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    pub fn observe_suspended_battlefield(&mut self, assets: &GameAssets, world: &mut World, credits: u32) {
        self.accept_observed_writes(assets, world, credits, false);
        if self.cursor_state.advance() {
            world.release_selection_marker_motion();
        }
        self.publish_snapshot(assets, world, credits, true);
    }

    /// The stopped ceremony still accepts deferred images. Its callback
    /// does not advance either of the ordinary gameplay cursors.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    pub fn observe_ceremony(&mut self, assets: &GameAssets, world: &mut World, credits: u32) {
        self.publish_ceremony(assets, world, credits, false);
    }

    /// The flag callback survives the banner's equal-black wait. It still
    /// prepares a sprite list, but the blank display can accept every image.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation to update.
    /// - `ending` The ending to update.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `acknowledge` Whether acknowledge applies to this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn step_ending(
        &mut self, assets: &GameAssets, simulation: &mut MissionSimulation,
        ending: &mut CampaignEnding, camera: Camera, acknowledge: bool,
    ) -> Result<()> {
        let blanked = matches!(ending.banner_transition(), Some(BannerTransition::Blanking { .. }));
        ending.step_projected(assets, simulation, acknowledge, |world, flag, credits, tick| {
            self.publish_ceremony(assets, world, credits, blanked);
            self.prepare_observed_ceremony(assets, world, camera, credits, flag, tick);
        })
    }

    /// Publish the ceremony.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    /// - `blanked` Whether blanked applies to this operation.
    fn publish_ceremony(
        &mut self, assets: &GameAssets, world: &mut World, credits: u32, blanked: bool,
    ) {
        self.accept_observed_writes(assets, world, credits, blanked);
        self.publish_snapshot(assets, world, credits, true);
    }

    /// Accept the observed writes.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    /// - `display_blanked` Whether to display blanked.
    fn accept_observed_writes(
        &mut self, assets: &GameAssets, world: &mut World, credits: u32, display_blanked: bool,
    ) {
        let changes = world.map.take_terrain_display_changes();
        if let (Some(coverage), Some(prepared)) = (&mut self.terrain_coverage, &self.prepared) {
            for change in changes {
                match change {
                    TerrainDisplayChange::EdgeImpact(redraw) => {
                        coverage.paint_edge_impact(world.hide_shroud, prepared.camera, redraw);
                    }
                    TerrainDisplayChange::GroundRestored { cell, previous, restored, overlay } => {
                        coverage.retain_restored_ground(cell, previous, restored, overlay);
                    }
                }
            }
        }
        let updates = world.map.take_sprite_images();
        if let Some(images) = &mut self.images {
            images.stage_frame(assets, updates, |value| Self::credit_suffix(&mut self.credit_text, value), credits);
            images.accept(assets, &mut self.cursor_state, display_blanked);
        } else {
            self.observe_credit_glyphs(credits);
            self.images = Some(ImagePublication::seed(assets, world, credits, self.history.hud_history()));
        }
    }


    /// The ceremony callback has already advanced the flag to its next
    /// position, but FIELD/BUILD and animation work have not yet executed.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `credits` The current credit amount.
    /// - `flag` The flag, if supplied.
    /// - `tick` The logical tick at which to perform the operation.
    pub fn prepare_ceremony(
        &mut self, assets: &GameAssets, world: &World, camera: Camera,
        credits: u32, flag: Option<&FlagMotion>, tick: u32,
    ) {
        self.cursor_state.hide(0);
        self.cursor_state.hide(1);
        self.prepare(assets, world, camera, &Control::default(), (-1, -1), credits,
            Some(CeremonySprites::Prepared(flag)), None, tick, None);
    }

    /// Prepare the observed ceremony.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `credits` The current credit amount.
    /// - `flag` The flag, if supplied.
    /// - `tick` The logical tick at which to perform the operation.
    pub fn prepare_observed_ceremony(
        &mut self, assets: &GameAssets, world: &mut World, camera: Camera,
        credits: u32, flag: Option<&FlagMotion>, tick: u32,
    ) {
        world.camera_effects.observe_origin((camera.x, camera.y));
        self.cursor_state.hide(0);
        self.cursor_state.hide(1);
        let mut visited = Vec::new();
        self.prepare(assets, world, camera, &Control::default(), (-1, -1), credits,
            Some(CeremonySprites::Prepared(flag)), None, tick, Some(&mut visited));
        world.advance_visited_field_effects(&visited);
    }

    /// Apply the prepare operation to the mission frames.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `control` The player's selection and input state.
    /// - `cursor` The current pointer position or cursor state.
    /// - `credits` The current credit amount.
    /// - `ceremony` The ceremony, if supplied.
    /// - `relative_grid` The relative grid, if supplied.
    /// - `tick` The logical tick at which to perform the operation.
    /// - `visited` The visited, if supplied.
    fn prepare(
        &mut self, assets: &GameAssets, world: &World, camera: Camera, control: &Control,
        cursor: Point, credits: u32, ceremony: Option<CeremonySprites<'_>>,
        relative_grid: Option<Cell>, tick: u32,
        visited: Option<&mut Vec<UnitId>>,
    ) {
        if self.history.has_observed(tick) {
            return;
        }
        if let Some(coverage) = &mut self.terrain_coverage {
            coverage.observe_camera(camera);
        }
        // The input tail owns retained HUD writes. Projection before the
        // next input/actor pass only consumes that previous logical state.
        if self.history.hud_history().is_none() || ceremony.is_some() {
            self.history.refresh_hud(assets, world, control);
        }
        let next_radar = camera.radar_cursor(world.map.region, cursor);
        let radar_anchor = if ceremony.is_some() { None } else {
            self.radar_anchor.unwrap_or(next_radar)
        };
        let placement = self.placement.filter(|_| relative_grid.is_none() && ceremony.is_none());
        let cursor = placement.map_or(cursor, |c| {
            (i32::from(c.x) * 32 - camera.x, i32::from(c.y) * 32 - camera.y)
        });
        let relative_grid = relative_grid.or(placement);
        let mut descriptors = mission_descriptors(
            assets, world, camera, control, cursor, credits, ceremony, relative_grid, true,
            self.history.hud_history(), Some(radar_anchor),
        );
        if let Some(request) = self.cursor_request {
            descriptors.retain(|d| !matches!(d.id, DescriptorId::Ui(UiRole::Cursor | UiRole::Selection)));
            retained_cursor_descriptors(assets, world, control, camera, cursor, relative_grid,
                request, self.cursor_state, ceremony.is_some(), &mut descriptors);
        }
        let mut order = self.history.retained_order();
        prepare_mission_order(&descriptors, &mut order);
        let mut pass = self.history.begin(tick);
        let mut pieces = Vec::new();
        // Share one immutable private graphic per descriptor; static art
        // needs no copy. No full raster is generated on this logical tick.
        let mut graphics = BTreeMap::new();
        let bounds=self.expanded.map(|r|[r.start.0-camera.x,r.start.1-camera.y,r.end.0-camera.x,r.end.1-camera.y]);
        project_view(&descriptors, &mut order, &mut pass, visited, bounds, |d, piece, position| {
            let graphic = match (d.shared_bank, d.id) {
                (Some(bank), _) => Some(PieceGraphic::SharedBank(bank)),
                (None, DescriptorId::UnitBody(id)) if world.unit(id)
                    .is_some_and(|u| matches!(u.sprite.image, FieldImage::Frigate { .. })) =>
                {
                    Some(PieceGraphic::FrigateBank)
                }
                _ => d.graphic.as_ref().map(|g| {
                    PieceGraphic::Private(Arc::clone(
                        graphics.entry(d.id).or_insert_with(|| Arc::new(g.as_ref().clone())),
                    ))
                }),
            };
            pieces.push(FramePiece { id: d.id, piece, position, graphic });
        });
        let frigate_variant = world.map.frigate_variant().filter(|_| {
            pieces.iter().any(|p| matches!(p.graphic, Some(PieceGraphic::FrigateBank)))
        });
        let shared_sprite_images = world.map.shared_sprite_images();
        self.history.commit_order(tick, pass, order);
        self.prepared = Some(Arc::new(SpriteFrameSnapshot {
            tick, camera, placement, pieces, cursor_banks: self.cursor_request.map(|_| self.cursor_state.banks()),
            frigate_variant, shared_sprite_images,
        }));
        // 5518 runs after the ordinary/grid projection. Its result is
        // visible to the next preparation, not this already prepared list.
        if ceremony.is_none() {
            self.radar_anchor = Some(next_radar);
        }
    }

    /// Initial mission entry or return from a modal has no previous native
    /// frame. Seed once; ordinary repeated paints use the published snapshot.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `control` The player's selection and input state.
    /// - `navigation` The current cursor and navigation state.
    /// - `credits` The current credit amount.
    /// - `tick` The logical tick at which to perform the operation.
    pub fn seed_battlefield(
        &mut self, assets: &GameAssets, world: &World, camera: Camera, control: &Control,
        navigation: &Navigation, credits: u32, tick: u32,
    ) {
        if self.prepared.is_none() {
            self.observe_credit_glyphs(credits);
            // A production reveal retains the pre-window HUD; its
            // selected-object refresh belongs to the returned caller.
            let panel_return = std::mem::take(&mut self.panel_reveal);
            if !panel_return || self.history.hud_history().is_none() {
                self.history.refresh_hud(assets, world, control);
            }
            let reload = std::mem::take(&mut self.reload_cursor);
            if panel_return {
                // Preserve the outstanding secondary transfer, its show
                // request and the blink phase until gameplay observes them.
                self.cursor_state.restore_primary();
            } else {
                if reload {
                    self.cursor_state.force_reload(assets, world.mission.house);
                }
                self.refresh_cursor(assets, world, camera, control, navigation);
                self.cursor_state.show(0);
                self.cursor_state.settle_initial();
            }
            self.prepare(assets, world, camera, control, navigation.point(), credits,
                None, navigation.relative_grid(), tick, None);
        }
        if self.published.is_none() {
            self.publish_prepared(assets, world, credits);
        }
    }

    /// Discard the old descriptors and keep the HUD's numeric bar keys.
    ///
    /// Returns the constructed mission frames.
    pub fn reload_mission(&self) -> Self {
        Self { history: self.history.reload(), ..Self::default() }
    }

    /// The loader prepares the first sprite list while the screen is
    /// blank. The cleared briefing screen has no published sprites until
    /// the first active gameplay callback accepts that list.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `navigation` The current cursor and navigation state.
    /// - `previous_pointer` The previous pointer for this update.
    /// - `credits` The current credit amount.
    /// - `tick` The logical tick at which to perform the operation.
    pub fn seed_mission_entry(
        &mut self, assets: &GameAssets, world: &World, camera: Camera,
        navigation: &Navigation, previous_pointer: Point, credits: u32, tick: u32,
    ) {
        if self.published.is_some() {
            return;
        }
        let mut coverage = TerrainCoverage::new(camera, assets.world_rules.fog[15]);
        if let Some(anchor) = world.initial_yard_viewport_origin() {
            coverage.paint_initial_yard_viewport(anchor);
        }
        self.terrain_coverage = Some(coverage);
        let request = CursorRequest::mission_entry();
        self.cursor_state = CursorPublication::blanked();
        self.credit_text.fill(0);
        self.observe_credit_glyphs(credits);
        request.update(&mut self.cursor_state, assets, world.mission.house);
        self.cursor_request = Some(request);
        // The minimap upload samples the retained pointer at the new camera.
        // Projection picks up the newly placed pointer one list later.
        self.radar_anchor = Some(camera.radar_cursor(world.map.region, previous_pointer));
        self.prepare(assets, world, camera, &Control::default(), navigation.point(), credits,
            None, navigation.relative_grid(), tick, None);
        self.published = Some(Arc::new(PublishedFrame {
            terrain: self.capture_terrain(assets, world, camera),
            sprites: Arc::new(SpriteFrameSnapshot {
                tick,
                camera,
                placement: None,
                pieces: Vec::new(),
                cursor_banks: None,
                frigate_variant: None,
                shared_sprite_images: SharedSpriteImages::default(),
            }),
        }));
    }

    /// Obtain the pixel buffer for the mission frames.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    ///
    /// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
    pub fn raster(&self, assets: &GameAssets) -> Result<Raster> {
        let frame = self.published.as_ref().ok_or_else(|| super::bad("mission frame not published"))?;
        if crate::presentation::retained::enabled(){return self.scene(0)?.picture(assets);}
        frame.sprites.raster(assets, &frame.terrain)
    }

    /// Obtain the battlefield for the mission frames.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `camera` The battlefield camera used for coordinate projection.
    /// - `control` The player's selection and input state.
    /// - `navigation` The current cursor and navigation state.
    /// - `credits` The current credit amount.
    /// - `tick` The logical tick at which to perform the operation.
    ///
    /// Returns the rendered logical pixel buffer, or an error if the operation cannot complete.
    pub fn battlefield(
        &mut self, assets: &GameAssets, world: &World, camera: Camera, control: &Control,
        navigation: &Navigation, credits: u32, tick: u32,
    ) -> Result<Raster> {
        self.seed_battlefield(assets, world, camera, control, navigation, credits, tick);
        self.raster(assets)
    }
}

#[cfg(test)]
mod tests;
