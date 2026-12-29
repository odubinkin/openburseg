//! Dispatch of player input into movement, targeting, and construction orders.

use super::*;

impl World {
    /// Use one traversal decision for selection, order validation and dispatch.
    /// - `assets` Loaded game assets.
    /// - `building` Structure being evaluated.
    /// - `cell` Target map cell.
    /// - `unit` Unit being evaluated.
    /// Returns whether entry is legal or a traversal error.
    pub(in crate::world) fn can_enter_facility(
        &self,
        assets: &GameAssets,
        unit: UnitId,
        cell: Cell,
        building: BuildingId,
    ) -> Result<bool, LiveError> {
        let traversal = self
            .traversal_at(assets, cell)
            .ok_or(LiveError::InvalidPosition)?;
        let actor = self
            .traversal_actor(assets, unit, Some(Target::Building(building)))
            .ok_or(LiveError::MissingUnit)?;
        Ok(traversal
            .building
            .is_some_and(|target| target.entry(actor) != Entry::Denied))
    }

    /// Complete a player placement and dispatch the new refinery's own harvester.
    /// The caller owns the transaction, including rollback of transport RNG.
    /// - `assets` Loaded game assets.
    /// - `origin` Structure origin.
    /// - `rng` Simulation random stream.
    /// - `viewport` Visible battlefield region.
    /// - `yard` Construction yard being evaluated.
    /// Returns the placement outcome or a live simulation error.
    pub(in crate::world) fn place_player_product(
        &mut self,
        assets: &GameAssets,
        yard: BuildingId,
        origin: Cell,
        viewport: Viewport,
        rng: &mut GameRandom,
    ) -> Result<PlacementResult, LiveError> {
        let placed = self.place_produced(assets, yard, origin)?;
        if let PlacementResult::Building(id) = placed {
            let building = self.building(id).ok_or(LiveError::InvalidPosition)?;
            if building.kind.id() == 12 {
                let owner = self.issuer_house(building.owner);
                let entrance = Cell {
                    x: origin.x + 2,
                    y: origin.y + 1,
                };
                if let Some(harvester) = self.spawn_transport(
                    assets,
                    owner,
                    FieldKind::from_id(16).unwrap(),
                    Some(Target::Cell(entrance)),
                    viewport,
                    rng,
                )? {
                    self.unit_mut(harvester)?.home = Some(Target::Building(id));
                }
            }
        }
        Ok(placed)
    }
}

impl Control {
    /// Apply the with panel entry.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `rng` The random number generator from which to draw.
    /// - `input` The input to interpret or dispatch.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `open_market` Whether to open market.
    ///
    /// Returns the logical outcome of the input action, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn apply_with_panel_entry(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        rng: &mut GameRandom,
        input: Input,
        viewport: Viewport,
        open_market: bool,
    ) -> Result<InputResult, LiveError> {
        let result = self.apply_inner(assets, world, rng, input, viewport, true)?;
        if open_market && result == InputResult::Panel {
            if let Some(id) = self
                .panel
                .filter(|&id| world.building(id).is_some_and(|b| b.kind.id() == 11))
            {
                world.open_starport(assets, id, rng)?;
            }
        }
        if self.panel.is_none() {
            world.refresh_control_placement(assets);
        }
        self.sync_indicator_selection(world);
        Ok(result)
    }

    /// The ordinary window has already emitted its closing cue and
    /// returned through the reveal. Consume its saved result now.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `rng` The random number generator from which to draw.
    /// - `choice` The choice used by this operation.
    /// - `viewport` The visible battlefield bounds for this operation.
    ///
    /// Returns the logical outcome of the input action, or a live-world error if the action cannot be resolved.
    pub(in crate::world) fn apply_restored_product(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        rng: &mut GameRandom,
        choice: i16,
        viewport: Viewport,
    ) -> Result<InputResult, LiveError> {
        let result =
            self.apply_inner(assets, world, rng, Input::Product(choice), viewport, false)?;
        if self.panel.is_none() {
            world.refresh_control_placement(assets);
        }
        self.sync_indicator_selection(world);
        Ok(result)
    }

    /// Apply the inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `rng` The random number generator from which to draw.
    /// - `input` The input to interpret or dispatch.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `closing_cue` Whether closing cue applies to this operation.
    ///
    /// Returns the logical outcome of the input action, or a live-world error if the action cannot be resolved.
    pub(super) fn apply_inner(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        rng: &mut GameRandom,
        input: Input,
        viewport: Viewport,
        closing_cue: bool,
    ) -> Result<InputResult, LiveError> {
        self.reconcile(world);
        if let Input::A(c) = input {
            if world.map.active(c)
                && world.palace.missile.is_some()
                && world.palace.missile_countdown != 0
            {
                world.control_cells.clicked = c;
                world.control_cells.selected = c;
                world.palace_launch(assets, c, rng)?;
                self.change_mode(assets, world, ControlMode::Normal)?;
                return Ok(InputResult::Changed);
            }
        }
        if let Some(id) = self.panel {
            if world.building(id).is_some_and(|b| b.kind.id() == 11) {
                let returned = match input {
                    Input::B | Input::Product(28) => true,
                    Input::Product(29) => {
                        if world.building(id).is_some_and(|b| {
                            b.health < assets.catalog.buildings[11].stats.max_health
                        }) {
                            world.set_building_repair(assets, id, true)?;
                        }
                        true
                    }
                    Input::Product(30) => {
                        world.set_building_repair(assets, id, false)?;
                        true
                    }
                    Input::Product(31 | 32) => {
                        world
                            .sound_cues
                            .push(crate::audio::dispatch::Cue::Effect(47));
                        false
                    }
                    Input::Product(k) if (0..27).contains(&k) => world.starport_purchase(
                        assets,
                        id,
                        FieldKind::from_id(k as u16).map_err(|_| LiveError::InvalidPosition)?,
                        rng,
                    )?,
                    _ => false,
                };
                if returned {
                    self.panel = None;
                    world
                        .sound_cues
                        .push(crate::audio::dispatch::Cue::Effect(38));
                }
                return Ok(if returned {
                    InputResult::Changed
                } else {
                    InputResult::Rejected
                });
            }
            return match input {
                Input::B | Input::Product(-1) => {
                    self.panel = None;
                    if closing_cue {
                        world
                            .sound_cues
                            .push(crate::audio::dispatch::Cue::Effect(38));
                    }
                    Ok(InputResult::Changed)
                }
                Input::Product(choice) => {
                    self.confirm_product(assets, world, rng, id, choice, closing_cue)
                }
                _ => Ok(InputResult::Rejected),
            };
        }
        match input {
            Input::Product(_) => Ok(InputResult::Rejected),
            Input::B => {
                // The selected FIELD handles B first. With no FIELD,
                // only a retained, charged Palace can clear the latch.
                if !matches!(self.selection, Some(Selection::Unit(_)))
                    && world.palace.targeting.is_some()
                    && self
                        .retained_building
                        .and_then(|id| world.charged_palace(id))
                        .is_some_and(|b| b.owner == world.mission.house)
                {
                    world.palace.targeting = None;
                    return Ok(InputResult::Changed);
                }
                match self.selection {
                    Some(Selection::Unit(id)) => {
                        if world.unit(id).is_some_and(|u| u.combat.effect.armed()) {
                            // B stops the pulse but preserves the action latch.
                            // FIELD consumes its zero-duration action next pass.
                            world.unit_mut(id)?.combat.effect.stop_special(false);
                        } else {
                            self.restore(world);
                        }
                    }
                    Some(Selection::Building(id)) => {
                        let b = world.building(id).ok_or(LiveError::InvalidPosition)?;
                        if b.owner != world.mission.house {
                            self.restore(world);
                            if self.selection.is_some() {
                                world
                                    .sound_cues
                                    .push(crate::audio::dispatch::Cue::Effect(38));
                            }
                        } else if self.ready_placement(world).is_some() {
                            self.selection = None;
                            self.retained_building = None;
                        } else if assets.catalog.buildings[b.kind.id()].stats.flags & 2 != 0
                            && !b.construction.repairing
                            && b.construction.production.is_none()
                            && b.construction.upgrade.is_none()
                        {
                            // The original quick-production command consults the
                            // same capacity indicator displayed in the selected HUD.
                            // Concrete and wall orders are exempt at a full map pool.
                            if self.quick_production_blocked(assets, world, id) {
                                world
                                    .sound_cues
                                    .push(crate::audio::dispatch::Cue::Effect(47));
                                return Ok(InputResult::Rejected);
                            }
                            // B uses the retained choice directly. The menu's
                            // current availability is not a second gate.
                            let started = if b.kind.id() == 11 {
                                // The Starport retains the catalog initializer,
                                // which returns zero instead of placing a batch.
                                false
                            } else {
                                let Some(p) = product(world, id, b.construction.choice) else {
                                    return Ok(InputResult::Rejected);
                                };
                                world.request_production(assets, id, p, rng)?
                            };
                            let (cue, result) = if started {
                                (13, InputResult::Changed)
                            } else {
                                // Show the indicator until the input tail refreshes it.
                                self.set_production_gate(true);
                                (47, InputResult::Rejected)
                            };
                            world
                                .sound_cues
                                .push(crate::audio::dispatch::Cue::Effect(cue));
                            return Ok(result);
                        }
                    }
                    _ => {}
                }
                Ok(InputResult::Changed)
            }
            Input::A(c) => {
                world.control_cells.clicked = c;
                if !world.map.active(c) {
                    return Ok(InputResult::Rejected);
                }
                let hit_building = world.map.at(c).building;
                // Only an owned, aimed Palace or ready Yard suppresses a
                // different BUILD. Empty-cell confirmation reads the active
                // Palace's charge regardless of its current owner.
                let suppress_building = self.retained_building.is_some_and(|id| {
                    hit_building != Some(id)
                        && (Self::ready_yard_product(world, id).is_some()
                            || (world.palace.targeting.is_some()
                                && world
                                    .charged_palace(id)
                                    .is_some_and(|b| b.owner == world.mission.house)))
                });
                if (hit_building.is_none() || suppress_building) && world.palace.targeting.is_some()
                {
                    if let Some((id, owner)) = match self.selection {
                        Some(Selection::Building(id)) => {
                            world.usable_palace_charge(id).map(|b| (id, b.owner))
                        }
                        _ => None,
                    } {
                        world.palace_action(assets, id, Some(c), viewport, rng)?;
                        if owner == House::Harkonnen {
                            world.palace_launch(assets, c, rng)?;
                        }
                        world.control_cells.selected = c;
                        world.palace.targeting = None;
                        world.buildings[id.0].construction.palace.ready = false;
                        // The source falls through to initial field selection.
                        // The hit map object was suppressed by the aim branch.
                        self.choose_unit(assets, world, c, false);
                        return Ok(InputResult::Changed);
                    }
                }
                if let Some((id, kind)) = self
                    .ready_placement(world)
                    .filter(|(id, _)| hit_building != Some(*id))
                {
                    if !world.check_control_placement(assets, kind, c) {
                        world
                            .sound_cues
                            .push(crate::audio::dispatch::Cue::Effect(47));
                        return Ok(InputResult::Rejected);
                    }
                    world.control_cells.selected = c;
                    world.control_cells.anchor = c;
                    self.change_mode(assets, world, ControlMode::BuildingPlacement)?;
                    let origin = world.selected_cell();
                    let placed = world.place_player_product(assets, id, origin, viewport, rng)?;
                    if placed == PlacementResult::Rejected {
                        // Preflight already detached the admitted child
                        // and acknowledged the input. The failed placement
                        // keeps the child allocated and the yard ready.
                        if let Some(order) = &mut world.buildings[id.0].construction.production {
                            order.structure = None;
                            order.completion_observed = true;
                        }
                        world
                            .sound_cues
                            .push(crate::audio::dispatch::Cue::Effect(20));
                        return Ok(InputResult::PlacementRejected);
                    }
                    self.change_mode(assets, world, ControlMode::Normal)?;
                    world.control_cells.placement = None;
                    return Ok(InputResult::Changed);
                }
                world.control_cells.selected = c;
                if let Some(Selection::Unit(id)) = self.selection {
                    if let Some(u) = world.unit(id) {
                        if u.owner == world.mission.house && u.kind.id() != 6 {
                            self.command(assets, world, id, c)?;
                            self.change_mode(assets, world, ControlMode::AfterCommand)?;
                            // 02815E restores the retained map marker;
                            // only a non-building destination additionally
                            // substitutes the previous own map object.
                            if hit_building.is_none() {
                                self.restore(world);
                            } else {
                                self.selection = self.retained_building.map(Selection::Building);
                            }
                            return Ok(InputResult::Changed);
                        }
                        // Own worms suppress the hit building just like
                        // other owned units, but cannot be commanded.
                        if u.owner == world.mission.house
                            || hit_building.is_none()
                            || suppress_building
                        {
                            self.choose_unit(assets, world, c, true);
                            return Ok(InputResult::Changed);
                        }
                        // coverage-exclude-start: Reconciliation clears absent units before dispatch, and the preceding targeting and placement paths either return or leave the unit unchanged.
                    }
                    // coverage-exclude-end
                }
                if let Some(b) = hit_building.filter(|_| !suppress_building) {
                    return self.choose_building(assets, world, c, b);
                }
                self.choose_unit(assets, world, c, false);
                Ok(InputResult::Changed)
            }
        }
    }

    /// Obtain the command for the control.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `c` The relevant map cell.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn command(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        id: UnitId,
        c: Cell,
    ) -> Result<(), LiveError> {
        self.contextual_command(assets, world, id, c, None)
    }

    /// Validate and apply an ordinary panel choice on the authoritative world.
    /// - `assets` Loaded game assets.
    /// - `choice` Signed production card identifier.
    /// - `closing_cue` Sound played on panel exit.
    /// - `id` Local actor identifier.
    /// - `rng` Simulation random stream.
    /// - `world` Current battlefield state.
    /// Returns the confirmation outcome or a simulation error.
    pub(in crate::world) fn confirm_product(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        rng: &mut GameRandom,
        id: BuildingId,
        choice: i16,
        closing_cue: bool,
    ) -> Result<InputResult, LiveError> {
        // Disabled commands, omitted slots and the full
        // aircraft pool never return from the original menu.
        if !world.product_accepts(assets, id, choice) {
            world
                .sound_cues
                .push(crate::audio::dispatch::Cue::Effect(47));
            return Ok(InputResult::Rejected);
        }
        // 028F38 consumes only an available menu result.
        let b = world
            .building(id)
            .ok_or(LiveError::InvalidPosition)?
            .clone();
        let producer = matches!(b.kind.id(), 3 | 4 | 5 | 7 | 8 | 10);
        let n = if b.kind.id() == 8 { 19 } else { 27 };
        let retain_yard_order = b.kind.id() == 8
            && b.construction.production.is_some()
            && b.construction.choice == choice as u16;
        let retain_yard_upgrade = b.kind.id() == 8 && b.construction.upgrade.is_some();
        if closing_cue {
            world
                .sound_cues
                .push(crate::audio::dispatch::Cue::Effect(38));
        }
        let changed = match choice {
            -2 if b.health < assets.catalog.buildings[b.kind.id()].stats.max_health => {
                world.set_building_repair(assets, id, true)?;
                true
            }
            -3 if b.construction.production.is_some()
                || b.construction.upgrade.is_some()
                || b.construction.repairing =>
            {
                if producer {
                    world.cancel_production(assets, id)?;
                }
                world.set_building_repair(assets, id, false)?;
                true
            }
            v if producer && v == n && world.panel_upgrade_product(assets, id).is_some() => {
                if retain_yard_upgrade {
                    self.panel = None;
                    return Ok(InputResult::Changed);
                }
                let child = world
                    .panel_upgrade_product(assets, id)
                    .ok_or(LiveError::InvalidPosition)?;
                world.cancel_production(assets, id)?;
                world.set_building_repair(assets, id, false)?;
                let started = world.start_upgrade_for_product(assets, id, child)?;
                if started {
                    world
                        .sound_cues
                        .push(crate::audio::dispatch::Cue::Effect(12));
                }
                started
            }
            v if producer
                && v >= 0
                && v < n
                && world
                    .production_mask(assets, id)
                    .is_some_and(|m| m & (1 << v) != 0) =>
            {
                let p = product(world, id, v as u16).ok_or(LiveError::InvalidPosition)?;
                world.set_building_repair(assets, id, false)?;
                if retain_yard_order {
                    self.panel = None;
                    return Ok(InputResult::Changed);
                }
                let started = world.request_production(assets, id, p, rng)?;
                world
                    .sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(if started {
                        13
                    } else {
                        47
                    }));
                started
            }
            // coverage-exclude-start: The grid admits only the handled repair, cancel, upgrade and product choices after the separate close and disabled-card checks.
            _ => return Ok(InputResult::Rejected),
            // coverage-exclude-end
        };
        self.panel = None;
        Ok(if changed {
            InputResult::Changed
        } else {
            InputResult::Rejected
        })
    }

    /// Network callers supply only the operand authorized for the issuing seat.
    /// Campaign callers retain local selection, mode changes and target snapping.
    /// - `assets` Loaded game assets.
    /// - `c` Target map cell.
    /// - `id` Local actor identifier.
    /// - `projected` Current seat projection.
    /// - `world` Current battlefield state.
    /// Returns success or an order resolution error.
    pub(in crate::world) fn contextual_command(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        id: UnitId,
        c: Cell,
        projected: Option<Target>,
    ) -> Result<(), LiveError> {
        let u = world.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        let k = u.kind.id();
        let issuer = projected.map_or(world.mission.house, |_| u.owner);
        // A blind click is a move. Never classify invisible spice, walls or blooms.
        let blind = projected.is_some()
            && world
                .skirmish
                .as_ref()
                .is_some_and(|net| net.sight[c.index()] & (1 << issuer.id()) == 0);
        let class = if blind {
            0
        } else {
            world.map.spice_class(assets, c)
        };
        let mut t = *world.map.at(c);
        if let Some(target) = projected {
            t.unit = if let Target::Unit(q) = target {
                Some(q)
            } else {
                None
            };
            t.building = if let Target::Building(q) = target {
                Some(q)
            } else {
                None
            };
        }
        let field = t.unit.filter(|&q| {
            (projected.is_some() || selectable(assets, world, c))
                && (q == id || world.unit(q).is_some_and(|v| v.owner != issuer))
        });
        // The source confirmation blocks only a carrier already linked
        // to the relevant facility. Both operands address retained
        // admissions; a facility need not have a physical footprint.
        let linked_facility = match u.transport.link {
            Some(Target::Unit(q)) => world.field_operand_record(q).and_then(|v| v.attack_target),
            _ => None,
        }
        .and_then(|target| match target {
            Target::Building(b) => world.building_operand_geometry(b).map(|(kind, _)| kind),
            _ => None,
        });
        let command = if k == 16 {
            if matches!(class, 8 | 9) {
                let waiting = world.map.selected_spice_neighbor(assets, c) != c;
                let actor = world.unit_mut(id)?;
                actor.spice.search_failed = false;
                if waiting {
                    actor.spice.waiting = true;
                }
                5
            } else {
                1
            }
        } else if k == 17 {
            if field == Some(id) {
                if u.combat.effect.armed() {
                    world.unit_mut(id)?.combat.effect.stop_special(true);
                } else if world.can_deploy_mcv(assets, id) {
                    world.start_field_effect(id, EffectPurpose::SpecialAction, 255, 8, 46)?;
                } else {
                    world
                        .sound_cues
                        .push(crate::audio::dispatch::Cue::Effect(47));
                }
                7
            } else {
                world.unit_mut(id)?.combat.effect.stop_special(true);
                1
            }
        } else if field == Some(id) {
            3
        } else if let Some(b) = t.building {
            if world.can_enter_facility(assets, id, c, b)? {
                1
            } else if world
                .building(b)
                .is_some_and(|b| b.owner == issuer && b.kind.id() == 13)
            {
                3
            } else {
                0
            }
        } else if field.is_some() || matches!(class, 11 | 14) {
            0
        } else {
            1
        };
        // The source marks class-fourteen attacks before confirmation.
        // The latch survives a blocked shot/confirmation and is consumed
        // only by the successful ordinary firing path.
        if !matches!(k, 16 | 17) && field != Some(id) && class == 14 {
            world.unit_mut(id)?.combat.guard_after_fire = true;
        }
        // 27B4C performs feedback and special-action setup before E260
        // tests the carrier/facility confirmation gate. Even a blocked
        // command retains these effects and its acknowledgment.
        if !matches!(k, 16 | 17) && field != Some(id) && t.building.is_none() {
            if let Some(target) = field {
                world.acknowledge_target(issuer, target)?;
            } else {
                world
                    .sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(36));
            }
        }
        if k == 11 {
            if u.combat.effect.armed() {
                world.unit_mut(id)?.combat.effect.stop_special(true);
            } else if command == 3 {
                world.start_field_effect(id, EffectPurpose::SpecialAction, 255, 8, 46)?;
            }
        }
        world.sound_cues.push(crate::audio::dispatch::Cue::Effect(
            if assets.catalog.fields[k].movement_class == 0 {
                16
            } else {
                18
            },
        ));
        // The input caller enters command mode before confirming the
        // destination, so confirmation cannot use placement-mode snapping.
        if projected.is_none() {
            self.change_mode(assets, world, ControlMode::CommandTarget)?;
            self.selection = None;
        }
        if linked_confirmation_blocks(u.kind, linked_facility) {
            return Ok(());
        }
        // E260 clears previous targets, then assigns only the source command's target.
        let c = if projected.is_none() && !matches!(command, 1 | 5) && class < 11 {
            nearest_position(assets, world, c).wrapped_cell()
        } else {
            c
        };
        {
            let actor = &mut world.units[id.0];
            if k != 16 {
                actor.attack_target = None;
            }
            actor.movement_target = None;
            actor.motion.route.clear();
        }
        world.request_combat_order(assets, id, command)?;
        let destination = match projected {
            Some(t @ Target::Building(_)) if !matches!(k, 16 | 17) => t,
            Some(t @ Target::Unit(_)) if command == 0 => t,
            _ => Target::Cell(c),
        };
        match command {
            1 => world.request_unit_destination(assets, id, Some(destination))?,
            5 => world.units[id.0].movement_target = Some(Target::Cell(c)),
            _ => world.assign_combat_target(assets, id, Some(destination))?,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio::dispatch::Cue, mission::Heading, world::allocation::FieldPresence};

    const HOUSE: House = House::Atreides;
    const SITE: Cell = Cell { x: 25, y: 32 };

    #[test]
    fn clicking_the_mcv_arms_deployment_and_cancel_only_stops_its_display_pulse() {
        let mut assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, HOUSE, 1).unwrap();
        let mut random = GameRandom::new([79, 185, 41]);
        let mcv = world
            .create_positioned_ground(
                &assets,
                HOUSE,
                FieldKind::from_id(17).unwrap(),
                SITE,
                Heading::from_byte(51),
                FieldPresence::Deployed,
                &mut random,
            )
            .unwrap()
            .unwrap();
        let viewport = Viewport { origin: SITE };
        let mut control = Control::default();
        control.selection = Some(Selection::Unit(mcv));
        for terrain in &mut assets.world_rules.terrain {
            terrain.building_allowed = false;
        }
        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(SITE),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        assert!(!world.unit(mcv).unwrap().combat.effect.armed());
        assert!(world.sound_cues.contains(&Cue::Effect(47)));

        for terrain in &mut assets.world_rules.terrain {
            terrain.building_allowed = true;
        }
        control.selection = Some(Selection::Unit(mcv));
        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(SITE),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        let effect = world.unit(mcv).unwrap().combat.effect;
        assert!(effect.armed());
        assert_eq!(effect.remaining(), 255);
        assert!(world.map.at(SITE).building.is_none());

        control.selection = Some(Selection::Unit(mcv));
        assert_eq!(
            control.apply_inner(&assets, &mut world, &mut random, Input::B, viewport, true),
            Ok(InputResult::Changed)
        );
        let effect = world.unit(mcv).unwrap().combat.effect;
        assert!(effect.armed());
        assert_eq!(effect.remaining(), 0);
        assert_eq!(effect.display_countdown(), 0);

        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(SITE),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        assert!(!world.unit(mcv).unwrap().combat.effect.armed());

        control.selection = Some(Selection::Unit(mcv));
        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(SITE),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        assert!(world.unit(mcv).unwrap().combat.effect.armed());
        let destination = Cell { x: 26, y: 32 };
        control.selection = Some(Selection::Unit(mcv));
        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(destination),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        let departing = world.unit(mcv).unwrap();
        assert!(!departing.combat.effect.armed());
        assert_eq!(departing.combat.effect.remaining(), 0);
        assert_eq!(departing.movement_target, Some(Target::Cell(destination)));
        assert_eq!(world.map.at(SITE).unit, Some(mcv));
    }

    #[test]
    fn a_spice_command_preserves_its_cell_and_an_attack_on_a_bloom_sets_the_fire_latch() {
        let assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, HOUSE, 1).unwrap();
        let mut random = GameRandom::new([79, 185, 41]);
        let harvester = world
            .create_positioned_ground(
                &assets,
                HOUSE,
                FieldKind::from_id(16).unwrap(),
                SITE,
                Heading::from_byte(51),
                FieldPresence::Deployed,
                &mut random,
            )
            .unwrap()
            .unwrap();
        let attacker = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
        let viewport = Viewport {
            origin: Cell { x: 22, y: 24 },
        };
        let target = Cell { x: 27, y: 31 };
        world.map.at_mut(target).ground = 81;
        let rich = (0..512)
            .find(|&ground| assets.battlefield.terrain_class(ground, 0) == Some(9))
            .unwrap();
        let neighbor =
            crate::world::map::packed_neighbor(target, assets.geometry.spice_selection_offsets[0])
                .unwrap();
        world.map.at_mut(neighbor).ground = rich;
        world.map.at_mut(neighbor).overlay = 0;
        assert_eq!(world.map.selected_spice_neighbor(&assets, target), neighbor);
        world.unit_mut(harvester).unwrap().spice.search_failed = true;
        let mut control = Control {
            selection: Some(Selection::Unit(harvester)),
            ..Control::default()
        };
        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(target),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        let actor = world.unit(harvester).unwrap();
        assert_eq!(actor.movement_target, Some(Target::Cell(target)));
        assert!(!actor.spice.search_failed);
        assert!(actor.spice.waiting);

        let clear = Cell { x: 25, y: 36 };
        world.map.at_mut(clear).ground = 5;
        control.selection = Some(Selection::Unit(harvester));
        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(clear),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        assert_eq!(
            world.unit(harvester).unwrap().movement_target,
            Some(Target::Cell(clear))
        );

        control.selection = Some(Selection::Unit(attacker));
        world.map.at_mut(target).ground = 143;
        assert_eq!(
            control.apply_inner(
                &assets,
                &mut world,
                &mut random,
                Input::A(target),
                viewport,
                true
            ),
            Ok(InputResult::Changed)
        );
        let attacker = world.unit(attacker).unwrap();
        assert_eq!(attacker.attack_target, Some(Target::Cell(target)));
        assert!(attacker.combat.guard_after_fire);
        assert!(world.sound_cues.contains(&Cue::Effect(36)));
    }

    #[test]
    fn quick_production_uses_published_availability_and_the_retained_yard_choice() {
        let assets = crate::test_fixtures::assets();
        let mut world = World::from_assets(&assets, HOUSE, 5).unwrap();
        let mut random = GameRandom::new([79, 185, 41]);
        let site = Cell { x: 27, y: 24 };
        let yard = world.map.at(site).building.unwrap();
        let viewport = Viewport { origin: site };
        world.buildings[yard.0].construction.choice = 9;
        let mut control = Control {
            selection: Some(Selection::Building(yard)),
            ..Control::default()
        };
        control.set_production_gate(true);
        assert_eq!(
            control.apply_inner(&assets, &mut world, &mut random, Input::B, viewport, true),
            Ok(InputResult::Rejected)
        );
        assert_eq!(world.building(yard).unwrap().construction.production, None);
        assert_eq!(world.sound_cues.last(), Some(&Cue::Effect(47)));

        control.set_production_gate(false);
        world.buildings[yard.0].construction.choice = u16::MAX;
        let before = random;
        assert_eq!(
            control.apply_inner(&assets, &mut world, &mut random, Input::B, viewport, true),
            Ok(InputResult::Rejected)
        );
        assert!(world
            .building(yard)
            .unwrap()
            .construction
            .production
            .is_none());
        assert_eq!(random, before);
        world.buildings[yard.0].construction.choice = 9;
        assert_eq!(
            control.apply_inner(&assets, &mut world, &mut random, Input::B, viewport, true),
            Ok(InputResult::Changed)
        );
        assert_eq!(
            world
                .building(yard)
                .unwrap()
                .construction
                .production
                .unwrap()
                .product,
            Product::Structure(BuildingKind::from_id(9).unwrap())
        );
        assert_eq!(world.sound_cues.last(), Some(&Cue::Effect(13)));
    }
}
