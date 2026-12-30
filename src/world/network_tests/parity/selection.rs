//! Exercise secondary production and friendly targets through the seat adapter.
use super::*;

#[test]
fn repeat_is_bound_to_an_idle_producers_retained_choice() {
    let mut a = crate::test_fixtures::assets();
    let mut g = host(&mut a);
    let p = projection(g.assets(), g.world(), 0);
    let yard = handle(&p, Actor::Building(BuildingId(0)));
    let choice = g.world().buildings[0].construction.choice;
    assert!(!issue(&mut g, &p, vec![yard], Intent::Repeat((choice + 1) % 19)).accepted);
    assert!(g.world().buildings[0].construction.production.is_none());
    assert!(issue(&mut g, &p, vec![yard], Intent::Repeat(choice)).accepted);
    let job = g.world().buildings[0].construction.production.unwrap();
    assert!(!issue(&mut g, &p, vec![yard], Intent::Repeat(choice)).accepted);
    assert_eq!(g.world().buildings[0].construction.production.unwrap(), job);
    assert_eq!(
        g.world()
            .sound_cues
            .iter()
            .filter(|s| **s == Sound::Effect(13))
            .count(),
        1
    );
}

#[test]
fn friendly_fire_is_explicit_and_does_not_authorize_attack() {
    let mut a = crate::test_fixtures::assets();
    a.catalog.fields[9].attack_strength = 10;
    let mut g = host(&mut a);
    let id = UnitId(0);
    let unit = g.simulation.world_mut().unwrap().unit_mut(id).unwrap();
    unit.kind = FieldKind::from_id(9).unwrap();
    unit.order = Order::Guard;
    let c = unit.cell().unwrap();
    let p = projection(g.assets(), g.world(), 0);
    let yard = handle(&p, Actor::Building(BuildingId(0)));
    let site = g.world().buildings[0].footprint[0];
    for allow in [false, true] {
        let mut s = SeatScene::new(g.assets(), p.view(), 0).unwrap();
        s.click(g.assets(), p.view(), c);
        let action = s.click_with_policy(g.assets(), p.view(), site, allow);
        assert_eq!(action.is_some(), allow);
        if let Some((ids, intent)) = action {
            assert_eq!(intent, Intent::OwnBuilding(site.index() as u16, yard));
            assert!(!issue(&mut g, &p, ids.clone(), Intent::Attack(yard)).accepted);
            assert!(issue(&mut g, &p, ids, intent).accepted);
            assert_eq!(
                g.world().unit(id).unwrap().attack_target,
                Some(Target::Building(BuildingId(0)))
            );
        }
    }
}

#[test]
fn building_scan_uses_reverse_ties_and_rejects_zero_or_hidden_scores() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.buildings[8].target_weight = 3000;
    let mut w = host(&mut assets).world().clone();
    let actor = UnitId(0);
    let a = BuildingId(1);
    let b = BuildingId(2);
    w.buildings[b.0].origin = w.buildings[a.0].origin;
    w.skirmish.as_mut().unwrap().sight.fill(2);
    let score = w.target_score(&assets, actor, Target::Building(a));
    assert!(score > 0);
    assert_eq!(w.target_score(&assets, actor, Target::Building(b)), score);
    for (first, last) in [(a, b), (b, a)] {
        w.building_relation_order = vec![first, last];
        assert_eq!(
            w.scan_combat_buildings(&assets, actor, 0),
            Some(Target::Building(first))
        );
    }
    w.skirmish.as_mut().unwrap().sight.fill(0);
    assert_eq!(w.scan_combat_buildings(&assets, actor, 0), None);
    w.skirmish.as_mut().unwrap().sight.fill(2);
    assets.world_rules.buildings[8].target_weight = 0;
    assert_eq!(w.scan_combat_buildings(&assets, actor, 0), None);
}

#[test]
fn selection_order_matches_campaign_at_one_repair_entrance_over_wire() {
    for reverse in [false, true] {
        let mut assets = crate::test_fixtures::assets();
        assets.world_rules.buildings[13].allowed_cargo = 1 << 9;
        let mut g = host(&mut assets);
        let w = g.simulation.world_mut().unwrap();
        w.buildings[0].kind = BuildingKind::from_id(13).unwrap();
        let c = w.buildings[0].origin;
        let mut actors = [UnitId(0), UnitId(3)];
        for id in actors {
            let u = w.unit_mut(id).unwrap();
            u.kind = FieldKind::from_id(9).unwrap();
            u.health = 1;
        }
        let p = projection(g.assets(), g.world(), 0);
        actors.sort_by_key(|&u| handle(&p, Actor::Unit(u)));
        if reverse {
            actors.reverse();
        }
        let ids = actors.map(|u| handle(&p, Actor::Unit(u))).to_vec();
        let port = handle(&p, Actor::Building(BuildingId(0)));
        let mut solo = g.world().clone();
        solo.skirmish = None;
        solo.mission.house = House::Atreides;
        // A reservation does not occupy the bay. Compare both link changes
        // in campaign order before simulating either vehicle's arrival.
        for u in actors {
            control::Control::default()
                .contextual_command(g.assets(), &mut solo, u, c, None)
                .unwrap();
            assert_eq!(
                solo.unit(u).unwrap().transport.link,
                Some(Target::Building(BuildingId(0)))
            );
        }
        let receipt = issue(&mut g, &p, ids, Intent::Click(c.index() as u16, Some(port)));
        assert_eq!(receipt.applied, [true, true]);
        for id in actors {
            let actual = g.world().unit(id).unwrap();
            let expected = solo.unit(id).unwrap();
            assert_eq!(actual.order, expected.order);
            assert_eq!(actual.movement_target, expected.movement_target);
            assert_eq!(actual.transport.link, expected.transport.link);
        }
        assert_eq!(g.world().unit(actors[0]).unwrap().transport.link, None);
    }
}

#[test]
fn guest_repeat_rechecks_quota_after_preview() {
    let mut assets = crate::test_fixtures::assets();
    assets.catalog.buildings[4].stats.flags |= 2;
    let mut g = host(&mut assets);
    let w = g.simulation.world_mut().unwrap();
    let b = &mut w.buildings[1];
    b.kind = BuildingKind::from_id(4).unwrap();
    b.construction.choice = 9;
    let c = b.origin;
    let owner = b.owner;
    let p = projection(g.assets(), g.world(), 1);
    let mut scene = SeatScene::new(g.assets(), p.view(), 0).unwrap();
    scene.click(g.assets(), p.view(), c);
    let (ids, intent) = scene.secondary(g.assets(), false).unwrap();
    assert_eq!(intent, Intent::Repeat(9));
    let h = &mut g.simulation.world_mut().unwrap().houses[owner.id()];
    h.quota_used = h.unit_limit;
    let rng = g.simulation.random();
    assert!(!issue(&mut g, &p, ids, intent).accepted);
    assert_eq!(g.simulation.random(), rng);
    assert!(g.world().buildings[1].construction.production.is_none());
}

#[test]
fn non_admitted_infantry_clicks_friendly_repair_bay() {
    for allow in [false, true] {
        let mut assets = crate::test_fixtures::assets();
        assets.world_rules.buildings[13].allowed_cargo = 1 << 9;
        assets.catalog.fields[2].movement_class = 0;
        let mut game = host(&mut assets);
        let w = game.simulation.world_mut().unwrap();
        w.buildings[0].kind = BuildingKind::from_id(13).unwrap();
        let bay = w.buildings[0].origin;
        let id = UnitId(0);
        let u = w.unit_mut(id).unwrap();
        u.kind = FieldKind::from_id(2).unwrap();
        u.order = Order::Guard;
        let start = u.cell().unwrap();
        let p = projection(game.assets(), game.world(), 0);
        let a = game.assets();
        let mut solo = game.world().clone();
        solo.skirmish = None;
        solo.mission.house = House::Atreides;
        let mut group = control::MouseGroup::default();
        let mut focus = control::Control::default();
        group.click(a, &mut solo, &mut focus, allow, start).unwrap();
        assert_eq!(group.members(), &[id]);
        let mut seat = SeatScene::new(a, p.view(), 0).unwrap();
        seat.click_with_policy(a, p.view(), start, allow);
        assert_eq!(seat.group.members().len(), 1);
        let forwarded = group.click(a, &mut solo, &mut focus, allow, bay).unwrap();
        let intent = seat.click_with_policy(a, p.view(), bay, allow);
        let actor = solo.unit(id).unwrap();
        assert_eq!(forwarded.is_none(), allow);
        assert_eq!(intent.is_some(), allow);
        if let Some((subjects, intent)) = intent {
            assert_eq!(
                seat.control.selection,
                Some(control::Selection::Unit(seat.group.members()[0]))
            );
            assert!(issue(&mut game, &p, subjects, intent).accepted);
            assert_eq!(actor.order, Order::AreaGuard);
            assert_eq!(actor.attack_target, Some(Target::Building(BuildingId(0))));
        } else {
            assert!(matches!(
                seat.control.selection,
                Some(control::Selection::Building(_))
            ));
            assert_eq!(actor.order, Order::Guard);
        }
        let actual = game.world().unit(id).unwrap();
        assert_eq!(actual.order, actor.order);
        assert_eq!(actual.attack_target, actor.attack_target);
        assert_eq!(actual.movement_target, actor.movement_target);
        assert_eq!(actual.motion.route, actor.motion.route);
    }
}

#[test]
fn a_previewed_product_cannot_replace_a_destroyed_producers_job() {
    for houses in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
        let mut assets = crate::test_fixtures::assets();
        let mut game = Host::new(&mut assets, room(houses, EMPTY), [7; 3]).unwrap();
        for seat in 0..3 {
            let id = BuildingId(seat);
            let p = Projection::new(
                Identity {
                    room: 5,
                    match_id: game.room().match_id,
                    seat: seat as u8,
                    stream: 10 + seat as u64,
                    setup: [42; 32],
                },
                game.room().settings(),
                game.world(),
                game.assets(),
            )
            .unwrap();
            let yard = handle(&p, Actor::Building(id));
            let site = game.world().buildings[seat].origin;
            let mut scene = SeatScene::new(game.assets(), p.view(), 0).unwrap();
            scene.click(game.assets(), p.view(), site);
            scene.click(game.assets(), p.view(), site);
            let panel = scene.control.panel.unwrap();
            let grid = scene.world().ordinary_product_grid(game.assets(), panel);
            let choice = grid.into_iter().find(|v| (0..19).contains(v)).unwrap();
            let (subjects, intent) = scene.product(p.view(), choice).unwrap();
            assert_eq!(subjects, [yard]);
            assert_eq!(intent, Intent::Produce(choice as u8));
            let before = game.world().houses.clone();
            let rng = game.simulation.random();
            game.simulation.world_mut().unwrap().buildings[seat].destroying = true;
            assert!(!issue(&mut game, &p, subjects, intent).accepted);
            assert_eq!(before, game.world().houses);
            assert_eq!(rng, game.simulation.random());
            assert!(game.world().buildings[seat]
                .construction
                .production
                .is_none());
            game.simulation.world_mut().unwrap().buildings[seat].destroying = false;
        }
    }
}
