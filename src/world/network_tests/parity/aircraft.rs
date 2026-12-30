//! Aircraft discovery and target acquisition across multiplayer and campaign play.
use super::*;

#[test]
fn zero_sight_aircraft_do_not_trace_their_route_through_fog() {
    let mut assets = crate::test_fixtures::assets();
    for k in [0, 1, 26] {
        assets.world_rules.fields[k].sight = 0;
    }
    let g = host(&mut assets);
    for k in [0, 1, 26] {
        let mut w = g.world().clone();
        for x in 26..=38 {
            let u = w.unit_mut(UnitId(0)).unwrap();
            u.kind = FieldKind::from_id(k).unwrap();
            u.location = UnitLocation::Deployed(Position::center(Cell { x, y: 32 }));
            w.refresh_sight(g.assets());
        }
        let own = projection(g.assets(), &w, 0);
        let other = projection(g.assets(), &w, 1);
        for x in 26..=38 {
            for y in 29..=35 {
                let i = Cell { x, y }.index() as u16;
                assert!(!own.view().visible(i));
                assert!(!other.view().visible(i));
            }
        }
    }
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn stock_ornithopter_flight_and_launch_match_campaign_discovery() {
    let mut assets = GameAssets::load("assets").unwrap();
    let g = host(&mut assets);
    let a = g.assets();
    let mut w = g.world().clone();
    let id = UnitId(0);
    let center = Cell { x: 32, y: 32 };
    let u = w.unit_mut(id).unwrap();
    u.kind = FieldKind::from_id(1).unwrap();
    u.location = UnitLocation::Deployed(Position::center(center));
    let owner = u.owner;
    let mut campaign = w.clone();
    campaign.skirmish = None;
    campaign.mission.house = owner;
    for c in WorldMap::radius_cells(center, 4) {
        campaign.map.at_mut(c).revealed = false;
        campaign.map.at_mut(c).overlay = a.world_rules.fog[15];
    }
    for firing in [false, true] {
        if firing {
            for world in [&mut campaign, &mut w] {
                let shot = combat::Shot {
                    origin: Position::center(center),
                    kind: FieldKind::from_id(a.catalog.fields[1].projectile.unwrap()).unwrap(),
                    owner,
                    strength: 10,
                    target: Target::Cell(Cell { x: 36, y: 32 }),
                    source: Some(Target::Unit(id)),
                    heavy_bullet: false,
                };
                world
                    .spawn_projectile(a, shot, &mut GameRandom::new([5; 3]))
                    .unwrap()
                    .unwrap();
            }
        }
        campaign.reveal_unit(a, id).unwrap();
        w.refresh_sight(a);
        let own = projection(a, &w, 0);
        let other = projection(a, &w, 1);
        assert_eq!(campaign.map.at(center).revealed, firing);
        for c in WorldMap::radius_cells(center, 4) {
            assert_eq!(
                own.view().visible(c.index() as u16),
                campaign.map.at(c).revealed
            );
            assert!(!other.view().visible(c.index() as u16));
        }
    }
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn stock_ornithopter_acquires_scouted_base() {
    let mut assets = GameAssets::load("assets").unwrap();
    let mut game = host(&mut assets);
    let mut world = game.world().clone();
    let a = game.assets();
    let owner = House::Atreides;
    let enemy = world
        .buildings()
        .iter()
        .find(|b| b.owner == House::Harkonnen && b.placed())
        .unwrap();
    let target = Target::Building(enemy.id);
    let site = enemy.origin;
    let start = world
        .buildings()
        .iter()
        .find(|b| b.owner == owner && b.placed())
        .unwrap()
        .origin;
    let id = world
        .create_transport_actor(
            a,
            owner,
            FieldKind::from_id(1).unwrap(),
            UnitLocation::Deployed(Position::center(start)),
            Heading::from_byte(0),
            &mut GameRandom::cold_start(),
        )
        .unwrap()
        .unwrap();
    // Flying directly over a hidden yard does not grant personal radar.
    let mut overflight = world.clone();
    overflight.unit_mut(id).unwrap().location = UnitLocation::Deployed(Position::center(site));
    overflight.refresh_sight(a);
    assert_eq!(overflight.target_score(a, id, target), 0);
    assert_eq!(world.target_score(a, id, target), 0);
    assert_eq!(world.scan_combat_buildings(a, id, 4), None);
    *game.simulation.world_mut().unwrap() = world;
    let launched = |world: &World| {
        world
            .units()
            .iter()
            .find(|u| u.combat.source == Some(Target::Unit(id)))
            .map(|u| (u.cell().unwrap(), u.attack_target))
    };
    for _ in 0..400 {
        assert!(game.step().unwrap());
        assert_eq!(game.world().unit(id).unwrap().attack_target, None);
        assert!(launched(game.world()).is_none());
    }
    // Scouting changes only the map knowledge. Let the original AI choose and fire.
    let mut world = game.world().clone();
    world
        .reveal_for_house(game.assets(), owner, site, 2)
        .unwrap();
    assert_eq!(
        world.scan_combat_buildings(game.assets(), id, 4),
        Some(target)
    );
    *game.simulation.world_mut().unwrap() = world;
    for _ in 0..1600 {
        assert!(game.step().unwrap());
        if let Some((origin, victim)) = launched(game.world()) {
            assert_eq!(victim, Some(target));
            let view = projection(game.assets(), game.world(), 0);
            for cell in WorldMap::radius_cells(origin, 2) {
                assert!(view.view().visible(cell.index() as u16));
            }
            return;
        }
    }
    panic!("no launch after scouting the hostile base");
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn stock_ornithopter_native_campaign() {
    let a = &GameAssets::load("assets").unwrap();
    let owner = House::Atreides;
    for (stage, score) in (2..=9).zip([150, 200, 175, 225, 175, 275, 300, 300]) {
        let mut w = World::from_assets(a, owner, stage).unwrap();
        let b = w
            .buildings()
            .iter()
            .find(|b| {
                b.owner != owner
                    && b.placed()
                    && !a.world_rules.related(owner, owner, b.owner)
                    && a.world_rules.buildings[b.kind.id()].target_weight > 0
                    && b.footprint.iter().all(|&c| !w.map.at(c).revealed)
            })
            .unwrap();
        let site = b.origin;
        let building = b.id;
        let target = Target::Building(building);
        let id = w
            .create_transport_actor(
                a,
                owner,
                FieldKind::from_id(1).unwrap(),
                UnitLocation::Deployed(Position::center(site)),
                Heading::from_byte(0),
                &mut GameRandom::cold_start(),
            )
            .unwrap()
            .unwrap();
        w.reveal_unit(a, id).unwrap();
        let before = (
            w.target_score(a, id, target),
            w.choose_combat_target(a, id, 4).unwrap(),
        );
        assert_eq!(before, (0, None), "stage {stage}");
        let mut rebuilt = w.clone();
        rebuilt.publish_rebuilt_building(building);
        assert!(!rebuilt.map.at(site).revealed);
        assert_eq!(
            rebuilt.choose_combat_target(a, id, 4).unwrap(),
            Some(target)
        );
        w.reveal_for_house(a, owner, site, 2).unwrap();
        let after = (
            w.target_score(a, id, target),
            w.choose_combat_target(a, id, 4).unwrap(),
        );
        assert_eq!(after, (score, Some(target)), "stage {stage}");
    }
}

#[test]
fn automatic_acquisition_of_rebuilt_bases_does_not_disclose_them() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.buildings[8].target_weight = 3000;
    let game = host(&mut assets);
    let a = game.assets();
    for seat in 0..3 {
        let mut w = game.world().clone();
        let id = UnitId(seat);
        let owner = w.unit(id).unwrap().owner;
        let enemy = BuildingId((seat + 1) % 3);
        let site = w.buildings[enemy.0].origin;
        let target = Target::Building(enemy);
        w.unit_mut(id).unwrap().kind = FieldKind::from_id(1).unwrap();
        assert_eq!(w.scan_combat_buildings(a, id, 4), None);
        let mut scouted = w.clone();
        scouted.reveal_for_house(a, owner, site, 2).unwrap();
        assert_eq!(
            scouted.choose_combat_target(a, id, 4).unwrap(),
            Some(target)
        );
        assert!(scouted.target_in_sight(owner, target));
        w.publish_rebuilt_building(enemy);
        assert_eq!(w.choose_combat_target(a, id, 4).unwrap(), Some(target));
        assert!(!w.target_in_sight(owner, target));
        let p = projection(a, &w, seat as u8);
        assert!(!p.view().visible(site.index() as u16));
        assert!(!p
            .view()
            .entities
            .keys()
            .any(|&h| p.resolve(h) == Some(Actor::Building(enemy))));
        w.reveal_for_house(a, owner, site, 2).unwrap();
        assert!(w.target_in_sight(owner, target));
        assert_eq!(w.choose_combat_target(a, id, 4).unwrap(), Some(target));
    }
}
