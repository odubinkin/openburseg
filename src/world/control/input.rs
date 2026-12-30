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

/// Commands left after applying local secondary selection changes.
pub(super) enum SecondaryAction {
    /// Stop the selected unit's armed pulse.
    Finish(UnitId),
    /// Repeat the retained production choice.
    Repeat(BuildingId),
}

/// Local selection result or command to execute on the authority.
#[derive(Clone, Copy)]
pub(super) enum PrimaryAction {
    /// Selection or rejected input already handled locally.
    Local(InputResult),
    /// Contextual unit order.
    Order(UnitId),
    /// Confirm an aimed palace weapon.
    Palace(BuildingId),
    /// Confirm a completed structure.
    Place(BuildingId),
}

impl Control {
    /// Resolve a secondary click without executing any simulation order.
    /// - `assets` Catalog of repeatable producers.
    /// - `world` Campaign world or visible seat records.
    /// Returns the command, if any, after local focus changes.
    pub(super) fn secondary_action(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
    ) -> Result<Option<SecondaryAction>, LiveError> {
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
            return Ok(None);
        }
        match self.selection {
            Some(Selection::Unit(id)) => {
                if world.unit(id).is_some_and(|u| u.combat.effect.armed()) {
                    return Ok(Some(SecondaryAction::Finish(id)));
                }
                self.restore(world);
            }
            Some(Selection::Building(id)) => {
                let b = world.building(id).ok_or(LiveError::InvalidPosition)?;
                if b.owner != world.mission.house {
                    self.restore(world);
                    if self.selection.is_some() {
                        world.confirm_input();
                    }
                } else if self.ready_placement(world).is_some() {
                    self.selection = None;
                    self.retained_building = None;
                } else if b.can_repeat(assets) {
                    return Ok(Some(SecondaryAction::Repeat(id)));
                }
            }
            _ => {}
        }

        Ok(None)
    }

    /// Resolve selection, placement and targeting before dispatching a command.
    /// - `assets` Game rules.
    /// - `world` Campaign or disclosed seat world.
    /// - `c` Clicked map cell.
    /// Returns the resolved action or a selection error.
    pub(super) fn primary_action(
        &mut self,
        assets: &GameAssets,
        world: &mut World,
        c: Cell,
    ) -> Result<PrimaryAction, LiveError> {
        world.control_cells.clicked = c;
        if !world.map.active(c) {
            return Ok(PrimaryAction::Local(InputResult::Rejected));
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
        if (hit_building.is_none() || suppress_building) && world.palace.targeting.is_some() {
            if let Some(id) = match self.selection {
                Some(Selection::Building(id)) => world.usable_palace_charge(id).map(|_| id),
                _ => None,
            } {
                return Ok(PrimaryAction::Palace(id));
            }
        }
        if let Some((id, kind)) = self
            .ready_placement(world)
            .filter(|(id, _)| hit_building != Some(*id))
        {
            return Ok(if world.confirm_site(assets, kind, c) {
                PrimaryAction::Place(id)
            } else {
                PrimaryAction::Local(InputResult::Rejected)
            });
        }
        world.control_cells.selected = c;
        if let Some(Selection::Unit(id)) = self.selection {
            if let Some(u) = world.unit(id) {
                if u.owner == world.mission.house && u.kind.id() != 6 {
                    return Ok(PrimaryAction::Order(id));
                }
                // Own worms suppress the hit building but cannot be commanded.
                if u.owner == world.mission.house || hit_building.is_none() || suppress_building {
                    self.choose_unit(assets, world, c, true);
                    return Ok(PrimaryAction::Local(InputResult::Changed));
                }
            }
        }
        if let Some(b) = hit_building.filter(|_| !suppress_building) {
            return self
                .choose_building(assets, world, c, b)
                .map(PrimaryAction::Local);
        }
        self.choose_unit(assets, world, c, false);
        Ok(PrimaryAction::Local(InputResult::Changed))
    }

    /// Restore the retained marker after a classic unit command.
    /// - `world` Current battlefield.
    /// - `hit_building` Whether the destination was a building before the command.
    pub(super) fn restore_after_order(&mut self, world: &World, hit_building: bool) {
        if hit_building {
            self.selection = self.retained_building.map(Selection::Building);
        } else {
            self.restore(world);
        }
    }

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
                        if world.building(id).is_some_and(|b| b.needs_repair(assets)) {
                            world.set_building_repair(assets, id, true)?;
                        }
                        true
                    }
                    Input::Product(30) => {
                        world.set_building_repair(assets, id, false)?;
                        true
                    }
                    Input::Product(31 | 32) => {
                        world.reject_input();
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
                    world.confirm_input();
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
                        world.confirm_input();
                    }
                    Ok(InputResult::Changed)
                }
                Input::Product(choice) => {
                    match world.apply_facility_card(assets, rng, id, choice, closing_cue)? {
                        Some(result) => {
                            self.panel = None;
                            Ok(result)
                        }
                        None => Ok(InputResult::Rejected),
                    }
                }
                _ => Ok(InputResult::Rejected),
            };
        }
        match input {
            Input::Product(_) => Ok(InputResult::Rejected),
            Input::B => {
                match self.secondary_action(assets, world)? {
                    Some(SecondaryAction::Finish(id)) => {
                        world.finish_special(id)?;
                    }
                    Some(SecondaryAction::Repeat(id)) => {
                        return self.repeat(assets, world, rng, id)
                    }
                    None => {}
                }
                Ok(InputResult::Changed)
            }
            Input::A(c) => match self.primary_action(assets, world, c)? {
                PrimaryAction::Local(result) => Ok(result),
                PrimaryAction::Palace(id) => {
                    world.confirm_palace(assets, id, c, viewport, rng)?;
                    world.control_cells.selected = c;
                    world.palace.targeting = None;
                    world.buildings[id.0].construction.palace.ready = false;
                    // The source falls through to initial field selection.
                    // The hit map object was suppressed by the aim branch.
                    self.choose_unit(assets, world, c, false);
                    Ok(InputResult::Changed)
                }
                PrimaryAction::Place(id) => {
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
                    Ok(InputResult::Changed)
                }
                PrimaryAction::Order(id) => {
                    let hit_building = world.map.at(c).building.is_some();
                    self.command(assets, world, id, c)?;
                    self.change_mode(assets, world, ControlMode::AfterCommand)?;
                    self.restore_after_order(world, hit_building);
                    Ok(InputResult::Changed)
                }
            },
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
        let click::Click {
            issuer,
            class,
            field,
            building,
            action,
        } = world.classify_click(assets, id, c, projected)?;
        let u = world.unit(id).ok_or(LiveError::MissingUnit)?;
        let k = u.kind.id();
        let armed = u.combat.effect.armed();
        let command = action.command();
        if k == 17 {
            if action != click::Action::Deploy || armed {
                world.unit_mut(id)?.combat.effect.stop_special(true);
            } else if world.can_deploy_mcv(assets, id) {
                world.start_field_effect(id, EffectPurpose::SpecialAction, 255, 8, 46)?;
            } else {
                world.reject_input();
            }
        }
        // The source marks class-fourteen attacks before confirmation.
        // The latch survives a blocked shot/confirmation and is consumed
        // only by the successful ordinary firing path.
        if !matches!(k, 16 | 17) && field != Some(id) && class == 14 {
            world.unit_mut(id)?.combat.guard_after_fire = true;
        }
        // 27B4C performs feedback and special-action setup before E260
        // tests the carrier/facility confirmation gate. Even a blocked
        // command retains these effects and its acknowledgment.
        if !matches!(k, 16 | 17) && field != Some(id) && building.is_none() {
            if let Some(target) = field {
                world.acknowledge_target(issuer, target)?;
            } else {
                world
                    .sound_cues
                    .push(crate::audio::dispatch::Cue::Effect(36));
            }
        }
        if k == 11 {
            if armed {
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
        let c = if projected.is_none() && snap_command(command, class) {
            nearest_position(assets, world, c).wrapped_cell()
        } else {
            c
        };
        let destination = match projected {
            Some(t @ Target::Building(_)) if !matches!(k, 16 | 17) => t,
            Some(t @ Target::Unit(_)) if command == 0 => t,
            _ => Target::Cell(c),
        };
        let action = match command {
            1 => ResolvedOrder::Move(destination),
            5 => ResolvedOrder::Harvest(c),
            _ => ResolvedOrder::Target(command, destination),
        };
        world.commit_order(assets, id, action)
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
