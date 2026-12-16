use super::*;
use crate::mission::{MissionDefinition, Order, Reinforcement, Setup};
use crate::world::host::OperandWords;
use crate::world::scripts::{GameRandom, Viewport};

mod rescue_boundaries;

#[test]
fn native_facility_status_footprint_build_callback() {
    use crate::{
        emc::{Module, Program, Step, Vm},
        resources::EmcScript,
    };

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let facility = world
        .buildings()
        .iter()
        .find(|building| building.kind.id() == 12 && building.access.occupant.is_none())
        .unwrap()
        .clone();
    let payload = world.deployed_fields().next().unwrap().id;
    world.units[payload.0].location = UnitLocation::InBuilding(facility.id);
    let mut rng = GameRandom::new([147, 91, 130]);
    for (status, occupant, remaining, expected) in [
        (0, None, 0, CargoStatus::Empty),
        (1, None, 0, CargoStatus::Reserved),
        (2, None, 0, CargoStatus::Ready),
        (0xffff, None, 0, CargoStatus::Unavailable),
        (0xfffe, None, 0, CargoStatus::Empty),
        (0xfffe, Some(payload), 1, CargoStatus::Reserved),
        (0xfffe, Some(payload), 0, CargoStatus::Ready),
    ] {
        let building = &mut world.buildings[facility.id.0];
        building.access.occupant = occupant;
        building.construction.repair_remaining = remaining;
        let code = [0x2300u16, status, 0x4e04, 0x4801];
        let program = Program::decode(
            Module::Build,
            &EmcScript {
                order: vec![0],
                bytecode: code.into_iter().flat_map(u16::to_be_bytes).collect(),
            },
        )
        .unwrap();
        for (overlay, painted) in [(19, 0), (20, 20), (33, 0), (34, 34), (124, 124)] {
            let mut vm = Vm::new(&program, 0).unwrap();
            assert_eq!(vm.step(&program).unwrap(), Step::Advanced);
            let Step::Callback(request) = vm.step(&program).unwrap() else {
                panic!("expected BUILD status callback"); // coverage-exclude: This diagnostic runs only when the transport test fails.
            };
            for &c in &facility.footprint {
                let tile = world.map.at_mut(c);
                tile.ground = 419;
                tile.overlay = overlay;
                tile.owner = None;
                tile.revealed = true;
            }
            let reply = world
                .building_callback_with_words(
                    &assets,
                    facility.id,
                    request,
                    &vm,
                    &mut rng,
                    OperandWords::Entity,
                    None,
                )
                .unwrap()
                .unwrap();
            assert_eq!(reply.reply.value, 0);
            assert_eq!(world.building(facility.id).unwrap().cargo_status, expected);
            for &c in &facility.footprint {
                let tile = world.map.at(c);
                assert_eq!(
                    tile.overlay, painted,
                    "status {status:#06x}, overlay {overlay}" // coverage-exclude: This diagnostic runs only when the transport test fails.
                );
                assert_eq!(tile.ground, 419);
                assert_eq!(tile.owner, Some(facility.owner));
                assert_eq!(tile.building, Some(facility.id));
                assert!(tile.revealed);
            }
        }
    }
    let actor = Target::Unit(payload);
    let target = Target::Building(facility.id);
    for (occupant, status, overlay) in [
        (None, CargoStatus::Reserved, 0),
        (Some(payload), CargoStatus::Ready, 33),
    ] {
        let building = &mut world.buildings[facility.id.0];
        building.access.occupant = occupant;
        building.cargo_status = CargoStatus::Ready;
        world.map.at_mut(facility.origin).overlay = 33;
        world.set_object_link(&assets, target, Some(actor));
        assert_eq!(world.object_link(target), Some(actor));
        assert_eq!(world.building(facility.id).unwrap().cargo_status, status);
        assert_eq!(world.map.at(facility.origin).overlay, overlay);
        world.map.at_mut(facility.origin).overlay = 33;
        world.clear_object_link(&assets, target);
        assert_eq!(world.object_link(target), None);
        let expected = if occupant.is_none() {
            CargoStatus::Empty
        } else {
            CargoStatus::Ready
        };
        assert_eq!(world.building(facility.id).unwrap().cargo_status, expected);
        assert_eq!(world.map.at(facility.origin).overlay, overlay);
    }
}

#[test]
fn reservation_clear_distinguishes_unregistered_and_retiring_footprints() {
    let assets = crate::test_fixtures::assets();
    let mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let b = w
        .active_buildings()
        .find(|b| {
            b.access.occupant.is_none()
                && assets.catalog.buildings[b.kind.id()].stats.flags & 16 != 0
        })
        .unwrap()
        .clone();
    let u = w.deployed_fields().next().unwrap().id;
    w.set_object_link(&assets, Target::Building(b.id), None);
    assert_eq!(w.facility_link(b.id), None);
    assert_eq!(
        w.building(b.id).unwrap().cargo_status,
        CargoStatus::Reserved
    );
    w.clear_object_link(&assets, Target::Building(b.id));
    assert_eq!(w.building(b.id).unwrap().cargo_status, CargoStatus::Empty);
    w.set_object_link(&assets, Target::Building(b.id), Some(Target::Unit(u)));
    assert_eq!(
        w.building(b.id).unwrap().cargo_status,
        CargoStatus::Reserved
    );
    for &c in &b.footprint {
        w.map.at_mut(c).building = None;
    }
    w.unlink_object(&assets, Target::Building(b.id));
    assert_eq!(w.building(b.id).unwrap().cargo_status, CargoStatus::Empty);
    // A live allocation can lose all of its registrations when a
    // different building's demolition clears a shared footprint.
    assert!(b
        .footprint
        .iter()
        .all(|&c| w.map.at(c).building == Some(b.id)));
    w.set_object_link(&assets, Target::Building(b.id), Some(Target::Unit(u)));
    // Simulate demolition after footprint removal but before link cleanup.
    // Unlinking the cargo must leave the retired footprint empty.
    w.buildings[b.id.0].construction.footprint_retired = true;
    for &c in &b.footprint {
        w.map.at_mut(c).building = None;
    }
    w.unlink_object(&assets, Target::Building(b.id));
    assert_eq!(w.building(b.id).unwrap().cargo_status, CargoStatus::Empty);
    assert!(b.footprint.iter().all(|&c| w.map.at(c).building.is_none()));
}

#[test]
fn native_reference_cleanup_preserves_unpaired_suspended_words() {
    use crate::mission::{HealthRatio, UnitSpawn};
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    for (i, k) in [7, 7, 16].into_iter().enumerate() {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner: house,
            kind: FieldKind::from_id(k).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: Cell {
                x: 20 + i as u8,
                y: 20,
            },
            heading: Heading::from_byte(0),
            order: Order::Guard,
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
    let ids = w.units().iter().map(|u| u.id).collect::<Vec<_>>();
    let target = ids[0];
    let mut rng = GameRandom::new([147, 91, 130]);
    let reserve = w
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let partner = w
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let t = Some(Target::Unit(target));
    use crate::world::{geometry::Direction, route::Route};
    let path = Route {
        steps: vec![Direction::East, Direction::North],
        cost: 1,
        terminated: true,
    };
    for id in [ids[1], ids[2], reserve, partner] {
        let u = w.unit_mut(id).unwrap();
        u.attack_target = t;
        u.movement_target = t;
        u.transport.link = t;
        u.motion.route.install(&path);
    }
    assert_eq!(w.count_deployed(house, 7), 2);
    assert!(w.field_exists(Some(house), Some(FieldKind::from_id(7).unwrap())));
    w.suspend_payload(&assets, target, UnitLocation::Reserve)
        .unwrap();
    assert_eq!(w.count_deployed(house, 7), 1);
    assert_eq!(w.unit(ids[1]).unwrap().movement_target, None);
    assert_eq!(w.unit(ids[1]).unwrap().attack_target, None);
    assert_eq!(w.linked_target(ids[1]), None);
    assert_eq!(
        w.unit(ids[1])
            .unwrap()
            .motion
            .route
            .directions()
            .collect::<Vec<_>>(),
        path.steps
    );
    assert_eq!(w.unit(ids[2]).unwrap().attack_target, t);
    assert_eq!(w.unit(reserve).unwrap().movement_target, t);
    assert_eq!(w.unit(reserve).unwrap().attack_target, t);
    assert_eq!(w.linked_target(reserve), t);
    w.unit_mut(target).unwrap().transport.link = Some(Target::Unit(partner));
    let rank = w.allocation_rank(target).unwrap();
    assert!(w.script_target_exists(Target::Unit(target)));
    w.release_unit(&assets, target).unwrap();
    assert!(!w.script_target_exists(Target::Unit(target)));
    for id in [ids[1], ids[2], reserve, partner] {
        assert_eq!(
            w.query_unit_with_words(&assets, id, 1, OperandWords::Entity)
                .unwrap(),
            Some(0)
        );
    }
    assert_eq!(w.linked_target(ids[1]), None);
    assert_eq!(w.linked_target(ids[2]), None);
    assert_eq!(w.linked_target(partner), None);
    assert_eq!(w.linked_target(reserve), t);
    assert_eq!(w.unit(ids[1]).unwrap().attack_target, None);
    assert_eq!(w.unit(ids[2]).unwrap().attack_target, t);
    assert_eq!(w.unit(reserve).unwrap().attack_target, t);
    assert_eq!(w.unit(reserve).unwrap().movement_target, t);
    assert_eq!(w.unit(partner).unwrap().attack_target, t);
    assert_eq!(w.unit(partner).unwrap().movement_target, t);
    let replacement = w
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    assert_ne!(replacement, target);
    assert_eq!(w.allocation_rank(replacement), Some(rank));
    assert_eq!(w.linked_target(reserve), t);
    assert!(!w.script_target_exists(Target::Unit(target)));
    w.unit_mut(replacement).unwrap().combat.target_disabled = true;
    let link = Some(Target::Unit(replacement));
    let observer = w.unit_mut(ids[1]).unwrap();
    observer.transport.link = link;
    observer.attack_target = link;
    observer.movement_target = link;
    w.release_unit_slot(&assets, replacement).unwrap();
    let observer = w.unit(ids[1]).unwrap();
    assert_eq!(observer.transport.link, link);
    assert_eq!(observer.attack_target, link);
    assert_eq!(observer.movement_target, link);
}

#[test]
fn native_reference_cleanup_release_scope_matrix() {
    use crate::mission::{
        BuildingKind, HealthRatio, StructureMode, StructureSpawn, TeamSpawn, UnitSpawn,
    };
    use crate::world::{geometry::Direction, route::Route, teams::Staging};

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    for (i, k) in [7, 7, 16].into_iter().enumerate() {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner: house,
            kind: FieldKind::from_id(k).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: Cell {
                x: 20 + i as u8,
                y: 20,
            },
            heading: Heading::from_byte(0),
            order: Order::Guard,
        }));
    }
    for (i, k) in [15, 16, 12, 13].into_iter().enumerate() {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: house,
            kind: BuildingKind::from_id(k).unwrap(),
            cell: Cell {
                x: 20 + 5 * i as u8,
                y: 35,
            },
            mode: StructureMode::FindOrCreate {
                scenario_id: i as u16,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    let mut base = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let ids: Vec<_> = base.units().iter().map(|u| u.id).collect();
    let victim = ids[0];
    let observer = ids[1];
    let harvester = ids[2];
    let mut rng = GameRandom::new([2, 3, 4]);
    let detached = base
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let paired = base
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let placed_turret = base
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 15)
        .unwrap()
        .id;
    let detached_turret = base
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 16)
        .unwrap()
        .id;
    let facility = base
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 12)
        .unwrap()
        .id;
    let paired_facility = base
        .buildings()
        .iter()
        .find(|b| b.kind.id() == 13)
        .unwrap()
        .id;
    // The detached turret is an allocated yard product and cannot
    // participate in ordinary placed-building traversal.
    base.buildings[detached_turret.0].construction.deferred = true;
    let team = base
        .create_team(
            &assets,
            TeamSpawn {
                owner: house,
                script_entry: 0,
                movement_class: 1,
                min_members: 1,
                max_members: 4,
            },
        )
        .unwrap()
        .unwrap();
    let target = Some(Target::Unit(victim));
    base.attach_team(team, victim).unwrap();
    base.set_team_target(team, target, Staging::Ready).unwrap();
    let path = Route {
        steps: vec![Direction::East, Direction::North],
        cost: 1,
        terminated: true,
    };
    for id in [observer, harvester, detached, paired] {
        let u = base.unit_mut(id).unwrap();
        u.attack_target = target;
        u.movement_target = target;
        u.transport.link = target;
        u.motion.route.install(&path);
    }
    for id in [placed_turret, detached_turret] {
        base.buildings[id.0].construction.turret_target = target;
    }
    for id in [facility, paired_facility] {
        base.set_object_link(&assets, Target::Building(id), target);
    }
    {
        let mut w = base.clone();
        w.unit_mut(victim).unwrap().transport.link = Some(Target::Building(paired_facility));
        let speed = crate::world::motion::Speed {
            throttle: 7,
            cadence: 9,
            phase: 3,
            stride: 2,
        };
        w.unit_mut(victim).unwrap().motion.speed = speed;
        w.unit_mut(victim).unwrap().motion.route.install(&path);
        let count = w.field_active_order().len();
        w.suspend_payload(&assets, victim, UnitLocation::Reserve)
            .unwrap();
        assert_eq!(w.field_active_order().len(), count);
        assert!(w.unit(victim).is_some());
        assert!(w.unit(victim).unwrap().position().is_none());
        assert_eq!(w.unit(victim).unwrap().motion.speed, speed);
        assert_eq!(
            w.unit(victim)
                .unwrap()
                .motion
                .route
                .directions()
                .collect::<Vec<_>>(),
            path.steps
        );
        assert_eq!(w.facility_link(paired_facility), None);
        assert_eq!(w.facility_link(facility), Some(victim));
        assert_eq!(
            w.building(facility).unwrap().cargo_status,
            CargoStatus::Reserved
        );
        assert_eq!(
            w.allocated_building(placed_turret)
                .unwrap()
                .construction
                .turret_target,
            None
        );
        assert_eq!(
            w.allocated_building(detached_turret)
                .unwrap()
                .construction
                .turret_target,
            target
        );
    }
    for presence in [FieldPresence::Deployed, FieldPresence::Allocated] {
        for disabled in [false, true] {
            for link_to_facility in [false, true] {
                let mut w = base.clone();
                let partner = if link_to_facility {
                    Target::Building(paired_facility)
                } else {
                    Target::Unit(paired)
                };
                let u = w.unit_mut(victim).unwrap();
                u.combat.target_disabled = disabled;
                u.transport.link = Some(partner);
                let count = w.field_active_order().len();
                let old_quota = w.owner_quota_used(&assets, house);
                w.release_unit_slot_in(&assets, victim, presence).unwrap();
                assert!(w.unit(victim).is_none());
                assert_eq!(w.field_active_order().len(), count - 1);
                assert_eq!(w.owner_quota_used(&assets, house), old_quota - 1);
                assert_eq!(w.team_of(victim), None);
                assert_eq!(
                    w.team_state(team).unwrap().target,
                    if disabled { target } else { None }
                );
                assert_eq!(w.team_state(team).unwrap().staging, Staging::Ready);
                for id in [observer, harvester, detached, paired] {
                    let visited =
                        id == observer || id == harvester || presence == FieldPresence::Allocated;
                    let clears = visited && !disabled;
                    let u = w.unit(id).unwrap();
                    assert_eq!(u.movement_target, if clears { None } else { target });
                    assert_eq!(
                        u.attack_target,
                        if clears && id != harvester {
                            None
                        } else {
                            target
                        }
                    );
                    assert_eq!(
                        u.transport.link,
                        if clears || (id == paired && !link_to_facility) {
                            None
                        } else {
                            target
                        }
                    );
                    assert_eq!(u.motion.route.directions().collect::<Vec<_>>(), path.steps);
                }
                assert_eq!(
                    w.allocated_building(placed_turret)
                        .unwrap()
                        .construction
                        .turret_target,
                    if disabled { target } else { None }
                );
                assert_eq!(
                    w.allocated_building(detached_turret)
                        .unwrap()
                        .construction
                        .turret_target,
                    if disabled || presence == FieldPresence::Deployed {
                        target
                    } else {
                        None
                    }
                );
                assert_eq!(w.facility_link(facility), Some(victim));
                assert_eq!(
                    w.building(facility).unwrap().cargo_status,
                    CargoStatus::Reserved
                );
                assert_eq!(
                    w.facility_link(paired_facility),
                    if link_to_facility { None } else { Some(victim) }
                );
                // BUILD[2] consumes the stale unpaired reservation
                // without accidentally rebinding it to a new actor.
                let vm = w.scripts.buildings[&facility].vm.clone();
                let reply = w
                    .building_callback_with_words(
                        &assets,
                        facility,
                        crate::emc::CallbackRequest {
                            module: Module::Build,
                            slot: 2,
                        },
                        &vm,
                        &mut rng,
                        OperandWords::Entity,
                        None,
                    )
                    .unwrap()
                    .unwrap();
                assert_eq!(reply.reply.value, 0);
                assert_eq!(w.facility_link(facility), None);
                assert_eq!(
                    w.building(facility).unwrap().cargo_status,
                    CargoStatus::Empty
                );
            }
        }
    }
}

#[test]
fn native_reference_cleanup_building_demolition_retains_unmatched_state() {
    use crate::world::{geometry::Direction, route::Route};

    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let facility = world
        .active_buildings()
        .find(|b| b.kind.id() == 12 && b.access.occupant.is_none())
        .unwrap()
        .id;
    let target = Some(Target::Building(facility));
    let active = world.deployed_fields().next().unwrap().id;
    let detached = world
        .create_transport_actor(
            &assets,
            house,
            FieldKind::from_id(7).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut GameRandom::new([147, 91, 130]),
        )
        .unwrap()
        .unwrap();
    let route = Route {
        steps: vec![Direction::East, Direction::North],
        cost: 1,
        terminated: true,
    };
    for id in [active, detached] {
        let unit = world.unit_mut(id).unwrap();
        unit.movement_target = target;
        unit.attack_target = target;
        unit.transport.link = target;
        unit.motion.route.install(&route);
    }
    world.demolish_building(&assets, facility).unwrap();
    assert!(!world.script_target_exists(Target::Building(facility)));
    for (id, expected) in [(active, None), (detached, target)] {
        let unit = world.unit(id).unwrap();
        assert_eq!(unit.movement_target, expected);
        assert_eq!(unit.attack_target, expected);
        assert_eq!(unit.transport.link, target);
        assert_eq!(
            unit.motion.route.directions().collect::<Vec<_>>(),
            route.steps
        );
    }
}

#[test]
fn sardaukar_reinforcement_reads_signed_retained_tallies() {
    let assets = crate::test_fixtures::assets();
    let mut initial = World::from_assets(&assets, House::Atreides, 4).unwrap();
    initial.reinforcements.retain(|record| record.slot == 1);
    let record = &mut initial.reinforcements[0];
    let id = record.unit;
    record.remaining_passes = 1;
    record.repeat = false;
    let owner = House::Sardaukar;
    assert_eq!(initial.unit(id).unwrap().owner, owner);
    let viewport = Viewport {
        origin: Cell { x: 20, y: 20 },
    };
    // provenance: Bytes generated by the preceding engine from this test's authored seed.
    let seed = GameRandom::controlled_sequence(&[118, 142, 44, 193, 78, 250, 70], 13);
    for (tallies, delivered) in [([255u8, 10], true), ([255, 11], false), ([5, 5], false)] {
        let mut world = initial.clone();
        let mut random = seed;
        for (kind, value) in [3, 5].into_iter().zip(tallies) {
            let kind = FieldKind::from_id(kind).unwrap();
            let previous = world.owned_field_count(owner, kind) as u8;
            world.adjust_field_type_tally(owner, kind, value.wrapping_sub(previous) as i8);
        }

        let report = world
            .reinforcement_pass(&assets, viewport, &mut random)
            .unwrap();
        assert_eq!(report.loaded, usize::from(delivered), "tallies={tallies:?}");
        if delivered {
            assert!(matches!(
                world.unit(id).unwrap().location,
                UnitLocation::InCarrier(_)
            ));
            assert!(world.reinforcements.is_empty());
            let mut expected = seed;
            for _ in 0..7 {
                expected.next_byte();
            }
            assert_eq!(random, expected);
            assert_eq!(random.controlled_draws(), 7);
        } else {
            assert_eq!(world.unit(id).unwrap().location, UnitLocation::Reserve);
            assert_eq!(world.reinforcements[0].remaining_passes, 10);
            assert_eq!(random, seed);
        }
        eprintln!(
            "native Sardaukar tallies {tallies:?}: delivered={delivered}, RNG {:?}",
            random.state()
        );
    }
}

#[test]
fn shared_carrier_preserves_blocked_head_and_redeploys_in_order() {
    let assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    mission
        .setup
        .retain(|s| !matches!(s, Setup::Reinforcement(_)));
    for slot in 0..2 {
        mission.setup.push(Setup::Reinforcement(Reinforcement {
            slot,
            owner: house,
            kind: FieldKind::from_id(7).unwrap(),
            location_code: 0,
            delay_passes: 1,
            repeat: false,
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
    let ids = w
        .reinforcements()
        .iter()
        .map(|r| r.unit)
        .collect::<Vec<_>>();
    let mut rng = GameRandom::new([147, 91, 130]);
    let viewport = Viewport {
        origin: Cell { x: 20, y: 20 },
    };
    let report = w.reinforcement_pass(&assets, viewport, &mut rng).unwrap();
    assert_eq!(report.loaded, 2);
    let UnitLocation::InCarrier(c) = w.unit(ids[1]).unwrap().location else {
        panic!("cargo") // coverage-exclude: This diagnostic runs only when the transport test fails.
    };
    let cells = (1..63)
        .flat_map(|y| (1..63).map(move |x| Cell { x, y }))
        .filter(|&p| w.map.active(p) && w.cargo_placement(&assets, ids[1], p) == Ok(true))
        .take(2)
        .collect::<Vec<_>>();
    let first = cells[0];
    let second = cells[1];
    // Position the aircraft at the test landing point. Its air class
    // has no independent ground occupancy; this isolates unload.
    w.unit_mut(c).unwrap().location = UnitLocation::Deployed(Position::center(first));
    w.unit_mut(c).unwrap().movement_target = Some(Target::Cell(first));
    let n = w.units().len();
    let hp = w.unit(ids[1]).unwrap().health;
    assert_eq!(w.unit(c).unwrap().transport.cargo, [ids[1], ids[0]]);
    assert!(w.unload_carrier_for_unit(&assets, c, None).unwrap());
    assert_eq!(w.unit(c).unwrap().transport.cargo, [ids[0]]);
    assert_eq!(w.map.at(first).unit, Some(ids[1]));
    assert_eq!(w.unit(ids[1]).unwrap().health, hp);
    assert!(!w.unload_carrier_for_unit(&assets, c, None).unwrap());
    assert_eq!(w.cargo_head(c), Some(ids[0]));
    assert_eq!(w.unit(ids[0]).unwrap().location, UnitLocation::InCarrier(c));
    assert_eq!(
        w.unit(ids[0]).unwrap().transport.drop_candidate,
        Some(Position::center(first))
    );
    w.unit_mut(c).unwrap().location = UnitLocation::Deployed(Position::center(second));
    assert!(w.unload_carrier_for_unit(&assets, c, None).unwrap());
    assert_eq!(w.cargo_head(c), None);
    assert_eq!(w.map.at(second).unit, Some(ids[0]));
    assert_eq!(w.units().len(), n);
    assert!(w.reinforcements().is_empty());
}
