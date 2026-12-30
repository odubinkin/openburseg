use super::*;

#[test]
fn a_new_harvest_order_reopens_spice_search_and_waiting_spends_one_draw() {
    use crate::{
        mission::{Cell, FieldKind, Heading},
        world::{
            allocation::FieldPresence,
            control::{Control, Input, InputResult, Selection},
        },
    };

    let assets = crate::test_fixtures::harvest_wait_assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let cell = Cell { x: 24, y: 24 };
    let patch = Cell { x: 23, y: 24 };
    let mut random = GameRandom::new([199, 35, 71]);
    let harvester = world
        .create_positioned_ground(
            &assets,
            house,
            FieldKind::from_id(16).unwrap(),
            cell,
            Heading::from_byte(32),
            FieldPresence::Allocated,
            &mut random,
        )
        .unwrap()
        .unwrap();

    assert_eq!(world.find_unit_spice(&assets, harvester), Ok(None));
    assert!(world.unit(harvester).unwrap().spice.search_failed);
    assert!(world.map.change_spice(&assets, patch, 1));
    assert_eq!(world.map.find_spice(&assets, cell, 32), Some(patch));
    assert_eq!(world.find_unit_spice(&assets, harvester), Ok(None));

    let mut control = Control {
        selection: Some(Selection::Unit(harvester)),
        ..Control::default()
    };
    let viewport = crate::presentation::live::Camera::new(&world).viewport();
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::A(patch),
            viewport,
            true,
        ),
        Ok(InputResult::Changed)
    );
    assert_eq!(world.find_unit_spice(&assets, harvester), Ok(Some(patch)));
    assert!(!world.unit(harvester).unwrap().spice.search_failed);

    assert!(world.map.change_spice(&assets, cell, 1));
    world.unit_mut(harvester).unwrap().spice.waiting = true;
    let terrain = world.map.at(cell).ground;
    let mut random = GameRandom::controlled(1, 1, 0);
    let mut expected = random;
    for keep_waiting in [true, false] {
        assert_eq!(expected.next_byte() & 3 != 0, keep_waiting);
        assert_eq!(
            world.harvest(&assets, harvester, &mut random),
            Ok(keep_waiting)
        );
        assert_eq!(random, expected);
        let harvester = world.unit(harvester).unwrap();
        assert_eq!(harvester.spice.waiting, keep_waiting);
        assert_eq!(harvester.spice.load, 0);
        assert!(!harvester.spice.has_load);
        assert_eq!(world.map.at(cell).ground, terrain);
    }
}

#[test]
fn refinery_releases_its_airborne_payload_at_the_origin_and_preserves_speed() {
    use crate::{
        mission::{Cell, FieldKind, Heading},
        world::{
            geometry::Position,
            live::{LiveError, PendingEffect},
            motion::Speed,
            refinery::{CargoStatus, RefineryExit},
            UnitLocation,
        },
    };

    let mut assets = crate::test_fixtures::assets();
    assets.catalog.buildings[12].stats.flags &= !16;
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let origin = Cell { x: 37, y: 30 };
    let refinery = world.map.at(origin).building.unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let mut random = GameRandom::new([199, 35, 71]);
    let seed = random;
    let pending = LiveError::Pending(PendingEffect::BuildingEntry);
    assert_eq!(world.refine_spice(&assets, yard, &mut random), Err(pending));
    assert_eq!(
        world.refinery_exit_cell(&assets, yard, true, &mut random),
        Err(pending)
    );
    assert_eq!(
        world.facility_exit_cell(&assets, refinery, false, &mut random),
        Ok(None)
    );
    assert_eq!(random, seed);

    let aircraft = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(38),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world
        .receive_refinery_payload(&assets, aircraft, refinery)
        .unwrap();
    assert_eq!(
        world.building(refinery).unwrap().cargo_status,
        CargoStatus::Reserved
    );
    assert_eq!(
        world.unit(aircraft).unwrap().location,
        UnitLocation::InBuilding(refinery)
    );
    let mut detached = world.clone();
    detached.unit_mut(aircraft).unwrap().location = UnitLocation::Reserve;
    let mut rejected_rng = random;
    assert_eq!(
        detached.refine_spice(&assets, refinery, &mut rejected_rng),
        Err(pending)
    );
    assert_eq!(
        detached.building(refinery).unwrap().access.occupant,
        Some(aircraft)
    );
    assert_eq!(rejected_rng, random);

    let mut blocked = crate::test_fixtures::assets();
    for terrain in &mut blocked.world_rules.terrain {
        terrain.speed[4] = 0;
    }
    let exit_shape = usize::from(assets.catalog.buildings[12].footprint_id);
    for exit_offset in [i16::MAX, -1] {
        let mut rejected = world.clone();
        blocked.geometry.exit_offsets[exit_shape].fill(exit_offset);
        let exit = rejected.map.at_mut(Cell {
            x: origin.x - 1,
            y: origin.y,
        });
        exit.ground = 127;
        exit.overlay = 0;
        assert_eq!(
            rejected.deliver_refinery(&blocked, refinery, &mut rejected_rng),
            Ok(None)
        );
        assert_eq!(
            rejected.unit(aircraft).unwrap().location,
            UnitLocation::InBuilding(refinery)
        );
        assert_eq!(
            rejected.building(refinery).unwrap().access.occupant,
            Some(aircraft)
        );
    }

    let reservation = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(49),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.link_facility(&assets, reservation, refinery).unwrap();
    assert_eq!(world.facility_link(refinery), Some(reservation));
    let speed = Speed::tune(43, 129);
    world.unit_mut(aircraft).unwrap().motion.speed = speed;

    let shape = assets.catalog.buildings[12].footprint_id;
    assets.catalog.buildings[12].footprint_id = u16::MAX;
    let seed = random;
    assert_eq!(
        world.refinery_exit_cell(&assets, refinery, true, &mut random),
        Err(pending)
    );
    assert_eq!(random, seed);
    assets.catalog.buildings[12].footprint_id = shape;
    assert_eq!(
        world.deliver_refinery(&assets, refinery, &mut random),
        Ok(Some(RefineryExit {
            unit: aircraft,
            cell: origin,
            sound: None,
        }))
    );
    assert_eq!(
        world.unit(aircraft).unwrap().position(),
        Some(Position::center(origin))
    );
    assert_eq!(world.unit(aircraft).unwrap().motion.speed, speed);
    let facility = world.building(refinery).unwrap();
    assert_eq!(facility.access.occupant, None);
    assert_eq!(facility.cargo_status, CargoStatus::Empty);
    assert_eq!(world.linked_target(reservation), None);
    assert_eq!(random, seed);
}

/// Run the UNIT and BUILD scripts from the local asset pack on a controlled
/// map to test movement and production independently of combat.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_gameplay_chain_refinery_delivery_and_harvest() {
    refinery_delivery_and_harvest(false);
}

#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_gameplay_chain_refinery_blocked_exit_airlift() {
    refinery_delivery_and_harvest(true);
}

fn refinery_delivery_and_harvest(blocked: bool) {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        UnitSpawn,
    };
    use crate::world::{
        control::{Control, Input, InputResult, Selection},
        UnitLocation,
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    mission.conditions.ending_flags = 0;
    let origin = Cell::new(24, 24).unwrap();
    for (kind, cell) in [(12, origin), (9, Cell::new(20, 24).unwrap())] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: house,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind: FieldKind::from_id(16).unwrap(),
        health: HealthRatio::from_raw(256),
        cell: Cell::new(29, 25).unwrap(),
        heading: Heading::from_byte(64),
        order: Order::Guard,
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let refinery = world
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 12)
        .unwrap()
        .id;
    let harvester = world.units()[0].id;
    for y in 18..38 {
        for x in 18..40 {
            let c = Cell::new(x, y).unwrap();
            let tile = world.map.at_mut(c);
            if tile.building.is_none() {
                tile.ground = 127;
                tile.overlay = 0;
                tile.revealed = true;
            }
        }
    }
    let patch = Cell::new(31, 25).unwrap();
    assert!(world.map.change_spice(&assets, patch, 1));
    assert!(world.map.change_spice(&assets, patch, 1));
    for c in [Cell::new(30, 27).unwrap(), Cell::new(32, 27).unwrap()] {
        assert!(world.map.change_spice(&assets, c, 1));
        assert!(world.map.change_spice(&assets, c, 1));
    }
    // A nearly full starting load reduces test duration but still
    // requires actual harvesting, movement, stock scripts and credits.
    world.units[harvester.0].spice.load = 96;
    world.units[harvester.0].spice.has_load = true;
    world.houses[house.id()].credits = 100;
    let viewport = Viewport {
        origin: Cell::new(23, 21).unwrap(),
    };
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 0, 6]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(
            &assets,
            &mut control,
            Input::A(Cell::new(29, 25).unwrap()),
            viewport
        ),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, Some(Selection::Unit(harvester)));
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(patch), viewport),
        Ok(InputResult::Changed)
    );
    let mut gathered = false;
    let mut entered = false;
    let mut paid = false;
    let mut released = false;
    let mut resumed = false;
    let mut carried_after_refining = false;
    for tick in 1..=12000 {
        let p = sim.advance(&assets, tick, viewport);
        assert!(matches!(p, Progress::Completed(_)), "tick {tick}: {p:?}");
        let w = sim.world();
        let u = w.unit(harvester).unwrap();
        gathered |= u.spice.load == 100;
        let first_entry = !entered && u.location == UnitLocation::InBuilding(refinery);
        if first_entry {
            assert_eq!(u.spice.load, 100);
            assert_eq!(
                w.building(refinery).unwrap().access.occupant,
                Some(harvester)
            );
            entered = true;
            eprintln!("harvester entered refinery at {tick}");
        }
        paid |= w.spice_income[0] > 0;
        if entered && paid {
            if let UnitLocation::InCarrier(carrier) = u.location {
                carried_after_refining = true;
                assert_eq!(u.spice.load, 0);
                assert_eq!(w.spice_income[0], 700);
                assert!(w
                    .unit(carrier)
                    .unwrap()
                    .transport
                    .cargo
                    .contains(&harvester));
                assert!(w.building(refinery).unwrap().access.occupant.is_none());
            }
        }
        if !released && entered && paid && u.position().is_some() {
            assert_eq!(carried_after_refining, blocked);
            assert_eq!(u.spice.load, 0);
            assert_eq!(w.spice_income[0], 700);
            assert_eq!(
                w.building(refinery).unwrap().cargo_status,
                crate::world::refinery::CargoStatus::Empty
            );
            assert_eq!(w.building(refinery).unwrap().access.occupant, None);
            released = true;
            eprintln!("harvester completed unloading at {tick}; income 700");
        }
        if released && u.spice.load > 0 {
            resumed = true;
            eprintln!("harvester resumed collection at {tick}");
            break;
        }
        if first_entry && blocked {
            // The harvester has entered normally. Now close every legal
            // perimeter exit using stock wall terrain; the rest of the map
            // remains available to the original Carryall drop script.
            let w = sim.world_mut().unwrap();
            let shape = usize::from(assets.catalog.buildings[12].footprint_id);
            let offsets = &assets.geometry.exit_offsets;
            let exits = offsets[shape]
                .iter()
                .copied()
                .chain(offsets.get(shape + 1).into_iter().map(|row| row[0]))
                .filter(|&off| off != 0)
                .filter_map(|off| crate::world::map::packed_neighbor(origin, off))
                .filter(|&c| w.map.at(c).building.is_none())
                .collect::<Vec<_>>();
            for c in exits {
                w.map.at_mut(c).ground = assets.world_rules.wall_base + 1;
                assert_eq!(w.map.spice_class(&assets, c), 11);
            }
        }
    }
    assert!(gathered && entered && paid && released && resumed,
        "gathered={gathered}, entered={entered}, paid={paid}, released={released}, resumed={resumed}; {:?}",sim.world().unit(harvester));
    // coverage-exclude: This diagnostic runs only when the gameplay test fails.
}

/// Real EMC contention: three full harvesters, two carriers, and one
/// or two refinery slots. No fabricated host callback results or
/// direct delivery calls after the scenario starts.
#[test]
#[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
fn native_gameplay_chain_contending_harvesters() {
    use crate::mission::{
        BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, StructureMode, StructureSpawn,
        UnitSpawn,
    };
    use crate::world::{refinery::CargoStatus, traversal::Target, UnitLocation};
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let house = House::Atreides;
    for count in [1, 2] {
        let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
        mission.conditions.ending_flags = 0;
        mission
            .setup
            .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
        let mut structures = vec![(9, 20, 24), (12, 24, 24)];
        if count == 2 {
            structures.push((12, 34, 24));
            structures.push((9, 38, 24));
        }
        for (i, (k, x, y)) in structures.into_iter().enumerate() {
            mission.setup.push(Setup::Structure(StructureSpawn {
                owner: house,
                kind: BuildingKind::from_id(k).unwrap(),
                cell: Cell::new(x, y).unwrap(),
                mode: StructureMode::FindOrCreate {
                    scenario_id: i as u16,
                    declared_health: HealthRatio::from_raw(256),
                },
            }));
        }
        for (kind, x, y) in [
            (0, 24, 20),
            (0, 35, 20),
            (16, 22, 29),
            (16, 32, 29),
            (16, 27, 35),
        ] {
            mission.setup.push(Setup::Unit(UnitSpawn {
                owner: house,
                kind: FieldKind::from_id(kind).unwrap(),
                health: HealthRatio::from_raw(256),
                cell: Cell::new(x, y).unwrap(),
                heading: Heading::from_byte(64),
                order: if kind == 0 {
                    Order::Ambush
                } else {
                    Order::Return
                },
            }));
        }
        let mut w = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        // This synthetic contention fixture starts after its refinery
        // requests have been fulfilled by the three preloaded harvesters.
        // Keep automatic scenario-start deliveries out of the pickup test;
        // the stock interphase regression checks the initial request tail.
        w.houses[house.id()].harvester_retry = 0;
        let harvesters = w
            .units()
            .iter()
            .filter(|u| u.kind.id() == 16)
            .map(|u| u.id)
            .collect::<Vec<_>>();
        for y in 18..42 {
            for x in 18..42 {
                let t = w.map.at_mut(Cell::new(x, y).unwrap());
                if t.building.is_none() {
                    t.ground = 127;
                    t.overlay = 0;
                    t.revealed = true;
                }
            }
        }
        for &id in &harvesters {
            let c = w.unit(id).unwrap().cell().unwrap();
            assert!(w.map.change_spice(&assets, c, 1));
            assert!(w.map.change_spice(&assets, c, 1));
            let u = w.unit_mut(id).unwrap();
            u.spice.load = 100;
            u.spice.has_load = true;
        }
        // The second case begins with two genuine UNIT[35] requests,
        // rather than relying on the script to choose air over ground.
        // All transfers and later retries are handled by stock EMC.
        if count == 2 {
            let first = w
                .request_pickup(&assets, harvesters[0], 0)
                .unwrap()
                .unwrap();
            let second = w
                .request_pickup(&assets, harvesters[1], 0)
                .unwrap()
                .unwrap();
            assert_ne!(first, second);
        }
        let viewport = Viewport {
            origin: Cell::new(21, 23).unwrap(),
        };
        let mut sim = MissionSimulation::new(w, GameRandom::new([0, 6, 0]), 0, u64::MAX);
        let mut entered = std::collections::BTreeSet::new();
        let mut released = std::collections::BTreeSet::new();
        let mut used_carriers = std::collections::BTreeSet::new();
        let mut simultaneous = false;
        for tick in 1..=24000 {
            let p = sim.advance(&assets, tick, viewport);
            assert!(
                matches!(p, Progress::Completed(_)),
                "{count} refineries, tick {tick}: {p:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            );
            let w = sim.world();
            for &id in &harvesters {
                let u = w
                    .unit(id)
                    .expect("harvester identity must survive contention");
                match u.location {
                    UnitLocation::InCarrier(carrier) => {
                        used_carriers.insert(carrier);
                        assert_eq!(
                            w.unit(carrier)
                                .unwrap()
                                .transport
                                .cargo
                                .iter()
                                .filter(|&&q| q == id)
                                .count(),
                            1
                        );
                    }
                    UnitLocation::InBuilding(b) => {
                        if entered.insert(id) {
                            eprintln!("{count} facilities: {id:?} entered {b:?} at {tick}");
                        }
                        assert_eq!(w.building(b).unwrap().access.occupant, Some(id));
                    }
                    UnitLocation::Deployed(_) if entered.contains(&id) && u.spice.load == 0 => {
                        if released.insert(id) {
                            eprintln!("{count} facilities: {id:?} released at {tick}");
                        }
                    }
                    _ => {}
                }
            }
            simultaneous |= w
                .buildings()
                .iter()
                .filter(|b| b.kind.id() == 12 && b.access.occupant.is_some())
                .count()
                == 2;
            if tick % 10 == 0 {
                let mut cargo = std::collections::BTreeSet::new();
                for b in w.buildings().iter().filter(|b| b.kind.id() == 12) {
                    if let Some(q) = b.access.occupant {
                        assert!(cargo.insert(q), "duplicate facility cargo");
                        assert_eq!(w.unit(q).unwrap().location, UnitLocation::InBuilding(b.id));
                        assert_ne!(b.cargo_status, CargoStatus::Empty);
                    }
                    if let Some(q) = b.access.reserved_for {
                        assert_eq!(w.linked_target(q), Some(Target::Building(b.id)));
                    }
                }
                for u in w
                    .units()
                    .iter()
                    .filter(|u| u.kind.id() == 0 && u.allocated())
                {
                    for &q in &u.transport.cargo {
                        assert!(cargo.insert(q), "duplicate carrier cargo");
                        assert_eq!(w.unit(q).unwrap().location, UnitLocation::InCarrier(u.id));
                    }
                }
            }
            if released.len() == harvesters.len() {
                if count == 2 {
                    // Both reservations must coexist, but the harvester can
                    // cancel one and complete its delivery by ground.
                    assert!(!used_carriers.is_empty());
                    assert!(simultaneous);
                }
                assert!(w.spice_income[0] >= 2100);
                eprintln!("{count} refineries: three complete cycles by tick {tick}, {} distinct carriers", used_carriers.len());
                break;
            }
        }
        assert_eq!(
            released.len(),
            harvesters.len(),
            // coverage-exclude-start: These diagnostics run only when the gameplay test fails.
            "{count} refineries: entered={entered:?}, released={released:?}; {:?}",
            sim.world()
                .units()
                .iter()
                .filter(|u| u.kind.id() == 0 || u.kind.id() == 16)
                .map(|u| (
                    u.id,
                    u.kind,
                    u.location,
                    u.order,
                    u.spice.load,
                    u.transport.link,
                    u.movement_target
                ))
                .collect::<Vec<_>>() // coverage-exclude-end
        );
    }
}
