//! Production, capacity and delivery parity tests.
use super::*;

fn build_structure(
    w: &mut World,
    a: &GameAssets,
    yard: BuildingId,
    k: BuildingKind,
    rng: &mut GameRandom,
) -> BuildingId {
    let owner = w.buildings[yard.0].owner;
    assert!(w
        .request_production(a, yard, construction::Product::Structure(k), rng)
        .unwrap());
    w.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 0;
    let site = WorldMap::radius_cells(w.buildings[yard.0].origin, 8)
        .find(|&c| w.placement(a, owner, k, c).valid)
        .unwrap();
    w.place_produced(a, yard, site).unwrap();
    w.map.at(site).building.unwrap()
}

#[test]
fn multiplayer_factory_defaults_and_upgrades_match_the_campaign_for_every_house() {
    let mut assets = crate::test_fixtures::assets();
    let g = host(&mut assets);
    let a = g.assets();
    for seat in 0..3 {
        for kind in [3, 5, 7, 10] {
            let mut w = g.world().clone();
            let yard = BuildingId(seat);
            let owner = w.buildings[seat].owner;
            w.houses[owner.id()].credits = 100000;
            let mut campaign = w.clone();
            campaign.skirmish = None;
            campaign.mission.house = owner;
            campaign.mission.map_id = 1;
            let mut rng = GameRandom::new([5; 3]);
            let mut local_rng = rng;
            let k = BuildingKind::from_id(kind).unwrap();
            let id = build_structure(&mut w, a, yard, k, &mut rng);
            let local = build_structure(&mut campaign, a, yard, k, &mut local_rng);
            for outpost in [false, true] {
                if outpost {
                    let radar = BuildingKind::from_id(18).unwrap();
                    build_structure(&mut w, a, yard, radar, &mut rng);
                    build_structure(&mut campaign, a, yard, radar, &mut local_rng);
                }
                let b = w.building(id).unwrap();
                let expected = campaign.building(local).unwrap();
                assert_eq!(b.kind, expected.kind);
                assert_eq!(
                    b.construction.upgrade_level,
                    expected.construction.upgrade_level
                );
                assert_eq!(
                    w.ordinary_product_grid(a, id),
                    campaign.ordinary_product_grid(a, local)
                );
                if kind == 3 {
                    assert_eq!(b.kind.id(), 4);
                    assert_eq!(w.production_mask(a, id).unwrap() & (1 << 10) != 0, outpost);
                }
            }
        }
    }
}

#[test]
fn projected_yard_upgrade_requires_live_infrastructure_for_each_house() {
    let mut a = crate::test_fixtures::assets();
    a.world_rules.buildings[8].upgrade_levels = [1, 0, 0];
    // Keep room for the upgrade card in the fifteen-slot campaign grid.
    for k in [2, 5, 11, 13] {
        a.catalog.buildings[k].stats.minimum_technology = 99;
    }
    a.catalog.buildings[16].stats.prerequisites = 1 << 9;
    let mut g = host(&mut a);
    for seat in 0..3 {
        let id = BuildingId(seat);
        let mut w = g.world().clone();
        let owner = w.buildings[seat].owner;
        w.houses[owner.id()].credits = 100000;
        let mut rng = GameRandom::new([5; 3]);
        // Exercise the ordinary upgrade path on a yard without the late-stage bonus.
        w.buildings[seat].construction.upgrade_level = 0;
        assert!(!w.can_upgrade_building(g.assets(), id));
        let outpost = build_structure(
            &mut w,
            g.assets(),
            id,
            BuildingKind::from_id(18).unwrap(),
            &mut rng,
        );
        assert!(!w.can_upgrade_building(g.assets(), id));
        build_structure(
            &mut w,
            g.assets(),
            id,
            BuildingKind::from_id(9).unwrap(),
            &mut rng,
        );
        *g.simulation.world_mut().unwrap() = w;
        let p = projection(g.assets(), g.world(), seat as u8);
        let mut scene = SeatScene::new(g.assets(), p.view(), 0).unwrap();
        let c = g.world().building(id).unwrap().origin;
        scene.click(g.assets(), p.view(), c);
        scene.click(g.assets(), p.view(), c);
        let local = scene.control.panel.unwrap();
        assert!(scene
            .world()
            .ordinary_product_grid(g.assets(), local)
            .contains(&19));
        let (actors, intent) = scene.product(p.view(), 19).unwrap();
        assert_eq!(intent, Intent::Upgrade);
        let ready = g.world().clone();
        // A live campaign on the same map must ignore the retained HUD latch.
        let mut solo = ready.clone();
        solo.skirmish = None;
        solo.buildings[seat].construction.upgrade_available = false;
        assert_eq!(solo.panel_upgrade_product(g.assets(), id), Some(16));
        let mut lost = ready.clone();
        lost.demolish_building(g.assets(), outpost).unwrap();
        *g.simulation.world_mut().unwrap() = lost;
        let updated = projection(g.assets(), g.world(), seat as u8);
        let yard = handle(&updated, Actor::Building(id));
        assert!(
            !updated.view().entities[&yard]
                .facility
                .as_ref()
                .unwrap()
                .upgradable
        );
        scene.sync(g.assets(), updated.view(), 1).unwrap();
        assert_eq!(scene.world().panel_upgrade_product(g.assets(), local), None);
        assert!(!issue(&mut g, &p, actors.clone(), Intent::Upgrade).accepted);
        *g.simulation.world_mut().unwrap() = ready;
        assert!(issue(&mut g, &p, actors, intent).accepted);
        assert!(g
            .world()
            .building(id)
            .unwrap()
            .construction
            .upgrade
            .is_some());
    }
}

#[test]
fn construction_clears_the_entire_guest_footprint_and_concrete_edges() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.buildings[3].sight = 0;
    assets.world_rules.placement_neighbors.fill(1);
    assets.battlefield.classes[43] = 4;
    let game = host(&mut assets);
    let a = game.assets();
    let owner = House::Harkonnen;
    for product in [0, 1, 3] {
        let mut w = game.world().clone();
        let kind = BuildingKind::from_id(product).unwrap();
        for c in WorldMap::radius_cells(w.buildings[1].origin, 8) {
            if !w.map.at(c).has_registered_object() {
                w.map.at_mut(c).ground = 43;
            }
        }
        let origin = WorldMap::radius_cells(w.buildings[1].origin, 8)
            .find(|&c| w.placement(a, owner, kind, c).valid)
            .unwrap();
        w.skirmish.as_mut().unwrap().sight.fill(0);
        w.construct(a, owner, kind, origin).unwrap();
        let guest = projection(a, &w, 1);
        let opponent = projection(a, &w, 0);
        let scene = SeatScene::new(a, guest.view(), 0).unwrap();
        let footprint = if kind.is_terrain() {
            let shape = &a.battlefield.animations.footprints
                [a.catalog.buildings[product as usize].footprint_id as usize];
            let painted: Vec<_> = cells(origin, shape)
                .unwrap()
                .into_iter()
                .filter(|&c| w.map.at(c).ground == a.world_rules.concrete)
                .collect();
            assert!(!painted.is_empty());
            painted
        } else {
            w.building(w.map.building_at(origin).unwrap())
                .unwrap()
                .footprint
                .clone()
        };
        for c in footprint {
            assert_eq!(
                scene.world().map.shroud_mask(c, false),
                0,
                "product {product} at {c:?}"
            );
            assert!(!opponent.view().visible(c.index() as u16));
        }
    }
}

#[test]
fn palace_infantry_explores_for_atreides_as_it_moves() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.fields[3].sight = 1;
    let game = host(&mut assets);
    let a = game.assets();
    let mut w = game.world().clone();
    let id = UnitId(0);
    let u = w.unit_mut(id).unwrap();
    u.owner = House::Fremen;
    u.kind = FieldKind::from_id(3).unwrap();
    let mut path = vec![];
    for x in 28..34 {
        let c = Cell { x, y: 32 };
        w.unit_mut(id).unwrap().location = UnitLocation::Deployed(Position::center(c));
        w.refresh_sight(a);
        path.push(Cell { x: x + 1, ..c }.index() as u16);
        let ally = projection(a, &w, 0);
        let enemy = projection(a, &w, 1);
        assert!(path
            .iter()
            .all(|&i| ally.view().visible(i) && !enemy.view().visible(i)));
    }
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn stock_guest_starport_rejects_orders_during_unloading_and_departs() {
    let mut assets = GameAssets::load("assets").unwrap();
    let mut g = host(&mut assets);
    let owner = House::Harkonnen;
    let mut w = g.world().clone();
    let a = g.assets();
    let kind = BuildingKind::from_id(11).unwrap();
    let origin = WorldMap::radius_cells(w.buildings[1].origin, 10)
        .find(|&c| w.placement(a, owner, kind, c).valid)
        .unwrap();
    w.construct(a, owner, kind, origin).unwrap();
    let port = w.map.building_at(origin).unwrap();
    *g.simulation.world_mut().unwrap() = w;
    let buy = |g: &mut Host<'_>, count| {
        let p = projection(g.assets(), g.world(), 1);
        let h = handle(&p, Actor::Building(port));
        issue(
            g,
            &p,
            vec![h],
            Intent::Purchase {
                revision: p.view().market.revision,
                items: vec![(9, count)],
            },
        )
        .accepted
    };
    assert!(buy(&mut g, 1));
    g.step().unwrap();
    let timer = g.world().starport.delivery_timer[owner.id()];
    assert!(buy(&mut g, 1));
    assert_eq!(g.world().starport.delivery_timer[owner.id()], timer);
    let chain = g.world().starport.pending[owner.id()].clone();
    assert_eq!(chain.len(), 2);
    let p = projection(g.assets(), g.world(), 1);
    let mut scene = SeatScene::new(g.assets(), p.view(), g.tick()).unwrap();
    assert!(scene.world().starport.projected_pending);
    assert_eq!(scene.world().starport.delivery_timer[owner.id()], timer);
    let mut landed = false;
    for _ in 0..4000 {
        g.step().unwrap();
        if !landed && g.world().buildings[port.0].access.occupant.is_some() {
            landed = true;
            let p = projection(g.assets(), g.world(), 1);
            scene.sync(g.assets(), p.view(), g.tick()).unwrap();
            assert!(!scene.world().starport.projected_pending);
            let local = scene.world().map.building_at(origin).unwrap();
            scene.control.panel = Some(local);
            assert!(scene.product(p.view(), 9).is_none());
            assert_eq!(scene.control.panel, Some(local));
            assert_eq!(scene.take_sounds(), [Sound::Effect(47)]);
            let credits = g.world().houses[owner.id()].credits;
            assert!(!buy(&mut g, 1));
            assert_eq!(g.world().houses[owner.id()].credits, credits);
        }
        if landed && g.world().market_frigate(owner).is_none() {
            assert!(chain
                .iter()
                .all(|&id| g.world().unit(id).unwrap().cell().is_some()));
            assert!(buy(&mut g, 1));
            return;
        }
    }
    panic!("Starport delivery did not complete");
}

#[test]
fn pending_order_does_not_delay_another_houses_frigate() {
    let mut assets = crate::test_fixtures::assets();
    let game = host(&mut assets);
    let a = game.assets();
    let mut w = game.world().clone();
    let mut rng = GameRandom::new([5; 3]);
    let order = [(FieldKind::from_id(9).unwrap(), 1, 1)];
    for seat in 0..2 {
        w.buildings[seat].kind = BuildingKind::from_id(11).unwrap();
        assert_eq!(
            w.starport_order_batch(a, BuildingId(seat), &order, &mut rng)
                .unwrap(),
            1
        );
    }
    let owner = House::Harkonnen;
    w.starport.delivery_timer[owner.id()] = 1;
    let viewport = scripts::Viewport {
        origin: Cell { x: 1, y: 1 },
    };
    assert!(w.starport_house_tick(a, owner, viewport, &mut rng).unwrap());
    let ship = w.market_frigate(owner).unwrap();
    assert!(w.starport_accepts_orders(&w.buildings[0]));
    assert!(!w.starport_accepts_orders(&w.buildings[1]));
    let port = BuildingId(1);
    assert!(w.unload_starport_chain(a, ship, port).unwrap());
    assert!(w.frigate_blocked(w.unit(ship).unwrap()));
    assert!(w.deliver_produced(a, port, &mut rng).unwrap().is_some());
    assert_eq!(w.starport.pending[House::Atreides.id()].len(), 1);
    assert!(!w.frigate_blocked(w.unit(ship).unwrap()));
}

#[test]
fn friendly_facility_orders_match_campaign_and_reject_incompatible_units() {
    for seat in [0, 1] {
        for (kind, facility) in [(16, 12), (9, 13)] {
            let mut assets = crate::test_fixtures::assets();
            assets.world_rules.buildings[facility].allowed_cargo = 1 << kind;
            let mut g = host(&mut assets);
            let w = g.simulation.world_mut().unwrap();
            let port = BuildingId(seat);
            let unit = UnitId(seat);
            let other = UnitId(seat + 3);
            let owner = w.buildings[seat].owner;
            let c = w.buildings[seat].origin;
            w.buildings[seat].kind = BuildingKind::from_id(facility as u16).unwrap();
            let u = w.unit_mut(unit).unwrap();
            u.kind = FieldKind::from_id(kind).unwrap();
            u.health = 1;
            let start = u.cell().unwrap();
            let mut campaign = w.clone();
            campaign.skirmish = None;
            campaign.mission.house = owner;
            control::Control::default()
                .contextual_command(g.assets(), &mut campaign, unit, c, None)
                .unwrap();
            let p = projection(g.assets(), g.world(), seat as u8);
            let mut scene = SeatScene::new(g.assets(), p.view(), 0).unwrap();
            scene.click(g.assets(), p.view(), start);
            let (mut ids, intent) = scene
                .click(g.assets(), p.view(), c)
                .expect("facility order");
            ids.push(handle(&p, Actor::Unit(other)));
            let receipt = issue(&mut g, &p, ids, intent);
            assert_eq!(receipt.partial(), Some((1, 2)));
            let received = g.world().unit(unit).unwrap();
            assert_eq!(received.movement_target, Some(Target::Building(port)));
            assert_eq!(
                received.movement_target,
                campaign.unit(unit).unwrap().movement_target
            );
            assert_eq!(received.order, campaign.unit(unit).unwrap().order);
            assert_eq!(g.world().unit(other).unwrap().attack_target, None);
            let mut scene = SeatScene::new(g.assets(), p.view(), 0).unwrap();
            scene.click(
                g.assets(),
                p.view(),
                g.world().unit(other).unwrap().cell().unwrap(),
            );
            assert!(scene.click(g.assets(), p.view(), c).is_none());
            assert!(matches!(
                scene.control.selection,
                Some(control::Selection::Building(_))
            ));
        }
    }
}

#[test]
fn capacity_restrictions_reach_each_seat_even_with_hidden_units() {
    let mut assets = crate::test_fixtures::assets();
    let g = host(&mut assets);
    let a = g.assets();
    for seat in 0..3 {
        let mut w = g.world().clone();
        let owner = w.buildings[seat].owner;
        let port = BuildingId(seat);
        w.buildings[seat].kind = BuildingKind::from_id(11).unwrap();
        for full in [true, false] {
            w.houses[owner.id()].quota_used = if full { 20 } else { 3 };
            w.tick_building_indicator(a, port);
            assert_eq!(w.starport_accepts_orders(&w.buildings[seat]), !full);
            let p = projection(a, &w, seat as u8);
            let view = deliver(&Snapshot::new(1, 0, p.view().clone()).unwrap()).view;
            let scene = SeatScene::new(a, &view, 0).unwrap();
            let local = scene.world();
            assert_eq!(local.houses[owner.id()].unit_limit, 20);
            assert_eq!(
                local.houses[owner.id()].quota_used,
                w.houses[owner.id()].quota_used
            );
            assert_eq!(
                local.buildings[0].construction.restriction,
                w.buildings[seat].construction.restriction
            );
        }
    }
}

#[test]
fn full_ground_pool_blocks_guest_palace_until_a_slot_is_free() {
    let mut assets = crate::test_fixtures::assets();
    let game = Host::new(&mut assets, room([0, 1, EMPTY], EMPTY), [7; 3]).unwrap();
    let mut w = game.world().clone();
    let a = game.assets();
    let palace = BuildingId(1);
    w.buildings[1].kind = BuildingKind::from_id(2).unwrap();
    w.buildings[1].construction.palace.ready = true;
    for blocked in [true, false] {
        w.field_allocations.availability.ground_blocked = blocked;
        w.tick_building_indicator(a, palace);
        assert_eq!(w.usable_palace_charge(palace).is_none(), blocked);
        let identity = projection(a, &w, 1).view().identity.clone();
        let p = Projection::new(identity, game.room().settings(), &w, a).unwrap();
        let view = deliver(&Snapshot::new(1, 0, p.view().clone()).unwrap()).view;
        let scene = SeatScene::new(a, &view, 0).unwrap();
        let local = scene.world();
        assert_eq!(local.houses[House::Atreides.id()].unit_limit, 30);
        assert_eq!(local.usable_palace_charge(BuildingId(0)).is_none(), blocked);
    }
}

#[test]
fn attack_and_capture_sight_do_not_reach_bystanders() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.buildings[8].sight = 3;
    let g = host(&mut assets);
    let a = g.assets();
    for seat in [0, 1] {
        let mut w = g.world().clone();
        let mut rng = GameRandom::new([4; 3]);
        let victim = BuildingId(1 - seat);
        let attacker = UnitId(seat);
        let origin = w.unit(attacker).unwrap().cell().unwrap();
        w.skirmish.as_mut().unwrap().sight.fill(0);
        projectile_order(&mut w, a, attacker, Target::Building(victim), &mut rng);
        let edge = Cell {
            x: origin.x + 2,
            ..origin
        };
        assert!(projection(a, &w, (1 - seat) as u8)
            .view()
            .visible(edge.index() as u16));
        assert!(!projection(a, &w, 2).view().visible(edge.index() as u16));
        w.skirmish.as_mut().unwrap().sight.fill(0);
        w.buildings[victim.0].health = 1;
        w.unit_mut(attacker).unwrap().kind = FieldKind::from_id(2).unwrap();
        let c = w.buildings[victim.0].origin;
        w.enter_hostile_building(a, attacker, victim, &mut rng)
            .unwrap();
        let edge = Cell { x: c.x - 3, ..c };
        assert!(projection(a, &w, seat as u8)
            .view()
            .visible(edge.index() as u16));
        assert!(!projection(a, &w, 2).view().visible(edge.index() as u16));
    }
}

#[test]
fn automatic_turret_can_track_aircraft_without_disclosing_the_contact() {
    let mut assets = crate::test_fixtures::assets();
    let g = host(&mut assets);
    let a = g.assets();
    for seat in [0, 1] {
        let mut w = g.world().clone();
        let turret = BuildingId(seat);
        let origin = w.buildings[seat].origin;
        w.buildings[seat].kind = BuildingKind::from_id(16).unwrap();
        let enemy = UnitId(1 - seat);
        let u = w.unit_mut(enemy).unwrap();
        u.kind = FieldKind::from_id(1).unwrap();
        u.location = UnitLocation::Deployed(Position::center(Cell {
            x: origin.x + 5,
            ..origin
        }));
        w.skirmish.as_mut().unwrap().sight.fill(0);
        let target = Target::Unit(enemy);
        for previous in [None, Some(target)] {
            assert_eq!(
                w.defensive_target(a, turret, previous, 570).unwrap(),
                Some(target)
            );
            assert!(!w.combat_visible(w.buildings[seat].owner, target));
        }
    }
}

#[test]
fn starport_stock_refreshes_without_resetting_campaign_prices() {
    let mut assets = crate::test_fixtures::assets();
    let mut g = host(&mut assets);
    let original = g.world().current_market();
    assert_eq!(g.world().starport.price_timer, 18000);
    let mut local = g.world().clone();
    local.skirmish = None;
    local.buildings[0].kind = BuildingKind::from_id(11).unwrap();
    let mut rng = GameRandom::new([3; 3]);
    local
        .open_starport(g.assets(), BuildingId(0), &mut rng)
        .unwrap();
    for (quote, row) in original.quotes.iter().zip(&local.starport.rows) {
        assert_eq!(quote.price, row.price.max(1));
        assert_eq!(quote.stock, u16::from(row.stock));
    }
    let w = g.simulation.world_mut().unwrap();
    w.starport_stock[9] = Some(6);
    w.invalidate_market_quotes();
    let market = g.world().current_market();
    assert!(market.revision > original.revision);
    for seat in [0, 1] {
        let p = projection(g.assets(), g.world(), seat);
        let quote = p
            .view()
            .market
            .quotes
            .iter()
            .find(|q| q.product == 9)
            .unwrap();
        assert_eq!(quote.stock, 6);
        assert_eq!(
            quote.price,
            original
                .quotes
                .iter()
                .find(|q| q.product == 9)
                .unwrap()
                .price
        );
    }
    g.simulation.world_mut().unwrap().starport.price_timer = 2;
    g.step().unwrap();
    assert_eq!(g.world().starport.price_timer, 1);
    g.step().unwrap();
    assert_eq!(g.world().starport.price_timer, 18000);
    assert!(g.world().current_market().revision > market.revision);
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn stock_skirmish_yards_reach_siege_tanks_through_the_campaign_catalog() {
    let mut assets = GameAssets::load("assets").unwrap();
    let g = host(&mut assets);
    let a = g.assets();
    for seat in 0..3 {
        let mut w = g.world().clone();
        let yard = BuildingId(seat);
        let owner = w.buildings[seat].owner;
        let mut rng = GameRandom::new([5; 3]);
        w.houses[owner.id()].credits = 100000;
        for kind in [9, 12, 18, 3] {
            let grid = w.ordinary_product_grid(a, yard);
            assert!(
                grid.contains(&kind),
                "{owner:?}: expected {kind} in {grid:?}"
            );
            let id = build_structure(
                &mut w,
                a,
                yard,
                BuildingKind::from_id(kind as u16).unwrap(),
                &mut rng,
            );
            if kind == 3 {
                assert_eq!(w.buildings[id.0].kind.id(), 4);
                assert!(w.ordinary_product_grid(a, id).contains(&10));
            }
        }
    }
}

#[test]
fn port_waits_for_its_own_result_and_handles_both_poll_orders() {
    for purchase_first in [false, true] {
        let mut a = crate::test_fixtures::assets();
        let mut g = host(&mut a);
        let w = g.simulation.world_mut().unwrap();
        w.buildings[0].kind = BuildingKind::from_id(11).unwrap();
        w.starport_stock[9] = Some(2);
        let p = projection(g.assets(), g.world(), 0);
        let mut scene = SeatScene::new(g.assets(), p.view(), 0).unwrap();
        let port = BuildingId(0);
        scene.control.panel = Some(port);
        let (ids, _) = scene.product(p.view(), 9).unwrap();
        scene.pending_purchase(2, ids[0]);
        assert!(scene.product(p.view(), 9).is_none());
        assert!(scene.take_sounds().is_empty());
        let group = Receipt {
            id: 1,
            tick: 1,
            accepted: true,
            applied: vec![true, false],
        };
        let purchase = Receipt {
            id: 2,
            tick: 1,
            accepted: false,
            applied: vec![false],
        };
        let mut results = orders::Results::default();
        for receipt in if purchase_first {
            [&purchase, &group]
        } else {
            [&group, &purchase]
        } {
            results.record(receipt.clone());
        }
        let mut partial = vec![];
        for r in results.drain() {
            if !scene.complete_purchase(&r) {
                partial.extend(r.partial());
            }
        }
        assert_eq!(partial, [(1, 2)]);
        assert!(!scene.complete_purchase(&purchase));
        assert_eq!(scene.take_sounds(), [Sound::Effect(47)]);
        assert_eq!(scene.control.panel, Some(port));
        scene.pending_purchase(3, ids[0]);
        assert!(scene.complete_purchase(&Receipt {
            id: 3,
            accepted: true,
            applied: vec![true],
            ..purchase.clone()
        }));
        assert_eq!(scene.take_sounds(), [Sound::Effect(38)]);
        assert!(scene.control.panel.is_none());
        scene.control.panel = Some(port);
        scene.pending_purchase(2, ids[0]);
        scene.product(p.view(), -1);
        assert!(!scene.complete_purchase(&purchase));
        assert!(scene.control.panel.is_none());
    }
}

#[test]
fn aircraft_pool_closing_after_preview_refuses_the_entire_batch() {
    let mut a = crate::test_fixtures::assets();
    let mut g = host(&mut a);
    let w = g.simulation.world_mut().unwrap();
    w.buildings[0].kind = BuildingKind::from_id(11).unwrap();
    w.starport_stock[1] = Some(2);
    w.starport_stock[9] = Some(2);
    w.field_allocations.availability.aircraft_open = true;
    w.starport.rows = [1, 9]
        .map(|k| starport::MarketRow {
            kind: FieldKind::from_id(k).unwrap(),
            stock: 2,
            price: 1,
            ordered: 0,
        })
        .to_vec();
    let before = w.current_market();
    let credits = w.houses[1].credits;
    let p = projection(g.assets(), g.world(), 0);
    let mut scene = SeatScene::new(g.assets(), p.view(), 0).unwrap();
    scene.control.panel = Some(BuildingId(0));
    let (ids, _) = scene.product(p.view(), 1).unwrap();
    g.simulation
        .world_mut()
        .unwrap()
        .field_allocations
        .availability
        .aircraft_open = false;
    let intent = Intent::Purchase {
        revision: before.revision,
        items: vec![(1, 1), (9, 1)],
    };
    assert!(!issue(&mut g, &p, ids, intent).accepted);
    assert_eq!(g.world().current_market(), before);
    assert_eq!(g.world().houses[1].credits, credits);
    assert!(g.world().starport.pending[1].is_empty());
}

#[test]
fn fremen_observe_the_issuing_house_before_binding_a_target() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.palace_weapon[1] = palace::Weapon::Fremen;
    assets.world_rules.fremen_counts[0] = 3;
    let game = host(&mut assets);
    let mut base = game.world().clone();
    base.buildings[0].kind = BuildingKind::from_id(2).unwrap();
    let viewport = scripts::Viewport {
        origin: Cell { x: 0, y: 0 },
    };
    let enemy = base.unit(UnitId(1)).unwrap().cell().unwrap();
    let site = base.buildings[1].footprint[0];
    for c in [enemy, site, Cell { x: 27, y: 27 }, Cell { x: 0, y: 0 }] {
        let run = |visible: Option<bool>| {
            let mut w = base.clone();
            match visible {
                None => w.skirmish = None,
                Some(seen) => w
                    .skirmish
                    .as_mut()
                    .unwrap()
                    .sight
                    .fill(if seen { 2 } else { 0 }),
            }
            let mut rng = GameRandom::new([3, 2, 1]);
            assert!(w
                .palace_action(game.assets(), BuildingId(0), Some(c), viewport, &mut rng)
                .unwrap());
            let soldiers = w
                .units
                .iter()
                .filter(|u| u.owner == House::Fremen)
                .map(|u| {
                    (
                        u.cell(),
                        u.order,
                        u.movement_target,
                        u.attack_target,
                        u.health,
                    )
                })
                .collect::<Vec<_>>();
            assert!(!soldiers.is_empty());
            (soldiers, rng, w.buildings[0].construction.palace)
        };
        let local = run(None);
        let shown = run(Some(true));
        assert_eq!(local, shown, "{c:?}");
        let blind = run(Some(false));
        assert_eq!(blind.1, shown.1);
        if c.index() != 0 {
            assert!(blind.0.iter().all(|s| s.3 == Some(Target::Cell(c))));
        }
    }
}

#[test]
fn house_pass_caps_each_active_seat_under_overflow() {
    let mut assets = crate::test_fixtures::assets();
    let mut game = host(&mut assets);
    let houses = [House::Atreides, House::Harkonnen, House::Ordos];
    for h in houses {
        let state = &mut game.simulation.world_mut().unwrap().houses[h.id()];
        state.storage = 4000;
        state.credits = i32::MAX;
    }
    for _ in 0..12 {
        assert!(game.step().unwrap());
    }
    for h in houses {
        let state = &game.world().houses[h.id()];
        assert!(state.credits <= state.storage as i32 && state.credits > 0);
    }
}

#[test]
fn network_hold_resume_and_sale_remain_separate_from_cancellation() {
    for seat in 0..3 {
        let mut assets = crate::test_fixtures::assets();
        let mut g = host(&mut assets);
        let id = BuildingId(seat);
        let p = projection(g.assets(), g.world(), seat as u8);
        let yard = handle(&p, Actor::Building(id));
        let owner = g.world().buildings[seat].owner;
        let credits = g.world().houses[owner.id()].credits;
        let choice = g.world().buildings[seat].construction.choice;
        assert!(!issue(&mut g, &p, vec![yard], Intent::Hold).accepted);
        assert!(issue(&mut g, &p, vec![yard], Intent::Repeat(choice)).accepted);
        for (intent, paused) in [(Intent::Hold, true), (Intent::Resume, false)] {
            assert!(issue(&mut g, &p, vec![yard], intent.clone()).accepted);
            assert_eq!(
                g.world().buildings[seat]
                    .construction
                    .production
                    .unwrap()
                    .paused,
                paused
            );
            assert!(!issue(&mut g, &p, vec![yard], intent).accepted);
        }
        assert!(issue(&mut g, &p, vec![yard], Intent::Cancel).accepted);
        assert_eq!(g.world().houses[owner.id()].credits, credits);
        assert!(issue(&mut g, &p, vec![yard], Intent::Sell).accepted);
        let refund = i32::from(g.assets().catalog.buildings[8].stats.cost / 2);
        assert_eq!(g.world().houses[owner.id()].credits, credits + refund);
        assert!(!issue(&mut g, &p, vec![yard], Intent::Sell).accepted);
        assert_eq!(g.world().houses[owner.id()].credits, credits + refund);
    }
}

#[test]
fn refinery_uses_retained_floor_until_the_next_house_visit() {
    let mut assets = crate::test_fixtures::assets();
    let game = host(&mut assets);
    let mut world = game.world().clone();
    let port = BuildingId(0);
    let actor = UnitId(0);
    let owner = world.buildings[0].owner;
    let i = owner.id();
    world.buildings[0].kind = BuildingKind::from_id(12).unwrap();
    world.buildings[0].prepend_cargo(actor);
    let unit = world.unit_mut(actor).unwrap();
    unit.location = UnitLocation::InBuilding(port);
    unit.kind = FieldKind::from_id(16).unwrap();
    unit.spice.load = 50;
    world.houses[i].credits = 999;
    world.houses[i].storage = 500;
    world.skirmish.as_mut().unwrap().floors[i] = 1200;
    let mut rng = GameRandom::new([4; 3]);
    let seed = rng;
    let batch = world
        .refine_spice(game.assets(), port, &mut rng)
        .unwrap()
        .unwrap();
    assert_eq!(world.houses[i].credits, 999 + i32::from(batch.income));
    assert_eq!(world.skirmish.as_ref().unwrap().floors[i], 1200);
    world.houses[i].storage = 1500;
    world.cap_house_credits(owner);
    assert_eq!(world.skirmish.as_ref().unwrap().floors[i], 0);
    world.houses[i].storage = 500;
    world
        .refine_spice(game.assets(), port, &mut rng)
        .unwrap()
        .unwrap();
    assert_eq!(world.houses[i].credits, 500);
    world.cap_house_credits(owner);
    assert_eq!(world.skirmish.as_ref().unwrap().floors[i], 1000);
    assert_eq!(rng, seed);
}

#[test]
fn host_spawn_and_witness_delivery_ignore_camera_and_later_sight_changes() {
    let mut assets = crate::test_fixtures::assets();
    let game = host(&mut assets);
    let run = |origin| {
        let mut w = game.world().clone();
        let mut rng = GameRandom::new([25, 3, 7]);
        let cosmetic = w.skirmish.as_ref().unwrap().cosmetic;
        let view = scripts::Viewport { origin };
        let spawn = w.fremen_spawn_origin(view, &mut rng).unwrap();
        let carrier = w
            .spawn_transport(
                game.assets(),
                House::Atreides,
                FieldKind::from_id(0).unwrap(),
                None,
                view,
                &mut rng,
            )
            .unwrap()
            .unwrap();
        let cells = w.buildings[0].footprint.clone();
        let net = w.skirmish.as_mut().unwrap();
        net.feedback.clear();
        net.sight.fill(0);
        for c in &cells {
            net.sight[c.index()] = 3;
        }
        w.witness_voice(House::Atreides, &cells, 21);
        w.skirmish.as_mut().unwrap().sight.fill(4);
        assert_eq!(
            w.seat_feedback(House::Harkonnen).collect::<Vec<_>>(),
            [Cue::Voice(21)]
        );
        assert_eq!(w.seat_feedback(House::Atreides).count(), 0);
        assert_eq!(w.seat_feedback(House::Ordos).count(), 0);
        assert_eq!(w.skirmish.as_ref().unwrap().cosmetic, cosmetic);
        (spawn, w.unit(carrier).unwrap().position(), rng)
    };
    assert_eq!(run(Cell { x: 1, y: 1 }), run(Cell { x: 51, y: 54 }));
}
