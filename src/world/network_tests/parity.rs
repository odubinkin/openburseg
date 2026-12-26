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
            let yard = w.map.at(c).building.unwrap();
            assert_eq!(w.building(yard).unwrap().construction.upgrade_level, 1);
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
    w.unit_mut(UnitId(0)).unwrap().kind = FieldKind::from_id(16).unwrap();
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
    let x = i32::from(c.x) * 32;
    s.rectangle((x, 0), (x + 63, 2048));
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

#[test]
fn second_refinery_dispatches_its_own_harvester_for_host_and_guest() {
    for seat in [0, 1] {
        let mut assets = crate::test_fixtures::assets();
        let mut game = host(&mut assets);
        let mut w = game.world().clone();
        let a = game.assets();
        let owner = House::ALL[game.room().houses[seat] as usize];
        let yard = w
            .buildings()
            .iter()
            .find(|b| b.owner == owner && b.kind.id() == 8)
            .unwrap()
            .id;
        let refinery = BuildingKind::from_id(12).unwrap();
        let origin = w.building(yard).unwrap().origin;
        let site = WorldMap::radius_cells(origin, 8)
            .find(|&c| w.placement(a, owner, refinery, c).valid)
            .unwrap();
        w.construct(a, owner, refinery, site).unwrap();
        let original = w.units().iter().find(|u| u.owner == owner).unwrap().id;
        w.unit_mut(original).unwrap().kind = FieldKind::from_id(16).unwrap();
        let mut rng = GameRandom::new([5; 3]);
        assert!(w
            .request_production(
                a,
                yard,
                construction::Product::Structure(refinery),
                &mut rng
            )
            .unwrap());
        w.buildings[yard.0]
            .construction
            .production
            .as_mut()
            .unwrap()
            .remaining = 1;
        w.building_economy_tick(a, yard, &mut rng).unwrap();
        let site = (0..4096)
            .map(|i| Cell {
                x: (i % 64) as u8,
                y: (i / 64) as u8,
            })
            .find(|&c| w.placement(a, owner, refinery, c).valid)
            .unwrap();
        let mut p = projection(a, &w, seat as u8);
        let h = handle(&p, Actor::Building(yard));
        *game.simulation.world_mut().unwrap() = w;
        let place = Intent::Place(site.index() as u16);
        assert!(issue(&mut game, &p, vec![h], place.clone()).accepted);
        assert!(!issue(&mut game, &p, vec![h], place).accepted);
        let a = game.assets();
        let mut w = game.world().clone();
        let new_refinery = w.map.at(site).building.unwrap();
        assert_eq!(
            w.buildings()
                .iter()
                .filter(|b| b.owner == owner && b.kind == refinery && b.placed())
                .count(),
            2
        );
        let mut harvesters = w
            .units()
            .iter()
            .filter(|u| u.owner == owner && u.kind.id() == 16 && u.allocated() && u.id != original);
        let payload = harvesters.next().unwrap();
        assert!(harvesters.next().is_none());
        assert_eq!(payload.home, Some(Target::Building(new_refinery)));
        let cargo = payload.id;
        let UnitLocation::InCarrier(carrier) = payload.location else {
            panic!("expected a carryall")
        };
        let entrance = Cell {
            x: site.x + 2,
            y: site.y + 1,
        };
        assert_eq!(w.unit(carrier).unwrap().owner, owner);
        assert_eq!(
            w.unit(carrier).unwrap().movement_target,
            Some(Target::Cell(entrance))
        );
        p.observe(&w, a, 1, running()).unwrap();
        let contact = handle(&p, Actor::Unit(cargo));
        assert!(p.view().entities[&contact].transported);
        // Synthetic programs do not fly the route. Exercise the real arrival callback.
        w.unit_mut(carrier).unwrap().location = UnitLocation::Deployed(Position::center(entrance));
        assert!(w
            .unload_carrier_for_unit(a, carrier, Some(&mut rng))
            .unwrap());
        w.refresh_sight(a);
        let cues = p.observe(&w, a, 2, running()).unwrap();
        assert!(cues.contains(&Cue::Effect(24)));
        let v = deliver(&Snapshot::new(1, 0, p.view().clone()).unwrap()).view;
        assert!(!v.entities[&contact].transported);
        let scene = SeatScene::new(a, &v, 2).unwrap();
        assert_eq!(
            scene
                .world()
                .units()
                .iter()
                .filter(|u| u.owner == owner && u.kind.id() == 16)
                .count(),
            2
        );
        use crate::emc::{CallbackRequest, Module, Vm};
        w.receive_refinery_payload(a, cargo, new_refinery).unwrap();
        let reply = w
            .building_callback_with_words(
                a,
                new_refinery,
                CallbackRequest {
                    module: Module::Build,
                    slot: 7,
                },
                &Vm::inactive(Module::Build),
                &mut rng,
                crate::world::host::OperandWords::Entity,
                None,
            )
            .unwrap()
            .unwrap();
        assert_eq!(reply.reply.value, 1);
        let voice = Cue::Voice(0x44 + owner.id() as i16);
        assert!(p.observe(&w, a, 3, running()).unwrap().contains(&voice));
        for other in House::ALL.into_iter().filter(|&h| h != owner) {
            assert!(!w
                .seat_feedback(other)
                .any(|c| c == voice || c == Cue::Effect(24)));
        }
    }
}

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
#[ignore = "requires extracted stock assets"]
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
fn losing_the_only_scout_preserves_live_targets_until_they_leave_explored_ground() {
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.fields[9].sight = 3;
    let mut game = host(&mut assets);
    let a = game.assets();
    let mut w = game.world().clone();
    let scout = UnitId(0);
    let base = w.unit(scout).unwrap().cell().unwrap();
    let enemies = [UnitId(1), UnitId(2)];
    let center = Cell { x: 32, y: 32 };
    let mut p = projection(a, &w, 0);
    assert!(!p.view().visible(center.index() as u16));
    let mut at = |id, x| {
        let u = w.unit_mut(id).unwrap();
        u.kind = FieldKind::from_id(9).unwrap();
        u.location = UnitLocation::Deployed(Position::center(Cell { x, ..center }));
    };
    at(scout, 32);
    at(enemies[0], 31);
    at(enemies[1], 33);
    w.refresh_sight(a);
    p.observe(&w, a, 1, running()).unwrap();
    let contacts = enemies.map(|id| handle(&p, Actor::Unit(id)));
    let mut stream = Stream::new(p.view()).unwrap();
    let mut guest = WorldReplica::default();
    guest.install(deliver(&stream.cut(1, 20).unwrap())).unwrap();
    guest.caught_up(p.view().identity.stream, 0, 1).unwrap();
    w.death_animation(a, scout).unwrap();
    w.release_unit(a, scout).unwrap();
    for (tick, x) in [(2, 31), (3, 30), (4, 23)] {
        let c = Cell { x, ..center };
        w.unit_mut(enemies[0]).unwrap().location = UnitLocation::Deployed(Position::center(c));
        w.refresh_sight(a);
        let cues = p.observe(&w, a, tick, running()).unwrap();
        let batch = stream
            .observe(p.view(), &cues, tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
            .unwrap();
        guest
            .apply(&Batch::parse(&batch.encode()).unwrap())
            .unwrap();
        let view = guest.view().unwrap();
        assert!(view.visible(center.index() as u16));
        assert_eq!(view.entities.contains_key(&contacts[0]), tick < 4);
        assert!(view.entities.contains_key(&contacts[1]));
        assert_eq!(
            w.combat_visible(House::Atreides, Target::Unit(enemies[0])),
            tick < 4
        );
        let fresh = projection(a, &w, 0);
        assert_eq!(fresh.view().visible(c.index() as u16), tick < 4);
        if tick < 4 {
            assert_eq!(
                view.entities[&contacts[0]]
                    .pose
                    .as_ref()
                    .unwrap()
                    .sample(tick)
                    .0,
                Position::center(c).x
            );
            let scene = SeatScene::new(a, view, tick).unwrap();
            assert_eq!(scene.world().units().len(), 4);
        } else {
            assert!(p.resolve(contacts[0]).is_none());
            assert!(!view.cells.contains_key(&(c.index() as u16)));
        }
    }

    // Send a new order from the base after the scout is gone. Only the
    // opponent still on explored ground should resolve as a live target.
    let tank = w
        .create_positioned_ground(
            a,
            House::Atreides,
            FieldKind::from_id(9).unwrap(),
            Cell {
                x: base.x + 1,
                ..base
            },
            Heading::from_byte(0),
            allocation::FieldPresence::Deployed,
            &mut GameRandom::new([2; 3]),
        )
        .unwrap()
        .unwrap();
    w.refresh_sight(a);
    p.observe(&w, a, 5, running()).unwrap();
    let subject = handle(&p, Actor::Unit(tank));
    *game.simulation.world_mut().unwrap() = w;
    for (i, x) in [(0, 23), (1, 33)] {
        let action = Intent::Click(Cell { x, ..center }.index() as u16, Some(contacts[i]));
        assert_eq!(issue(&mut game, &p, vec![subject], action).accepted, i == 1);
    }
    assert_eq!(
        game.world().unit(tank).unwrap().attack_target,
        Some(Target::Unit(enemies[1]))
    );
}

#[test]
fn manual_combat_orders_follow_house_across_seat_swaps() {
    for houses in [[1, 0, 2], [0, 1, 2]] {
        let mut assets = crate::test_fixtures::assets();
        assets.world_rules.fields[20].player_order = Order::Guard as u16;
        assets.world_rules.fields[20].ai_order = Order::Hunt as u16;
        assets.catalog.fields[7].movement_class = 0;
        let g = Host::new(&mut assets, room(houses, EMPTY), [7; 3]).unwrap();
        let a = g.assets();
        for seat in 0..2 {
            let mut w = g.world().clone();
            let mut rng = GameRandom::new([5; 3]);
            let id = UnitId(seat);
            let enemy = UnitId(1 - seat);
            let owner = w.unit(id).unwrap().owner;
            assert_eq!(owner.id(), houses[seat] as usize);
            let pos = w.unit(id).unwrap().position().unwrap();
            w.unit_mut(enemy).unwrap().kind = FieldKind::from_id(7).unwrap();
            let victim = w.unit_mut(id).unwrap();
            victim.order = Order::Guard;
            victim.movement_target = None;
            let hp = victim.health;
            w.impact(a, 2, pos, 1, Some(Target::Unit(enemy)), &mut rng)
                .unwrap();
            let victim = w.unit(id).unwrap();
            assert_eq!(victim.health, hp - 1);
            assert_eq!(victim.movement_target, None);
            assert_eq!(victim.order, Order::Guard);

            let goal = Target::Cell(Cell { x: 36, y: 32 });
            assert_eq!(
                projectile_order(&mut w, a, id, goal, &mut rng),
                Order::Guard
            );

            let actor = w.unit_mut(id).unwrap();
            actor.kind = FieldKind::from_id(9).unwrap();
            actor.location = UnitLocation::Deployed(Position::center(Cell { x: 32, y: 32 }));
            actor.order = Order::Move;
            actor.attack_target = Some(goal);
            actor.movement_target = Some(goal);
            for x in 31..=33 {
                for y in 31..=33 {
                    let tile = w.map.at_mut(Cell { x, y });
                    tile.ground = 100;
                    tile.overlay = 0;
                }
            }
            let result = w.route_unit(a, id, Some(goal), &mut rng).unwrap();
            assert_eq!(result.progress, live::RouteProgress::NoPath);
            let actor = w.unit(id).unwrap();
            assert_eq!(actor.attack_target, None);
            assert_eq!(actor.order, Order::AreaGuard);
        }
    }
}

#[test]
fn base_voices_follow_the_owner_and_only_visible_losses_reach_opponents() {
    let mut assets = crate::test_fixtures::assets();
    let g = host(&mut assets);
    let a = g.assets();
    for (seat, owner, voice) in [
        (0, House::Atreides, 23),
        (1, House::Harkonnen, 22),
        (2, House::Ordos, 24),
    ] {
        let mut w = g.world().clone();
        let b = w
            .buildings()
            .iter()
            .find(|b| b.owner == owner && b.kind.id() == 8)
            .unwrap()
            .clone();
        let mut mine = projection(a, &w, seat);
        let observer = (seat + 1) % 3;
        let mut witness = projection(a, &w, observer);
        let mut hidden = projection(a, &w, (seat + 2) % 3);
        let mask = 1 << g.room().houses[observer as usize];
        for c in b.footprint.iter().rev().take(2) {
            w.skirmish.as_mut().unwrap().sight[c.index()] |= mask;
        }
        let mut rng = GameRandom::new([5; 3]);
        w.impact(a, 2, Position::center(b.origin), 1, None, &mut rng)
            .unwrap();
        assert_eq!(w.houses[owner.id()].attack_warning, 8);
        w.react_to_building_attack(a, owner).unwrap();
        assert_eq!(
            mine.observe(&w, a, 1, running())
                .unwrap()
                .iter()
                .filter(|&&c| c == Cue::Voice(48))
                .count(),
            1
        );
        w.skirmish.as_mut().unwrap().feedback.clear();
        w.houses[owner.id()].attack_warning = 0;
        w.react_to_building_attack(a, owner).unwrap();
        assert!(w.damage_building(a, b.id, b.health).unwrap());
        let cues = mine.observe(&w, a, 2, running()).unwrap();
        assert!(cues.contains(&Cue::Voice(48)));
        assert!(cues.contains(&Cue::Voice(voice)));
        assert!(!cues.contains(&Cue::Voice(21)));
        assert_eq!(
            witness.observe(&w, a, 2, running()).unwrap(),
            vec![Cue::Voice(21)]
        );
        assert!(hidden.observe(&w, a, 2, running()).unwrap().is_empty());
    }
}

#[test]
fn contact_voice_requires_new_hostile_sight_and_respects_cooldown() {
    let mut assets = crate::test_fixtures::assets();
    assets.catalog.fields[9].movement_flags |= 0x8000;
    let g = host(&mut assets);
    let a = g.assets();
    for seat in [0, 1] {
        let mut w = g.world().clone();
        let owner = w.unit(UnitId(seat)).unwrap().owner;
        let mut p = projection(a, &w, seat as u8);
        let id = UnitId(1 - seat);
        let here = w.unit(UnitId(seat)).unwrap().position().unwrap();
        let far = Position::center(Cell { x: 32, y: 32 });
        let enemy = w.unit(id).unwrap().owner;
        let mut check = |w: &mut World, tick, at, house, expected| {
            let u = w.unit_mut(id).unwrap();
            u.kind = FieldKind::from_id(9).unwrap();
            u.location = UnitLocation::Deployed(at);
            u.owner = house;
            w.skirmish.as_mut().unwrap().feedback.clear();
            w.refresh_sight(a);
            let cues = p.observe(w, a, tick, running()).unwrap();
            assert_eq!(
                cues.contains(&Cue::Voice(1)),
                expected,
                "seat {seat}, tick {tick}"
            );
        };
        check(&mut w, 1, far, enemy, false);
        if owner == House::Atreides {
            check(&mut w, 2, here, House::Fremen, false);
        }
        check(&mut w, 3, here, enemy, true);
        check(&mut w, 4, far, enemy, false);
        check(&mut w, 5, here, enemy, false);
        w.houses[owner.id()].contact_warning = 0;
        check(&mut w, 6, here, enemy, false);
        check(&mut w, 7, far, enemy, false);
        check(&mut w, 8, here, enemy, true);
    }
}

fn projectile_order(
    w: &mut World,
    a: &GameAssets,
    id: UnitId,
    target: Target,
    rng: &mut GameRandom,
) -> Order {
    let unit = w.unit(id).unwrap();
    let shot = combat::Shot {
        origin: unit.position().unwrap(),
        kind: FieldKind::from_id(20).unwrap(),
        owner: unit.owner,
        strength: 10,
        target,
        source: Some(Target::Unit(id)),
        heavy_bullet: false,
    };
    let launched = w.spawn_projectile(a, shot, rng).unwrap().unwrap();
    w.unit(launched).unwrap().order
}

#[test]
fn campaign_keeps_distinct_projectile_orders_and_local_warnings() {
    let (mut a, mut w) = fixture();
    a.world_rules.fields[20].player_order = Order::Guard as u16;
    a.world_rules.fields[20].ai_order = Order::Hunt as u16;
    let mut rng = GameRandom::new([5; 3]);
    for (id, expected) in [(UnitId(0), Order::Guard), (UnitId(1), Order::Hunt)] {
        let target = Target::Cell(Cell { x: 30, y: 30 });
        assert_eq!(projectile_order(&mut w, &a, id, target, &mut rng), expected);
    }
    // The minimal mission fixture contains only actors and buildings.
    w.houses[House::Atreides.id()].human = true;
    w.sound_cues.clear();
    w.react_to_building_attack(&a, House::Atreides).unwrap();
    w.react_to_building_attack(&a, House::Atreides).unwrap();
    w.warn_contact(House::Atreides);
    w.warn_contact(House::Atreides);
    assert_eq!(w.sound_cues, vec![Sound::Voice(48), Sound::Voice(1)]);
    assert!(w.seat_feedback(House::Atreides).next().is_none());
}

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
#[ignore = "requires extracted stock assets"]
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
#[ignore = "requires extracted stock assets"]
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
