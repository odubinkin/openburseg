use super::*;
use crate::{
    mission::{
        Cell, FieldKind, Heading, HealthRatio, House, MissionDefinition, Order, Setup, UnitSpawn,
    },
    world::geometry::Displacement,
};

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
    for u in w.units.clone() {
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
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0).unwrap();
    assert_eq!(w.unit(id).unwrap().sprite, initial);
    w.unit_mut(id).unwrap().animation_frame = 0;
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0).unwrap();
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
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0).unwrap();
    assert!(!w.unit(id).unwrap().combat.firing);
    assert_eq!(w.unit(id).unwrap().sprite, shot);
    w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0).unwrap();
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
        w.field_unit_pass_elapsed(&a, id, due, viewport, &mut rng, 0).unwrap();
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
                "kind {kind}, health {health}"
            );
            assert_eq!(rng.state(), [147, 91, 130]);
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
            .apply_with_panel_entry(&a, &mut w, &mut rng, Input::A(d), Viewport { origin: c }, true)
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
    let mut rng = GameRandom::new([0, 0, 0]);
    let mut expect = rng;
    assert_eq!(expect.next_byte() & 3, 0);
    w.move_unit(&a, p, 32, &mut rng).unwrap();
    assert_eq!(w.unit(p).unwrap().health, hp - 1);
    assert_eq!(rng.state(), expect.state());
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
