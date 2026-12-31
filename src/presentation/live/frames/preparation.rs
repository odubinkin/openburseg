//! Observation and preparation of the next battlefield sprite frame.

use super::*;

impl MissionFrames {
    /// Accept the observed writes.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    /// - `display_blanked` Whether to display blanked.
    pub(super) fn accept_observed_writes(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        credits: u32,
        display_blanked: bool,
    ) {
        let updates = world.map.take_sprite_images();
        if let Some(images) = &mut self.images {
            images.stage_frame(
                assets,
                updates,
                |value| Self::credit_suffix(&mut self.credit_text, value),
                credits,
            );
            images.accept(assets, &mut self.cursor_state, display_blanked);
        } else {
            self.observe_credit_glyphs(credits);
            self.images = Some(ImagePublication::seed(
                assets,
                world,
                credits,
                self.history.hud_history(),
            ));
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
        &mut self,
        assets: &GameAssets,
        world: &World,
        camera: Camera,
        credits: u32,
        flag: Option<&FlagMotion>,
        tick: u32,
    ) {
        self.cursor_state.hide(0);
        self.cursor_state.hide(1);
        self.prepare(
            assets,
            world,
            camera,
            &Control::default(),
            (-1, -1),
            credits,
            Some(CeremonySprites::Prepared(flag)),
            None,
            tick,
            None,
            false,
        );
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
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        camera: Camera,
        credits: u32,
        flag: Option<&FlagMotion>,
        tick: u32,
    ) {
        world.camera_effects.observe_origin((camera.x, camera.y));
        self.cursor_state.hide(0);
        self.cursor_state.hide(1);
        let mut visited = Vec::new();
        self.prepare(
            assets,
            world,
            camera,
            &Control::default(),
            (-1, -1),
            credits,
            Some(CeremonySprites::Prepared(flag)),
            None,
            tick,
            Some(&mut visited),
            false,
        );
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
    /// - `relative` Whether the cursor hotspot follows world navigation.
    pub(super) fn prepare(
        &mut self,
        assets: &GameAssets,
        world: &World,
        camera: Camera,
        control: &Control,
        cursor: Point,
        credits: u32,
        ceremony: Option<CeremonySprites<'_>>,
        relative_grid: Option<Cell>,
        tick: u32,
        visited: Option<&mut Vec<UnitId>>,
        relative: bool,
    ) {
        if self.history.has_observed(tick) {
            return;
        }
        // The input tail owns retained HUD writes. Projection before the
        // next input/actor pass only consumes that previous logical state.
        if self.history.hud_history().is_none() || ceremony.is_some() {
            self.history.refresh_hud(assets, world, control);
        }
        let placement = self
            .placement
            .filter(|_| relative_grid.is_none() && ceremony.is_none());
        // Project the confirmed cell even between controller steps or during camera shake.
        let anchor = placement.or(relative_grid
            .filter(|_| ceremony.is_none() && control.ready_placement(world).is_some()));
        let cursor = anchor.map_or(cursor, |c| {
            (
                i32::from(c.x) * 32 - camera.x,
                i32::from(c.y) * 32 - camera.y,
            )
        });
        let relative_grid = relative_grid.or(placement);
        let radar = self
            .images
            .as_ref()
            .and_then(|images| images.bank(ImageBank::Hud(UiRole::Radar)))
            .cloned();
        let mut descriptors = mission_descriptors(
            assets,
            world,
            camera,
            control,
            cursor,
            credits,
            ceremony,
            relative_grid,
            true,
            radar.is_none(),
            self.history.hud_history(),
        );
        if let Some(request) = self.cursor_request {
            descriptors
                .retain(|d| !matches!(d.id, DescriptorId::Ui(UiRole::Cursor | UiRole::Selection)));
            retained_cursor_descriptors(
                assets,
                world,
                control,
                camera,
                cursor,
                relative_grid,
                request,
                self.cursor_state,
                ceremony.is_some(),
                &mut descriptors,
            );
        }
        let commanding = matches!(control.selection, Some(Selection::Unit(id))
            if world.unit(id).is_some_and(|u| u.owner == world.mission.house && u.kind.id() != 6));
        let mut order = self.history.retained_order();
        prepare_mission_order(&descriptors, &mut order);
        let mut pass = self.history.begin(tick);
        let mut pieces = Vec::new();
        // Share one immutable private graphic per descriptor; static art
        // needs no copy. No full raster is generated on this logical tick.
        let mut graphics = BTreeMap::new();
        let capture = self.capture(camera, world.map.region);
        let bounds = capture.map(|r| {
            [
                r.start.0 - camera.x,
                r.start.1 - camera.y,
                r.end.0 - camera.x,
                r.end.1 - camera.y,
            ]
        });
        let mut markers = Vec::new();
        if self.modern_mouse
            && commanding
            && ceremony.is_none()
            && self.mouse_group.first().copied().map(Selection::Unit) == control.selection
        {
            markers.extend(self.mouse_group.iter().skip(1).filter_map(|&id| {
                world
                    .selection_marker_position(Selection::Unit(id))
                    .map(|p| camera.screen(p))
            }));
        }
        project_view(
            &descriptors,
            &mut order,
            &mut pass,
            visited,
            bounds,
            &markers,
            |d, piece, position| {
                let graphic = match (d.shared_bank, d.id) {
                    (Some(bank), _) => Some(PieceGraphic::SharedBank(bank)),
                    (None, DescriptorId::UnitBody(id))
                        if world.unit(id).is_some_and(|u| {
                            matches!(u.sprite.image, FieldImage::Frigate { .. })
                        }) =>
                    {
                        Some(PieceGraphic::FrigateBank)
                    }
                    (None, DescriptorId::Ui(UiRole::Radar)) if radar.is_some() => {
                        radar.clone().map(PieceGraphic::Private)
                    }
                    _ => d.graphic.as_ref().map(|g| {
                        PieceGraphic::Private(Arc::clone(graphics.entry(d.id).or_insert_with(
                            || {
                                #[cfg(feature = "test-support")]
                                super::super::audit::WORK
                                    .with_borrow_mut(|work| work.copied_bytes += g.bytes.len());
                                Arc::new(g.as_ref().clone())
                            },
                        )))
                    }),
                };
                pieces.push(FramePiece {
                    id: d.id,
                    piece,
                    position,
                    graphic,
                });
            },
        );
        if !markers.is_empty() {
            sprites::append_group_count(&mut pieces, assets, markers.len() + 1);
        }
        let frigate_variant = world.map.frigate_variant().filter(|_| {
            pieces
                .iter()
                .any(|p| matches!(p.graphic, Some(PieceGraphic::FrigateBank)))
        });
        let shared_sprite_images = world.map.shared_sprite_images();
        self.history.commit_order(tick, pass, order);
        self.prepared = Some(PreparedFrame {
            coverage_view: self.view_request,
            sprites: Arc::new(SpriteFrameSnapshot {
                hud_selection: control.selection,
                tick,
                camera,
                region: world.map.region,
                placement,
                pieces,
                capture,
                placement_mode: ceremony.is_none() && control.ready_placement(world).is_some(),
                relative_cursor: relative.then_some((camera.x + cursor.0, camera.y + cursor.1)),
                cursor_banks: self.cursor_request.map(|_| self.cursor_state.banks()),
                frigate_variant,
                shared_sprite_images,
            }),
        });
    }
}
