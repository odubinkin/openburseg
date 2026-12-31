//! Impact resolution, retaliation, and terrain damage.

use super::*;

impl World {
    /// Select physical bounds or the campaign material lookup before radial damage.
    /// - `pos` Unwrapped impact position.
    /// Returns the building cell and whether terrain processing is required.
    fn impact_site(&self, pos: Position) -> (Option<crate::mission::Cell>, bool) {
        if self.skirmish.is_some() {
            let cell = pos.cell();
            (cell, cell.is_some())
        } else {
            (pos.impact_cell(), true)
        }
    }

    /// Logical damage falloff, building hit and wall chance. This is a
    /// transaction because nested damage or terrain effects may be pending.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `effect` The effect used by this operation.
    /// - `pos` The position used by this operation.
    /// - `amount` Quantity to apply to the current record or balance.
    /// - `source` The source record or origin of the operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn impact(
        &mut self,
        assets: &GameAssets,
        effect: u16,
        pos: Position,
        amount: u16,
        source: Option<Target>,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        w.impact_inner(assets, effect, pos, amount, source, &mut rng)?;
        *self = w;
        *random = rng;
        Ok(())
    }
    /// The northmost wrapped probe can read the first two retained
    /// BUILD type counts in a four-type group for a stock faction.
    ///
    /// - `index` The zero-based index into the relevant sequence.
    ///
    /// Returns the northern build tally material if it is available.
    pub(super) fn northern_build_tally_material(&self, index: u16) -> Option<u16> {
        let column = usize::from(index.checked_sub(255 * 64)?);
        let owner = *House::ALL.get(column / 8)?;
        if owner == House::Mercenary {
            return None;
        }
        let first = 4 * (column % 8);
        let counts = self.building_counts(owner);
        let pair = counts.get(first..first + 2)?;
        Some(u16::from_be_bytes([pair[0] as u8, pair[1] as u8]))
    }

    /// Obtain the impact inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `effect` The effect used by this operation.
    /// - `pos` The position used by this operation.
    /// - `amount` Quantity to apply to the current record or balance.
    /// - `source` The source record or origin of the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn impact_inner(
        &mut self,
        assets: &GameAssets,
        effect: u16,
        pos: Position,
        amount: u16,
        source: Option<Target>,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let attacker = match source {
            Some(Target::Unit(id)) => self.unit(id).map(|u| u.owner),
            Some(Target::Building(id)) => self.buildings.get(id.0).map(|b| b.owner),
            _ => None,
        };
        self.impact_from(assets, effect, pos, amount, (source, attacker), rng)
    }

    /// Retaliation uses the original target. Kill credit follows the projectile
    /// owner even if the launcher no longer exists when the projectile lands.
    ///
    /// - `assets` Game rules and entity definitions.
    /// - `effect` Impact effect index.
    /// - `pos` Center of the blast.
    /// - `amount` Damage before distance falloff.
    /// - `source` Original target record used for retaliation.
    /// - `attacker` House responsible for the hit, when known.
    /// - `rng` Simulation random stream.
    ///
    /// Returns success or an error resolving damage and terrain effects.
    pub(in crate::world) fn impact_from(
        &mut self,
        assets: &GameAssets,
        mut effect: u16,
        pos: Position,
        amount: u16,
        (source, attacker): (Option<Target>, Option<House>),
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        // 00A934 evaluates radial damage even when the projected map
        // index is outside the playable world. The map-object lookup then
        // returns null. Raw adjacent RAM is not native terrain storage.
        let (cell, terrain) = self.impact_site(pos);
        let strength = if effect == 6
            && source
                .and_then(|t| self.impact_origin(t))
                .is_some_and(|record| record.kind.id() != 11)
        {
            0
        } else {
            amount
        };
        if strength != 0 {
            let radius = if effect == 11 { 32 } else { 16 };
            // Damage and retaliation consume RNG and may change later
            // actors. Preserve the same active order as FIELD and rank-all.
            let mut cursor = crate::world::allocation::ActiveRosterCursor::default();
            while let Some(id) = cursor.field(self) {
                cursor.advance();
                let Some(u) = self.unit(id) else { continue };
                let Some(position) = u.position() else {
                    continue;
                };
                let d = (pos.source_word_distance(position) as i16) >> 4;
                if d >= radius {
                    continue;
                }
                let k = u.kind.id();
                let prior_range = assets.catalog.fields[k].attack_range;
                if k != 26 && !(k == 25 && effect == 13) {
                    self.damage_unit_inner(
                        assets,
                        id,
                        u32::from(strength)
                            .checked_shr(((d >> 2) as u32) & 63)
                            .unwrap_or(0) as u16,
                        false,
                        attacker,
                        rng,
                    )?;
                }
                self.retaliate(assets, id, source, prior_range)?;
            }
            if let Some(cell) = cell {
                self.impact_building(assets, cell, &mut effect, strength, attacker)?;
            }
            if !terrain {
                self.emit_impact(assets, effect, pos, amount);
                return Ok(());
            }
            let projected_index = pos.source_cell_index();
            let target_cell = pos.wrapped_cell();
            let tally_block = Self::southern_field_tally_block(target_cell.x)
                .filter(|_| projected_index / 64 == 64)
                .map(|(owner, first_kind)| {
                    let tallies: [u8; 4] = std::array::from_fn(|offset| {
                        FieldKind::from_id(first_kind + offset as u16)
                            .map_or(0, |kind| self.owned_field_count(owner, kind) as u8)
                    });
                    (owner, first_kind, tallies)
                });
            let tally_material =
                tally_block.map(|(_, _, [high, low, _, _])| u16::from_be_bytes([high, low]));
            // The second row beyond the south edge can sample the live
            // pointer's Y coordinate at this column.
            let cursor_material = self
                .battlefield_cursor_y
                .filter(|_| projected_index == 65 * 64 + 30);
            let grid_pan_material = self
                .battlefield_grid_pan
                .filter(|_| projected_index == 65 * 64 + 43)
                .map(|pan| u16::from(pan.previous_direction));
            let selection_material = self
                .selection_marker
                .filter(|_| projected_index == 65 * 64 + 48)
                .map(|(_, position)| position.x as u16);
            let radar_overlay = (projected_index == 65 * 64 + 53)
                .then(|| self.radar.interruption_overlay())
                .flatten();
            // A farther east probe at the same edge can sample the
            // retained Starport price countdown.
            let market_material =
                (projected_index == 65 * 64 + 59).then_some(self.starport.price_timer);
            // The two adjacent shake samples affect different fields:
            // one redirects the return, the other changes when it occurs.
            let shake_material = self
                .camera_effects
                .edge_impact_material()
                .filter(|_| projected_index == 65 * 64 + 2);
            let shake_countdown_material = self
                .camera_effects
                .remaining()
                .filter(|_| projected_index == 65 * 64 + 3);
            let chooser_material =
                (projected_index == 65 * 64 + 25).then_some(self.house_chooser_ticks);
            // A southwest offset can borrow from Y through the packed X
            // coordinate, reaching the consecutive kill and loss counts.
            let statistics_material =
                (projected_index == 66 * 64 + 63).then_some(self.combat_statistics.unit_kills);
            // The northern lookup can read BUILD tallies, restoration
            // tiles or the map itself. The read contributes to impact
            // classification even at an alias where the wall store misses.
            let northern_material = if projected_index >= 0x4000 {
                let tile = self.map.at(target_cell);
                Some(tile.ground | (u16::from(tile.overlay) << 9))
            } else {
                self.northern_build_tally_material(projected_index)
                    .or_else(|| self.map.northern_restoration_material(projected_index))
            };
            let wall = if cell.is_some() {
                self.map.spice_class(assets, target_cell) == 11
            } else if radar_overlay.is_some() {
                true
            } else {
                cursor_material
                    .or(grid_pan_material)
                    .or(selection_material)
                    .or(market_material)
                    .or(shake_material)
                    .or(shake_countdown_material)
                    .or(chooser_material)
                    .or(tally_material)
                    .or(statistics_material)
                    .or(northern_material)
                    .is_some_and(|material| {
                        assets
                            .battlefield
                            .terrain_class(material & 0x01ff, (material >> 9) as u8)
                            == Some(11)
                    })
            };
            if wall {
                let max = assets.catalog.buildings[14].stats.max_health;
                if strength >= max
                    || i16::from(rng.next_byte())
                        <= HealthRatio::scaled_fraction(max, strength) as i16
                {
                    if let Some(cell) = cell {
                        self.map.break_wall(cell, &assets.world_rules);
                    }
                    if let Some(y) = cursor_material {
                        let base = assets.world_rules.wall_base;
                        self.battlefield_cursor_y = Some((y & 0xfe00) | base);
                    }
                    if grid_pan_material.is_some() {
                        let base = assets.world_rules.wall_base;
                        self.battlefield_grid_pan = Some(crate::world::camera::GridPanState {
                            previous_direction: base as u8,
                            slow_remaining: 0,
                        });
                    }
                    if let (Some(x), Some((_, position))) =
                        (selection_material, &mut self.selection_marker)
                    {
                        let base = assets.world_rules.wall_base;
                        position.x = i32::from((x & 0xfe00) | base);
                    }
                    if radar_overlay.is_some() {
                        self.radar.interrupt_reveal();
                    }
                    if let Some(timer) = market_material {
                        let base = assets.world_rules.wall_base;
                        self.starport.price_timer = (timer & 0xfe00) | base;
                    }
                    if shake_material.is_some() {
                        let base = assets.world_rules.wall_base;
                        self.camera_effects.repaint_shake_anchor(base);
                    }
                    if shake_countdown_material.is_some() {
                        let base = assets.world_rules.wall_base;
                        self.camera_effects.repaint_shake_countdown(base);
                    }
                    if let Some(ticks) = chooser_material {
                        let base = assets.world_rules.wall_base;
                        self.house_chooser_ticks = (ticks & 0xfe00) | base;
                    }
                    if let Some(kills) = statistics_material {
                        let base = assets.world_rules.wall_base;
                        self.combat_statistics.unit_kills = (kills & 0xfe00) | base;
                        self.combat_statistics.building_losses &= 0xc800;
                    }
                    if let Some((owner, first_kind, tallies)) = tally_block {
                        let base = assets.world_rules.wall_base;
                        let [high, low, flags, _] = tallies;
                        let ground = (u16::from_be_bytes([high, low]) & 0xfe00) | base;
                        let [ground_high, ground_low] = ground.to_be_bytes();
                        let updated = [ground_high, ground_low, flags & 0xc8, 0];
                        for (offset, (old, new)) in tallies.into_iter().zip(updated).enumerate() {
                            if let Ok(kind) = FieldKind::from_id(first_kind + offset as u16) {
                                self.adjust_field_type_tally(
                                    owner,
                                    kind,
                                    new.wrapping_sub(old) as i8,
                                );
                            }
                        }
                    }
                    // The source walks the ordinary deployed FIELD iterator.
                    // It clears only exact target words, not cached steps or
                    // references belonging to suspended payloads.
                    let ids: Vec<_> = self.deployed_fields().map(|u| u.id).collect();
                    for id in ids {
                        let u = self.unit_mut(id)?;
                        let t = Some(Target::Cell(target_cell));
                        if u.attack_target == t {
                            u.attack_target = None;
                        }
                        if u.movement_target == t {
                            u.movement_target = None;
                        }
                    }
                }
            }
        }
        self.emit_impact(assets, effect, pos, amount);
        Ok(())
    }
    /// 02365C: building attack notification and the one-time nonselected
    /// owner reaction. The separate hostile-contact automation latch is
    /// deliberately not changed by this routine.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn react_to_building_attack(
        &mut self,
        assets: &GameAssets,
        owner: House,
    ) -> Result<bool, LiveError> {
        let h = self.houses[owner.id()];
        if !self.manual_owner(owner) && h.attacked {
            return Ok(false);
        }
        self.houses[owner.id()].attacked = true;
        if h.human {
            if h.attack_warning == 0 {
                self.owner_voice(owner, 48);
                self.houses[owner.id()].attack_warning = 8;
            }
        } else {
            // The original iterator starts with (owner, kind=0), not
            // an all-types selector. Its only reachable action test is
            // action 4 and the weapon word must not be FFFF. Stock
            // Carryalls (kind 0) have no weapon, so this is normally a
            // latch-only response; do not issue a generalized AI order.
            let ids = self
                .units
                .iter()
                .filter(|u| {
                    u.position().is_some()
                        && u.owner == owner
                        && u.kind.id() == 0
                        && u.order == Order::Harvest
                        && assets.catalog.fields[u.kind.id()].projectile.is_some()
                })
                .map(|u| u.id)
                .collect::<Vec<_>>();
            for id in ids {
                self.request_combat_order(assets, id, 11)?;
            }
        }
        Ok(true)
    }

    /// Source 02E38C reads the retained field record before testing
    /// allocation status. Building and inline operands have no origin.
    ///
    /// - `source` The source record or origin of the operation.
    ///
    /// Returns the impact origin if it is available.
    pub(super) fn impact_origin(&self, source: Target) -> Option<&Unit> {
        match source {
            Target::Unit(id) => self.field_operand_record(id),
            _ => None,
        }
    }

    /// Obtain the retaliate for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `source` The source record or origin of the operation.
    /// - `prior_range` The prior range used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn retaliate(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        source: Option<Target>,
        prior_range: u16,
    ) -> Result<(), LiveError> {
        let Some(record) = source.and_then(|target| self.impact_origin(target)) else {
            return Ok(());
        };
        let attacker = Target::Unit(record.id);
        let (owner, kind) = (record.owner, record.kind.id());
        let source = Some(attacker);
        let Some(u) = self.unit(id).cloned() else {
            return Ok(());
        };
        if self.manual_owner(u.owner)
            || Target::Unit(id) == attacker
            || assets
                .world_rules
                .related(self.mission.house, u.owner, owner)
        {
            return Ok(());
        }
        if let Some(team) = self.team_of(id) {
            let state = self.team_state(team).unwrap();
            if state.order == 1 {
                self.detach_team(id);
                self.request_combat_order(assets, id, 11)?;
            } else if let Some(old) = state.target {
                if self.impact_origin(old).is_some_and(|record| {
                    assets.catalog.fields[record.kind.id()].projectile.is_none()
                }) {
                    // The source writes the operand even if its admission
                    // is vacant; this does not create a new live target.
                    self.team_states[team.0].target = source;
                }
            }
            return Ok(());
        }
        if u.kind.id() == 16
            && assets.catalog.fields[kind].movement_class == 0
            && u.movement_target.is_none()
        {
            if u.order != Order::Retreat {
                self.request_combat_order(assets, id, 1)?;
            }
            self.unit_mut(id)?.movement_target = source;
            return Ok(());
        }
        if assets.catalog.fields[u.kind.id()].projectile.is_none() {
            return Ok(());
        }
        if u.order == Order::AreaGuard && u.scenario_linked {
            self.request_combat_order(assets, id, 11)?;
        }
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.kind.id() == 25 || (u.attack_target.is_some() && u.order != Order::Deploy) {
            return Ok(());
        }
        if let Some(old) = u.attack_target.and_then(|t| self.impact_origin(t)) {
            if let (Some(a), Some(b)) = (u.cell(), old.marker_position().script_cell()) {
                if super::super::super::geometry::cell_distance(a, b) < prior_range {
                    return Ok(());
                }
            }
        }
        self.assign_combat_target(assets, id, source)?;
        Ok(())
    }
    /// Apply terrain aftermath independently of radial actor damage.
    /// The transaction includes bloom removal, resource changes, visual
    /// effects, audio cues and the shared simulation random stream.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `pos` The position used by this operation.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn apply_terrain_impact(
        &mut self,
        assets: &GameAssets,
        pos: Position,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut trial = self.clone();
        let mut rng = *random;
        trial.terrain_impact(assets, pos, &mut rng)?;
        *self = trial;
        *random = rng;
        Ok(())
    }

    /// Obtain the terrain impact for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `pos` The position used by this operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world::combat) fn terrain_impact(
        &mut self,
        assets: &GameAssets,
        pos: Position,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let Some(c) = pos.impact_cell() else {
            return Ok(());
        };
        if !self.map.at(c).is_exposed(&assets.world_rules) {
            return Ok(());
        }
        let class = self.map.spice_class(assets, c);
        if !usize::try_from(class)
            .ok()
            .and_then(|i| assets.world_rules.terrain_impact_allowed.get(i))
            .copied()
            .unwrap_or(false)
        {
            return Ok(());
        }
        match class {
            8 => {
                for d in [1, -1, 64, -64] {
                    if let Some(q) = super::super::super::map::packed_neighbor(c, d) {
                        if self.map.spice_class(assets, q) == 9 {
                            self.map.change_spice(assets, q, -1);
                        }
                    }
                }
                if self.map.at(c).overlay != 9 {
                    self.map.change_spice(assets, c, -1);
                }
            }
            9 => {
                self.map.change_spice(assets, c, -1);
            }
            10 => self.map.restore_shadow_cell(c),
            13 => {}
            14 => self.bloom(assets, c, Some(self.mission.house), BloomMode::Burst, rng)?,
            _ => {
                if !self.map.at(c).has_building_registration() {
                    self.map.crater(c, class, rng)
                }
            }
        }
        Ok(())
    }
    /// Apply a bloom as a logical transaction, including resource-only
    /// generation when destructive effects are suppressed by the caller.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    /// - `house` The house selected for this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn apply_spice_bloom(
        &mut self,
        assets: &GameAssets,
        c: crate::mission::Cell,
        house: Option<House>,
        mode: BloomMode,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        if c.x >= 64 || c.y >= 64 {
            return Err(LiveError::InvalidPosition);
        }
        let mut w = self.clone();
        let mut rng = *random;
        w.bloom(assets, c, house, mode, &mut rng)?;
        *self = w;
        *random = rng;
        Ok(())
    }

    /// Obtain the bloom for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `c` The relevant map cell.
    /// - `house` The house selected for this operation.
    /// - `mode` The active mode that selects the processing rules.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn bloom(
        &mut self,
        assets: &GameAssets,
        c: crate::mission::Cell,
        house: Option<House>,
        mode: BloomMode,
        rng: &mut GameRandom,
    ) -> Result<(), LiveError> {
        if mode == BloomMode::Burst {
            self.release_registered_field(assets, c)?;
            // The burst and spice propagation see the restored center ground.
            self.map.restore_shadow_cell(c);
            self.emit_impact(assets, 19, Position::center(c), 0);
        }
        if house == Some(self.mission.house) {
            self.sound_cues.push(crate::audio::dispatch::Cue::Voice(36));
        }
        self.map.spread_spice(assets, c, 5, rng);
        Ok(())
    }
}
