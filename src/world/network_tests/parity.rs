//! Synthetic end-to-end regressions for the multiplayer parity audit.
use super::*;
use crate::audio::dispatch::Cue as Sound;
use construction::status::Marker;
use control::SeatScene;
use orders::{Intent, Order as Command, Receipt};
use scripts::GameRandom;
use traversal::Target;

fn host(assets: &mut GameAssets) -> Host<'_> {
    Host::new(assets, room([1, 0, 2], EMPTY), [7; 3]).unwrap()
}

fn issue(game: &mut Host<'_>, p: &Projection, subjects: Vec<Handle>, intent: Intent) -> Receipt {
    let order = Command {
        id: 1,
        match_id: p.view().identity.match_id,
        subjects,
        intent,
    };
    order.validate().unwrap();
    game.execute(p, &order)
}

fn handle(p: &Projection, actor: Actor) -> Handle {
    *p.view()
        .entities
        .keys()
        .find(|&&h| p.resolve(h) == Some(actor))
        .unwrap()
}

#[test]
fn self_click_arms_blinks_disarms_and_secondary_finishes() {
    for kind in [11, 17] {
        let mut a = crate::test_fixtures::assets();
        for rule in &mut a.world_rules.terrain {
            rule.building_allowed = true;
        }
        let mut g = host(&mut a);
        let id = UnitId(0);
        let w = g.simulation.world_mut().unwrap();
        let u = w.unit_mut(id).unwrap();
        u.kind = FieldKind::from_id(kind).unwrap();
        u.order = Order::Guard;
        let c = u.cell().unwrap();
        let mut p = projection(g.assets(), g.world(), 0);
        let mut s = SeatScene::new(g.assets(), p.view(), 0).unwrap();
        s.click(g.assets(), p.view(), c);
        assert!(s.take_sounds().contains(&Sound::Effect(38)));
        for (tick, armed) in [(1, true), (2, false), (3, true)] {
            let (ids, action) = s.click(g.assets(), p.view(), c).unwrap();
            assert!(issue(&mut g, &p, ids, action).accepted);
            let effect = g.world().unit(id).unwrap().combat.effect;
            assert_eq!(effect.armed(), armed, "kind {kind}");
            assert_eq!(effect.remaining(), if armed { 255 } else { 0 });
            assert!(g.world().map.at(c).building.is_none());
            if armed {
                g.simulation
                    .world_mut()
                    .unwrap()
                    .advance_field_effect_display(9);
            }
            let cues = p.observe(g.world(), g.assets(), tick, running()).unwrap();
            if armed {
                assert!(cues.contains(&Cue::Effect(46)));
            }
            let view = deliver(&Snapshot::new(tick, 0, p.view().clone()).unwrap()).view;
            s.sync(g.assets(), &view, tick).unwrap();
            let u = &s.world().units()[0];
            assert_eq!(u.combat.body_hidden, armed);
            assert_eq!(u.combat.effect.armed(), armed);
            g.clear_transients();
        }
        let (ids, intent) = s.secondary(g.assets(), true).unwrap();
        assert_eq!(intent, Intent::FinishSpecial);
        assert!(issue(&mut g, &p, ids, intent).accepted);
        let mut w = g.world().clone();
        w.tick_special_effect(g.assets(), id, 1).unwrap();
        if kind == 17 {
            assert!(w
                .seat_feedback(House::Atreides)
                .any(|c| c == Cue::Effect(20)));
            assert!(w.map.at(c).building.is_some());
        } else {
            assert_eq!(w.unit(id).unwrap().order, Order::from_id(10).unwrap());
        }
    }
}

#[test]
fn mixed_group_uses_individual_orders_and_reports_partial_rejection() {
    let mut a = crate::test_fixtures::assets();
    let mut g = host(&mut a);
    let mut w = g.world().clone();
    let c = w.unit(UnitId(0)).unwrap().cell().unwrap();
    let next = Cell { x: c.x + 1, ..c };
    let tank = w
        .create_positioned_ground(
            g.assets(),
            House::Atreides,
            FieldKind::from_id(9).unwrap(),
            next,
            Heading::from_byte(0),
            allocation::FieldPresence::Deployed,
            &mut GameRandom::new([2; 3]),
        )
        .unwrap()
        .unwrap();
    let spice = Cell { y: c.y + 1, ..c };
    w.map.at_mut(spice).ground = (0..256)
        .find(|&i| g.assets().battlefield.terrain_class(i, 0) == Some(8))
        .unwrap();
    w.map.at_mut(spice).overlay = 0;
    *g.simulation.world_mut().unwrap() = w;
    let p = projection(g.assets(), g.world(), 0);
    let mut s = SeatScene::new(g.assets(), p.view(), 0).unwrap();
    s.rectangle((0, 0), (2048, 2048));
    let (mut ids, action) = s.click(g.assets(), p.view(), spice).unwrap();
    assert_eq!(ids.len(), 2);
    ids.push(Handle {
        kind: UNIT,
        serial: u32::MAX,
    });
    let result = issue(&mut g, &p, ids, action);
    assert_eq!(result.partial(), Some((2, 3)));
    for (id, cmd) in [(UnitId(0), 5), (tank, 1)] {
        let u = g.world().unit(id).unwrap();
        assert_eq!(u.order, Order::from_id(cmd).unwrap());
        assert_eq!(u.movement_target, Some(Target::Cell(spice)));
    }
}

#[test]
fn infantry_enters_a_capturable_enemy_yard() {
    let mut a = crate::test_fixtures::assets();
    a.catalog.buildings[8].stats.flags |= 0x80;
    a.catalog.fields[2].movement_class = 0;
    let mut g = host(&mut a);
    let w = g.simulation.world_mut().unwrap();
    let id = UnitId(0);
    w.unit_mut(id).unwrap().kind = FieldKind::from_id(2).unwrap();
    let b = BuildingId(0);
    w.buildings[0].owner = House::Ordos;
    let c = w.buildings[0].origin;
    w.unit_mut(id).unwrap().location =
        UnitLocation::Deployed(Position::center(Cell { x: c.x + 2, ..c }));
    let p = projection(g.assets(), g.world(), 0);
    let mut campaign = g.world().clone();
    campaign.skirmish = None;
    campaign.mission.house = House::Atreides;
    control::Control::default()
        .contextual_command(g.assets(), &mut campaign, id, c, None)
        .unwrap();
    let target = handle(&p, Actor::Building(b));
    let unit = handle(&p, Actor::Unit(id));
    assert!(
        issue(
            &mut g,
            &p,
            vec![unit],
            Intent::Click(c.index() as u16, Some(target))
        )
        .accepted
    );
    let u = g.world().unit(id).unwrap();
    assert_eq!(u.order, campaign.unit(id).unwrap().order);
    assert_eq!(u.movement_target, Some(Target::Building(b)));
    assert!(u.attack_target.is_none());
}

#[test]
fn production_accepts_installments_replacement_and_upgrade_cancellation() {
    let mut a = crate::test_fixtures::assets();
    let mut g = host(&mut a);
    let b = BuildingId(0);
    let mut p = projection(g.assets(), g.world(), 0);
    let yard = handle(&p, Actor::Building(b));
    let mask = p.view().entities[&yard].facility.as_ref().unwrap().products;
    let kinds: Vec<_> = (0..19)
        .filter(|k| mask & (1 << k) != 0 && g.assets().catalog.buildings[*k].stats.cost > 1)
        .collect();
    assert!(kinds.len() >= 2);
    g.simulation.world_mut().unwrap().houses[1].credits = 1;
    for &k in &kinds[..2] {
        assert!(issue(&mut g, &p, vec![yard], Intent::Produce(k as u8)).accepted);
        let job = g.world().buildings[0].construction.production.unwrap();
        assert_eq!(job.product.kind(), k);
        assert_eq!(job.paid, 0);
    }
    let mut w = g.world().clone();
    w.houses[1].credits = 0;
    let mut rng = GameRandom::new([4; 3]);
    for _ in 0..32 {
        w.building_economy_tick(g.assets(), b, &mut rng).unwrap();
        if w.buildings[0].construction.credit_blocked {
            break;
        }
    }
    assert!(w.buildings[0].construction.credit_blocked);
    w.houses[1].credits = 10000;
    w.building_economy_tick(g.assets(), b, &mut rng).unwrap();
    assert!(!w.buildings[0].construction.credit_blocked);
    w.buildings[0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 1;
    w.building_economy_tick(g.assets(), b, &mut rng).unwrap();
    assert!(w
        .seat_feedback(House::Atreides)
        .any(|cue| cue == Cue::Voice(0)));
    assert!(w.seat_feedback(House::Ordos).next().is_none());
    assert!(issue(&mut g, &p, vec![yard], Intent::Cancel).accepted);
    g.simulation.world_mut().unwrap().buildings[0]
        .construction
        .upgrade = Some(construction::Upgrade {
        remaining: 36,
        paid: 0,
        prior_choice: 0,
    });
    let cues = p.observe(g.world(), g.assets(), 1, running()).unwrap();
    assert!(cues.contains(&Cue::Effect(13)));
    let v = deliver(&Snapshot::new(1, 0, p.view().clone()).unwrap()).view;
    let mut s = SeatScene::new(g.assets(), &v, 1).unwrap();
    assert_eq!(
        s.world().buildings[0]
            .construction
            .upgrade
            .unwrap()
            .remaining,
        36
    );
    s.control.panel = Some(b);
    assert!(g
        .assets()
        .live
        .product_grid(g.assets(), s.world(), b)
        .contains(&-3));
    let (ids, action) = s.product(&v, -3).unwrap();
    assert!(issue(&mut g, &p, ids, action).accepted);
    assert!(g.world().buildings[0].construction.upgrade.is_none());
}

#[test]
fn seat_markers_match_campaign_and_clear_on_state_change() {
    let (a, w) = fixture();
    let p = projection(&a, &w, 0);
    let h = handle(&p, Actor::Building(BuildingId(0)));
    for (model, marker) in [
        (8, Marker::Ready(3)),
        (2, Marker::Ready(6)),
        (9, Marker::PowerShortage),
    ] {
        let mut v = p.view().clone();
        let entity = v.entities.get_mut(&h).unwrap();
        entity.model = model;
        let f = entity.facility.as_mut().unwrap();
        f.ready = true;
        f.cooldown = 0;
        if model == 8 {
            f.production = Some(Production {
                product: 9,
                structure: true,
                remaining: 0,
                fraction: 0,
                paused: false,
            });
        }
        v.economy.power = 0;
        v.economy.usage = 10;
        let mut s = SeatScene::new(&a, &v, 0).unwrap();
        let id = BuildingId(0);
        let image = |s: &SeatScene| s.world().published_building_indicator(id).map(|m| m.0);
        assert_eq!(image(&s), Some(marker));
        if model == 8 {
            s.click(&a, &v, w.buildings[0].origin);
        } else {
            v.economy.power = 20;
            let f = v.entities.get_mut(&h).unwrap().facility.as_mut().unwrap();
            f.cooldown = 20;
            f.ready = false;
            s.sync(&a, &v, 1).unwrap();
        }
        assert_eq!(image(&s), None);
    }
}

#[test]
fn target_blink_and_body_retirement_survive_wire_delivery() {
    let mut a = crate::test_fixtures::assets();
    let mut g = host(&mut a);
    let w = g.simulation.world_mut().unwrap();
    let id = UnitId(0);
    let enemy = UnitId(1);
    let c = w.unit(id).unwrap().cell().unwrap();
    let contact = Cell { x: c.x + 1, ..c };
    w.unit_mut(id).unwrap().kind = FieldKind::from_id(9).unwrap();
    w.unit_mut(enemy).unwrap().location = UnitLocation::Deployed(Position::center(contact));
    let mut p = projection(g.assets(), g.world(), 0);
    let h = handle(&p, Actor::Unit(enemy));
    let attacker = handle(&p, Actor::Unit(id));
    let mut stream = Stream::new(p.view()).unwrap();
    let mut guest = WorldReplica::default();
    guest.install(deliver(&stream.cut(1, 0).unwrap())).unwrap();
    guest.caught_up(p.view().identity.stream, 0, 0).unwrap();
    assert!(
        issue(
            &mut g,
            &p,
            vec![attacker],
            Intent::Click(contact.index() as u16, Some(h))
        )
        .accepted
    );
    // A remote acknowledgment must not disturb the victim's action timer.
    assert!(!g.world().unit(enemy).unwrap().combat.effect.targeted());
    for (tick, elapsed, hidden) in [(1, 7, true), (2, 1, false), (3, 1, true)] {
        let w = g.simulation.world_mut().unwrap();
        w.advance_field_effect_display(elapsed);
        assert!(!w.target_blink(House::Harkonnen, enemy));
        assert_eq!(w.target_blink(House::Atreides, enemy), tick == 1);
        if tick == 3 {
            w.unit_mut(enemy).unwrap().combat.body_hidden = true;
        }
        let cues = p.observe(g.world(), g.assets(), tick, running()).unwrap();
        if tick == 1 {
            assert!(cues.contains(&Cue::Effect(36)));
            assert!(!g
                .world()
                .seat_feedback(House::Harkonnen)
                .any(|c| c == Cue::Effect(36)));
        }
        let batch = stream
            .observe(p.view(), &cues, tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
            .unwrap();
        let raw = Batch::parse(&batch.encode()).unwrap();
        assert_eq!(guest.apply(&raw).unwrap(), cues);
        assert!(guest.apply(&raw).unwrap().is_empty());
        let scene = SeatScene::new(g.assets(), guest.view().unwrap(), tick).unwrap();
        assert_eq!(
            scene
                .world()
                .units()
                .iter()
                .find(|u| u.owner == House::Harkonnen)
                .unwrap()
                .combat
                .body_hidden,
            hidden
        );
        g.clear_transients();
    }
}

#[test]
fn witnessed_death_and_shake_are_transient_and_filtered() {
    let mut a = crate::test_fixtures::assets();
    let g = host(&mut a);
    let mut w = g.world().clone();
    let mut p = projection(g.assets(), &w, 0);
    let mut other = projection(g.assets(), &w, 2);
    let id = UnitId(0);
    let mut stream = Stream::new(p.view()).unwrap();
    let mut replay = replay::Replay::new(stream.cut(1, 0).unwrap()).unwrap();
    w.death_animation(g.assets(), id).unwrap();
    w.explosion_chain(g.assets(), id, &mut GameRandom::new([5; 3]))
        .unwrap();
    let cues = p.observe(&w, g.assets(), 1, running()).unwrap();
    assert!(cues.contains(&Cue::Effect(30)));
    assert!(cues.contains(&Cue::Shake(16)));
    replay
        .append(stream.observe(p.view(), &cues, 20).unwrap().unwrap())
        .unwrap();
    let decoded = replay::Replay::parse(&replay.encode()).unwrap();
    let mut player = decoded.player().unwrap();
    assert_eq!(player.advance(1).unwrap(), cues);
    assert!(player.advance(1).unwrap().is_empty());
    assert!(other
        .observe(&w, g.assets(), 1, running())
        .unwrap()
        .is_empty());
}

#[test]
fn blind_click_neither_classifies_hidden_spice_nor_tracks_the_occupant() {
    let mut a = crate::test_fixtures::assets();
    let mut g = host(&mut a);
    let id = UnitId(0);
    let unseen = g.world().unit(UnitId(1)).unwrap().cell().unwrap();
    let spice = (0..256)
        .find(|&i| g.assets().battlefield.terrain_class(i, 0) == Some(8))
        .unwrap();
    let tile = g.simulation.world_mut().unwrap().map.at_mut(unseen);
    tile.ground = spice;
    tile.overlay = 0;
    let p = projection(g.assets(), g.world(), 0);
    assert!(!p.view().visible(unseen.index() as u16));
    let subject = handle(&p, Actor::Unit(id));
    let click = Intent::Click(unseen.index() as u16, None);
    assert!(issue(&mut g, &p, vec![subject], click).accepted);
    let actor = g.world().unit(id).unwrap();
    assert_eq!(actor.order, Order::from_id(1).unwrap());
    assert_eq!(actor.movement_target, Some(Target::Cell(unseen)));
    let stale = Handle {
        kind: UNIT,
        serial: u32::MAX,
    };
    assert!(
        !issue(
            &mut g,
            &p,
            vec![subject],
            Intent::Click(unseen.index() as u16, Some(stale))
        )
        .accepted
    );
}

#[test]
fn panel_rejection_stays_open_and_close_sound_is_local() {
    let (a, w) = fixture();
    let p = projection(&a, &w, 0);
    let mut s = SeatScene::new(&a, p.view(), 0).unwrap();
    let id = BuildingId(0);
    s.control.panel = Some(id);
    assert!(s.product(p.view(), -4).is_none());
    assert_eq!(s.control.panel, Some(id));
    assert_eq!(s.take_sounds(), [Sound::Effect(47)]);
    assert!(s.product(p.view(), -1).is_none());
    assert!(s.control.panel.is_none());
    assert_eq!(s.take_sounds(), [Sound::Effect(38)]);
    assert!(s.take_sounds().is_empty());
}
