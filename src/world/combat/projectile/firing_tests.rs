//! Firing gates and boundary behavior with authored units and terrain.

use super::*;
use crate::{mission::Cell, world::motion::Orientation};

#[test]
fn a_reaching_missile_bursts_the_bloom_before_publishing_its_impact() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let mut random = GameRandom::new([18, 163, 55]);
    let origin = Position::center(Cell { x: 30, y: 38 });
    let target = Target::Cell(Cell { x: 37, y: 38 });
    let missile = world
        .spawn_projectile(
            &assets,
            Shot {
                origin,
                kind: FieldKind::from_id(19).unwrap(),
                owner: house,
                strength: 29,
                target,
                source: None,
                heavy_bullet: false,
            },
            &mut random,
        )
        .unwrap()
        .unwrap();
    let contact = super::flight_tests::contact(&mut world, &assets, missile);
    let cell = contact.cell().unwrap();
    world.map.at_mut(cell).ground = 143;
    world.map.at_mut(cell).overlay = 0;
    assert_eq!(world.map.spice_class(&assets, cell), 14);

    let kind = world.unit(missile).unwrap().kind;
    let live_count = world.owned_field_count(house, kind);
    for (marked, adjustment) in [(false, 1), (true, 2)] {
        let mut trial = world.clone();
        if marked {
            trial.map.at_mut(cell).unit = Some(missile);
        }
        let mut seed = random;
        let result = trial.tick_projectile(&assets, missile, &mut seed).unwrap();
        assert!(matches!(
            result,
            MotionTick::Moved(MoveResult { arrived: true, .. })
        ));
        assert_ne!(trial.map.spice_class(&assets, cell), 14);
        assert!(trial.unit(missile).is_none());
        let cues = &trial.impact_cues;
        let bloom = cues.iter().position(|cue| cue.effect == 19).unwrap();
        let explosion = cues.iter().position(|cue| cue.effect == 3).unwrap();
        assert!(bloom < explosion);
        assert_eq!(cues[explosion].position, contact);
        assert_eq!(
            trial.owned_field_count(house, kind),
            usize::from((live_count as u8).wrapping_sub(adjustment))
        );
    }
}

#[test]
fn invalid_projectile_operands_leave_the_shooter_and_random_stream_untouched() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let actor = world.map.at(cell).unit.unwrap();
    let origin = world.unit(actor).unwrap().position().unwrap();
    let seed = GameRandom::new([17, 95, 142]);
    let mut random = seed;
    let admissions = world.units.len();

    let shot = Shot {
        origin,
        kind: FieldKind::from_id(9).unwrap(),
        owner: house,
        strength: 31,
        target: Target::Cell(Cell { x: 28, y: 26 }),
        source: Some(Target::Unit(actor)),
        heavy_bullet: false,
    };
    assert_eq!(world.spawn_projectile(&assets, shot, &mut random), Ok(None));
    let invalid = Target::Unit(UnitId(admissions + 12));
    let shot = Shot {
        kind: FieldKind::from_id(20).unwrap(),
        target: invalid,
        ..shot
    };
    assert_eq!(world.spawn_projectile(&assets, shot, &mut random), Ok(None));
    world
        .assign_combat_target(&assets, actor, Some(invalid))
        .unwrap();
    assert!(world.unit(actor).unwrap().attack_target.is_none());
    assert_eq!(
        world.tick_projectile(&assets, actor, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.unit(actor).unwrap().position(), Some(origin));
    assert_eq!(world.units.len(), admissions);
    assert_eq!(random, seed);

    let occupied = Cell { x: 24, y: 26 };
    assert!(world.map.at(occupied).unit.is_some());
    let aim = assets.geometry.bearing(origin, Position::center(occupied));
    let shooter = world.unit_mut(actor).unwrap();
    shooter.attack_target = Some(Target::Cell(occupied));
    shooter.motion.primary = Orientation::new(aim);
    shooter.motion.secondary = Orientation::new(aim);
    assets.catalog.fields[shooter.kind.id()].projectile = Some(23);
    let before = shooter.clone();
    let cues = world.sound_cues.clone();
    let unit_program = assets.programs.remove(&crate::emc::Module::Unit).unwrap();
    assert_eq!(
        world.fire_unit(&assets, actor, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.unit(actor), Some(&before));
    assert_eq!(world.units.len(), admissions);
    assert_eq!(world.sound_cues, cues);
    assert_eq!(random, seed);
    assets
        .programs
        .insert(crate::emc::Module::Unit, unit_program);

    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let kind = world.building(yard).unwrap().kind;
    assets.catalog.buildings[kind.id()].footprint_id = u16::MAX;
    let target = Target::Building(yard);
    assert!(world.script_target_exists(target));
    assert_eq!(world.script_target_position(&assets, target), None);
    assert_eq!(
        world.spawn_projectile(&assets, Shot { target, ..shot }, &mut random),
        Ok(None)
    );
    assert_eq!(world.units.len(), admissions);
    assert_eq!(random, seed);
}

#[test]
fn impact_on_sand_uses_the_airburst_effect_and_only_eligible_rounds_crater() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut random = GameRandom::new([73, 105, 212]);
    let origin = Position::center(Cell { x: 32, y: 39 });
    let target = Target::Cell(Cell { x: 40, y: 39 });
    for (kind, heavy_bullet, crater) in [(22, false, true), (23, false, false), (23, true, true)] {
        assets.catalog.fields[kind as usize].movement_flags |= 0x800;
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        let id = world
            .spawn_projectile(
                &assets,
                Shot {
                    origin,
                    kind: FieldKind::from_id(kind).unwrap(),
                    owner: house,
                    strength: 29,
                    target,
                    source: None,
                    heavy_bullet,
                },
                &mut random,
            )
            .unwrap()
            .unwrap();
        let contact = super::flight_tests::contact(&mut world, &assets, id);
        let from = world.unit(id).unwrap().cell().unwrap();
        let to = contact.cell().unwrap();
        for cell in [from, to] {
            let tile = world.map.at_mut(cell);
            assert!(!tile.has_field_registration());
            tile.ground = 127;
            tile.overlay = 0;
            tile.revealed = true;
        }
        assert_eq!(world.map.spice_class(&assets, from), 0);
        assert!(matches!(
            world.tick_projectile(&assets, id, &mut random),
            Ok(MotionTick::Moved(MoveResult { arrived: true, .. }))
        ));
        assert!(world.unit(id).is_none());
        let impact = world.impact_cues.last().unwrap();
        assert_eq!((impact.effect, impact.position), (8, contact));
        assert_eq!(matches!(world.map.at(to).overlay, 7 | 8), crater);
    }
}

#[test]
fn a_northbound_shell_can_start_outside_the_map_without_revealing_the_edge() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let target = Cell { x: 32, y: 0 };
    let origin = Position {
        x: Position::center(target).x,
        y: 140,
    };
    let previous = *world.map.at(target);
    assert!(!previous.revealed);
    let mut random = GameRandom::new([118, 55, 231]);
    let id = world
        .spawn_projectile(
            &assets,
            Shot {
                origin,
                kind: FieldKind::from_id(23).unwrap(),
                owner: House::Ordos,
                strength: 24,
                target: Target::Cell(target),
                source: None,
                heavy_bullet: true,
            },
            &mut random,
        )
        .unwrap()
        .unwrap();
    let shell = world.unit(id).unwrap();
    let position = shell.position().unwrap();
    assert!(position.y < 0);
    assert!(position.impact_cell().is_none());
    assert_eq!(shell.motion.destination, Some(Position::center(target)));
    assert!(!world.field_observers(id).contains(house));
    assert_eq!(world.map.at(target), &previous);
}

#[test]
fn a_round_without_an_impact_effect_retires_without_changing_terrain() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let mut random = GameRandom::new([114, 43, 153]);
    let kind = FieldKind::from_id(19).unwrap();
    assets.catalog.fields[kind.id()].impact_effect = None;
    let id = world
        .spawn_projectile(
            &assets,
            Shot {
                origin: Position::center(Cell { x: 32, y: 39 }),
                kind,
                owner: house,
                strength: 25,
                target: Target::Cell(Cell { x: 39, y: 39 }),
                source: None,
                heavy_bullet: false,
            },
            &mut random,
        )
        .unwrap()
        .unwrap();
    let contact = super::flight_tests::contact(&mut world, &assets, id);
    let cell = contact.cell().unwrap();
    let site = world.map.at_mut(cell);
    site.ground = 143;
    site.overlay = 0;
    let before = *site;
    let seed = random;
    let marker = world.owned_field_count(house, kind);
    assert_eq!(world.map.spice_class(&assets, cell), 14);
    assert!(matches!(
        world.tick_projectile(&assets, id, &mut random),
        Ok(MotionTick::Moved(MoveResult { arrived: true, .. }))
    ));
    assert!(world.unit(id).is_none());
    assert_eq!(world.owned_field_count(house, kind), marker - 1);
    assert_eq!(world.map.at(cell), &before);
    assert!(world.impact_cues.is_empty());
    assert_eq!(random, seed);
}

#[test]
fn a_failed_death_script_rolls_back_contact_for_each_radial_impact_path() {
    use crate::{
        emc::Module,
        world::{allocation::FieldPresence, geometry::Displacement},
    };

    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let origin = Position::center(Cell { x: 32, y: 39 });
    let target = Target::Cell(Cell { x: 39, y: 39 });
    assets.world_rules.missile_offsets[0] = Displacement { x: 37, y: 23 };
    for (kind, rough_wall) in [(18, false), (19, false), (23, true), (23, false)] {
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        let mut random = GameRandom::new([83, 160, 47]);
        let projectile = world
            .spawn_projectile(
                &assets,
                Shot {
                    origin,
                    kind: FieldKind::from_id(kind).unwrap(),
                    owner: house,
                    strength: 81,
                    target,
                    source: None,
                    heavy_bullet: true,
                },
                &mut random,
            )
            .unwrap()
            .unwrap();
        let contact = super::flight_tests::contact(&mut world, &assets, projectile);
        let mut preview = random;
        let point = match (kind, rough_wall) {
            (18, _) => contact.translated(assets.world_rules.missile_offsets[0]),
            (23, false) => World::scatter_impact(&assets, contact, &mut preview),
            _ => contact,
        };
        let victim = world
            .create_positioned_ground(
                &assets,
                House::Ordos,
                FieldKind::from_id(3).unwrap(),
                point.cell().unwrap(),
                Heading::from_byte(70),
                FieldPresence::Deployed,
                &mut GameRandom::new([79, 165, 124]),
            )
            .unwrap()
            .unwrap();
        world.unit_mut(victim).unwrap().health = 1;
        let tile = world.map.at_mut(contact.cell().unwrap());
        tile.ground = if rough_wall { 100 } else { 127 };
        tile.overlay = 0;
        let terrain = *tile;
        let units = world.units().to_vec();
        let sound = world.sound_cues.clone();
        let seed = random;

        let program = assets.programs.remove(&Module::Unit).unwrap();
        assert_eq!(
            world.tick_projectile(&assets, projectile, &mut random),
            Err(LiveError::InvalidPosition),
            "kind {kind}, rough wall {rough_wall}" // coverage-exclude: This diagnostic runs only when the test fails.
        );
        assert!(world.units().iter().eq(&units));
        assert_eq!(world.map.at(contact.cell().unwrap()), &terrain);
        assert_eq!(world.sound_cues, sound);
        assert!(world.impact_cues.is_empty());
        assert_eq!(random, seed);

        assets.programs.insert(Module::Unit, program);
        world
            .tick_projectile(&assets, projectile, &mut random)
            .unwrap();
        assert!(world.unit(projectile).is_none());
        assert!(world.unit(victim).unwrap().combat.dying);
        assert!(world.impact_cues.iter().any(|cue| cue.position == point));
    }
}

#[test]
fn aircraft_can_fire_at_aircraft_without_turning_toward_the_target() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let kind = FieldKind::from_id(0).unwrap();
    assets.catalog.fields[kind.id()].stats.flags = 0x1000;
    assets.catalog.fields[kind.id()].attack_range = 9;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let mut random = GameRandom::new([29, 75, 206]);
    let from = Position::center(Cell { x: 24, y: 34 });
    let to = Position::center(Cell { x: 29, y: 34 });
    let away = Heading::from_byte(assets.geometry.bearing(from, to).units().wrapping_add(128));
    let shooter = world
        .create_transport_actor(
            &assets,
            house,
            kind,
            UnitLocation::Deployed(from),
            away,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let victim = world
        .create_transport_actor(
            &assets,
            House::Ordos,
            kind,
            UnitLocation::Deployed(to),
            away,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let target = Target::Unit(victim);
    world
        .assign_combat_target(&assets, shooter, Some(target))
        .unwrap();
    let fire = world
        .fire_unit(&assets, shooter, &mut random)
        .unwrap()
        .unwrap();
    let missile = world.unit(fire.projectile().unwrap()).unwrap();
    assert_eq!(missile.attack_target, Some(target));
    assert_eq!(missile.combat.source, Some(Target::Unit(shooter)));
    assert_eq!(world.unit(shooter).unwrap().motion.primary.current, away);
}

#[test]
fn a_stored_aircraft_keeps_its_target_without_firing_or_spending_reload() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let mut random = GameRandom::new([215, 68, 139]);
    let aircraft = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(65),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let target = Target::Cell(Cell { x: 27, y: 26 });
    world
        .assign_combat_target(&assets, aircraft, Some(target))
        .unwrap();
    let seed = random;
    let admissions = world.units.len();
    assert_eq!(world.fire_unit(&assets, aircraft, &mut random), Ok(None));
    let actor = world.unit(aircraft).unwrap();
    assert_eq!(actor.location, UnitLocation::Reserve);
    assert_eq!(actor.attack_target, Some(target));
    assert_eq!(actor.combat.reload, 0);
    assert_eq!(world.units.len(), admissions);
    assert_eq!(random, seed);
}

#[test]
fn a_sonic_projectile_crosses_a_structure_before_spending_its_last_pulse() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let origin = Cell { x: 27, y: 24 };
    let building = world.map.at(origin).building.unwrap();
    let health = world.building(building).unwrap().health;
    let mut random = GameRandom::new([21, 77, 213]);
    let position = Position::center(origin);
    let shot = Shot {
        origin: position,
        kind: FieldKind::from_id(24).unwrap(),
        owner: House::Ordos,
        strength: 8,
        target: Target::Cell(Cell { x: 36, y: 24 }),
        source: None,
        heavy_bullet: false,
    };
    assets.catalog.fields[24].attack_strength = 40;
    let id = world
        .spawn_projectile(&assets, shot, &mut random)
        .unwrap()
        .unwrap();
    let next = super::flight_tests::contact(&mut world, &assets, id);
    let cell = next.cell().unwrap();
    assert_eq!(world.map.at(cell).building, Some(building));
    world.unit_mut(id).unwrap().combat.reload = 2;

    let mut contested = world.clone();
    let footprint = contested.building(building).unwrap().clone();
    let marker = contested.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    contested.map.at_mut(cell).unit = Some(marker);
    contested
        .map
        .paint_building_footprint(&footprint, &contested.field_allocations);
    assert!(contested.map.at(cell).has_field_object());
    assert_eq!(contested.map.field_at(cell), None);
    assert_eq!(contested.map.building_at(cell), Some(building));
    let mut contested_random = random;
    assert!(matches!(
        contested.tick_projectile(&assets, id, &mut contested_random),
        Ok(MotionTick::Moved(MoveResult { to, arrived: false, .. })) if to == next
    ));
    assert_eq!(contested.building(building).unwrap().health, health);
    assert_eq!(contested.unit(id).unwrap().health, 7);

    let result = world.tick_projectile(&assets, id, &mut random).unwrap();
    assert!(
        matches!(result, MotionTick::Moved(MoveResult { to, arrived: false, .. }) if to == next)
    );
    assert_eq!(world.building(building).unwrap().health, health - 3);
    let p = world.unit(id).unwrap();
    assert!(p.combat.strong_projectile);
    assert_eq!(p.health, 7);
    assert_eq!(p.position(), Some(next));

    let end = super::flight_tests::contact(&mut world, &assets, id);
    world.tick_projectile(&assets, id, &mut random).unwrap();
    assert!(world.unit(id).is_none());
    let retired = world.issued_unit(id).unwrap();
    assert_eq!(retired.location, UnitLocation::Released(end));
    assert_eq!(retired.health, 6);
    assert!(!retired.combat.strong_projectile);
}

#[test]
fn ordinary_shot_waits_for_a_ready_weapon_and_consumes_the_bloom_guard_latch() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let actor = world.map.at(cell).unit.unwrap();
    let origin = world.unit(actor).unwrap().position().unwrap();
    let waypoint = Cell { x: 25, y: 26 };
    let inline = Target::Cell(waypoint);
    let aim = assets.geometry.bearing(origin, Position::center(waypoint));
    let mut random = GameRandom::new([18, 27, 182]);
    let seed = random;

    world.unit_mut(actor).unwrap().attack_target = Some(Target::Cell(cell));
    assert_eq!(world.fire_unit(&assets, actor, &mut random), Ok(None));
    world.unit_mut(actor).unwrap().attack_target = Some(inline);
    world.unit_mut(actor).unwrap().motion.primary = Orientation::new(aim);
    world.unit_mut(actor).unwrap().motion.primary.desired =
        Heading::from_byte(aim.units().wrapping_add(16));
    assert_eq!(world.fire_unit(&assets, actor, &mut random), Ok(None));

    world.unit_mut(actor).unwrap().motion.primary =
        Orientation::new(Heading::from_byte(aim.units().wrapping_add(16)));
    assert_eq!(world.fire_unit(&assets, actor, &mut random), Ok(None));
    world.unit_mut(actor).unwrap().motion.primary = Orientation::new(aim);
    assets.catalog.fields[9].projectile = None;
    assert_eq!(world.fire_unit(&assets, actor, &mut random), Ok(None));
    assets.catalog.fields[9].projectile = Some(0);
    assert_eq!(world.fire_unit(&assets, actor, &mut random), Ok(None));
    assert_eq!(random, seed);
    assert_eq!(world.unit(actor).unwrap().combat.reload, 0);

    assets.catalog.fields[9].projectile = Some(23);
    let v = world.unit_mut(actor).unwrap();
    v.combat.guard_after_fire = true;
    v.combat.reload = 2;
    assert_eq!(world.fire_unit(&assets, actor, &mut random), Ok(None));
    assert!(world.unit(actor).unwrap().combat.guard_after_fire);
    world.unit_mut(actor).unwrap().combat.reload = 0;
    let fire = world
        .fire_unit(&assets, actor, &mut random)
        .unwrap()
        .unwrap();
    assert!(!world.unit(actor).unwrap().combat.guard_after_fire);
    let bullet = world.unit(fire.projectile().unwrap()).unwrap();
    assert_eq!(bullet.kind.id(), 23);
    assert!(bullet.combat.heavy_bullet);
    assert_eq!(bullet.combat.source, Some(Target::Unit(actor)));
    assert_eq!(bullet.health, assets.catalog.fields[9].attack_strength);
    assert_ne!(random, seed);
}

#[test]
fn projectile_leaving_the_map_releases_its_slot_without_creating_an_impact() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let origin = Position {
        x: 1,
        y: 35 * 256 + 128,
    };
    let target = Target::Cell(Cell { x: 25, y: 35 });
    let mut random = GameRandom::new([81, 193, 23]);
    let mut shot = Shot {
        origin: Position::OFF_MAP,
        kind: FieldKind::from_id(19).unwrap(),
        owner: House::Atreides,
        strength: 31,
        target,
        source: None,
        heavy_bullet: false,
    };
    assert_eq!(
        world.spawn_projectile(&assets, shot, &mut random),
        Err(LiveError::InvalidPosition)
    );
    shot.origin = origin;
    let projectile = world
        .spawn_projectile(&assets, shot, &mut random)
        .unwrap()
        .unwrap();
    let p = world.unit_mut(projectile).unwrap();
    p.motion.primary = Orientation::new(assets.geometry.bearing(
        Position {
            x: 500,
            y: origin.y,
        },
        origin,
    ));
    p.motion.speed.phase = 2;
    let impacts = world.impact_cues.len();
    let path = world
        .tick_projectile(&assets, projectile, &mut random)
        .unwrap();
    assert_eq!(
        path,
        MotionTick::Moved(MoveResult {
            from: origin,
            to: origin,
            arrived: true,
            restored_ground: false
        })
    );
    assert!(world.unit(projectile).is_none());
    assert_eq!(world.impact_cues.len(), impacts);
}

#[test]
fn scattered_missile_aim_uses_both_draw_paths_and_lasts_longer_against_aircraft() {
    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let kind = FieldKind::from_id(20).unwrap();
    let meta = &mut assets.catalog.fields[kind.id()];
    meta.movement_flags |= 0x4000;
    meta.attack_range = 11;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let destination = Position::center(Cell { x: 38, y: 34 });
    let air = world
        .create_transport_actor(
            &assets,
            House::Ordos,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(destination),
            Heading::from_byte(33),
            &mut GameRandom::new([49, 125, 203]),
        )
        .unwrap()
        .unwrap();
    let origin = Position::center(Cell { x: 24, y: 26 });

    for random_magnitude in [false, true] {
        let seed = (0..=u8::MAX)
            .map(|byte| GameRandom::new([97, 145, byte]))
            .find(|&seed| {
                let mut probe = seed;
                (probe.next_byte() & 15 == 0) == random_magnitude
            })
            .unwrap();
        let mut expected_rng = seed;
        expected_rng.next_byte();
        let magnitude = if random_magnitude {
            u16::from(expected_rng.next_byte())
        } else {
            origin.source_word_distance(destination) >> 8
        };
        let aim =
            assets
                .geometry
                .random_motion(destination, magnitude + 8, false, &mut expected_rng);
        let mut random = seed;
        let mut trial = world.clone();
        let projectile = trial
            .spawn_projectile(
                &assets,
                Shot {
                    origin,
                    kind,
                    owner: house,
                    strength: 37,
                    target: Target::Unit(air),
                    source: None,
                    heavy_bullet: false,
                },
                &mut random,
            )
            .unwrap()
            .unwrap();
        let missile = trial.unit(projectile).unwrap();
        assert_eq!(missile.attack_target, Some(Target::Unit(air)));
        assert_eq!(missile.motion.destination, Some(aim));
        assert_eq!(missile.combat.reload, 22);
        assert_eq!(random, expected_rng);
    }
}

#[test]
fn turret_shells_cross_friendly_walls_but_collide_with_hostile_walls() {
    use super::flight_tests::contact;

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut base = World::from_assets(&assets, house, 5).unwrap();
    let building = base.map.at(Cell { x: 30, y: 27 }).building.unwrap();
    let mut random = GameRandom::new([85, 141, 63]);
    let projectile = base
        .spawn_projectile(
            &assets,
            Shot {
                origin: Position::center(Cell { x: 32, y: 36 }),
                kind: FieldKind::from_id(23).unwrap(),
                owner: house,
                strength: 27,
                target: Target::Cell(Cell { x: 41, y: 36 }),
                source: Some(Target::Building(building)),
                heavy_bullet: true,
            },
            &mut random,
        )
        .unwrap()
        .unwrap();
    let contact_point = contact(&mut base, &assets, projectile);
    let cell = contact_point.cell().unwrap();
    base.unit_mut(projectile).unwrap().combat.reload = 2;
    base.map.at_mut(cell).ground = (0..512)
        .find(|&ground| assets.battlefield.terrain_class(ground, 0) == Some(11))
        .unwrap();
    base.map.at_mut(cell).overlay = 0;
    for owner in [house, House::Ordos] {
        let mut world = base.clone();
        world.map.at_mut(cell).owner = Some(owner);
        let tick = world
            .tick_projectile(&assets, projectile, &mut random)
            .unwrap();
        if owner == house {
            assert!(
                matches!(tick, MotionTick::Moved(MoveResult { arrived: false, to, .. }) if to == contact_point)
            );
            assert_eq!(
                world.unit(projectile).unwrap().position(),
                Some(contact_point)
            );
            assert!(world.impact_cues.is_empty());
        } else {
            assert!(matches!(
                tick,
                MotionTick::Moved(MoveResult { arrived: true, .. })
            ));
            assert!(world.unit(projectile).is_none());
            assert_eq!(world.impact_cues.last().unwrap().position, contact_point);
        }
    }
}
