use super::*;

#[test]
fn failed_terrain_transaction_restores_both_shared_layers_and_rng() {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let cell = (0..64u8)
        .flat_map(|y| (0..64u8).map(move |x| crate::mission::Cell { x, y }))
        .find(|&cell| world.map.active(cell) && world.map.spice_class(&assets, cell) == 0)
        .unwrap();
    let cells = world.map.cells().as_ptr();
    let ground = world.map.original_ground(cell);
    let rng = GameRandom::new([64, 193, 47]);
    let mut sim = MissionSimulation::new(world, rng, 0, u64::MAX);
    let blocked = BlockReason::Host(HostError::Live(LiveError::Pending(PendingEffect::Damage)));
    assert_eq!(
        sim.transaction(|world, random| {
            assert!(world.map.change_spice(&assets, cell, 1));
            assert_ne!(world.map.cells().as_ptr(), cells);
            assert_ne!(world.map.original_ground(cell), ground);
            random.next_byte();
            Err::<(), _>(blocked)
        }),
        Err(blocked)
    );
    assert_eq!(sim.world().map.cells().as_ptr(), cells);
    assert_eq!(sim.world().map.original_ground(cell), ground);
    assert_eq!(sim.random(), rng);
}

#[test]
fn building_credit_block_commits_only_after_a_returned_script() {
    use crate::{
        emc::Module,
        mission::{BuildingKind, Cell, HealthRatio, StructureMode, StructureSpawn},
        presentation::live::Camera,
        test_fixtures,
        world::{construction::Product, WORLD_CLONES},
    };

    let mut assets = test_fixtures::assets();
    let owner = House::Atreides;
    let cell = Cell { x: 31, y: 30 };
    let mission = test_fixtures::mission(
        owner,
        5,
        vec![Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(8).unwrap(),
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: 67,
                declared_health: HealthRatio::from_raw(256),
            },
        })],
    );
    let product_kind = BuildingKind::from_id(9).unwrap();
    let stats = &mut assets.catalog.buildings[product_kind.id()].stats;
    stats.cost = 259;
    stats.build_duration = 17;
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.mission.conditions.ending_flags = 0;
    world.house_automation.fill(false);
    let yard = world.map.building_at(cell).unwrap();
    let mut random = GameRandom::new([48, 167, 93]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(product_kind), &mut random),
        Ok(true)
    );
    world.houses[owner.id()].credits = 0;
    let original_order = world.building(yard).unwrap().construction.production;
    let viewport = Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
    sim.phase = Phase::Buildings;
    sim.building.deadlines[1] = 5;
    let mut uninterrupted = sim.clone();
    let mut no_economy = sim.clone();
    no_economy.building.deadlines[0] = 10;
    let program = assets.programs.remove(&Module::Build).unwrap();

    let clones_for = |simulation: &mut MissionSimulation| {
        let before = WORLD_CLONES.with(|count| count.get());
        let blocked = simulation.advance(&assets, 1, viewport);
        assert!(matches!(
            blocked,
            Progress::Blocked {
                at: Blocked { actor: Actor::Building(id), reason: BlockReason::Host(HostError::MissingContext) },
                ..
            } if id == yard
        ));
        WORLD_CLONES.with(|count| count.get()) - before
    };
    assert_eq!(clones_for(&mut sim), clones_for(&mut no_economy));
    assert!(
        !sim.world()
            .building(yard)
            .unwrap()
            .construction
            .credit_blocked
    );
    assert!(sim.world().map == no_economy.world().map);
    assert_eq!(sim.random(), random);

    assets.programs.insert(Module::Build, program);
    let Progress::Completed(report) = sim.advance(&assets, 2, viewport) else {
        // coverage-exclude-start: This diagnostic runs only when the test fails.
        panic!("retry must complete after the BUILD program is restored");
        // coverage-exclude-end
    };
    assert_eq!(report.tick, 1);
    assert_eq!(report.buildings, 1);
    let production = &sim.world().building(yard).unwrap().construction;
    assert!(production.credit_blocked);
    assert_eq!(production.production, original_order);
    assert_eq!(
        uninterrupted.advance(&assets, 1, viewport),
        Progress::Completed(report)
    );
    assert_eq!(sim.random(), uninterrupted.random());
    assert!(sim.world().map == uninterrupted.world().map);
}

#[test]
#[ignore = "requires locally extracted stock assets"]
fn native_build_contact_enables_the_same_visits_economy() {
    use crate::{
        audio::synth::{AudioEngine, SAMPLE_RATE},
        mission::Cell,
        presentation::{
            live::{terrain_frame, Camera, WIDTH},
            palette::MissionEntry,
        },
        world::construction::Product,
    };

    let assets = GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap();
    let selected = House::Atreides;
    let enemy = House::Ordos;
    let mut base =
        MissionSimulation::load_scenario(&assets, selected, 5, GameRandom::cold_start()).unwrap();
    base.enable_sound(Preferences::default());
    let mut entry = MissionEntry::new(assets.battlefield.atlas.palette, true);
    for _ in 0..4 {
        entry.observe(&assets, &mut base).unwrap();
    }
    let viewport = Camera::new(base.world()).viewport();
    assert!(base.observe_gameplay_tick(&assets, |_| ()).is_some());
    let Progress::Completed(first) = base.advance(&assets, 1, viewport) else {
        panic!("first gameplay pass"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
    };
    assert_eq!(first.phase, Phase::Teams);
    base.take_sound_commands();
    let world = base.world();
    let factory = world
        .buildings()
        .iter()
        .find(|b| b.owner == enemy && b.origin == Cell { x: 10, y: 42 })
        .unwrap();
    let kind = factory.kind;
    assert_eq!(kind.id(), 4);
    let factory = factory.id;
    let marker = Cell { x: 10, y: 43 };
    let contact_cell = Cell { x: 9, y: 43 };
    let unit = world
        .units()
        .iter()
        .find(|unit| {
            let meta = &assets.catalog.fields[unit.kind.id()];
            unit.owner == enemy
                && meta.movement_flags & 0x8000 != 0
                && meta.movement_class != 4
                && unit.kind.id() != 25
                && !world.field_observers(unit.id).contains(selected)
                && unit
                    .cell()
                    .is_some_and(|cell| world.map.at(cell).unit == Some(unit.id))
        })
        .unwrap()
        .id;

    for (damaged, contact) in [(true, false), (true, true), (false, true)] {
        let mut sim = base.clone();
        let world = sim.world_mut().unwrap();
        world.house_automation[enemy.id()] = false;
        world.house_automation[selected.id()] = false;
        let b = &mut world.buildings[factory.0];
        if damaged {
            b.health = assets.catalog.buildings[kind.id()].stats.max_health / 2 - 1;
        }
        b.construction.visual.initialized = true;
        b.construction.visual.marker_timer = 1;
        for (cell, overlay) in [
            (marker, assets.world_rules.fog[1]),
            (contact_cell, assets.world_rules.fog[15]),
        ] {
            let tile = world.map.at_mut(cell);
            tile.overlay = overlay;
            tile.revealed = false;
        }
        assert!(!world.map.at(contact_cell).has_registration_target());
        if contact {
            world.map.at_mut(contact_cell).unit = Some(unit);
        }
        assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
        let Progress::Completed(report) = sim.advance(&assets, 2, viewport) else {
            panic!("BUILD did not complete"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        };
        assert!(report.building_due.unwrap().economy);
        let world = sim.world();
        assert_eq!(world.house_automation[enemy.id()], contact);
        assert_eq!(world.house_automation[selected.id()], contact);
        let b = world.building(factory).unwrap();
        assert_eq!(
            b.construction.repairing,
            damaged && contact,
            "contact reached by the factory marker must enable repair in that BUILD visit" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        );
        let field_product = b.construction.production.map(|order| match order.product {
            Product::Field(kind) => kind.id(),
            Product::Structure(_) => panic!("factory requested a structure"), // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        });
        assert_eq!(field_product.is_some(), !damaged && contact);
        let delay = world.scripts.buildings[&factory].delay;
        assert_eq!(delay, if contact { 111 } else { 0 });
        let camera = Camera {
            x: (i32::from(contact_cell.x) - 1) * 32,
            y: (i32::from(contact_cell.y) - 1) * 32,
        };
        let terrain = terrain_frame(&assets, world, camera).unwrap().rgba;
        let tile_rgb = (32..64).flat_map(|y| &terrain[4 * (y * WIDTH + 32)..4 * (y * WIDTH + 64)]);
        let raster = tile_rgb.fold(0xcbf29ce484222325u64, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
        // Accepted source terrain from source_build_contact_enables_the_same_visits_economy.
        assert_eq!(raster, 0xa3cde9955372aab5);
        let commands = sim.take_sound_commands();
        assert_eq!(
            commands,
            if contact {
                vec![Command::Stop(0), Command::Start(64)]
            } else {
                vec![]
            }
        );
        let mut mixer = AudioEngine::new(&assets.audio.game, &assets.audio.tuning);
        for command in commands {
            assert!(mixer.accept(command));
        }
        let mut pcm = [0.0; SAMPLE_RATE as usize / 25];
        let mut stereo = 0xcbf29ce484222325u64;
        let audible = (0..48)
            .filter(|_| {
                mixer.render(&mut pcm);
                for sample in pcm {
                    stereo = (stereo ^ u64::from(sample.to_bits())).wrapping_mul(0x100000001b3);
                }
                pcm.iter().any(|sample| sample.abs() > 0.001)
            })
            .count();
        assert_eq!(audible, if contact { 40 } else { 0 });
        assert!(sim.observe_gameplay_tick(&assets, |_| ()).is_some());
        let Progress::Completed(house) = sim.advance(&assets, 3, viewport) else {
            panic!("HOUSE did not complete"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        };
        assert_eq!(house.phase, Phase::Houses);
        let owner = sim.world().houses[enemy.id()];
        assert_eq!(sim.world().house_automation[enemy.id()], contact);
        assert_eq!(
            (owner.credits, owner.power_produced, owner.power_used),
            (1000, 500, 285)
        );
        eprintln!("native BUILD damaged={damaged} contact={contact}: delay {delay}, field product {field_product:?}, RGB {raster:016x}, stereo {stereo:016x}, audible {audible}, HOUSE credits 1000 and power 500/285");
    }
}

#[test]
fn native_gameplay_chain_mcv_player_deployment() {
    use crate::emc::{CallbackRequest, Module, Vm};
    use crate::mission::{BuildingKind, Cell, FieldKind, Heading, HealthRatio, Order, UnitSpawn};
    use crate::world::control::{Control, Input, InputResult, Selection};
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    mission.conditions.ending_flags = 0;
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_) | Setup::Structure(_)));
    let base = World::initialize(
        mission.clone(),
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let kind = BuildingKind::from_id(8).unwrap();
    let site = (0..4096)
        .map(|i| Cell::new((i % 64) as u8, (i / 64) as u8).unwrap())
        .find(|&c| base.placement(&assets, house, kind, c).valid)
        .expect("valid yard site");
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind: FieldKind::from_id(17).unwrap(),
        health: HealthRatio::from_raw(256),
        cell: site,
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
    world.map.at_mut(site).revealed = true;
    world.map.at_mut(site).overlay = 0;
    let id = world.units()[0].id;
    let viewport = Viewport { origin: site };
    let mut callback_world = world.clone();
    let callback = callback_world
        .unit_callback(
            &assets,
            id,
            CallbackRequest {
                module: Module::Unit,
                slot: 9,
            },
            &Vm::inactive(Module::Unit),
            &mut GameRandom::new([89, 37, 149]),
        )
        .unwrap()
        .unwrap();
    assert_eq!(callback.reply.value, 1);
    assert!(callback_world.unit(id).is_none());
    let placed = callback_world.map.at(site).building.unwrap();
    assert_eq!(callback_world.building(placed).unwrap().kind, kind);

    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 0, 6]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(control.selection, Some(Selection::Unit(id)));
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(sim.world().unit(id).unwrap().combat.effect.remaining(), 255);
    for tick in 1..=255 {
        let p = sim.advance(&assets, tick, viewport);
        assert!(matches!(p, Progress::Completed(_)), "tick {tick}: {p:?}");
        if tick < 255 {
            assert!(
                sim.world().unit(id).is_some(),
                "premature deployment at {tick}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            );
        }
    }
    assert!(sim.world().unit(id).is_none());
    let b = sim
        .world()
        .buildings()
        .iter()
        .find(|b| b.origin == site && b.kind == kind && !b.construction.released)
        .expect("deployed construction yard");
    assert_eq!(b.health, assets.catalog.buildings[8].stats.max_health);
    assert_eq!(sim.world().map.at(site).building, Some(b.id));
    assert!(sim.world().scripts.buildings.contains_key(&b.id));
    eprintln!("MCV deployed at tick 255: {:?}", site);
}
#[test]
#[ignore = "requires locally extracted stock assets"]
fn native_gameplay_chain_construct_and_air_delivery() {
    use crate::mission::{BuildingKind, Cell};
    use crate::world::{
        control::{Control, Input, InputResult, Selection},
        UnitLocation,
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    mission.conditions.ending_flags = 0;
    mission.setup.retain(|s| match s {
        Setup::Map(_) | Setup::House(_) => true,
        Setup::Structure(b) => b.owner == house && b.kind.id() != 12,
        _ => false,
    });
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.houses[house.id()].active = true;
    world.houses[house.id()].credits = 2000;
    world.house_setup[house.id()]
        .as_mut()
        .unwrap()
        .initial_credits = 2000;
    world.credit_floor = 2000;
    let (yard, origin) = world
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 8)
        .map(|b| (b.id, b.origin))
        .unwrap();
    let viewport = crate::presentation::live::Camera::new(&world).viewport();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
    let mut control = Control::default();
    let mut tick = 0;
    for k in [9, 12] {
        let kind = BuildingKind::from_id(k).unwrap();
        let expected = if control.selection == Some(Selection::Building(yard)) {
            InputResult::Panel
        } else {
            InputResult::Changed
        };
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
            Ok(expected)
        );
        if control.panel.is_none() {
            assert_eq!(
                sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
                Ok(InputResult::Panel)
            );
        }
        let mask = sim.world().production_mask(&assets, yard).unwrap();
        assert_ne!(mask & (1 << k), 0, "product {k}, mask {mask:#x}");
        let site = (0..4096)
            .map(|i| Cell::new((i % 64) as u8, (i / 64) as u8).unwrap())
            .find(|&c| sim.world().placement(&assets, house, kind, c).valid)
            .expect("valid adjacent building site");
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::Product(k as i16), viewport),
            Ok(InputResult::Changed)
        );
        let balance = sim.world().houses[house.id()].credits;
        let limit = tick + 12000;
        while control.ready_placement(sim.world()).is_none() && tick < limit {
            tick += 1;
            let p = sim.advance(&assets, tick, viewport);
            assert!(
                matches!(p, Progress::Completed(_)),
                "product {k} tick {tick}: {p:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            );
        }
        assert_eq!(
            control.ready_placement(sim.world()),
            Some((yard, kind)),
            "product {k} never became ready" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        );
        assert!(sim.world().houses[house.id()].credits < balance);
        // Clicking the ready yard itself enters the source product menu;
        // leaving it without a new order keeps the finished structure.
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
            Ok(InputResult::Panel)
        );
        assert_eq!(control.panel, Some(yard));
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::B, viewport),
            Ok(InputResult::Changed)
        );
        assert_eq!(control.ready_placement(sim.world()), Some((yard, kind)));
        let invalid = (0..4096)
            .map(|i| Cell::new((i % 64) as u8, (i / 64) as u8).unwrap())
            .find(|&c| {
                sim.world().map.active(c)
                    && sim.world().map.at(c).building != Some(yard)
                    && !sim.world().placement(&assets, house, kind, c).valid
            })
            .expect("invalid non-yard building site");
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(invalid), viewport),
            Ok(InputResult::Rejected)
        );
        assert_eq!(control.ready_placement(sim.world()), Some((yard, kind)));
        assert_eq!(
            sim.apply_input(&assets, &mut control, Input::A(site), viewport),
            Ok(InputResult::Changed)
        );
        assert!(control.ready_placement(sim.world()).is_none());
        let b = sim
            .world()
            .buildings()
            .iter()
            .find(|b| b.origin == site && b.kind == kind)
            .unwrap();
        assert_eq!(sim.world().map.at(site).building, Some(b.id));
        assert!(sim.world().scripts.buildings.contains_key(&b.id));
        assert_ne!(sim.world().houses[house.id()].technology & (1 << k), 0);
        eprintln!("constructed kind {k} at tick {tick} at {site:?}");
    }
    let refinery = sim
        .world()
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 12)
        .unwrap()
        .id;
    let mut carried = None;
    let mut unloaded = false;
    let mut released = false;
    let limit = tick + 20000;
    while tick < limit {
        tick += 1;
        let p = sim.advance(&assets, tick, viewport);
        assert!(
            matches!(p, Progress::Completed(_)),
            "air delivery tick {tick}: {p:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        );
        let w = sim.world();
        let u = w
            .units()
            .iter()
            .find(|u| u.kind.id() == 16 && u.owner == house && u.alive())
            .expect("the refinery keeps its delivered harvester throughout the test");
        if let UnitLocation::InCarrier(c) = u.location {
            if carried.is_none() {
                eprintln!(
                    "HOUSE allocated harvester {:?} in carrier {c:?} at tick {tick}",
                    u.id
                );
            }
            carried = Some(u.id);
            assert!(w.unit(c).unwrap().transport.cargo.contains(&u.id));
        }
        if carried == Some(u.id) && u.location == UnitLocation::InBuilding(refinery) {
            if !unloaded {
                eprintln!("UNIT unloaded harvester {:?} at tick {tick}", u.id);
            }
            unloaded = true;
            assert_eq!(w.building(refinery).unwrap().access.occupant, Some(u.id));
        }
        if unloaded && u.position().is_some() {
            assert_eq!(carried, Some(u.id));
            released = true;
            eprintln!(
                "BUILD released harvester at tick {tick}; income {:?}",
                w.spice_income
            );
            break;
        }
    }
    assert!(
        carried.is_some() && unloaded && released,
        // coverage-exclude-start: These diagnostics run only when the gameplay test fails.
        "carried={carried:?}, unloaded={unloaded}, released={released}; units={:?}",
        sim.world().units() // coverage-exclude-end
    );
    assert!(sim.world().spice_income[0] >= 7);
}

/// The factory produces a real deferred unit; BUILD releases that same unit.
#[test]
#[ignore = "requires locally extracted stock assets"]
fn native_gameplay_chain_factory_order_and_release() {
    factory_order_and_release(false);
}
#[test]
#[ignore = "requires locally extracted stock assets"]
fn native_gameplay_chain_factory_blocked_exit_airlift() {
    factory_order_and_release(true);
}

fn factory_order_and_release(blocked: bool) {
    use crate::mission::{BuildingKind, Cell, HealthRatio, StructureMode, StructureSpawn};
    use crate::world::{
        control::{Control, Input, InputResult},
        UnitLocation,
    };
    let assets =
        GameAssets::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission.conditions.ending_flags = 0;
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    let origin = Cell::new(24, 24).unwrap();
    for (id, owner, cell) in [
        (3, house, origin),
        (9, house, Cell::new(20, 24).unwrap()),
        (9, House::Harkonnen, Cell::new(40, 40).unwrap()),
    ] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(id).unwrap(),
            cell,
            mode: StructureMode::FindOrCreate {
                scenario_id: id,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.houses[house.id()].active = true;
    world.houses[house.id()].credits = 3000;
    world.house_setup[house.id()]
        .as_mut()
        .unwrap()
        .initial_credits = 3000;
    world.credit_floor = 3000;
    let factory = world
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 3)
        .unwrap()
        .id;
    for y in 18..34 {
        for x in 18..34 {
            let tile = world.map.at_mut(Cell::new(x, y).unwrap());
            if tile.building.is_none() {
                tile.ground = 127;
                tile.overlay = 0;
            }
            tile.revealed = true;
        }
    }
    if blocked {
        // Surround the entire factory with original impassable wall
        // terrain. Leave the rest of the map available for a cargo drop.
        for y in 23..=26 {
            for x in 23..=27 {
                let c = Cell::new(x, y).unwrap();
                if world.map.at(c).building.is_none() {
                    world.map.at_mut(c).ground = assets.world_rules.wall_base + 1;
                    assert_eq!(world.map.spice_class(&assets, c), 11);
                }
            }
        }
    }
    let viewport = Viewport {
        origin: Cell::new(18, 18).unwrap(),
    };
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
    let mut control = Control::default();
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(origin), viewport),
        Ok(InputResult::Panel)
    );
    assert_ne!(
        sim.world().production_mask(&assets, factory).unwrap() & (1 << 13),
        0
    );
    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::Product(13), viewport),
        Ok(InputResult::Changed)
    );
    let unit = sim
        .world()
        .building(factory)
        .unwrap()
        .construction
        .production
        .unwrap()
        .unit
        .unwrap();
    assert_eq!(
        sim.world().unit(unit).unwrap().location,
        UnitLocation::InBuilding(factory)
    );
    let mut carried = false;
    for tick in 1..=12000 {
        let p = sim.advance(&assets, tick, viewport);
        assert!(
            matches!(p, Progress::Completed(_)),
            "factory tick {tick}: {p:?}" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
        );
        let w = sim.world();
        let u = w.unit(unit).expect("production preserves unit identity");
        if let UnitLocation::InCarrier(carrier) = u.location {
            if !carried {
                eprintln!("blocked factory cargo picked up at tick {tick} by {carrier:?}");
            }
            carried = true;
            assert!(w.unit(carrier).unwrap().transport.cargo.contains(&unit));
            assert!(w.building(factory).unwrap().access.occupant.is_none());
        }
        if u.position().is_some() {
            assert_eq!(
                carried, blocked,
                "blocked factory requires the original airlift path" // coverage-exclude: This diagnostic runs only when the gameplay test fails.
            );
            assert_eq!(u.kind.id(), 13);
            assert!(w.building(factory).unwrap().access.occupant.is_none());
            assert!(w
                .building(factory)
                .unwrap()
                .construction
                .production
                .is_none());
            assert!(w.houses[house.id()].credits < 3000);
            assert!(w.scripts.units.contains_key(&unit));
            eprintln!("factory released original order unit {unit:?} at tick {tick}");
            return;
        }
    }
    // coverage-exclude-start: These diagnostics run only when the gameplay test fails.
    panic!(
        "factory did not release ordered unit; blocked={blocked}, carried={carried}, unit={:?}",
        sim.world().unit(unit) // coverage-exclude-end
    );
}

/// A paid dependent order is reconciled by the regular BUILD pass,
/// not by a direct call from the test after removing its prerequisite.
#[test]
fn native_gameplay_chain_technology_loss_refunds_order() {
    use crate::mission::{BuildingKind, Cell, HealthRatio, StructureMode, StructureSpawn};
    use crate::world::construction::Product;
    let a = crate::test_fixtures::assets();
    let h = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&a, h, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    mission.conditions.ending_flags = 0;
    for (kind, x, y) in [(8, 20, 20), (9, 26, 20), (18, 20, 26), (4, 26, 26)] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: h,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: House::Ordos,
        kind: BuildingKind::from_id(8).unwrap(),
        cell: Cell { x: 42, y: 42 },
        mode: StructureMode::FindOrCreate {
            scenario_id: 100,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut w = World::initialize(
        mission,
        &a.catalog,
        &a.battlefield,
        &a.world_rules,
        &a.programs,
    )
    .unwrap();
    let yard = w.buildings()[0].id;
    let outpost = w.buildings()[2].id;
    let mut rng = GameRandom::new([0, 6, 0]);
    w.houses[h.id()].credits = 10000;
    assert!(w
        .request_production(
            &a,
            yard,
            Product::Structure(BuildingKind::from_id(5).unwrap()),
            &mut rng
        )
        .unwrap());
    for _ in 0..3 {
        w.building_economy_tick(&a, yard, &mut rng).unwrap();
    }
    let paid = w
        .building(yard)
        .unwrap()
        .construction
        .production
        .unwrap()
        .paid;
    assert!(paid > 0);
    let credits = w.houses[h.id()].credits;
    w.demolish_building(&a, outpost).unwrap();
    assert_eq!(w.houses[h.id()].technology & (1 << 18), 0);
    let viewport = Viewport {
        origin: Cell { x: 20, y: 20 },
    };
    let mut sim = MissionSimulation::new(w, rng, 0, u64::MAX);
    for tick in 1..=100 {
        let p = sim.advance(&a, tick, viewport);
        assert!(matches!(p, Progress::Completed(_)), "tick {tick}: {p:?}");
        let b = sim.world().building(yard).unwrap();
        if b.construction.production.is_none() {
            assert_eq!(b.construction.choice, 18);
            assert_eq!(
                sim.world().houses[h.id()].credits,
                credits + i32::from(paid)
            );
            return;
        }
    }
    panic!("BUILD pass did not reconcile order"); // coverage-exclude: This diagnostic runs only when the gameplay test fails.
}
