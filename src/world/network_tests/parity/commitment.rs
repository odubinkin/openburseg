//! Compare paid repair visits and explicit orders with campaign input.
use super::*;
use control::{Control, Input, InputResult};
use scripts::Viewport;

#[test]
fn repair_charges_only_at_economy_visits() {
    for seat in [0, 1] {
        for kind in [4, 11] {
            let mut assets = crate::test_fixtures::assets();
            assets.catalog.buildings[kind].stats.cost = 600;
            let mut game = host(&mut assets);
            let id = BuildingId(seat);
            let max = game.assets().catalog.buildings[kind].stats.max_health;
            let w = game.simulation.world_mut().unwrap();
            let owner = w.buildings[seat].owner;
            w.buildings[seat].kind = BuildingKind::from_id(kind as u16).unwrap();
            w.buildings[seat].health = max;
            let p = projection(game.assets(), game.world(), seat as u8);
            let subject = handle(&p, Actor::Building(id));
            assert!(!issue(&mut game, &p, vec![subject], Intent::Repair(true)).accepted);
            for balance in [0, 300] {
                let w = game.simulation.world_mut().unwrap();
                w.buildings[seat].health = max - 8;
                w.houses[owner.id()].credits = balance;
                let mut campaign = w.clone();
                campaign.skirmish = None;
                campaign.mission.house = owner;
                let mut rng = GameRandom::new([33, 182, 49]);
                let mut other = rng;
                let viewport = Camera::new(&campaign).viewport();
                let mut control = Control::default();
                control.panel = Some(id);
                let result = control
                    .apply_with_panel_entry(
                        game.assets(),
                        &mut campaign,
                        &mut rng,
                        Input::Product(if kind == 11 { 29 } else { -2 }),
                        viewport,
                        true,
                    )
                    .unwrap();
                assert_eq!(result, InputResult::Changed);
                assert!(issue(&mut game, &p, vec![subject], Intent::Repair(true)).accepted);
                let mut network = game.world().clone();
                assert!(network.buildings[seat].construction.repairing);
                assert!(campaign.buildings[seat].construction.repairing);
                assert_eq!(network.houses[owner.id()].credits, balance);
                let a = game.assets();
                for _ in 0..2 {
                    assert_eq!(
                        campaign.building_economy_tick(a, id, &mut rng).unwrap(),
                        network.building_economy_tick(a, id, &mut other).unwrap()
                    );
                    assert_eq!(
                        campaign.buildings[seat].health,
                        network.buildings[seat].health
                    );
                    assert_eq!(
                        campaign.buildings[seat].construction.repairing,
                        network.buildings[seat].construction.repairing
                    );
                    assert_eq!(
                        campaign.houses[owner.id()].credits,
                        network.houses[owner.id()].credits
                    );
                    assert_eq!(rng, other);
                }
                assert!(issue(&mut game, &p, vec![subject], Intent::Repair(false)).accepted);
                assert!(!game.world().buildings[seat].construction.repairing);
            }
        }
    }
}

#[test]
fn explicit_harvest_preserves_attack_and_matches_field_visit() {
    for linked in [false, true] {
        let mut assets = crate::test_fixtures::assets();
        let ground = |class| {
            (0..512)
                .find(|&n| assets.battlefield.terrain_class(n, 0) == Some(class))
                .unwrap()
        };
        let (spice, rich) = (ground(8), ground(9));
        let offset = assets.geometry.spice_selection_offsets[0];
        let mut game = host(&mut assets);
        let id = UnitId(0);
        let w = game.simulation.world_mut().unwrap();
        let origin = w.unit(id).unwrap().cell().unwrap();
        let target = Cell {
            x: origin.x + 1,
            ..origin
        };
        let neighbor = map::packed_neighbor(target, offset).unwrap();
        for (cell, g) in [(target, spice), (neighbor, rich)] {
            w.map.at_mut(cell).ground = g;
            w.map.at_mut(cell).overlay = 0;
        }
        if linked {
            w.buildings[0].kind = BuildingKind::from_id(12).unwrap();
            w.unit_mut(UnitId(1)).unwrap().attack_target = Some(Target::Building(BuildingId(0)));
        }
        let unit = w.unit_mut(id).unwrap();
        unit.kind = FieldKind::from_id(16).unwrap();
        unit.attack_target = Some(Target::Cell(origin));
        unit.movement_target = Some(Target::Cell(neighbor));
        unit.transport.link = linked.then_some(Target::Unit(UnitId(1)));
        unit.spice.load = 42;
        unit.spice.search_failed = true;
        let p = projection(game.assets(), game.world(), 0);
        let subject = handle(&p, Actor::Unit(id));
        let mut solo = game.world().clone();
        solo.skirmish = None;
        solo.mission.house = House::Atreides;
        Control::default()
            .contextual_command(game.assets(), &mut solo, id, target, None)
            .unwrap();
        assert!(
            issue(
                &mut game,
                &p,
                vec![subject],
                Intent::Harvest(target.index() as u16)
            )
            .accepted
        );
        let mut network = game.world().clone();
        assert!(network.unit(id).unwrap().spice.waiting);
        assert_eq!(
            network.unit(id).unwrap().attack_target,
            Some(Target::Cell(origin))
        );
        assert_eq!(
            network.unit(id).unwrap().movement_target,
            Some(Target::Cell(if linked { neighbor } else { target }))
        );
        assert_eq!(network.unit(id), solo.unit(id));
        let mut seed = GameRandom::new([14, 6, 9]);
        let mut other = seed;
        let due = live::FieldDue {
            motion: true,
            turning: true,
            aim: true,
            scripts: true,
            animation: true,
            control: true,
        };
        for (world, rng) in [(&mut solo, &mut seed), (&mut network, &mut other)] {
            world
                .field_unit_pass_elapsed(game.assets(), id, due, Viewport { origin }, rng, 1)
                .unwrap();
        }
        assert_eq!(network.unit(id), solo.unit(id));
        assert_eq!(seed, other);
        let blind = game
            .world()
            .unit(UnitId(1))
            .unwrap()
            .cell()
            .unwrap()
            .index() as u16;
        assert!(!p.view().visible(blind));
        let before = game.world().unit(id).unwrap().clone();
        assert!(!issue(&mut game, &p, vec![subject], Intent::Harvest(blind)).accepted);
        assert_eq!(game.world().unit(id), Some(&before));
    }
}

#[test]
fn explicit_reroute_and_stale_attack_keep_subject_transactions() {
    let mut assets = crate::test_fixtures::assets();
    assets.catalog.fields[9].attack_strength = 10;
    let mut game = host(&mut assets);
    let (id, enemy) = (UnitId(0), UnitId(1));
    let w = game.simulation.world_mut().unwrap();
    let origin = w.unit(id).unwrap().cell().unwrap();
    let contact = Cell {
        x: origin.x + 1,
        ..origin
    };
    w.unit_mut(id).unwrap().kind = FieldKind::from_id(9).unwrap();
    w.unit_mut(enemy).unwrap().location = UnitLocation::Deployed(Position::center(contact));
    let p = projection(game.assets(), game.world(), 0);
    let subject = handle(&p, Actor::Unit(id));
    let target = handle(&p, Actor::Unit(enemy));
    let mut campaign = game.world().clone();
    campaign.skirmish = None;
    campaign.mission.house = House::Atreides;
    campaign.map.at_mut(contact).unit = Some(enemy);
    campaign.map.at_mut(contact).overlay = 0;
    let mut control = Control::default();
    control
        .contextual_command(game.assets(), &mut campaign, id, contact, None)
        .unwrap();
    assert!(issue(&mut game, &p, vec![subject], Intent::Attack(target)).accepted);
    let network = game.world().unit(id).unwrap();
    assert_eq!(network.attack_target, Some(Target::Unit(enemy)));
    assert_eq!(
        network.attack_target,
        campaign.unit(id).unwrap().attack_target
    );
    let stale = Handle {
        serial: u32::MAX,
        ..target
    };
    let before = network.clone();
    assert!(!issue(&mut game, &p, vec![subject], Intent::Attack(stale)).accepted);
    assert_eq!(game.world().unit(id), Some(&before));
    let cell = Cell {
        x: origin.x + 4,
        y: origin.y + 2,
    };
    control
        .contextual_command(game.assets(), &mut campaign, id, cell, None)
        .unwrap();
    assert!(
        issue(
            &mut game,
            &p,
            vec![subject],
            Intent::Move(cell.index() as u16)
        )
        .accepted
    );
    let network = game.world().unit(id).unwrap();
    let solo = campaign.unit(id).unwrap();
    assert_eq!(network.order, solo.order);
    assert_eq!(network.attack_target, None);
    assert_eq!(network.motion.route, solo.motion.route);
    assert_eq!(network.movement_target, solo.movement_target);
}
