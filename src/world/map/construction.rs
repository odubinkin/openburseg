//! Construction graphics, terrain structures, and timed marker updates.

use super::*;

impl WorldMap {
    /// Ignore looping base graphics while draining finite explosion and rubble clips.
    /// - `assets` Rules listing the demolition tile sequences.
    /// Returns whether a pending effect still needs a visual tick.
    pub(in crate::world) fn demolition_active(&self, assets: &crate::assets::GameAssets) -> bool {
        !self.sprite_animations.is_empty()
            || self.construction_animations.iter().any(|a| {
                assets
                    .world_rules
                    .rubble_animations
                    .iter()
                    .any(|&clip| usize::from(clip) == a.clip)
            })
    }

    /// Obtain the class for the world map.
    ///
    /// - `c` The relevant map cell.
    /// - `battlefield` The terrain and battlefield art resources.
    ///
    /// Returns the class.
    pub(super) fn class(&self, c: Cell, battlefield: &BattlefieldAssets) -> i8 {
        let t = self.at(c);
        battlefield.terrain_class(t.ground, t.overlay).unwrap_or(-1)
    }

    /// Connect the wall.
    ///
    /// - `c` The relevant map cell.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    pub(super) fn connect_wall(
        &mut self,
        c: Cell,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
    ) {
        if self.class(c, battlefield) == 13 {
            return;
        }
        let mask = wall_neighbors(c)
            .iter()
            .enumerate()
            .fold(0, |mask, (i, n)| {
                if n.is_some_and(|p| matches!(self.class(p, battlefield), 11 | 13)) {
                    mask | 1 << i
                } else {
                    mask
                }
            });
        self.at_mut(c).ground = rules.wall_base + 1 + u16::from(rules.wall_variants[mask]);
    }

    /// Apply the terrain structure operation to the world map.
    ///
    /// - `s` A `StructureSpawn` value supplied to the terrain structure operation.
    /// - `shape` The shape used by this operation.
    /// - `selected` The selected used by this operation.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    /// - `exterior` The exterior used by this operation.
    pub(in crate::world) fn terrain_structure(
        &mut self,
        s: StructureSpawn,
        shape: &Footprint,
        selected: House,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
        exterior: &ShroudExterior,
    ) {
        let wall = s.kind.id() == 14;
        for pass in 0..if s.kind.id() == 1 { 2 } else { 1 } {
            for &(dx, dy) in &shape.cells {
                let Some(c) = offset(s.cell, i32::from(dx), i32::from(dy)) else {
                    continue;
                };
                if !self.paint_terrain_product(c, s.owner, selected, wall, battlefield, rules) {
                    continue;
                }
                if s.owner == selected {
                    self.reveal(c, 1, rules, Some(exterior));
                }
                let clear_overlay = (pass == 1 && s.owner == selected)
                    || (pass == 0 && self.at(c).is_exposed(rules));
                self.finish_terrain_product(c, wall, clear_overlay, battlefield, rules);
            }
        }
    }

    /// Write the material and owner before the reveal callback runs.
    ///
    /// - `c` The relevant map cell.
    /// - `owner` The house that owns or controls the entity.
    /// - `selected` The selected used by this operation.
    /// - `wall` Whether wall applies to this operation.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    ///
    /// Returns whether the terrain product test or action succeeded.
    pub(in crate::world) fn paint_terrain_product(
        &mut self,
        c: Cell,
        owner: House,
        selected: House,
        wall: bool,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
    ) -> bool {
        let tile = self.at(c);
        if !self.active(c) || tile.has_registered_object() {
            return false;
        }
        if wall
            && matches!(self.class(c, battlefield), 10..=12)
            && tile.owner.unwrap_or(House::Harkonnen) != selected
        {
            return false;
        }
        let tile = self.at_mut(c);
        tile.ground = if wall {
            rules.wall_base + 1
        } else {
            rules.concrete
        };
        tile.owner = Some(owner);
        true
    }

    /// The reveal may change the overlay before the placement tail clears
    /// it, retires the previous effects and reconnects neighboring walls.
    ///
    /// - `c` The relevant map cell.
    /// - `wall` Whether wall applies to this operation.
    /// - `clear_overlay` Whether to clear overlay.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    pub(in crate::world) fn finish_terrain_product(
        &mut self,
        c: Cell,
        wall: bool,
        clear_overlay: bool,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
    ) {
        if clear_overlay {
            self.at_mut(c).overlay = 0;
        }
        self.remove_animations_at(c);
        if wall {
            for n in wall_neighbors(c).into_iter().flatten() {
                if self.class(n, battlefield) == 11 {
                    self.connect_wall(n, battlefield, rules);
                }
            }
            self.connect_wall(c, battlefield, rules);
        }
    }

    /// Obtain the building sight center for the world map.
    ///
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `shape` The shape used by this operation.
    ///
    /// Returns the building sight center if it is available.
    pub(crate) fn building_sight_center(origin: Cell, shape: &Footprint) -> Option<Cell> {
        offset(
            origin,
            i32::from(shape.center_x / 256),
            i32::from(shape.center_y / 256),
        )
    }

    /// Reveal the building.
    ///
    /// - `b` The second operand.
    /// - `shape` The shape used by this operation.
    /// - `rules` The world rules that govern this operation.
    /// - `exterior` The exterior used by this operation.
    pub(in crate::world) fn reveal_building(
        &mut self,
        b: &Building,
        shape: &Footprint,
        rules: &WorldRules,
        exterior: &ShroudExterior,
    ) {
        if let Some(center) = Self::building_sight_center(b.origin, shape) {
            self.reveal(
                center,
                rules.buildings[b.kind.id()].sight,
                rules,
                Some(exterior),
            );
        }
    }

    /// Start the building animation.
    ///
    /// - `b` The second operand.
    /// - `shape` The shape used by this operation.
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `rules` The world rules that govern this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn start_building_animation(
        &mut self,
        b: &Building,
        shape: &Footprint,
        battlefield: &BattlefieldAssets,
        rules: &WorldRules,
    ) -> Result<()> {
        let clip = usize::from(rules.buildings[b.kind.id()].initial_animation);
        let frame = battlefield
            .animations
            .tile_variant(clip, 0)
            .and_then(|v| v.first())
            .ok_or_else(|| invalid("missing initial building frame"))?;
        let footprint = b
            .footprint
            .iter()
            .take(usize::from(shape.animation_count))
            .copied()
            .collect::<Vec<_>>();
        for &c in &b.footprint {
            self.remove_animations_at(c);
        }
        self.start_tile_animation(battlefield, b.origin, footprint, clip, *frame);
        Ok(())
    }

    /// Placement and capture register the same owned footprint and remove
    /// transient overlays while preserving the persistent map layers.
    ///
    /// - `b` The second operand.
    /// - `fields` The fields used by this operation.
    pub(in crate::world) fn paint_building_footprint(
        &mut self,
        b: &Building,
        fields: &FieldAllocations,
    ) {
        for &c in &b.footprint {
            let t = self.at_mut(c);
            t.owner = Some(b.owner);
            if let Some(rank) = b.admission.filter(|_| t.has_field_registration()) {
                t.shared = Some(SharedRegistration::Both(rank));
                t.unit = fields.retained_field_at_index(rank);
            } else {
                t.shared = None;
                t.unit = None;
            }
            t.building = Some(b.id);
            if t.overlay == 33 || t.overlay < 20 {
                t.overlay = 0;
            }
        }
    }

    /// A tile effect is rooted at a cell, not owned by an object. A new
    /// effect at the same origin replaces it; other origins are independent.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `footprint` The footprint used by this operation.
    /// - `clip` The clip used by this operation.
    /// - `frame` The frame to render, decode, or advance.
    pub(in crate::world) fn start_tile_animation(
        &mut self,
        battlefield: &BattlefieldAssets,
        origin: Cell,
        footprint: Vec<Cell>,
        clip: usize,
        frame: crate::battlefield::animation::Keyframe,
    ) {
        self.construction_animations.retain(|a| a.origin != origin);
        if self.terrain_animation_load() >= TERRAIN_ANIMATION_LIMIT {
            return;
        }
        self.paint_construction_frame(battlefield, origin, &footprint, frame.id);
        if frame.duration > 0 {
            self.construction_animations.push(ConstructionAnimation {
                origin,
                footprint,
                clip,
                next_frame: 1,
                remaining: frame.duration,
            });
        }
    }

    /// Paint the construction frame.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `origin` The origin relative to which coordinates are interpreted.
    /// - `footprint` The footprint used by this operation.
    /// - `tile` The tile index or descriptor to inspect or draw.
    pub(super) fn paint_construction_frame(
        &mut self,
        battlefield: &BattlefieldAssets,
        origin: Cell,
        footprint: &[Cell],
        tile: u16,
    ) {
        if tile == 0 {
            return;
        }
        if battlefield.animations.is_overlay(tile) {
            self.owner_marker_stamps.remove(&origin);
            self.at_mut(origin).overlay = tile as u8;
        } else {
            for (i, &c) in footprint.iter().enumerate() {
                self.owner_marker_stamps.remove(&c);
                let t = self.at_mut(c);
                if t.overlay == 33 || t.overlay <= 19 {
                    t.overlay = 0;
                }
                t.ground = tile + i as u16;
            }
        }
    }

    /// B1C2: one frame transition per observed elapsed interval;
    /// the terminal record removes the animation without repainting.
    ///
    /// - `battlefield` The terrain and battlefield art resources.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(in crate::world) fn advance_construction_animations(
        &mut self,
        battlefield: &BattlefieldAssets,
        elapsed: u16,
    ) {
        for group in 0..self.periodic_tiles.len() {
            let bank = &mut self.periodic_tiles[group];
            let prior = bank.phase;
            bank.advance(elapsed);
            if let Some(phase) = bank.phase.filter(|&phase| Some(phase) != prior) {
                self.stage_mission_image(
                    crate::battlefield::sprites::SpriteImageUpdate::Periodic { group, phase },
                );
            }
        }
        // B1C2 uses the newest active tile's duration when elapsed is
        // signed nonpositive; the independent periodic clocks above still
        // consume the caller's unmodified elapsed value.
        let delta = if elapsed as i16 <= 0 {
            self.construction_animations
                .last()
                .map_or(elapsed as i16, |a| a.remaining)
        } else {
            elapsed as i16
        };
        let mut active = std::mem::take(&mut self.construction_animations);
        for mut a in active.drain(..).rev() {
            let old = a.remaining;
            a.remaining = old.wrapping_sub(delta);
            if old <= delta {
                let Some(frame) = battlefield
                    .animations
                    .tile_variant(a.clip, 0)
                    .and_then(|clip| clip.get(a.next_frame))
                else {
                    // coverage-exclude-start: Each admitted tile animation begins at the first frame of a terminated variant and stops at that variant's terminator.
                    continue;
                    // coverage-exclude-end
                };
                if frame.duration <= 0 {
                    continue;
                }
                self.paint_construction_frame(battlefield, a.origin, &a.footprint, frame.id);
                a.remaining = frame.duration;
                a.next_frame += 1;
            }
            self.construction_animations.push(a);
        }
        // Keep newest-first traversal on the next pass.
        self.construction_animations.reverse();
    }

    /// The source publishes a new complete marker image every eight
    /// gameplay display ticks, first frame zero, then 1..7 and repeat.
    /// Before the first publication use coherent frame zero; stock
    /// building marker placement is delayed beyond that interval.
    ///
    /// Returns the building marker frame.
    pub fn building_marker_frame(&self) -> usize {
        ((self.marker_display_ticks / 8).saturating_sub(1) % 8) as usize
    }

    /// Obtain the building marker image for the world map.
    ///
    /// Returns the building marker image if it is available.
    pub(crate) fn building_marker_image(&self) -> Option<usize> {
        (!self.marker_base_image).then(|| self.building_marker_frame())
    }

    /// The mission terrain reload restores the base marker graphic.
    /// The following periodic callback still uses the retained phase.
    pub(in crate::world) fn restore_terrain_marker_graphic(&mut self) {
        self.marker_base_image = true;
    }

    /// Advance the marker display.
    ///
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub(in crate::world) fn advance_marker_display(&mut self, elapsed: u64) {
        let previous = self.marker_display_ticks / 8;
        self.marker_display_ticks = self.marker_display_ticks.saturating_add(elapsed);
        if self.marker_display_ticks / 8 != previous {
            self.marker_base_image = false;
        }
    }

    /// Source first six-tile bank and independent three nine-tile banks.
    ///
    /// Returns the periodic tile phases values in the order shown by the signature.
    pub fn periodic_tile_phases(&self) -> [Option<usize>; 2] {
        self.periodic_tiles.map(|clock| clock.phase)
    }
}
