//! Route admission and movement cost checks on an authored map.

use super::*;
use crate::world::UnitLocation;

const OWNER: House = House::Atreides;
const RIVAL: House = House::Harkonnen;

#[test]
fn traversal_cost_distinguishes_sabotage_capture_reservations_and_physical_steps() {
    let rules = WorldRules::synthetic();
    let saboteur = Actor {
        id: UnitId(11),
        kind: FieldKind::from_id(6).unwrap(),
        owner: OWNER,
        controlled: false,
        encodable: true,
        movement_class: 1,
        target: Some(Target::Unit(UnitId(23))),
    };
    let opposing = FieldOccupant {
        identity: Some(UnitId(23)),
        encoded_target: saboteur.target,
        effective_owner: RIVAL,
        movement_class: 0,
    };
    let floor = CellTraversal {
        active: true,
        terrain_class: 0,
        tile_owner: RIVAL,
        occupant: None,
        building: None,
    };
    assert_eq!(
        cell_cost(
            &rules,
            OWNER,
            saboteur,
            CellTraversal {
                occupant: Some(opposing),
                ..floor
            },
            false
        ),
        CellCost::SpecialTarget
    );
    assert_eq!(CellCost::SpecialTarget.score(), 0);
    assert_eq!(CellCost::EnterAvailable.score(), -1);
    let wall = CellTraversal {
        terrain_class: 11,
        ..floor
    };
    assert_eq!(
        cell_cost(&rules, OWNER, saboteur, wall, false),
        CellCost::Terrain(0)
    );
    let rough = rules.terrain[11].rough;
    assert_eq!(
        step_speed(&rules, saboteur, 11, 100, 100),
        Some((255, rough))
    );
    assert_eq!(
        step_speed(&rules, saboteur, 11, 40, 100),
        Some((192, rough))
    );

    let soldier = Actor {
        kind: FieldKind::from_id(7).unwrap(),
        target: None,
        ..saboteur
    };
    assert_eq!(
        cell_cost(&rules, OWNER, soldier, floor, false),
        CellCost::Terrain(159)
    );
    assert_eq!(
        cell_cost(&rules, OWNER, soldier, floor, true),
        CellCost::Terrain(101)
    );
    assert_eq!(
        cell_cost(
            &rules,
            OWNER,
            soldier,
            CellTraversal {
                terrain_class: -1,
                ..floor
            },
            false
        ),
        CellCost::Blocked
    );
    assert_eq!(step_speed(&rules, soldier, 12, 40, 100), Some((72, false)));
    assert_eq!(
        Actor {
            controlled: true,
            ..soldier
        }
        .effective_owner(),
        House::Ordos
    );

    let station = BuildingOccupant {
        encoded_target: Some(BuildingId(7)),
        owner: OWNER,
        capturable: true,
        allowed_cargo: 1 << 7,
        reserved_for: None,
        free: true,
    };
    let doorway = CellTraversal {
        building: Some(station),
        ..floor
    };
    assert_eq!(
        cell_cost(&rules, OWNER, soldier, doorway, false),
        CellCost::EnterAvailable
    );
    assert_eq!(route_score(&rules, OWNER, soldier, doorway, false), 256);
    assert_eq!(route_score(&rules, OWNER, soldier, doorway, true), 0);
    let occupied = BuildingOccupant {
        free: false,
        reserved_for: Some(soldier.id),
        ..station
    };
    assert_eq!(occupied.entry(soldier), Entry::Requested);
    assert_eq!(
        BuildingOccupant {
            reserved_for: None,
            ..occupied
        }
        .entry(soldier),
        Entry::Denied
    );
}

#[test]
fn refinery_targets_keep_their_origin_aim_and_harvester_route_destination_distinct() {
    use crate::{mission::Heading, world::allocation::FieldPresence};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let refinery = Cell { x: 37, y: 30 };
    let facility = world.map.at(refinery).building.unwrap();
    let target = Target::Building(facility);
    let start = Cell { x: 36, y: 30 };
    let id = world
        .create_positioned_ground(
            &assets,
            OWNER,
            FieldKind::from_id(16).unwrap(),
            start,
            Heading::from_byte(64),
            FieldPresence::Deployed,
            &mut crate::world::scripts::GameRandom::new([65, 125, 187]),
        )
        .unwrap()
        .unwrap();
    assert_eq!(world.target_cell(target), Some(refinery));
    assert_eq!(
        world.target_position(&assets, target),
        Some(Position {
            x: 38 * 256,
            y: 31 * 256
        })
    );
    assert_eq!(
        world.route_destination(id, target),
        Some(Cell { x: 39, y: 31 })
    );
    let yard = Cell { x: 27, y: 24 };
    let target = Target::Building(world.map.building_at(yard).unwrap());
    assert_eq!(world.route_destination(id, target), Some(yard));
    let goal = Cell { x: 36, y: 29 };
    let route = world
        .plan_unit_route(&assets, id, Target::Cell(goal))
        .unwrap();
    assert_eq!(route.steps, [Direction::North]);
    assert_eq!(route.cost, 0);
    assert!(route.terminated);
    assert_eq!(world.unit(id).unwrap().cell(), Some(start));
}

#[test]
fn inline_half_cell_positions_keep_their_fraction_and_outside_steps_do_not_move_the_unit() {
    use crate::{mission::Heading, world::motion::MotionState};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 1).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let actor = world.map.at(cell).unit.unwrap();
    let half = Position {
        x: 23 * 256,
        y: 26 * 256 + 128,
    };
    let point = Target::from_inline_position(half).unwrap();
    assert_eq!(point.inline_cell(), Some(cell));
    assert_eq!(point.inline_position(), Some(half));
    assert_eq!(
        Target::from_inline_position(Position::center(cell)),
        Some(Target::Cell(cell))
    );
    assert_eq!(
        Target::from_inline_position(Position {
            x: half.x + 1,
            ..half
        }),
        None
    );
    assert_eq!(
        world.target_position(&assets, Target::Unit(actor)),
        world.unit(actor).unwrap().position()
    );

    let boundary = Position { x: 128, y: half.y };
    world.unit_mut(actor).unwrap().location = UnitLocation::Deployed(boundary);
    world.unit_mut(actor).unwrap().motion = MotionState::new(Heading::from_byte(192));
    let proposed = world.prepare_unit_step(&assets, actor, None).unwrap();
    assert_eq!(proposed.decision, StepDecision::Rejected);
    assert_eq!(world.unit(actor).unwrap().position(), Some(boundary));
    assert!(world.traversal_at(&assets, Cell { x: 64, y: 0 }).is_none());

    let boundary = Position {
        x: 63 * 256,
        y: half.y,
    };
    world.unit_mut(actor).unwrap().location = UnitLocation::Deployed(boundary);
    world.unit_mut(actor).unwrap().motion = MotionState::new(Heading::from_byte(64));
    assert!(assets
        .geometry
        .adjacent(boundary, Heading::from_byte(64))
        .cell()
        .is_none());
    assert_eq!(
        world
            .prepare_unit_step(&assets, actor, None)
            .unwrap()
            .decision,
        StepDecision::Rejected
    );
    assert_eq!(world.unit(actor).unwrap().position(), Some(boundary));
}

#[test]
fn route_search_rejects_north_edge_detours_outside_the_map() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 1).unwrap();
    let actor = world.units()[0].id;
    let start = Cell { x: 2, y: 0 };
    let goal = Cell { x: 4, y: 0 };
    world.unit_mut(actor).unwrap().location = UnitLocation::Deployed(Position::center(start));
    for y in 0..=2 {
        for x in 1..=6 {
            let tile = world.map.at_mut(Cell { x, y });
            tile.ground = 127;
            tile.overlay = 0;
        }
    }
    let route = world
        .plan_unit_route(&assets, actor, Target::Cell(goal))
        .unwrap();
    assert!(route.steps.is_empty());
    assert_eq!(route.cost, 0);
    assert!(route.terminated);
    assert_eq!(world.unit(actor).unwrap().cell(), Some(start));
}

#[test]
fn vacant_build_registration_still_gates_facility_entry_from_retained_metadata() {
    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 1).unwrap();
    let cell = Cell { x: 31, y: 38 };
    let rank = world.first_free_admission().unwrap();
    let kind = BuildingKind::from_id(13).unwrap();
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    assets.world_rules.buildings[kind.id()].allowed_cargo |= 1 << 9;
    world.initialize_unplaced_admission(rank, OWNER, kind, 41);
    world.map.at_mut(cell).building = Some(BuildingId(0));
    world.map.clear_registration_target(cell);
    world
        .map
        .restore_registration_target(cell, rank, actor, None);

    let gate = world.traversal_at(&assets, cell).unwrap();
    let facility = gate.building.unwrap();
    assert_eq!(facility.owner, OWNER);
    assert_eq!(
        facility.encoded_target,
        Some(BuildingId::dormant_admission(rank))
    );
    let actor = world
        .traversal_actor(
            &assets,
            actor,
            facility.encoded_target.map(Target::Building),
        )
        .unwrap();
    assert_eq!(facility.entry(actor), Entry::Available);
    assert_eq!(
        route_score(&assets.world_rules, OWNER, actor, gate, false),
        256
    );
    world.map.at_mut(cell).overlay = 128;
    assert!(world.traversal_at(&assets, cell).is_none());
}

#[test]
fn a_shared_registration_can_name_a_reset_field_and_a_vacant_building() {
    use crate::{
        mission::Heading,
        world::{map::FieldMarker, scripts::GameRandom},
    };

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let cell = Cell { x: 33, y: 41 };
    let rank = world.first_free_admission().unwrap();
    let building_kind = BuildingKind::from_id(13).unwrap();
    let mut random = GameRandom::new([83, 163, 52]);
    let first_aircraft = world
        .create_transport_actor(
            &assets,
            OWNER,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(24),
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.initialize_unplaced_admission(rank, OWNER, building_kind, 42);
    let tile = world.map.at_mut(cell);
    tile.building = Some(BuildingId(0));
    tile.unit = Some(first_aircraft);
    world
        .map
        .restore_registration_target(cell, rank, first_aircraft, None);
    // The combined index remains after the FIELD endpoint is reset.
    world.map.at_mut(cell).unit = None;
    assert_eq!(
        world.map.at(cell).field_marker(),
        Some(FieldMarker::Unissued(rank))
    );
    assert_eq!(world.field_marker_position(cell), Some(Position::default()));

    let traversal = world.traversal_at(&assets, cell).unwrap();
    assert_eq!(
        traversal.occupant,
        Some(FieldOccupant {
            identity: None,
            encoded_target: Some(Target::Unit(first_aircraft)),
            effective_owner: RIVAL,
            movement_class: 4,
        })
    );
    let facility = traversal.building.unwrap();
    assert_eq!(
        facility.encoded_target,
        Some(BuildingId::dormant_admission(rank))
    );
    assert_eq!(facility.owner, OWNER);
    assert_eq!(
        facility.allowed_cargo,
        assets.world_rules.buildings[building_kind.id()].allowed_cargo
    );
    assert_eq!(
        world.inline_assignment_target(first_aircraft, Target::Cell(cell), false, cell),
        Some(Target::Unit(first_aircraft))
    );
    let observer = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let linked = Some(Target::Unit(first_aircraft));
    let observer_unit = world.unit_mut(observer).unwrap();
    observer_unit.attack_target = linked;
    observer_unit.movement_target = linked;
    let aircraft_kind = FieldKind::from_id(0).unwrap();
    let tally = world.owned_field_count(RIVAL, aircraft_kind) as u8;
    world.release_registered_field(&assets, cell).unwrap();
    assert!(world.unit(first_aircraft).is_some());
    assert_eq!(world.unit(observer).unwrap().attack_target, None);
    assert_eq!(world.unit(observer).unwrap().movement_target, None);
    assert_eq!(
        world.owned_field_count(RIVAL, aircraft_kind),
        usize::from(tally.wrapping_sub(1))
    );
    assert_eq!(
        world.traversal_at(&assets, cell).unwrap().building,
        Some(facility)
    );
}
