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
    use protocol::{Message, Packet, Sender};
    let wire = Packet {
        room: p.view().identity.room,
        match_id: order.match_id,
        message: Message::Submit { order },
    }
    .encode()
    .unwrap();
    let Message::Submit { order } = Packet::parse(&wire, Sender::Guest).unwrap().message else {
        panic!("unexpected packet")
    };
    let receipt = game.execute(p, &order);
    let wire = Packet {
        room: p.view().identity.room,
        match_id: order.match_id,
        message: Message::Result { receipt },
    }
    .encode()
    .unwrap();
    let Message::Result { receipt } = Packet::parse(&wire, Sender::Host).unwrap().message else {
        panic!("unexpected response")
    };
    receipt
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
        s.primary_input(g.assets(), p.view(), c, false, false);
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
    for reverse in [false, true] {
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
        if reverse {
            w.unit_mut(UnitId(0)).unwrap().kind = FieldKind::from_id(9).unwrap();
            w.unit_mut(tank).unwrap().kind = FieldKind::from_id(16).unwrap();
        }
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
        let focus = s.control.selection;
        let (mut ids, action) = s.click(g.assets(), p.view(), spice).unwrap();
        assert_eq!(ids.len(), 2);
        ids.push(Handle {
            kind: UNIT,
            serial: u32::MAX,
        });
        assert_eq!(s.control.selection, focus);
        if reverse {
            ids.reverse();
        }
        let rng = g.simulation.random();
        let result = issue(&mut g, &p, ids, action);
        assert_eq!(result.applied, [true, true, false]);
        assert_eq!(result.partial(), Some((2, 3)));
        assert_eq!(rng, g.simulation.random());
        for id in [UnitId(0), tank] {
            let cmd = if (id == tank) == reverse { 5 } else { 1 };
            let u = g.world().unit(id).unwrap();
            assert_eq!(u.order, Order::from_id(cmd).unwrap());
            assert_eq!(u.movement_target, Some(Target::Cell(spice)));
        }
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
        let occupied = site;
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
        let mut scene = SeatScene::new(a, p.view(), 0).unwrap();
        let origin = w.buildings[yard.0].origin;
        scene.click(a, p.view(), origin);
        scene.take_sounds();
        assert!(scene.click(a, p.view(), occupied).is_none());
        assert_eq!(scene.take_sounds(), [Sound::Effect(47)]);
        assert_eq!(
            scene.click(a, p.view(), site),
            Some((vec![h], Intent::Place(site.index() as u16)))
        );
        *game.simulation.world_mut().unwrap() = w;
        let place = Intent::Place(site.index() as u16);
        assert!(issue(&mut game, &p, vec![h], place.clone()).accepted);
        game.clear_transients();
        assert!(!issue(&mut game, &p, vec![h], place).accepted);
        assert_eq!(
            game.world().seat_feedback(owner).collect::<Vec<_>>(),
            [crate::network::Cue::Effect(47)]
        );
        for other in House::ALL.into_iter().filter(|&house| house != owner) {
            assert!(game.world().seat_feedback(other).next().is_none());
        }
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

mod production;

mod commitment;

mod selection;

#[test]
#[ignore = "requires extracted stock assets"]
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
fn unit_selection_and_cues_match_each_campaign_control_scheme() {
    let mut assets = crate::test_fixtures::assets();
    let game = host(&mut assets);
    let a = game.assets();
    for seat in [0, 1] {
        let p = projection(a, game.world(), seat);
        let cell = game
            .world()
            .unit(UnitId(usize::from(seat)))
            .unwrap()
            .cell()
            .unwrap();
        for modern in [false, true] {
            let mut scene = SeatScene::new(a, p.view(), 0).unwrap();
            let mut solo = scene.world().clone();
            let mut control = scene.control;
            if modern {
                assert_eq!(
                    control::MouseGroup::default()
                        .click(a, &mut solo, &mut control, false, cell)
                        .unwrap(),
                    None
                );
            } else {
                control
                    .apply_with_panel_entry(
                        a,
                        &mut solo,
                        &mut GameRandom::cold_start(),
                        control::Input::A(cell),
                        scripts::Viewport { origin: cell },
                        false,
                    )
                    .unwrap();
            }
            assert!(scene
                .primary_input(a, p.view(), cell, false, modern)
                .is_none());
            assert!(matches!(
                control.selection,
                Some(control::Selection::Unit(_))
            ));
            assert_eq!(scene.control.selection, control.selection);
            assert_eq!(scene.take_sounds(), solo.sound_cues);
        }
    }
}

#[test]
#[ignore = "requires extracted stock assets"]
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
