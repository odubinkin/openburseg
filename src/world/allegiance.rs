//! Source 047882 / 047A5A / 00ADBE. Logical owner, permanent allocation
//! owner, countdown and relation ordering are separate from rendering.
use super::{geometry::Position, live::LiveError, scripts::GameRandom, UnitId, World};
use crate::{
    assets::GameAssets,
    mission::{FieldKind, House},
};

impl World {
    /// Resolve the selected UNIT register independently of dispatch duration.
    /// - `owner` Effective owner, including temporary control.
    /// Returns the campaign selection or current skirmish controller.
    pub(super) fn unit_controller(&self, owner: House) -> House {
        self.skirmish.as_ref().map_or(self.mission.house, |_| owner)
    }

    /// Choose the command table for a successful control transfer.
    /// - `owner` House that acquired the unit.
    /// Returns whether acquisition uses the player command.
    fn player_acquisition(&self, owner: House) -> bool {
        match &self.skirmish {
            None => self.mission.house == House::Ordos,
            Some(_) => self.manual_owner(owner),
        }
    }

    /// Live ownership and permanent ownership are independent. Relinking
    /// reinserts at the head of the relation group, even for the same house.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `permanent` Whether permanent applies to this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(in crate::world) fn relink_owner(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        owner: House,
        permanent: bool,
    ) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?.clone();
        if permanent && u.permanent_owner != owner {
            // The census follows permanent allegiance. The retained
            // source quota is deliberately not transferred on capture.
            self.houses[u.permanent_owner.id()].unit_count = self.houses[u.permanent_owner.id()]
                .unit_count
                .saturating_sub(1);
            self.houses[owner.id()].unit_count = self.houses[owner.id()].unit_count.wrapping_add(1);
        }
        let v = self.unit_mut(id)?;
        v.owner = owner;
        // Relinking publishes the transition palette immediately. For
        // Fremen and Mercenary the observed banks differ from the usual
        // field-image palette selector. Keep this a typed house rule,
        // not an indexed read into adjacent machine instructions.
        v.sprite.palette = match owner {
            House::Fremen => 0,
            House::Mercenary => 2,
            _ => assets.battlefield.sprites.owner_palettes[owner.id()],
        };
        if permanent {
            v.permanent_owner = owner;
        }
        let member = self.field_relation_order.contains(&id);
        self.field_relation_order.retain(|&q| q != id);
        if member {
            self.field_relation_order.push(id);
        }
        Ok(())
    }
    /// Reset the control targets.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `command` The command to execute or queue.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn reset_control_targets(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        command: u16,
    ) -> Result<(), LiveError> {
        self.request_combat_order(assets, id, command)?;
        self.clear_field_references(assets, id);
        let u = self.unit_mut(id)?;
        if u.kind.id() != 16 {
            u.attack_target = None;
        }
        u.movement_target = None;
        Ok(())
    }
    /// Refresh the control visibility.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn refresh_control_visibility(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        self.refresh_field_visibility(assets, id)?;
        self.reset_field_visibility(id);
        if let Some(u) = self.unit(id).cloned() {
            // The explicit owner observation after relink is not
            // the mode-two physical registration. A detached actor's
            // valid retained position can still be marked.
            if let Some(c) = u.script_position().cell() {
                if self.map.at(c).revealed {
                    self.observe_allocated_contact(assets, id, self.mission.house)?;
                }
            }
        } // coverage-exclude: Control acquisition already resolved this unit, and visibility updates do not release it.
        Ok(())
    }
    /// 047882: immune kinds, Fremen and already-controlled units consume
    /// no draw. The selected/nonselected probability comes from house rules.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn acquire_control(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        owner: House,
        random: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        let result = w.acquire_control_inner(assets, id, owner, &mut rng)?;
        *self = w;
        *random = rng;
        Ok(result)
    }
    /// Obtain the acquire control inner for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    fn acquire_control_inner(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        owner: House,
        rng: &mut GameRandom,
    ) -> Result<bool, LiveError> {
        let Some(u) = self.unit(id).cloned() else {
            return Ok(false);
        };
        let flags = assets.catalog.fields[u.kind.id()].movement_flags;
        if flags & 0x8000 == 0 || flags & 0x1000 != 0 || u.controlled() || u.owner == House::Fremen
        {
            return Ok(false);
        }
        let mut probability = assets.world_rules.infantry_guard_threshold[u.owner.id()];
        if !self.manual_owner(u.owner) {
            probability = probability.wrapping_sub(probability >> 3);
        }
        if u16::from(rng.next_byte()) >= probability {
            return Ok(false);
        }
        self.relink_owner(assets, id, owner, false)?;
        self.unit_mut(id)?.control_timer = 120;
        self.refresh_control_visibility(assets, id)?;
        let rule = assets.world_rules.fields[u.kind.id()];
        let command = if self.player_acquisition(owner) {
            rule.player_order
        } else {
            rule.ai_order
        };
        self.reset_control_targets(assets, id, command)?;
        Ok(true)
    }
    /// 047A5A: amount zero selects the current house probability word.
    /// The source compares the timer as a signed byte and restores the
    /// permanent owner when it reaches or crosses the supplied amount.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    /// - `amount` Quantity to apply to the current record or balance.
    ///
    /// Returns whether the requested condition held or the state transition completed, or a live-world error if the action cannot be resolved.
    pub fn expire_control(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
        amount: u16,
    ) -> Result<bool, LiveError> {
        let Some(u) = self.unit(id).cloned() else {
            return Ok(false);
        };
        if !u.controlled() || assets.catalog.fields[u.kind.id()].movement_flags & 0x8000 == 0 {
            return Ok(false);
        }
        let amount = if amount == 0 {
            assets.world_rules.infantry_guard_threshold[u.owner.id()]
        } else {
            amount
        };
        if i16::from(u.control_timer as i8) > amount as i16 {
            self.unit_mut(id)?.control_timer = u.control_timer.wrapping_sub(amount as u8);
            return Ok(false);
        }
        let mut w = self.clone();
        w.relink_owner(assets, id, u.permanent_owner, false)?;
        w.unit_mut(id)?.control_timer = 0;
        w.refresh_field_visibility(assets, id)?;
        w.reset_field_visibility(id);
        let rule = assets.world_rules.fields[u.kind.id()];
        let command = if w.manual_owner(u.permanent_owner) {
            rule.player_order
        } else {
            rule.ai_order
        };
        w.reset_control_targets(assets, id, command)?;
        *self = w;
        Ok(true)
    }
    /// 00ADBE: walk the original opposite relation group in head order.
    /// Snapshot the IDs first: an acquired target changes its group and
    /// must not perturb the saved successor or consume a second RNG draw.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `effect` The effect used by this operation.
    /// - `pos` The position used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn control_impact(
        &mut self,
        assets: &GameAssets,
        effect: u16,
        pos: Position,
        owner: House,
        random: &mut GameRandom,
    ) -> Result<(), LiveError> {
        let mut w = self.clone();
        let mut rng = *random;
        w.sound_cues.push(crate::audio::dispatch::Cue::Effect(57));
        w.emit_impact(assets, effect, pos, 0);
        let group = assets
            .world_rules
            .related(w.mission.house, owner, w.mission.house);
        let ids = w
            .field_relation_order
            .iter()
            .rev()
            .filter_map(|&id| w.unit(id))
            .filter(|u| {
                if w.skirmish.is_some() {
                    !assets.world_rules.related(w.mission.house, owner, u.owner)
                } else {
                    assets
                        .world_rules
                        .related(w.mission.house, u.owner, w.mission.house)
                        != group
                }
            })
            .filter(|u| ((pos.source_word_distance(u.script_position()) as i16) >> 4) < 32)
            .map(|u| u.id)
            .collect::<Vec<_>>();
        for id in ids {
            w.acquire_control_inner(assets, id, owner, &mut rng)?;
        }
        *self = w;
        *random = rng;
        Ok(())
    }
    /// Dynamic type counts use current allegiance and retain changes
    /// that the source makes independently of the allocated actors.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the owned field count.
    pub fn owned_field_count(&self, owner: House, kind: FieldKind) -> usize {
        let count = self
            .units
            .iter()
            .filter(|u| u.allocated() && u.owner == owner && u.kind == kind)
            .count();
        usize::from(
            (count as u8)
                .wrapping_add(self.field_allocations.type_tally_adjustments[owner.id()][kind.id()]),
        )
    }

    /// Adjust the field type tally.
    ///
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    /// - `delta` The change used by this operation.
    pub(super) fn adjust_field_type_tally(&mut self, owner: House, kind: FieldKind, delta: i8) {
        let count = &mut self.field_allocations.type_tally_adjustments[owner.id()][kind.id()];
        *count = count.wrapping_add_signed(delta);
    }

    /// The first exterior row south of the map groups four type counts
    /// per column, starting at column 24 for the five stock FIELD owners.
    ///
    /// - `column` The column to read or update.
    ///
    /// Returns the southern field tally block if it is available.
    pub(super) fn southern_field_tally_block(column: u8) -> Option<(House, u16)> {
        (24..64).contains(&column).then(|| {
            let offset = column - 24;
            (
                House::ALL[usize::from(offset / 8)],
                4 * u16::from(offset % 8),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{
            BuildingKind, Cell, Heading, HealthRatio, MissionDefinition, Order, Setup,
            StructureMode, StructureSpawn, UnitSpawn,
        },
        world::{
            combat::Shot,
            live::{FieldDue, RouteProgress},
            motion::MotionState,
            refinery::CargoStatus,
            scripts::Viewport,
            traversal::Target,
            UnitLocation,
        },
    };

    fn fixture(
        a: &GameAssets,
        actors: &[(House, u16, Cell)],
        buildings: &[(House, u16, Cell)],
    ) -> World {
        let mut m = MissionDefinition::from_assets(a, House::Ordos, 5).unwrap();
        m.setup
            .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
        for &(owner, kind, cell) in actors {
            m.setup.push(Setup::Unit(UnitSpawn {
                owner,
                kind: FieldKind::from_id(kind).unwrap(),
                cell,
                health: HealthRatio::from_raw(256),
                heading: Heading::from_byte(64),
                order: Order::Move,
            }));
        }
        for &(owner, kind, cell) in buildings {
            m.setup.push(Setup::Structure(StructureSpawn {
                owner,
                kind: BuildingKind::from_id(kind).unwrap(),
                cell,
                mode: StructureMode::FindOrCreate {
                    scenario_id: kind,
                    declared_health: HealthRatio::from_raw(256),
                },
            }));
        }
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap()
    }

    #[test]
    fn temporary_control_handles_unplaced_and_released_field_records() {
        let mut assets = crate::test_fixtures::assets();
        let owner = House::Harkonnen;
        let mut world = fixture(&assets, &[], &[]);
        let seed = GameRandom::new([0x55; 3]);
        let mut random = seed;
        let kind = FieldKind::from_id(9).unwrap();
        assets.world_rules.infantry_guard_threshold[owner.id()] = 196;
        let id = world
            .create_transport_actor(
                &assets,
                owner,
                kind,
                UnitLocation::Reserve,
                Heading::from_byte(40),
                &mut random,
            )
            .unwrap()
            .unwrap();
        assert!(world.unit(id).unwrap().script_position().cell().is_none());
        assert_eq!(
            world.acquire_control(&assets, id, House::Ordos, &mut random),
            Ok(true)
        );
        assert_eq!(world.unit(id).unwrap().location, UnitLocation::Reserve);
        assert_eq!(world.unit(id).unwrap().owner, House::Ordos);

        world.release_unit_slot(&assets, id).unwrap();
        let random_before = random;
        assert_eq!(
            world.acquire_control(&assets, id, House::Ordos, &mut random),
            Ok(false)
        );
        assert_eq!(world.expire_control(&assets, id, 120), Ok(false));
        assert_eq!(random, random_before);
        assert!(world.unit(id).is_none());
    }

    #[test]
    fn temporary_control_preserves_harvester_targets_and_the_permanent_census() {
        let mut assets = crate::test_fixtures::assets();
        let selected = House::Atreides;
        let mut world = World::from_assets(&assets, selected, 5).unwrap();
        let kind = FieldKind::from_id(16).unwrap();
        let mut random = GameRandom::new([0x55; 3]);
        let site = Cell { x: 33, y: 34 };
        let actor = world
            .create_positioned_ground(
                &assets,
                selected,
                kind,
                site,
                Heading::from_byte(66),
                crate::world::allocation::FieldPresence::Deployed,
                &mut random,
            )
            .unwrap()
            .unwrap();
        assets.world_rules.fields[kind.id()].ai_order = Order::Harvest as u16;
        assets.world_rules.fields[kind.id()].player_order = Order::Guard as u16;
        assets.world_rules.infantry_guard_threshold[selected.id()] = 212;
        assets.world_rules.infantry_guard_threshold[House::Mercenary.id()] = 38;
        let spice = Some(Target::Cell(Cell { x: 36, y: 35 }));
        world.unit_mut(actor).unwrap().attack_target = spice;
        world.unit_mut(actor).unwrap().movement_target = spice;
        world.reveal_radius(&assets, site, 2).unwrap();
        let original_census = world.houses[selected.id()].unit_count;
        let temporary_census = world.houses[House::Mercenary.id()].unit_count;
        assert_eq!(
            world.acquire_control(&assets, actor, House::Mercenary, &mut random),
            Ok(true)
        );
        let unit = world.unit(actor).unwrap();
        assert_eq!(unit.owner, House::Mercenary);
        assert_eq!(unit.permanent_owner, selected);
        assert_eq!(unit.sprite.palette, 2);
        assert_eq!(unit.order, Order::Harvest);
        assert_eq!(unit.attack_target, spice);
        assert_eq!(unit.movement_target, None);
        assert_eq!(world.houses[selected.id()].unit_count, original_census);
        assert_eq!(
            world.houses[House::Mercenary.id()].unit_count,
            temporary_census
        );

        assert_eq!(world.expire_control(&assets, actor, 0), Ok(false));
        assert_eq!(world.unit(actor).unwrap().control_timer, 82);
        assert_eq!(world.expire_control(&assets, actor, 82), Ok(true));
        assert_eq!(world.unit(actor).unwrap().order, Order::Guard);
        assert_eq!(world.unit(actor).unwrap().owner, selected);
        assert_eq!(world.unit(actor).unwrap().attack_target, spice);

        let fremen_census = world.houses[House::Fremen.id()].unit_count;
        world
            .relink_owner(&assets, actor, House::Fremen, true)
            .unwrap();
        assert_eq!(world.unit(actor).unwrap().permanent_owner, House::Fremen);
        assert_eq!(world.unit(actor).unwrap().sprite.palette, 0);
        assert_eq!(
            world.houses[House::Fremen.id()].unit_count,
            fremen_census + 1
        );
        assert_eq!(world.houses[selected.id()].unit_count, original_census - 1);
        let before = random;
        assert_eq!(
            world.acquire_control(&assets, actor, House::Mercenary, &mut random),
            Ok(false)
        );
        assert_eq!(random, before);
    }

    #[test]
    fn native_allegiance_timer_integrates_motion_fire_damage_and_field_cadence() {
        let a = crate::test_fixtures::assets();
        let c = Cell { x: 20, y: 20 };
        let goal = Cell { x: 21, y: 20 };
        let target = Cell { x: 22, y: 20 };
        let mut w = fixture(
            &a,
            &[
                (House::Harkonnen, 9, c),
                (House::Harkonnen, 7, target),
                (House::Fremen, 3, Cell { x: 25, y: 25 }),
            ],
            &[],
        );
        let id = w.units()[0].id;
        let enemy = w.units()[1].id;
        let immune = w.units()[2].id;
        let count = w.houses[House::Harkonnen.id()].unit_count;
        let mut rng = GameRandom::controlled(0, 0, 0);
        let before = rng;
        assert!(!w
            .acquire_control(&a, immune, House::Ordos, &mut rng)
            .unwrap());
        assert_eq!(rng, before);
        assert!(w.acquire_control(&a, id, House::Ordos, &mut rng).unwrap());
        let before = rng;
        assert!(!w.acquire_control(&a, id, House::Ordos, &mut rng).unwrap());
        assert_eq!(rng, before);
        assert_eq!(w.unit(id).unwrap().control_timer, 120);
        let mut field = w.clone();
        field
            .field_unit_pass_elapsed(
                &a,
                id,
                FieldDue {
                    motion: false,
                    turning: false,
                    aim: false,
                    scripts: false,
                    animation: false,
                    control: true,
                },
                Viewport {
                    origin: Cell { x: 16, y: 16 },
                },
                &mut rng,
                0,
            )
            .unwrap();
        assert_eq!(field.unit(id).unwrap().control_timer, 119);
        let mut movement = w.clone();
        for cell in [c, goal] {
            let t = movement.map.at_mut(cell);
            t.ground = 127;
            t.overlay = 0;
        }
        movement.unit_mut(id).unwrap().motion = MotionState::new(Heading::from_byte(64));
        movement.unit_mut(id).unwrap().movement_target = Some(Target::Cell(goal));
        assert_eq!(
            movement
                .prepare_live_step(&a, id, Some(Target::Cell(goal)))
                .unwrap(),
            RouteProgress::Started
        );
        assert_eq!(movement.unit(id).unwrap().control_timer, 110);
        let mut fire = w.clone();
        let heading = a
            .geometry
            .bearing(Position::center(c), Position::center(target));
        fire.unit_mut(id).unwrap().motion = MotionState::new(heading);
        fire.assign_combat_target(&a, id, Some(Target::Unit(enemy)))
            .unwrap();
        let fired = fire
            .fire_unit(&a, id, &mut rng)
            .unwrap()
            .expect("controlled tank can fire");
        assert_eq!(fire.unit(id).unwrap().control_timer, 100);
        assert_eq!(
            fire.unit(fired.projectile().unwrap()).unwrap().owner,
            House::Ordos
        );
        let hp = w.unit(id).unwrap().health;
        assert!(!w.damage_unit(&a, id, 1, false, &mut rng).unwrap());
        assert_eq!(w.unit(id).unwrap().health, hp - 1);
        assert_eq!(w.unit(id).unwrap().owner, House::Harkonnen);
        assert_eq!(w.unit(id).unwrap().control_timer, 0);
        assert_eq!(w.houses[House::Harkonnen.id()].unit_count, count);
        fire.release_unit(&a, id).unwrap();
        assert_eq!(fire.houses[House::Harkonnen.id()].unit_count, count - 1);
    }

    #[test]
    fn native_allegiance_deviator_projectile_reaches_control_impact() {
        let mut a = crate::test_fixtures::assets();
        a.world_rules.infantry_guard_threshold[House::Harkonnen.id()] = 111;
        let target = Cell { x: 24, y: 20 };
        let mut base = fixture(
            &a,
            &[
                (House::Harkonnen, 9, target),
                (House::Fremen, 3, Cell { x: 24, y: 21 }),
                (House::Harkonnen, 9, Cell { x: 34, y: 30 }),
            ],
            &[],
        );
        // No bloom may introduce extra RNG draws on this controlled path.
        for y in 16..=28 {
            for x in 16..=32 {
                let t = base.map.at_mut(Cell { x, y });
                t.ground = 127;
                t.overlay = 0;
            }
        }
        let victim = base.units()[0].id;
        let immune = base.units()[1].id;
        let far = base.units()[2].id;
        let hp = base.unit(victim).unwrap().health;
        let mut acquired = 0;
        let mut refused = 0;
        // provenance: Authored RNG seeds exercise successful and refused projectile targeting.
        for seed in [
            [147, 91, 130],
            [0, 0, 1],
            [0, 6, 0],
            [42, 17, 3],
            [3, 7, 11],
            [21, 99, 151],
        ] {
            let mut w = base.clone();
            let mut rng = GameRandom::new(seed);
            let id = w
                .spawn_projectile(
                    &a,
                    Shot {
                        origin: Position::center(Cell { x: 20, y: 20 }),
                        kind: FieldKind::from_id(21).unwrap(),
                        owner: House::Ordos,
                        strength: 70,
                        target: Target::Unit(victim),
                        source: None,
                        heavy_bullet: false,
                    },
                    &mut rng,
                )
                .unwrap()
                .unwrap();
            let mut expected_rng = rng;
            let mut passes = 0;
            for _ in 0..400 {
                w.tick_projectile(&a, id, &mut rng).unwrap();
                passes += 1;
                if w.unit(id).is_none() {
                    break;
                }
                w.turn_unit(&a, id).unwrap();
            }
            assert!(w.unit(id).is_none(), "deviator projectile must terminate");
            let hit = w
                .impact_cues
                .iter()
                .find(|c| c.effect == 7)
                .expect("expected the control effect");
            assert!(w
                .sound_cues
                .contains(&crate::audio::dispatch::Cue::Effect(57)));
            let near =
                (hit.position.source_word_distance(Position::center(target)) as i16 >> 4) < 32;
            let threshold = a.world_rules.infantry_guard_threshold[House::Harkonnen.id()];
            assert!(near);
            let roll = expected_rng.next_byte();
            let expected = u16::from(roll) < threshold - (threshold >> 3);
            let u = w.unit(victim).unwrap();
            println!("Deviator seed {seed:?}: {passes} passes, hit {:?}, radius {near}, roll {roll:?}, expected control {expected}",hit.position);
            assert_eq!(u.health, hp);
            assert_eq!(
                u.owner,
                if expected {
                    House::Ordos
                } else {
                    House::Harkonnen
                }
            );
            assert_eq!(u.permanent_owner, House::Harkonnen);
            assert_eq!(u.control_timer, if expected { 120 } else { 0 });
            assert_eq!(rng.state(), expected_rng.state());
            assert_eq!(w.unit(immune).unwrap().owner, House::Fremen);
            assert_eq!(w.unit(far).unwrap().owner, House::Harkonnen);
            if expected {
                acquired += 1;
            } else {
                refused += 1;
            }
        }
        assert!(
            acquired > 0 && refused > 0,
            "cover both successful and refused control rolls" // coverage-exclude: This diagnostic runs only when the test fails.
        );
    }

    #[test]
    fn native_allegiance_carrier_delivers_vehicle_to_nearest_repair_facility() {
        let a = crate::test_fixtures::assets();
        let h = House::Ordos;
        let mut w = fixture(
            &a,
            &[(h, 0, Cell { x: 20, y: 20 }), (h, 9, Cell { x: 21, y: 20 })],
            &[
                (h, 13, Cell { x: 36, y: 20 }),
                (h, 13, Cell { x: 27, y: 20 }),
            ],
        );
        let carrier = w.units()[0].id;
        let cargo = w.units()[1].id;
        let near = w.map.building_at(Cell { x: 27, y: 20 }).unwrap();
        let far = w.map.building_at(Cell { x: 36, y: 20 }).unwrap();
        w.buildings[near.0].cargo_status = CargoStatus::Empty;
        w.buildings[far.0].cargo_status = CargoStatus::Empty;
        let mut rng = GameRandom::new([0, 6, 0]);
        let max = w.unit(cargo).unwrap().health;
        w.damage_unit(&a, cargo, max / 4, false, &mut rng).unwrap();
        w.unit_mut(carrier).unwrap().movement_target = Some(Target::Unit(cargo));
        assert!(
            !w.load_carrier(&a, carrier).unwrap(),
            "source field pickup returns zero even when loaded" // coverage-exclude: This diagnostic runs only when the test fails.
        );
        assert_eq!(
            w.unit(cargo).unwrap().location,
            UnitLocation::InCarrier(carrier)
        );
        assert_eq!(
            w.unit(carrier).unwrap().movement_target,
            Some(Target::Building(near))
        );
        assert_eq!(w.building(near).unwrap().access.reserved_for, Some(carrier));
        assert_eq!(w.building(far).unwrap().access.reserved_for, None);
        assert!(w.unload_carrier_for_unit(&a, carrier, None).unwrap());
        assert_eq!(
            w.unit(cargo).unwrap().location,
            UnitLocation::InBuilding(near)
        );
        assert_eq!(w.unit(cargo).unwrap().health, max);
        let b = w.building(near).unwrap();
        assert_eq!(b.access.occupant, Some(cargo));
        assert_eq!(b.cargo_status, CargoStatus::Reserved);
        assert!(b.construction.repair_remaining > 0);
        assert!(w.unit(carrier).unwrap().transport.cargo.is_empty());
        assert!(w.unit(carrier).unwrap().transport.link.is_none());
    }
    #[test]
    fn native_allegiance_capture_relinks_building_relation_head() {
        let a = crate::test_fixtures::assets();
        let h = House::Ordos;
        let origin = Cell { x: 22, y: 20 };
        let mut w = fixture(
            &a,
            &[(h, 4, Cell { x: 21, y: 20 })],
            &[
                (House::Harkonnen, 13, origin),
                (h, 13, Cell { x: 28, y: 20 }),
            ],
        );
        let actor = w.units()[0].id;
        let captured = w.buildings()[0].id;
        let own = w.buildings()[1].id;
        assert_eq!(
            w.related_buildings(&a.world_rules, true)
                .map(|b| b.id)
                .collect::<Vec<_>>(),
            vec![own]
        );
        let hp = w.building(captured).unwrap().health;
        w.damage_building(&a, captured, hp - hp / 8).unwrap();
        let mut rng = GameRandom::new([0, 6, 0]);
        w.enter_building_at(&a, actor, captured, Position::center(origin), &mut rng)
            .unwrap();
        assert_eq!(
            w.related_buildings(&a.world_rules, true)
                .map(|b| b.id)
                .collect::<Vec<_>>(),
            vec![captured, own]
        );
        w.demolish_building(&a, captured).unwrap();
        assert_eq!(
            w.related_buildings(&a.world_rules, true)
                .map(|b| b.id)
                .collect::<Vec<_>>(),
            vec![own]
        );
    }
}
