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
