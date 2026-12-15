use super::*;

/// Run the UNIT and BUILD scripts from the local asset pack on a controlled
/// map to test movement and production independently of combat.
#[test]
#[ignore = "requires locally extracted stock assets"]
fn native_gameplay_chain_refinery_delivery_and_harvest() {
    refinery_delivery_and_harvest(false);
}

#[test]
#[ignore = "requires locally extracted stock assets"]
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
            for offset in offsets[shape]
                .iter()
                .copied()
                .chain(offsets.get(shape + 1).into_iter().map(|row| row[0]))
            {
                if offset == 0 {
                    continue;
                }
                if let Some(c) = crate::world::map::packed_neighbor(origin, offset) {
                    if w.map.at(c).building.is_none() {
                        w.map.at_mut(c).ground = assets.world_rules.wall_base + 1;
                        assert_eq!(w.map.spice_class(&assets, c), 11);
                    }
                }
            }
        }
    }
    assert!(gathered && entered && paid && released && resumed,
        "gathered={gathered}, entered={entered}, paid={paid}, released={released}, resumed={resumed}; {:?}",sim.world().unit(harvester));
}

/// Real EMC contention: three full harvesters, two carriers, and one
/// or two refinery slots. No fabricated host callback results or
/// direct delivery calls after the scenario starts.
#[test]
#[ignore = "requires locally extracted stock assets"]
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
                "{count} refineries, tick {tick}: {p:?}"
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
                .collect::<Vec<_>>()
        );
    }
}
