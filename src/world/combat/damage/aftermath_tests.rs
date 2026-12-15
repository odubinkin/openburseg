//! Damage reactions against authored infantry, harvesters, and terrain.

use super::*;
use crate::test_fixtures;

const OWNER: House = House::Atreides;
const SITE: Cell = Cell { x: 31, y: 37 };

fn ground_actor(world: &mut World, assets: &GameAssets, kind: u16) -> UnitId {
    world
        .create_positioned_ground(
            assets,
            OWNER,
            FieldKind::from_id(kind).unwrap(),
            SITE,
            Heading::from_byte(53),
            FieldPresence::Deployed,
            &mut GameRandom::new([37, 79, 182]),
        )
        .unwrap_or_else(|error| panic!("could not place field kind {kind}: {error}"))
        .unwrap()
}

#[test]
fn scripted_impacts_publish_their_audio_cues_without_damage_at_zero_strength() {
    use crate::audio::dispatch::Cue;

    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let actor = ground_actor(&mut world, &assets, 9);
    let health = world.unit(actor).unwrap().health;
    let mut random = GameRandom::new([46, 187, 52]);
    let seed = random;
    for (effect, sound) in [(13, 63), (14, 51), (18, 51)] {
        world
            .impact(
                &assets,
                effect,
                Position::center(SITE),
                0,
                None,
                &mut random,
            )
            .unwrap();
        assert_eq!(world.impact_cues.last().unwrap().effect, effect);
        assert_eq!(world.sound_cues.last(), Some(&Cue::Effect(sound)));
        assert_eq!(world.unit(actor).unwrap().health, health);
    }
    assert_eq!(random, seed);
}

#[test]
fn lethal_damage_publishes_the_effect_for_the_units_movement_class() {
    use crate::audio::dispatch::Cue;

    let mut assets = test_fixtures::assets();
    let base = World::from_assets(&assets, OWNER, 5).unwrap();
    for (kind, class, effect, sound) in [(9, 2, 19, 57), (9, 3, 1, 41), (0, 4, 3, 49)] {
        let mut world = base.clone();
        let mut random = GameRandom::new([127, 57, 163]);
        let id = if kind == 0 {
            world
                .create_transport_actor(
                    &assets,
                    OWNER,
                    FieldKind::from_id(kind).unwrap(),
                    UnitLocation::Deployed(Position::center(SITE)),
                    Heading::from_byte(53),
                    &mut random,
                )
                .unwrap()
                .unwrap()
        } else {
            assets.catalog.fields[kind as usize].movement_class = 1;
            ground_actor(&mut world, &assets, kind)
        };
        assets.catalog.fields[kind as usize].movement_class = class;
        let hp = world.unit(id).unwrap().health;
        assert_eq!(
            world.damage_unit(&assets, id, hp, false, &mut random),
            Ok(true)
        );
        let dying = world.unit(id).unwrap();
        assert!(dying.combat.dying);
        assert_eq!(dying.order, Order::Hunt);
        assert!(!world.script_target_exists(Target::Unit(id)));
        let cue = world.impact_cues.last().unwrap();
        assert_eq!((cue.effect, cue.position), (effect, Position::center(SITE)));
        assert_eq!(world.sound_cues.last(), Some(&Cue::Effect(sound)));
    }
}

#[test]
fn only_a_valid_combat_order_detaches_the_harvesters_refinery_reservation() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let harvester = ground_actor(&mut world, &assets, 16);
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let target = Some(Target::Building(refinery));
    world.unit_mut(harvester).unwrap().transport.link = target;
    world.buildings[refinery.0].access.reserved_for = Some(harvester);
    assert_eq!(
        world.dispatch_combat_order(&assets, harvester, 200),
        Ok(false)
    );
    assert_eq!(world.linked_target(harvester), target);
    assert_eq!(
        world.building(refinery).unwrap().access.reserved_for,
        Some(harvester)
    );

    assert_eq!(
        world.dispatch_combat_order(&assets, harvester, Order::Retreat as u16),
        Ok(true)
    );
    assert_eq!(world.linked_target(harvester), None);
    assert_eq!(world.building(refinery).unwrap().access.reserved_for, None);
    assert_eq!(world.unit(harvester).unwrap().order, Order::Retreat);
}

#[test]
fn hostile_infantry_impact_supplies_the_harvester_retreat_operand() {
    let assets = test_fixtures::assets();
    let mut world = World::initialize(
        test_fixtures::mission(OWNER, 5, vec![crate::mission::Setup::Map(1)]),
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let mut random = GameRandom::new([61, 91, 187]);
    let attacker = ground_actor(&mut world, &assets, 3);
    let site = Cell { x: 36, y: 37 };
    let harvester = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(16).unwrap(),
            site,
            Heading::from_byte(37),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let health = world.unit(harvester).unwrap().health;
    let source = Some(Target::Unit(attacker));
    let position = Position::center(site);

    world
        .impact(&assets, 6, position, 17, source, &mut random)
        .unwrap();
    assert_eq!(world.unit(harvester).unwrap().health, health);
    assert_eq!(world.unit(harvester).unwrap().movement_target, None);

    let mut missing_program = test_fixtures::assets();
    missing_program.programs.remove(&crate::emc::Module::Unit);
    let seed = random;
    assert_eq!(
        world.impact(&missing_program, 1, position, 17, source, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.unit(harvester).unwrap().health, health);
    assert_eq!(random, seed);

    world
        .impact(&assets, 1, position, 17, source, &mut random)
        .unwrap();
    let victim = world.unit(harvester).unwrap();
    assert_eq!(victim.health, health - 17);
    assert_eq!(victim.order, Order::Retreat);
    assert_eq!(victim.movement_target, source);
    assert_eq!(victim.attack_target, None);

    world.unit_mut(harvester).unwrap().movement_target = None;
    world
        .impact(&assets, 1, position, 7, source, &mut random)
        .unwrap();
    let victim = world.unit(harvester).unwrap();
    assert_eq!(victim.health, health - 24);
    assert_eq!(victim.order, Order::Retreat);
    assert_eq!(victim.movement_target, source);
}

#[test]
fn a_hit_breaks_up_a_retreating_team_and_replaces_a_passive_target_for_an_active_team() {
    use crate::{mission::TeamSpawn, world::teams::Staging};

    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let attacker = ground_actor(&mut world, &assets, 3);
    let passive = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    assets.catalog.fields[world.unit(passive).unwrap().kind.id()].projectile = None;
    let rival = House::Harkonnen;
    let mut random = GameRandom::new([47, 163, 89]);
    for (entry, x) in [(0, 39), (1, 43)] {
        let team = world
            .create_team(
                &assets,
                TeamSpawn {
                    owner: rival,
                    script_entry: entry,
                    movement_class: 1,
                    min_members: 1,
                    max_members: 2,
                },
            )
            .unwrap()
            .unwrap();
        let cell = Cell { x, y: 38 };
        let member = world
            .create_positioned_ground(
                &assets,
                rival,
                FieldKind::from_id(9).unwrap(),
                cell,
                Heading::from_byte(87),
                FieldPresence::Deployed,
                &mut random,
            )
            .unwrap()
            .unwrap();
        world.attach_team(team, member).unwrap();
        let previous = Some(Target::Unit(passive));
        let source = Some(Target::Unit(attacker));
        world
            .set_team_target(team, previous, Staging::None)
            .unwrap();
        let health = world.unit(member).unwrap().health;
        world
            .impact(&assets, 1, Position::center(cell), 9, source, &mut random)
            .unwrap();
        assert_eq!(world.unit(member).unwrap().health, health - 9);
        if entry == 0 {
            assert_eq!(world.team_of(member), Some(team));
            assert_eq!(world.team_state(team).unwrap().target, source);
            world.set_team_target(team, None, Staging::None).unwrap();
            world.retaliate(&assets, member, source, 8).unwrap();
            assert_eq!(world.team_state(team).unwrap().target, None);
        } else {
            assert_eq!(world.team_of(member), None);
            assert_eq!(world.team_state(team).unwrap().target, previous);
            assert_eq!(world.unit(member).unwrap().order, Order::Deploy);
        }
    }
}

#[test]
fn retaliation_tolerates_a_released_victim_and_a_suspended_previous_target() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let attacker = ground_actor(&mut world, &assets, 3);
    let old = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    world.unit_mut(old).unwrap().location = UnitLocation::Reserve;
    assert_eq!(world.unit(old).unwrap().marker_position().script_cell(), None);
    let victim = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(9).unwrap(),
            Cell { x: 44, y: 38 },
            Heading::from_byte(75),
            FieldPresence::Deployed,
            &mut GameRandom::new([21, 184, 51]),
        )
        .unwrap()
        .unwrap();
    let victim_kind = world.unit(victim).unwrap().kind;
    assets.catalog.fields[victim_kind.id()].projectile = Some(23);
    let unit = world.unit_mut(victim).unwrap();
    unit.order = Order::Deploy;
    unit.attack_target = Some(Target::Unit(old));
    let source = Some(Target::Unit(attacker));
    world.retaliate(&assets, victim, source, 8).unwrap();
    assert_eq!(world.unit(victim).unwrap().attack_target, source);
    world.release_unit(&assets, victim).unwrap();
    world.retaliate(&assets, victim, source, 8).unwrap();
    assert!(world.unit(victim).is_none());
}

#[test]
fn the_first_building_hit_redirects_only_armed_carryalls_ordered_to_harvest() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 45, y: 43 };
    let building = world.map.at(site).building.unwrap();
    let owner = world.building(building).unwrap().owner;
    assert_ne!(owner, OWNER);
    let mut random = GameRandom::new([183, 107, 76]);
    let kind = FieldKind::from_id(0).unwrap();
    let mut craft = Vec::new();
    for (cell, order) in [
        (Cell { x: 36, y: 40 }, Order::Harvest),
        (SITE, Order::Guard),
    ] {
        let id = world
            .create_transport_actor(
                &assets,
                owner,
                kind,
                UnitLocation::Deployed(Position::center(cell)),
                Heading::from_byte(71),
                &mut random,
            )
            .unwrap()
            .unwrap();
        world
            .request_combat_order(&assets, id, order as u16)
            .unwrap();
        craft.push(id);
    }
    let weapon = assets.catalog.fields[9].projectile;
    assert!(weapon.is_some());
    let [harvester, guard] = craft.try_into().unwrap();
    for (weapon, expected) in [(None, Order::Harvest), (weapon, Order::Deploy)] {
        assets.catalog.fields[kind.id()].projectile = weapon;
        let mut trial = world.clone();
        assert!(!trial.houses[owner.id()].attacked);
        trial
            .impact(&assets, 1, Position::center(site), 3, None, &mut random)
            .unwrap();
        assert!(trial.houses[owner.id()].attacked);
        assert_eq!(trial.unit(harvester).unwrap().order, expected);
        assert_eq!(trial.unit(guard).unwrap().order, Order::Guard);
        assert_eq!(trial.react_to_building_attack(&assets, owner), Ok(false));
    }
}

#[test]
fn an_armed_defender_keeps_a_nearby_target_but_replaces_a_distant_one() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let source = ground_actor(&mut world, &assets, 3);
    let mut random = GameRandom::new([97, 132, 163]);
    let site = Cell { x: 34, y: 38 };
    let kind = FieldKind::from_id(9).unwrap();
    assets.catalog.fields[kind.id()].attack_range = 4;
    let defender = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            kind,
            site,
            Heading::from_byte(58),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    world
        .request_combat_order(&assets, defender, Order::Deploy as u16)
        .unwrap();
    let strength = 9;
    let health = world.unit(defender).unwrap().health;
    let previous = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    for (target, attacker) in [(source, previous), (previous, source)] {
        let mut trial = world.clone();
        trial
            .assign_combat_target(&assets, defender, Some(Target::Unit(target)))
            .unwrap();
        trial
            .impact(
                &assets,
                1,
                Position::center(site),
                strength,
                Some(Target::Unit(attacker)),
                &mut random,
            )
            .unwrap();
        let actor = trial.unit(defender).unwrap();
        assert_eq!(actor.health, health - strength);
        assert_eq!(actor.order, Order::Deploy);
        assert_eq!(actor.attack_target, Some(Target::Unit(source)));
    }
}

#[test]
fn northern_wrapped_wall_impact_redraws_the_alias_without_breaking_it() {
    use crate::world::map::{EdgeImpactRedraw, TerrainDisplayChange};

    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let position = Position {
        x: 64 * 256 + 128,
        y: -128,
    };
    let alias = Cell { x: 0, y: 0 };
    let tile = world.map.at_mut(alias);
    tile.ground = 40;
    tile.overlay = 2;
    world.map.take_terrain_display_changes();
    assert_eq!(position.impact_cell(), None);
    assert_eq!(position.wrapped_cell(), alias);
    assert_eq!(world.map.spice_class(&assets, alias), 11);

    let mut random = GameRandom::new([61, 91, 187]);
    let strength = assets.catalog.buildings[14].stats.max_health;
    world
        .impact(&assets, 1, position, strength, None, &mut random)
        .unwrap();
    assert_eq!(
        world.map.take_terrain_display_changes(),
        [TerrainDisplayChange::EdgeImpact(EdgeImpactRedraw {
            cell: alias,
            previous: (40, 2),
            replacement: (40, 2),
        })],
    );
    assert_eq!(world.map.at(alias).ground, 40);
    assert_eq!(world.map.at(alias).overlay, 2);
    assert_eq!(world.map.spice_class(&assets, alias), 11);
}

#[test]
fn northern_impact_redraw_uses_the_building_tally_without_mutating_it() {
    use crate::world::map::{EdgeImpactRedraw, TerrainDisplayChange};

    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let counts = world.building_counts(OWNER);
    assert!(counts[8] > 0);
    let packed = u16::from_be_bytes([counts[8] as u8, counts[9] as u8]);
    let ground = packed & 0x01ff;
    let overlay = (packed >> 9) as u8;
    assets.battlefield.classes[usize::from(ground)] = 11;
    let column = OWNER.id() as u8 * 8 + 2;
    let alias = Cell { x: column, y: 63 };
    let pos = Position {
        x: i32::from(column) * 256 + 128,
        y: -128,
    };
    let resident = *world.map.at(alias);
    world.map.take_terrain_display_changes();
    world
        .impact(
            &assets,
            1,
            pos,
            assets.catalog.buildings[14].stats.max_health,
            None,
            &mut GameRandom::new([97, 39, 116]),
        )
        .unwrap();
    assert_eq!(world.map.at(alias), &resident);
    assert_eq!(world.building_counts(OWNER), counts);
    assert_eq!(
        world.map.take_terrain_display_changes(),
        [TerrainDisplayChange::EdgeImpact(EdgeImpactRedraw {
            cell: alias,
            previous: (resident.ground, resident.overlay),
            replacement: (ground, overlay),
        })]
    );
}

#[test]
fn terrain_impact_obeys_the_exposed_terrain_and_structure_exceptions() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = Cell { x: 27, y: 24 };
    let corner = Cell { x: 0, y: 0 };
    let east = Cell { x: 1, y: 0 };
    let patch = assets.world_rules.ground_patch;
    let original = u16::from(world.map.original_ground(SITE));
    assert_ne!(patch, original);
    let mut random = GameRandom::new([49, 169, 210]);
    let seed = random;
    assets.battlefield.classes[usize::from(patch)] = 10;
    assets.battlefield.classes[11] = 13;
    for (cell, ground, overlay) in [(SITE, patch, 0), (corner, 177, 9), (east, 192, 0)] {
        let tile = world.map.at_mut(cell);
        tile.ground = ground;
        tile.overlay = overlay;
        tile.revealed = true;
    }

    world
        .apply_terrain_impact(&assets, Position::center(SITE), &mut random)
        .unwrap();
    assert_eq!(world.map.at(SITE).ground, original);

    world.map.at_mut(SITE).overlay = 11;
    let marked = *world.map.at(SITE);
    assert_eq!(world.map.spice_class(&assets, SITE), 13);
    world
        .apply_terrain_impact(&assets, Position::center(SITE), &mut random)
        .unwrap();
    assert_eq!(world.map.at(SITE), &marked);

    assert_eq!(world.map.spice_class(&assets, corner), 8);
    assert_eq!(world.map.spice_class(&assets, east), 9);
    world
        .apply_terrain_impact(&assets, Position::center(corner), &mut random)
        .unwrap();
    assert_eq!(world.map.spice_class(&assets, corner), 8);
    assert_eq!(world.map.at(corner).overlay, 9);
    assert_eq!(world.map.spice_class(&assets, east), 8);

    let tile = world.map.at_mut(yard);
    assert!(tile.building.is_some());
    tile.revealed = true;
    tile.overlay = 0;
    tile.ground = 127;
    let registered = *tile;
    assert_eq!(world.map.spice_class(&assets, yard), 0);
    world
        .apply_terrain_impact(&assets, Position::center(yard), &mut random)
        .unwrap();
    assert_eq!(world.map.at(yard), &registered);
    assert_eq!(random, seed);
}

#[test]
fn nonlethal_infantry_damage_on_a_bloom_cannot_revive_the_released_actor() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let soldier = ground_actor(&mut world, &assets, 2);
    let before = world.unit(soldier).unwrap().health;
    world.map.at_mut(SITE).ground = 143;
    world.map.at_mut(SITE).overlay = 0;
    let mut random = GameRandom::new([37, 79, 182]);
    let saved = random;
    assert_eq!(
        world.damage_unit(&assets, soldier, before / 2 + 12, true, &mut random),
        Ok(false)
    );
    assert!(world.unit(soldier).is_none());
    assert_eq!(world.issued_unit(soldier).unwrap().kind.id(), 2);
    assert_eq!(world.map.at(SITE).unit, None);
    assert!(world
        .impact_cues
        .iter()
        .any(|cue| cue.effect == 21 && cue.owner == OWNER));
    assert_ne!(world.map.spice_class(&assets, SITE), 14);
    assert_ne!(random, saved);
}

#[test]
fn lethal_damage_rolls_back_if_the_terrain_alias_cannot_reenter_a_contact_script() {
    use crate::emc::Module;

    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let tank = ground_actor(&mut world, &assets, 9);
    let health = world.unit(tank).unwrap().health;
    let alias = Position {
        x: i32::from(Position::center(SITE).source_cell_index()),
        y: 0,
    }
    .impact_cell()
    .unwrap();
    let tile = world.map.at_mut(alias);
    tile.ground = 127;
    tile.overlay = assets.world_rules.fog[15];
    tile.revealed = false;
    let mut random = GameRandom::new([76, 38, 121]);
    let saboteur = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(6).unwrap(),
            alias,
            Heading::from_byte(73),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(saboteur).unwrap().order = Order::Sabotage;
    let tile = world.map.at_mut(alias);
    tile.ground = 143;
    tile.overlay = 0;
    tile.revealed = true;
    let before = world.map.clone();
    let seed = random;
    assets.programs.remove(&Module::Unit);

    assert_eq!(
        world.damage_unit(&assets, tank, health, false, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.map, before);
    assert_eq!(world.unit(tank).unwrap().health, health);
    assert_eq!(world.unit(saboteur).unwrap().order, Order::Sabotage);
    assert_eq!(random, seed);
}

#[test]
fn light_bullet_damage_skips_terrain_while_heavy_bullet_damage_triggers_it() {
    use crate::world::combat::Shot;

    let mut assets = test_fixtures::assets();
    assets.catalog.fields[23].movement_flags |= 0x8000;
    let mut base = World::from_assets(&assets, OWNER, 5).unwrap();
    base.map.at_mut(SITE).ground = 143;
    base.map.at_mut(SITE).overlay = 0;
    let origin = Position::center(SITE);
    for heavy_bullet in [false, true] {
        let mut world = base.clone();
        let mut random = GameRandom::new([81, 166, 49]);
        let bullet = world
            .spawn_projectile(
                &assets,
                Shot {
                    origin,
                    kind: FieldKind::from_id(23).unwrap(),
                    owner: OWNER,
                    strength: 80,
                    target: Target::Cell(SITE),
                    source: None,
                    heavy_bullet,
                },
                &mut random,
            )
            .unwrap()
            .unwrap();
        assert_eq!(
            world.damage_unit(&assets, bullet, 1, true, &mut random),
            Ok(false)
        );
        assert_eq!(world.unit(bullet).unwrap().health, 79);
        assert_eq!(world.map.spice_class(&assets, SITE) == 14, !heavy_bullet);
    }
}

#[test]
fn dying_harvester_spills_its_load_and_worm_damage_selects_nearby_open_ground() {
    let assets = test_fixtures::assets();
    let mut harvest = World::from_assets(&assets, OWNER, 5).unwrap();
    let harvester = ground_actor(&mut harvest, &assets, 16);
    let mut random = GameRandom::new([37, 79, 182]);
    harvest.unit_mut(harvester).unwrap().spice.load = 78;
    assert_eq!(
        harvest.damage_unit(&assets, harvester, 500, false, &mut random),
        Ok(true)
    );
    assert_eq!(harvest.unit(harvester).unwrap().health, 0);
    assert!(harvest.unit(harvester).unwrap().combat.dying);
    assert!(matches!(harvest.map.spice_class(&assets, SITE), 8 | 9));
    assert!(matches!(
        harvest.map.spice_class(
            &assets,
            Cell {
                x: SITE.x,
                y: SITE.y + 1
            }
        ),
        8 | 9
    ));

    use crate::mission::{MissionDefinition, Setup, UnitSpawn};
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    let worm_kind = FieldKind::from_id(25).unwrap();
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: OWNER,
        kind: worm_kind,
        cell: SITE,
        health: HealthRatio::from_raw(256),
        heading: Heading::from_byte(53),
        order: Order::Guard,
    }));
    let mut dunes = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let worm = dunes
        .units()
        .iter()
        .find(|unit| unit.kind == worm_kind)
        .unwrap()
        .id;
    let health = dunes.unit(worm).unwrap().health;
    let mut blocked = dunes.clone();
    for y in (SITE.y - 8)..=(SITE.y + 7) {
        for x in (SITE.x - 8)..=(SITE.x + 7) {
            let tile = blocked.map.at_mut(Cell { x, y });
            tile.ground = 143;
            tile.overlay = 0;
        }
    }
    let mut blocked_random = random;
    blocked.unit_mut(worm).unwrap().attack_target = None;
    assert_eq!(
        blocked.damage_unit(&assets, worm, 1, false, &mut blocked_random),
        Ok(false)
    );
    assert_eq!(blocked.unit(worm).unwrap().attack_target, None);
    let mut expected = random;
    for _ in 0..20 {
        expected.range(0, 15);
    }
    assert_eq!(blocked_random, expected);

    let mut radial = dunes.clone();
    let mut impact_random = random;
    let ship = radial
        .create_transport_actor(
            &assets,
            OWNER,
            FieldKind::from_id(26).unwrap(),
            UnitLocation::Deployed(Position::center(SITE)),
            Heading::from_byte(97),
            &mut impact_random,
        )
        .unwrap()
        .unwrap();
    let hull = radial.unit(ship).unwrap().health;
    radial
        .impact(
            &assets,
            13,
            Position::center(SITE),
            8,
            None,
            &mut impact_random,
        )
        .unwrap();
    assert_eq!(radial.unit(worm).unwrap().health, health);
    assert_eq!(radial.unit(ship).unwrap().health, hull);
    radial
        .impact(
            &assets,
            1,
            Position::center(SITE),
            8,
            None,
            &mut impact_random,
        )
        .unwrap();
    assert_eq!(radial.unit(worm).unwrap().health, health - 8);
    assert_eq!(radial.unit(ship).unwrap().health, hull);

    let mut bloom = dunes.clone();
    bloom.map.at_mut(SITE).ground = 143;
    bloom.map.at_mut(SITE).overlay = 0;
    let mut fizzled = random;
    assert_eq!(
        bloom.damage_unit(&assets, worm, 1, true, &mut fizzled),
        Ok(false)
    );
    assert!(bloom.unit(worm).is_none());
    assert_eq!(bloom.map.at(SITE).unit, None);
    assert_ne!(fizzled, random);

    dunes.unit_mut(worm).unwrap().attack_target = None;
    assert_eq!(
        dunes.damage_unit(&assets, worm, 8, false, &mut random),
        Ok(false)
    );
    assert_eq!(dunes.unit(worm).unwrap().health, health - 8);
    let Some(Target::Cell(target)) = dunes.unit(worm).unwrap().attack_target else {
        panic!("worm must react to damage while above its half-health threshold"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    assert_eq!(dunes.map.spice_class(&assets, target), 0);
    assert_eq!(
        dunes.damage_unit(&assets, worm, health / 2, false, &mut random),
        Ok(false)
    );
    assert_eq!(dunes.unit(worm).unwrap().order, Order::Hunt);
}

#[test]
fn a_nonlethal_hit_cancels_hostile_sabotage_and_marks_a_wounded_vehicle() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let mut random = GameRandom::new([43, 103, 173]);
    let saboteur = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(6).unwrap(),
            SITE,
            Heading::from_byte(39),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(saboteur).unwrap().order = Order::Sabotage;
    assert_eq!(
        world.damage_unit(&assets, saboteur, 1, false, &mut random),
        Ok(false)
    );
    assert_eq!(world.unit(saboteur).unwrap().order, Order::Move);
    assert!(!world.unit(saboteur).unwrap().combat.dying);

    let vehicle = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let actor = world.unit_mut(vehicle).unwrap();
    actor.animation_frame = 3;
    actor.animation_delay = 27;
    let health = actor.health;
    let amount = health / 2 + 7;
    assert_eq!(
        world.damage_unit(&assets, vehicle, amount, false, &mut random),
        Ok(false)
    );
    let wounded = world.unit(vehicle).unwrap();
    assert_eq!(wounded.health, health - amount);
    assert!(wounded.combat.damaged);
    assert_eq!((wounded.animation_frame, wounded.animation_delay), (0, 0));
}

#[test]
fn survivor_spawn_obeys_ground_quota_and_inherits_the_parents_control_timer() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    assets.world_rules.fields[0].survivor_chance = 256;
    let mut random = GameRandom::new([37, 79, 182]);
    let parent = world
        .create_transport_actor(
            &assets,
            OWNER,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::center(SITE)),
            Heading::from_byte(53),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.unit_mut(parent).unwrap().control_timer = 77;
    world.houses[OWNER.id()].unit_limit = 0;
    let before = random;
    assert_eq!(
        world.spawn_survivor(&assets, parent, Order::Retreat as u16, &mut random),
        Ok(false)
    );
    assert!(world.map.at(SITE).unit.is_none());
    assert_ne!(random, before);

    world.houses[OWNER.id()].unit_limit = 40;
    let mut blocked = test_fixtures::assets();
    blocked.world_rules.fields[0].survivor_chance = 256;
    let class = usize::from(blocked.catalog.fields[4].movement_class);
    for terrain in &mut blocked.world_rules.terrain {
        terrain.speed[class] = 0;
    }
    let mut rejected = world.clone();
    let before = rejected.houses[OWNER.id()].unit_count;
    let mut rejected_random = random;
    assert_eq!(
        rejected.spawn_survivor(&blocked, parent, Order::Retreat as u16, &mut rejected_random),
        Ok(false)
    );
    assert_eq!(rejected.houses[OWNER.id()].unit_count, before);
    assert!(rejected.map.at(SITE).unit.is_none());
    assert_ne!(rejected_random, random);

    assert_eq!(
        world.spawn_survivor(&assets, parent, Order::Retreat as u16, &mut random),
        Ok(true)
    );
    let child = world
        .units()
        .iter()
        .find(|unit| unit.kind.id() == 4)
        .unwrap();
    assert_eq!(child.kind.id(), 4);
    assert_eq!(child.owner, OWNER);
    assert_eq!(child.order, Order::Retreat);
    assert_eq!(child.control_timer, 77);
}
