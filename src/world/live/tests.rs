use super::*;
use crate::{
    mission::{
        Cell, FieldKind, Heading, HealthRatio, House, MissionDefinition, Order, Setup, UnitSpawn,
    },
    world::geometry::Displacement,
};

mod harvesting;
mod movement;
mod route_edges;

fn fixture(a: &GameAssets, actors: &[(House, u16, Cell, Order)]) -> World {
    let mut m = MissionDefinition::from_assets(a, House::Atreides, 5).unwrap();
    m.setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    for &(owner, kind, cell, order) in actors {
        m.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(kind).unwrap(),
            health: HealthRatio::from_raw(256),
            cell,
            heading: Heading::from_byte(64),
            order,
        }));
    }
    let mut w =
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap();
    for u in &w.units.clone() {
        w.register_field_at(a, u.id, u.position().unwrap()).unwrap();
    }
    w
}
#[test]
fn native_carryall_motion_link_reads_vacant_and_reused_field_seats() {
    use crate::world::allocation::FieldPresence;

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let pickup = Cell { x: 24, y: 26 };
    let mut world = fixture(
        &assets,
        &[
            (house, 7, pickup, Order::Move),
            (house, 0, Cell { x: 25, y: 26 }, Order::AreaGuard),
        ],
    );
    let first = world.units()[0].id;
    let carrier = world.units()[1].id;
    let rank = world.allocation_rank(first).unwrap();
    assert_eq!(
        world.request_pickup(&assets, first, 0).unwrap(),
        Some(Target::Unit(carrier))
    );
    let retained_link = world.linked_target(carrier).unwrap();
    world.release_unit(&assets, first).unwrap();
    assert!(world.unit(first).is_none());
    // Supply the retained operand explicitly; ordinary deployed
    // retirement may clear the incoming link, depending on its caller.
    world.unit_mut(carrier).unwrap().transport.link = Some(retained_link);
    let origin = world.unit(carrier).unwrap().position().unwrap();
    let mut rng = GameRandom::new([147, 91, 130]);
    let mut vacant = world.clone();
    let before = rng;
    assert_eq!(
        vacant.move_unit(&assets, carrier, 25, &mut rng).unwrap().to,
        origin
    );
    assert_eq!(vacant.linked_target(carrier), None);
    assert_eq!(rng.state(), before.state());

    let replacement = world
        .create_positioned_ground(
            &assets,
            house,
            FieldKind::from_id(7).unwrap(),
            pickup,
            Heading::from_byte(0),
            FieldPresence::Deployed,
            &mut rng,
        )
        .unwrap()
        .unwrap();
    assert_eq!(world.allocation_rank(replacement), Some(rank));
    assert_ne!(replacement, first);
    assert!(world.unit(first).is_none());
    world.unit_mut(replacement).unwrap().order = Order::Guard;
    let mut departing = world.clone();
    let before = rng;
    assert_ne!(
        world.move_unit(&assets, carrier, 25, &mut rng).unwrap().to,
        origin
    );
    assert_eq!(world.linked_target(carrier), Some(retained_link));
    departing.unit_mut(replacement).unwrap().order = Order::Deploy;
    departing.unit_mut(replacement).unwrap().transport.link = Some(Target::Unit(carrier));
    assert_eq!(
        departing
            .move_unit(&assets, carrier, 25, &mut rng)
            .unwrap()
            .to,
        origin
    );
    assert_eq!(departing.linked_target(carrier), None);
    assert_eq!(departing.linked_target(replacement), None);
    assert!(departing.unit(first).is_none());
    assert_eq!(rng.state(), before.state());
}

#[test]
fn native_visual_published_frame_gates_in_field_pass() {
    use crate::battlefield::sprites::FieldImage;
    use crate::world::scripts::{GameRandom, Viewport};
    let a = crate::test_fixtures::assets();
    let site = Cell { x: 24, y: 24 };
    let mut w = fixture(&a, &[(House::Atreides, 9, site, Order::Guard)]);
    let id = w.units()[0].id;
    let due = FieldDue {
        motion: false,
        turning: true,
        aim: false,
        scripts: false,
        animation: false,
        control: false,
    };
    let viewport = Viewport { origin: site };
    let mut rng = GameRandom::new([0, 6, 0]);
    let initial = w.unit(id).unwrap().sprite;
    // A negative animation selector gates the whole ordinary child.
    let u = w.unit_mut(id).unwrap();
    u.animation_frame = 128;
    u.motion.primary = super::super::motion::Orientation::new(Heading::from_byte(128));
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0)
        .unwrap();
    assert_eq!(w.unit(id).unwrap().sprite, initial);
    w.unit_mut(id).unwrap().animation_frame = 0;
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0)
        .unwrap();
    let normal = w.unit(id).unwrap().sprite;
    assert_ne!(normal, initial);
    assert!(matches!(
        normal.image,
        FieldImage::Tank {
            firing: false,
            primary: 4,
            ..
        }
    ));
    w.unit_mut(id).unwrap().combat.firing = true;
    w.publish_firing_sprite(&a, id).unwrap();
    let shot = w.unit(id).unwrap().sprite;
    assert!(matches!(shot.image, FieldImage::Tank { firing: true, .. }));
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0)
        .unwrap();
    assert!(!w.unit(id).unwrap().combat.firing);
    assert_eq!(w.unit(id).unwrap().sprite, shot);
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0)
        .unwrap();
    assert_eq!(w.unit(id).unwrap().sprite, normal);

    // A successful shot still latches firing when the body lacks a
    // graphical seat, but the zero-node child leaves its image alone.
    for kind in [9, 10] {
        let mut w = fixture(&a, &[(House::Atreides, kind, site, Order::Guard)]);
        let id = w.units()[0].id;
        let target = super::super::traversal::Target::Cell(Cell {
            x: site.x + 1,
            y: site.y,
        });
        w.set_script_attack_target(&a, id, Some(target)).unwrap();
        for _ in 0..128 {
            w.turn_unit(&a, id).unwrap();
        }
        w.map.release_field_sprites(id);
        let retained = w.unit(id).unwrap().sprite;
        let result = w.fire_unit(&a, id, &mut rng).unwrap().unwrap();
        assert!(result.projectile().is_some());
        assert!(w.unit(id).unwrap().combat.firing);
        assert_eq!(w.unit(id).unwrap().sprite, retained);
        w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0)
            .unwrap();
        assert!(!w.unit(id).unwrap().combat.firing);
        assert_eq!(w.unit(id).unwrap().sprite, retained);
    }
}

#[test]
fn native_combat_fremen_reaction_health_threshold() {
    use crate::world::scripts::{GameRandom, Viewport};
    let a = crate::test_fixtures::assets();
    let site = Cell { x: 24, y: 24 };
    let due = FieldDue {
        motion: false,
        turning: false,
        aim: false,
        scripts: false,
        animation: false,
        control: false,
    };
    for kind in [3u16, 5] {
        let base = fixture(&a, &[(House::Fremen, kind, site, Order::Guard)]);
        let id = base.units()[0].id;
        let threshold = a.catalog.fields[usize::from(kind)].stats.max_health * 2;
        // FIELD's reaction precedes all six deadline gates. The
        // source uses a strict signed health threshold.
        for (health, reacts) in [
            (threshold - 1, true),
            (threshold, false),
            (threshold + 1, false),
            (0x8000, true),
            (0xffff, true),
        ] {
            let mut w = base.clone();
            w.unit_mut(id).unwrap().health = health;
            let mut rng = GameRandom::new([147, 91, 130]);
            w.field_unit_pass_elapsed(&a, id, due, Viewport { origin: site }, &mut rng, 0)
                .unwrap();
            assert_eq!(
                w.unit(id).unwrap().order,
                if reacts { Order::Deploy } else { Order::Guard },
                "kind {kind}, health {health}" // coverage-exclude: This diagnostic runs only when the test fails.
            );
            assert_eq!(rng, GameRandom::new([147, 91, 130]));
        }
    }
}

#[test]
fn native_combat_death_record_keeps_field_cadence_and_script_countdown() {
    use crate::world::scripts::{GameRandom, Viewport};
    let a = crate::test_fixtures::assets();
    let site = Cell { x: 24, y: 24 };
    let mut w = fixture(&a, &[(House::Harkonnen, 9, site, Order::Guard)]);
    let id = w.units()[0].id;
    let mut rng = GameRandom::new([147, 91, 130]);
    let hp = w.unit(id).unwrap().health;
    assert!(w.damage_unit(&a, id, hp, false, &mut rng).unwrap());
    let u = w.unit_mut(id).unwrap();
    u.combat.reload = 7;
    u.animation_delay = 4;
    u.motion.primary.request(
        Heading::from_byte(64),
        false,
        a.catalog.fields[9].turn_rate_base,
    );
    w.scripts.units.get_mut(&id).unwrap().delay = 5;
    let due = FieldDue {
        motion: true,
        turning: true,
        aim: false,
        scripts: true,
        animation: true,
        control: false,
    };
    let result = w
        .field_unit_pass_elapsed(&a, id, due, Viewport { origin: site }, &mut rng, 0)
        .unwrap();
    assert!(result.motion.is_some() && result.turns.is_some());
    let u = w.unit(id).unwrap();
    assert_eq!(u.combat.reload, 6);
    assert_eq!(u.animation_delay, 3);
    assert_eq!(w.scripts.units[&id].delay, 4);
    assert!(u.combat.body_hidden);
    assert_eq!(u.order, Order::Hunt);
}

#[test]
fn native_field_lifecycle_shared_timer_order() {
    use crate::audio::dispatch::Cue;
    use crate::world::{
        combat::effect::EffectPurpose,
        host::ScriptRun,
        scripts::{GameRandom, PassEnd, Viewport},
    };
    let a = crate::test_fixtures::assets();
    let c = Cell { x: 24, y: 24 };
    let mut w = fixture(&a, &[(House::Atreides, 11, c, Order::Guard)]);
    let id = w.units()[0].id;
    w.start_field_effect(id, EffectPurpose::SpecialAction, 255, 8, 46)
        .unwrap();
    w.start_field_effect(id, EffectPurpose::TargetFeedback, 24, 6, 36)
        .unwrap();
    w.advance_field_effect_display(6);
    w.sound_cues.clear();
    w.unit_mut(id).unwrap().combat.queued_order = Some(Order::AreaGuard);
    w.scripts.units.get_mut(&id).unwrap().delay = 5;
    let due = FieldDue {
        motion: false,
        turning: false,
        aim: false,
        scripts: true,
        animation: false,
        control: false,
    };
    let mut rng = GameRandom::new([147, 91, 130]);
    let before = rng.state();
    let report = w
        .field_unit_pass_elapsed(&a, id, due, Viewport { origin: c }, &mut rng, 12)
        .unwrap();
    assert_eq!(
        report.script,
        Some(ScriptRun::Finished {
            executed: 0,
            reason: PassEnd::Countdown
        })
    );
    let u = w.unit(id).unwrap();
    assert_eq!(u.order, Order::Hunt);
    assert_eq!(u.combat.queued_order, None);
    assert!(u.combat.effect.targeted());
    assert!(!u.combat.effect.armed());
    assert_eq!(u.combat.effect.remaining(), 0);
    assert_eq!(w.sound_cues, vec![Cue::Effect(36)]);
    assert_eq!(w.scripts.units[&id].vm.registers[0], Order::Hunt as i16);
    assert_eq!(rng.state(), before);
}

#[test]
fn native_combat_deferred_order_runs_old_unit_pass_first() {
    use crate::world::{
        host::ScriptRun,
        scripts::{PassEnd, Viewport},
    };
    let a = crate::test_fixtures::assets();
    let c = Cell { x: 24, y: 24 };
    let d = Cell { x: 25, y: 24 };
    let mut w = fixture(&a, &[(House::Atreides, 9, c, Order::Move)]);
    let id = w.units[0].id;
    motion(&mut w, id, d);
    w.request_combat_order(&a, id, 3).unwrap();
    w.scripts.units.get_mut(&id).unwrap().delay = 5;
    assert_eq!(
        w.unit(id).unwrap().combat.queued_order,
        Some(Order::AreaGuard)
    );
    let due = FieldDue {
        motion: false,
        turning: false,
        aim: false,
        scripts: true,
        animation: false,
        control: false,
    };
    let mut rng = GameRandom::new([147, 91, 130]);
    let before = rng.state();
    let view = Viewport { origin: c };
    let expected = Some(ScriptRun::Finished {
        executed: 0,
        reason: PassEnd::Countdown,
    });
    assert_eq!(
        w.field_unit_pass_elapsed(&a, id, due, view, &mut rng, 0)
            .unwrap()
            .script,
        expected
    );
    assert_eq!(w.unit(id).unwrap().order, Order::Move);
    assert_eq!(w.scripts.units[&id].delay, 4);
    assert_eq!(
        w.unit(id).unwrap().combat.queued_order,
        Some(Order::AreaGuard)
    );
    w.unit_mut(id).unwrap().motion.destination = None;
    assert_eq!(
        w.field_unit_pass_elapsed(&a, id, due, view, &mut rng, 0)
            .unwrap()
            .script,
        expected
    );
    assert_eq!(w.unit(id).unwrap().order, Order::AreaGuard);
    assert_eq!(w.unit(id).unwrap().combat.queued_order, None);
    assert_eq!(w.scripts.units[&id].vm.registers[0], 3);
    assert_eq!(w.scripts.units[&id].delay, 0);
    assert_eq!(rng.state(), before);

    // A terminal order rejects a stale queued command, but FIELD still
    // consumes it after its script pass rather than resurrecting the actor.
    w.request_combat_order(&a, id, Order::Hunt as u16).unwrap();
    w.unit_mut(id).unwrap().combat.queued_order = Some(Order::Move);
    w.unit_mut(id).unwrap().combat.dying = true;
    w.scripts.units.get_mut(&id).unwrap().delay = 2;
    assert_eq!(
        w.field_unit_pass_elapsed(&a, id, due, view, &mut rng, 0)
            .unwrap()
            .script,
        expected
    );
    assert_eq!(w.unit(id).unwrap().order, Order::Hunt);
    assert_eq!(w.unit(id).unwrap().combat.queued_order, None);
    assert_eq!(w.scripts.units[&id].delay, 1);
}

#[test]
fn native_combat_terrain_command_guard_latch_lifecycle() {
    use crate::world::{
        control::{Control, Input, InputResult, Selection},
        scripts::Viewport,
    };
    let a = crate::test_fixtures::assets();
    let c = Cell { x: 24, y: 24 };
    let d = Cell { x: 25, y: 24 };
    let mut w = fixture(&a, &[(House::Atreides, 9, c, Order::AreaGuard)]);
    let id = w.units[0].id;
    let tile = w.map.at_mut(d);
    tile.ground = (0..512)
        .find(|&g| a.battlefield.terrain_class(g, 0) == Some(14))
        .unwrap();
    tile.overlay = 0;
    tile.revealed = true;
    tile.unit = None;
    tile.building = None;
    let mut control = Control {
        selection: Some(Selection::Unit(id)),
        ..Default::default()
    };
    let mut rng = GameRandom::new([147, 91, 130]);
    assert_eq!(
        control
            .apply_with_panel_entry(
                &a,
                &mut w,
                &mut rng,
                Input::A(d),
                Viewport { origin: c },
                true
            )
            .unwrap(),
        InputResult::Changed
    );
    assert!(w.unit(id).unwrap().combat.guard_after_fire);
    assert_eq!(w.unit(id).unwrap().order, Order::Move);
    assert_eq!(w.unit(id).unwrap().attack_target, Some(Target::Cell(d)));
    w.set_script_attack_target(&a, id, Some(Target::Cell(d)))
        .unwrap();
    for _ in 0..100 {
        w.turn_unit(&a, id).unwrap();
    }
    w.unit_mut(id).unwrap().combat.reload = 1;
    let before = rng.state();
    assert!(w.fire_unit(&a, id, &mut rng).unwrap().is_none());
    assert!(w.unit(id).unwrap().combat.guard_after_fire);
    assert_eq!(w.unit(id).unwrap().order, Order::Move);
    assert_eq!(rng.state(), before);
    w.unit_mut(id).unwrap().combat.reload = 0;
    let fired = w
        .fire_unit(&a, id, &mut rng)
        .unwrap()
        .expect("allocated projectile");
    assert!(fired.projectile().is_some());
    assert!(!w.unit(id).unwrap().combat.guard_after_fire);
    assert_eq!(w.unit(id).unwrap().order, Order::AreaGuard);
    assert_eq!(w.scripts.units[&id].vm.registers[0], 3);
}

#[test]
fn native_visibility_reveal_observes_registered_occupants_not_global_census() {
    let a = crate::test_fixtures::assets();
    let c = Cell { x: 32, y: 32 };
    let other = Cell { x: 33, y: 32 };
    let mut w = fixture(
        &a,
        &[
            (House::Harkonnen, 7, c, Order::Guard),
            (House::Harkonnen, 7, other, Order::Guard),
        ],
    );
    let ids: Vec<_> = w.units.iter().map(|u| u.id).collect();
    // Both actors are deployed, but only the first has map registration.
    // An unrelated actor must not be observed solely because its cell is marked.
    for cell in [c, other] {
        let tile = w.map.at_mut(cell);
        tile.revealed = false;
        tile.overlay = a.world_rules.fog[15];
    }
    w.map.at_mut(other).unit = None;
    for id in ids.iter().copied() {
        w.forget_field_visibility(&a.world_rules, id);
    }
    w.house_automation.fill(false);
    w.enable_contact_feedback();
    w.sound_cues.clear();
    let initial = w.contact_counts(House::Atreides).hostile;
    w.map.reveal(c, 2, &a.world_rules, None);
    w.publish_map_contacts(&a).unwrap();
    assert!(w.map.at(other).revealed);
    assert!(w.field_observers(ids[0]).contains(House::Atreides));
    assert!(!w.field_observers(ids[1]).contains(House::Atreides));
    assert!(w.house_automation[House::Atreides.id()]);
    assert!(w.house_automation[House::Harkonnen.id()]);
    assert_eq!(w.contact_counts(House::Atreides).hostile, initial + 1);
    assert_eq!(w.sound_cues, vec![crate::audio::dispatch::Cue::Voice(1)]);
    w.publish_map_contacts(&a).unwrap();
    assert_eq!(w.contact_counts(House::Atreides).hostile, initial + 1);
}
fn blocked(a: &GameAssets, w: &mut World, center: Cell) {
    assert!(
        a.world_rules.terrain[a.battlefield.terrain_class(100, 0).unwrap() as usize].speed[1] == 0
    );
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx != 0 || dy != 0 {
                let c = Cell {
                    x: (i32::from(center.x) + dx) as u8,
                    y: (i32::from(center.y) + dy) as u8,
                };
                let t = w.map.at_mut(c);
                t.ground = 100;
                t.overlay = 0;
                t.unit = None;
                t.building = None;
            }
        }
    }
}
fn motion(w: &mut World, id: UnitId, dest: Cell) {
    let u = w.unit_mut(id).unwrap();
    let to = Position::center(dest);
    let from = u.position().unwrap();
    u.motion.ground_vector = Displacement {
        x: to.x - from.x,
        y: to.y - from.y,
    };
    u.motion.destination = Some(to);
    u.motion.previous_distance = Some(0x7fff);
}

#[test]
fn native_route_fallback_order_and_new_carrier() {
    let a = crate::test_fixtures::assets();
    let c = Cell { x: 20, y: 20 };
    let goal = Cell { x: 24, y: 20 };
    for (owner, order, attack, expected) in [
        (House::Atreides, Order::Move, true, Order::AreaGuard),
        (House::Harkonnen, Order::Deploy, true, Order::Deploy),
        (House::Harkonnen, Order::Move, true, Order::Harvest),
        (House::Atreides, Order::Move, false, Order::Move),
    ] {
        let mut w = fixture(&a, &[(owner, 7, c, order)]);
        let p = w.units[0].id;
        blocked(&a, &mut w, c);
        w.unit_mut(p).unwrap().movement_target = Some(Target::Cell(goal));
        w.unit_mut(p).unwrap().attack_target = attack.then_some(Target::Cell(goal));
        let mut rng = GameRandom::new([0, 0, 0]);
        let before = rng.state();
        let result = w
            .route_unit(&a, p, Some(Target::Cell(goal)), &mut rng)
            .unwrap();
        assert_eq!(result.progress, RouteProgress::NoPath);
        assert_eq!(result.script_result(), 1);
        assert_eq!(w.unit(p).unwrap().movement_target, None);
        assert_eq!(w.unit(p).unwrap().order, expected);
        assert_eq!(rng.state(), before);
        if attack {
            assert_eq!(w.units.len(), 1);
            if owner == House::Atreides || order == Order::Deploy {
                assert!(w.unit(p).unwrap().attack_target.is_none());
            }
        } else {
            let q = w.units[1].id;
            assert_eq!(w.linked_target(p), Some(Target::Unit(q)));
            assert_eq!(w.linked_target(q), Some(Target::Unit(p)));
            assert_eq!(w.unit(q).unwrap().position(), Some(Position::default()));
            assert_eq!(w.unit(q).unwrap().heading().units(), 96);
        }
    }
}
#[test]
fn blocked_repair_route_transfers_the_reservation_to_an_idle_carryall() {
    use crate::mission::{BuildingKind, StructureMode, StructureSpawn};

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let site = Cell { x: 21, y: 22 };
    let destination = Cell { x: 30, y: 28 };
    let mission = crate::test_fixtures::mission(
        house,
        5,
        vec![
            Setup::Structure(StructureSpawn {
                owner: house,
                kind: BuildingKind::from_id(13).unwrap(),
                cell: destination,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 49,
                    declared_health: HealthRatio::from_raw(256),
                },
            }),
            Setup::Unit(UnitSpawn {
                owner: house,
                kind: FieldKind::from_id(9).unwrap(),
                health: HealthRatio::from_raw(128),
                cell: site,
                heading: Heading::from_byte(64),
                order: Order::Move,
            }),
        ],
    );
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let tank = world.map.at(site).unit.unwrap();
    let bay = world.map.at(destination).building.unwrap();
    let mut random = GameRandom::new([77, 128, 31]);
    let carrier = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(Position::center(Cell { x: 28, y: 25 })),
            Heading::from_byte(12),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let target = Target::Building(bay);
    let actor = world.unit_mut(tank).unwrap();
    actor.transport.link = Some(target);
    actor.attack_target = Some(target);
    actor.movement_target = Some(target);
    world.buildings[bay.0].access.reserved_for = Some(tank);
    blocked(&assets, &mut world, site);

    let seed = random;
    let route = world
        .route_unit(&assets, tank, Some(target), &mut random)
        .unwrap();
    assert_eq!(route.progress, RouteProgress::NoPath);
    assert_eq!(world.unit(tank).unwrap().attack_target, Some(target));
    assert_eq!(world.linked_target(tank), Some(Target::Unit(carrier)));
    assert_eq!(world.linked_target(carrier), Some(Target::Unit(tank)));
    assert_eq!(world.building(bay).unwrap().access.reserved_for, None);
    assert_eq!(world.units().len(), 2);
    assert_eq!(random, seed);
}

#[test]
fn a_no_path_attack_outside_the_active_rectangle_retires_the_actor() {
    let mut assets = crate::test_fixtures::assets();
    let cell = Cell { x: 2, y: 22 };
    let outside = Cell { x: 0, y: 22 };
    let goal = Target::Cell(Cell { x: 18, y: 22 });
    let mut world = fixture(&assets, &[(House::Atreides, 9, cell, Order::Move)]);
    let tank = world.map.at(cell).unit.unwrap();
    let previous = world.unit(tank).unwrap().clone();
    world.map.unregister_live(&previous, &assets);
    let position = Position::center(outside);
    let actor = world.unit_mut(tank).unwrap();
    actor.location = UnitLocation::Deployed(position);
    world.register_field_at(&assets, tank, position).unwrap();
    for terrain in &mut assets.world_rules.terrain {
        terrain.speed[1] = 0;
    }
    let mut random = GameRandom::new([161, 52, 27]);
    let seed = random;
    assert!(!world.map.active(outside));
    let idle = world
        .route_unit(&assets, tank, Some(goal), &mut random)
        .unwrap();
    assert_eq!(idle.progress, RouteProgress::NoPath);
    assert_eq!(world.unit(tank).unwrap().position(), Some(position));

    world.unit_mut(tank).unwrap().attack_target = Some(goal);
    let result = world
        .route_unit(&assets, tank, Some(goal), &mut random)
        .unwrap();
    assert_eq!(result.progress, RouteProgress::NoPath);
    assert!(world.unit(tank).is_none());
    assert_eq!(
        world.issued_unit(tank).unwrap().location,
        UnitLocation::Released(position)
    );
    assert!(world.map.at(outside).unit.is_none());
    assert_eq!(random, seed);
}

#[test]
fn a_failed_fremen_reaction_keeps_the_original_field_order_and_rng() {
    use crate::{emc::Module, world::host::HostError};

    let mut assets = crate::test_fixtures::assets();
    let site = Cell { x: 28, y: 32 };
    let mut world = fixture(&assets, &[(House::Fremen, 3, site, Order::Guard)]);
    let soldier = world.map.at(site).unit.unwrap();
    let initial = world.unit(soldier).unwrap().clone();
    let mut random = GameRandom::new([78, 185, 46]);
    let seed = random;
    let due = FieldDue {
        motion: false,
        turning: false,
        aim: false,
        scripts: false,
        animation: false,
        control: false,
    };
    let view = crate::world::scripts::Viewport { origin: site };
    let script = assets.programs.remove(&Module::Unit).unwrap();
    assert!(matches!(
        world.field_unit_pass_elapsed(&assets, soldier, due, view, &mut random, 1),
        Err(HostError::Live(LiveError::InvalidPosition))
    ));
    assert_eq!(world.unit(soldier), Some(&initial));
    assert_eq!(random, seed);
    assets.programs.insert(Module::Unit, script);
    world
        .field_unit_pass_elapsed(&assets, soldier, due, view, &mut random, 1)
        .unwrap();
    assert_eq!(world.unit(soldier).unwrap().order, Order::Deploy);
}

#[test]
fn native_arrival_crush_sabotage_and_birth_trait() {
    let a = crate::test_fixtures::assets();
    let c = Cell { x: 20, y: 20 };
    let dest = Cell { x: 21, y: 20 };
    let mut w = fixture(
        &a,
        &[
            (House::Atreides, 7, c, Order::Move),
            (House::Harkonnen, 3, dest, Order::Move),
        ],
    );
    let p = w.units[0].id;
    let q = w.units[1].id;
    let hp = w.unit(q).unwrap().health;
    let mut rng = GameRandom::new([0, 0, 0]);
    motion(&mut w, p, dest);
    w.unit_mut(p).unwrap().attack_target = Some(Target::Unit(q));
    let before_count = w.houses[House::Harkonnen.id()].unit_count;
    assert!(w.move_unit(&a, p, 32, &mut rng).unwrap().arrived);
    let victim = w.unit(q).unwrap();
    assert!(victim.combat.crushed && victim.combat.dying);
    assert_eq!(victim.order, Order::Hunt);
    assert_eq!(victim.health, hp);
    assert_eq!(w.houses[House::Harkonnen.id()].unit_count, before_count);
    assert!(w.unit(p).unwrap().attack_target.is_none());
    w.death_animation(&a, q).unwrap();
    assert!(w
        .sound_cues
        .contains(&crate::audio::dispatch::Cue::Effect(35)));
    w.finish_unit_death(&a, q, &mut rng).unwrap();
    assert!(w.unit(q).is_none());
    let mut w = fixture(&a, &[(House::Atreides, 7, c, Order::Move)]);
    let p = w.units[0].id;
    let hp = w.unit(p).unwrap().health;
    motion(&mut w, p, dest);
    w.unit_mut(p).unwrap().birth_trait = true;
    let mut rng = GameRandom::controlled(0, 0, 0);
    let mut expect = rng;
    assert_eq!(expect.next_byte() & 3, 0);
    w.move_unit(&a, p, 32, &mut rng).unwrap();
    assert_eq!(w.unit(p).unwrap().health, hp - 1);
    assert_eq!(rng, expect);
    let mut w = fixture(
        &a,
        &[
            (House::Ordos, 6, c, Order::Die),
            (House::Harkonnen, 3, dest, Order::Move),
        ],
    );
    let p = w.units[0].id;
    let q = w.units[1].id;
    motion(&mut w, p, dest);
    w.unit_mut(p).unwrap().movement_target = Some(Target::Unit(q));
    let hp = w.unit(q).unwrap().health;
    assert!(w.move_unit(&a, p, 32, &mut rng).unwrap().arrived);
    assert!(w.unit(p).is_none());
    assert!(w.unit(q).unwrap().health < hp);
    assert!(w
        .impact_cues
        .iter()
        .any(|cue| cue.effect == 4 && cue.position == Position::center(dest)));
}

#[test]
fn arriving_on_a_ground_patch_restores_it_and_bursts_the_bloom() {
    use crate::audio::dispatch::Cue;

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let site = Cell { x: 20, y: 20 };
    let destination = Cell { x: 21, y: 20 };
    let mut world = fixture(&assets, &[(owner, 7, site, Order::Move)]);
    let id = world.map.at(site).unit.unwrap();
    assert_ne!(
        u16::from(world.map.original_ground(destination)),
        assets.world_rules.ground_patch
    );
    world.map.at_mut(destination).ground = assets.world_rules.ground_patch;
    motion(&mut world, id, destination);
    let mut random = GameRandom::new([39, 87, 193]);
    let seed = random;
    let movement = world.move_unit(&assets, id, 32, &mut random).unwrap();
    assert!(movement.arrived);
    assert!(movement.restored_ground);
    assert_eq!(movement.to, Position::center(destination));
    assert!(world.unit(id).is_none());
    assert_eq!(world.map.at(destination).unit, None);
    assert_ne!(
        world.map.at(destination).ground,
        assets.world_rules.ground_patch
    );
    assert!(world.sound_cues.contains(&Cue::Voice(36)));
    assert_ne!(random, seed);
}

#[test]
fn arriving_at_a_zero_health_building_marker_retires_the_mover_without_placing_it() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let site = Cell { x: 20, y: 20 };
    let destination = Cell { x: 21, y: 20 };
    let mut world = fixture(&assets, &[(owner, 7, site, Order::Move)]);
    let id = world.map.at(site).unit.unwrap();
    let rank = world.first_free_admission().unwrap();
    world.initialize_unplaced_admission(
        rank,
        owner,
        crate::mission::BuildingKind::from_id(13).unwrap(),
        0,
    );
    world.map.at_mut(destination).building = Some(crate::world::BuildingId(0));
    world
        .map
        .restore_registration_target(destination, rank, id, None);
    assert_eq!(world.map.building_at(destination), None);
    assert_eq!(world.building_marker_health(destination), Some(0));

    motion(&mut world, id, destination);
    let mut random = GameRandom::new([55, 123, 179]);
    let arrived = world.move_unit(&assets, id, 32, &mut random).unwrap();
    assert!(arrived.arrived);
    assert!(!arrived.restored_ground);
    assert_eq!(arrived.to, Position::center(site));
    assert_eq!(world.map.at(destination).unit, None);
    assert_eq!(world.building_marker_health(destination), Some(0));
    assert!(world.unit(id).is_none());
    assert_eq!(world.issued_unit(id).unwrap().motion.history, [None; 2]);
}

#[test]
fn simple_ground_destination_rejects_occupied_cells_and_keeps_the_current_route_on_repeat() {
    use crate::world::route::Route;

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let blocked = Cell { x: 24, y: 26 };
    let clear = Cell { x: 25, y: 26 };
    let far = Cell { x: 26, y: 26 };
    assert_eq!(
        world.set_ground_destination(actor, Cell { x: 64, y: 26 }),
        Err(LiveError::InvalidPosition)
    );
    let error = world.set_ground_destination(actor, blocked).unwrap_err();
    assert_eq!(error, LiveError::Pending(PendingEffect::TargetLink));
    assert!(error.to_string().contains("TargetLink"));
    assert_eq!(
        LiveError::from(crate::world::route::RouteError::TraversalUnavailable),
        LiveError::Route(crate::world::route::RouteError::TraversalUnavailable)
    );

    world.set_ground_destination(actor, clear).unwrap();
    let path = Route {
        steps: vec![crate::world::geometry::Direction::East],
        cost: 8,
        terminated: true,
    };
    world.unit_mut(actor).unwrap().motion.route.install(&path);
    world.set_ground_destination(actor, clear).unwrap();
    assert_eq!(
        world.unit(actor).unwrap().motion.route.next(),
        path.steps.first().copied()
    );
    world.set_ground_destination(actor, far).unwrap();
    assert_eq!(world.unit(actor).unwrap().motion.route.next(), None);
    assert_eq!(
        world.unit(actor).unwrap().movement_target,
        Some(Target::Cell(far))
    );
}

#[test]
fn harvesting_route_clears_its_argument_for_a_guarding_field_marker() {
    let assets = crate::test_fixtures::assets();
    let site = Cell { x: 22, y: 26 };
    let mut world = fixture(&assets, &[(House::Atreides, 16, site, Order::AreaGuard)]);
    let actor = world.map.at(site).unit.unwrap();
    let mut random = GameRandom::new([64, 132, 37]);
    let saved = random;
    let target = Target::Cell(site);
    world.unit_mut(actor).unwrap().movement_target = Some(target);
    let route = world
        .route_unit(&assets, actor, Some(target), &mut random)
        .unwrap();
    assert_eq!(route.progress, RouteProgress::Arrived);
    assert!(route.clear_argument);
    assert_eq!(world.unit(actor).unwrap().movement_target, None);
    assert_eq!(random, saved);

    let reserved = world
        .create_transport_actor(
            &assets,
            House::Atreides,
            FieldKind::from_id(9).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(13),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let detached = Target::Unit(reserved);
    world.unit_mut(actor).unwrap().movement_target = Some(detached);
    let route = world
        .route_unit(&assets, actor, Some(detached), &mut random)
        .unwrap();
    assert_eq!(route.progress, RouteProgress::Arrived);
    assert!(!route.clear_argument);
    assert_eq!(world.unit(actor).unwrap().movement_target, None);
}

#[test]
fn field_reload_guidance_follows_the_reused_aircraft_admission_after_release() {
    use crate::world::combat::Shot;

    let mut assets = crate::test_fixtures::assets();
    assets.catalog.fields[19].movement_class = 4;
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let where_target = Position::center(Cell { x: 32, y: 31 });
    let where_reused = Position::center(Cell { x: 36, y: 32 });
    let from = Position::center(Cell { x: 32, y: 33 });
    let mut random = GameRandom::new([34, 170, 119]);
    let aircraft_kind = FieldKind::from_id(0).unwrap();
    let aircraft = world
        .create_transport_actor(
            &assets,
            House::Harkonnen,
            aircraft_kind,
            UnitLocation::Deployed(where_target),
            Heading::from_byte(25),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let projectile = world
        .spawn_projectile(
            &assets,
            Shot {
                origin: from,
                kind: FieldKind::from_id(19).unwrap(),
                owner: House::Atreides,
                strength: 15,
                target: Target::Unit(aircraft),
                source: None,
                heavy_bullet: false,
            },
            &mut random,
        )
        .unwrap()
        .unwrap();
    let saved_operand = world.unit(projectile).unwrap().attack_target;
    world.release_unit(&assets, aircraft).unwrap();
    // Ordinary release clears deployed incoming targets. Reinstall the saved
    // operand to exercise the guidance callback's retained-admission lookup.
    let steering = world.unit_mut(projectile).unwrap();
    steering.attack_target = saved_operand;
    steering.motion.destination = Some(where_reused);
    let reload = world.unit(projectile).unwrap().combat.reload;
    world.tick_field_reload(&assets, projectile);
    assert_eq!(
        world.unit(projectile).unwrap().motion.primary.desired,
        assets.geometry.bearing(from, where_target)
    );
    assert_eq!(world.unit(projectile).unwrap().combat.reload, reload - 1);

    let replacement = world
        .create_transport_actor(
            &assets,
            House::Harkonnen,
            aircraft_kind,
            UnitLocation::Deployed(where_reused),
            Heading::from_byte(51),
            &mut random,
        )
        .unwrap()
        .unwrap();
    assert_ne!(aircraft, replacement);
    world.unit_mut(projectile).unwrap().motion.destination = Some(where_target);
    world.tick_field_reload(&assets, projectile);
    assert_eq!(
        world.unit(projectile).unwrap().motion.primary.desired,
        assets.geometry.bearing(from, where_reused)
    );
    assert_eq!(world.unit(projectile).unwrap().combat.reload, reload - 2);
}

#[test]
fn scheduled_field_visit_uses_only_the_outer_checkpoint() {
    use crate::world::{scripts::Viewport, WORLD_CLONES};
    let assets = crate::test_fixtures::assets();
    let origin = Cell { x: 23, y: 26 };
    let mut direct = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let id = direct.map.at(origin).unit.unwrap();
    let mut scheduled = direct.clone();
    let mut rng = GameRandom::new([17, 4, 29]);
    let mut outer_rng = rng;
    let due = FieldClock::default().advance(1);
    let viewport = Viewport { origin };
    let count = || WORLD_CLONES.with(|n| n.get());
    let before = count();
    let expected = direct
        .field_unit_pass_elapsed(&assets, id, due, viewport, &mut rng, 1)
        .unwrap();
    let standalone = count() - before;
    let before = count();
    let actual = scheduled
        .scheduled_field_visit(&assets, id, due, viewport, &mut outer_rng, 1)
        .unwrap();
    assert_eq!(standalone, count() - before + 1);
    assert_eq!(actual, expected);
    assert_eq!(outer_rng, rng);
    assert_eq!(scheduled.unit(id), direct.unit(id));
}
