//! Construction wear, demolitions, and arrivals with authored world fixtures.

use super::*;
use crate::test_fixtures;

const OWNER: House = House::Atreides;

#[test]
fn animating_visible_refinery_tiles_reveals_partial_shroud() {
    let mut assets = test_fixtures::assets();
    assets.catalog.buildings[12].footprint_id = 6;
    assets.battlefield.animations.footprints[6]
        .cells
        .extend([(2, 0), (2, 1)]);
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let refinery = world.map.at(Cell { x: 37, y: 30 }).building.unwrap();
    let cell = Cell { x: 39, y: 30 };
    assert_eq!(world.map.at(cell).building, Some(refinery));
    let tile = world.map.at_mut(cell);
    tile.overlay = assets.world_rules.fog[15] - 1;
    tile.revealed = false;
    let b = &mut world.buildings[refinery.0];
    b.cargo_status = CargoStatus::Reserved;
    b.construction.visual.initialized = true;
    b.construction.visual.facility_timer = 1;
    let viewport = crate::world::scripts::Viewport {
        origin: Cell { x: 32, y: 25 },
    };
    world
        .tick_building_visual(
            &assets,
            refinery,
            1,
            viewport,
            &mut GameRandom::new([43, 91, 175]),
        )
        .unwrap();
    assert_eq!(
        world.map.at(cell).ground,
        assets.world_rules.facility_animation_tiles[0][1]
    );
    assert!(world.map.at(cell).revealed);
    let former_tile = Cell { x: 39, y: 31 };
    world.map.clear_building_cell(former_tile);
    let previous_ground = world.map.at(former_tile).ground;
    world
        .tick_building_visual(
            &assets,
            refinery,
            20,
            viewport,
            &mut GameRandom::new([83, 199, 41]),
        )
        .unwrap();
    assert_eq!(world.map.at(former_tile).ground, previous_ground);
}

#[test]
fn low_power_writes_both_live_and_terrain_health_ceilings_before_wear() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
    let wall = BuildingKind::from_id(14).unwrap();
    let yard_health = world.building(yard).unwrap().health;
    let yard_limit = assets.catalog.buildings[8].stats.max_health / 2;
    let wall_health = assets.catalog.buildings[14].stats.max_health;
    let wall_limit = wall_health / 2;
    let terrain = world.begin_terrain_placement(OWNER, wall, wall_health);
    world.houses[OWNER.id()].power_used = 120;
    world.houses[OWNER.id()].power_produced = 10;
    world.damage_protected = true;
    assert!(world.power_degradation(&assets, OWNER).unwrap() > 1);
    assert_eq!(
        world.retained_terrain_health(wall),
        Some((wall_health, wall_limit))
    );
    assert_eq!(world.building(yard).unwrap().health, yard_health);
    assert_eq!(
        world.building(yard).unwrap().construction.health_limit,
        yard_limit
    );

    world.damage_protected = false;
    world.power_degradation(&assets, OWNER).unwrap();
    assert!(world.retained_terrain_health(wall).unwrap().0 < wall_health);
    let before = world.building(yard).unwrap().health;
    assert!(before < yard_health);
    world.release_terrain_admission(terrain);

    assets.world_rules.foundation_decay[OWNER.id()] = 4;
    world.buildings[yard.0].construction.foundation_damage = true;
    assert_eq!(world.foundation_decay(&assets, yard), Ok(true));
    assert_eq!(world.building(yard).unwrap().health, before - 4);
    let weakened_health = world.building(yard).unwrap().health;
    assets.world_rules.foundation_decay[OWNER.id()] = weakened_health;
    assets.programs.remove(&crate::emc::Module::Build);
    assert_eq!(
        world.foundation_decay(&assets, yard),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(world.building(yard).unwrap().health, weakened_health);
    world.buildings[yard.0].health = yard_limit;
    assert_eq!(world.foundation_decay(&assets, yard), Ok(false));
}

#[test]
fn demolition_installs_rubble_then_registers_survivors_and_records_the_rebuild_site() {
    let mut assets = test_fixtures::assets();
    assets.world_rules.buildings[8].survivor_chance = 256;
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let origin = Cell { x: 27, y: 24 };
    let yard = world.map.at(origin).building.unwrap();
    let footprint = world.building(yard).unwrap().footprint.clone();
    let health = world.building(yard).unwrap().health;
    let mut random = GameRandom::new([19, 92, 147]);
    assert_eq!(world.damage_building(&assets, yard, health), Ok(true));
    world.finish_demolition(&assets, yard, &mut random).unwrap();

    assert!(world.building(yard).is_none());
    assert!(footprint
        .iter()
        .all(|&cell| world.map.building_at(cell).is_none()));
    assert!(world.rebuild_orders[OWNER.id()]
        .iter()
        .flatten()
        .any(|order| { order.kind.id() == 8 && order.cell == origin }));
    let infantry = footprint
        .into_iter()
        .filter_map(|cell| world.map.at(cell).unit)
        .filter_map(|id| world.unit(id))
        .collect::<Vec<_>>();
    assert!(!infantry.is_empty());
    for unit in infantry {
        assert_eq!(
            (unit.kind.id(), unit.owner, unit.order),
            (4, OWNER, Order::Retreat)
        );
    }
}

#[test]
fn enemy_demolition_creates_moving_survivors_only_when_the_owner_has_room() {
    let mut assets = test_fixtures::assets();
    assets.world_rules.buildings[8].survivor_chance = 256;
    let base = World::from_assets(&assets, OWNER, 5).unwrap();
    let origin = Cell { x: 45, y: 43 };
    let yard = base.map.at(origin).building.unwrap();
    let owner = base.building(yard).unwrap().owner;
    let footprint = base.building(yard).unwrap().footprint.clone();
    assert_ne!(owner, OWNER);
    for (quota, expected) in [(0, false), (u16::MAX, true)] {
        let mut world = base.clone();
        world.houses[owner.id()].unit_limit = quota;
        let health = world.building(yard).unwrap().health;
        assert_eq!(world.damage_building(&assets, yard, health), Ok(true));
        world
            .finish_demolition(&assets, yard, &mut GameRandom::new([38, 167, 71]))
            .unwrap();
        assert!(world.building(yard).is_none());
        let units: Vec<_> = footprint
            .iter()
            .filter_map(|&cell| world.map.at(cell).unit)
            .collect();
        assert_eq!(!units.is_empty(), expected);
        for id in units {
            let survivor = world.unit(id).unwrap();
            assert_eq!(survivor.kind.id(), 4);
            assert_eq!(survivor.owner, owner);
            assert_eq!(survivor.order, Order::Move);
        }
    }
}

#[test]
fn demolishing_retained_terrain_releases_its_count_and_only_records_nonzero_types() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let origin = Cell { x: 0, y: 0 };
    let mut random = GameRandom::new([61, 85, 119]);
    for type_id in [0, 14] {
        let kind = BuildingKind::from_id(type_id).unwrap();
        let health = assets.catalog.buildings[kind.id()].stats.max_health;
        let before = world.terrain_type_count(OWNER, kind).unwrap();
        world.begin_terrain_placement(OWNER, kind, health);
        assert_eq!(world.terrain_type_count(OWNER, kind), Some(before + 1));
        world
            .finish_retained_terrain_demolition(&assets, OWNER, kind, &mut random)
            .unwrap();
        assert_eq!(world.terrain_type_count(OWNER, kind), Some(before));
        assert_eq!(world.map.building_at(origin), None);
        let recorded = world.rebuild_orders[OWNER.id()]
            .iter()
            .flatten()
            .any(|order| order.kind == kind && order.cell == origin);
        assert_eq!(recorded, type_id != 0);
    }
}

#[test]
fn allied_arrival_puts_cargo_inside_and_a_dead_facility_releases_the_actor() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 27, y: 24 };
    let yard = world.map.at(site).building.unwrap();
    let friendly = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let second = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    let mut random = GameRandom::new([19, 92, 147]);
    let wrong = Position::center(Cell { x: 24, y: 26 });
    assert_eq!(
        world.enter_building_at(&assets, friendly, yard, wrong, &mut random),
        Err(LiveError::InvalidPosition)
    );

    let arrival = Position::center(site);
    let interior = world
        .enter_building_at(&assets, friendly, yard, arrival, &mut random)
        .unwrap();
    assert_eq!(
        interior,
        Position {
            x: 28 * 256,
            y: 25 * 256
        }
    );
    let actor = world.unit(friendly).unwrap();
    assert_eq!(actor.location, UnitLocation::InBuilding(yard));
    assert_eq!(actor.transport.drop_candidate, Some(interior));
    assert_eq!(
        world.building(yard).unwrap().access.occupant,
        Some(friendly)
    );
    assert_eq!(
        world.building(yard).unwrap().cargo_status,
        CargoStatus::Reserved
    );
    let seed = random;
    assert_eq!(
        world.enter_building_at(&assets, friendly, yard, arrival, &mut random),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(
        world.unit(friendly).unwrap().location,
        UnitLocation::InBuilding(yard)
    );
    assert_eq!(
        world.building(yard).unwrap().access.occupant,
        Some(friendly)
    );
    assert_eq!(random, seed);

    let health = world.building(yard).unwrap().health;
    assert_eq!(world.damage_building(&assets, yard, health), Ok(true));
    assert!(world.unit(friendly).is_none());
    assert_eq!(
        world.enter_building_at(&assets, second, yard, arrival, &mut random),
        Ok(arrival)
    );
    assert!(world.unit(second).is_none());
}

#[test]
fn direct_demolition_releases_ready_facility_cargo() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 27, y: 24 };
    let yard = world.map.at(site).building.unwrap();
    let friendly = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let product = super::super::Product::Structure(BuildingKind::from_id(14).unwrap());
    assert_eq!(
        world.request_production(&assets, yard, product, &mut GameRandom::new([52, 99, 14])),
        Ok(true)
    );
    let child = world.structure_child(yard).unwrap();
    assets.catalog.buildings[8].stats.flags |= 16;
    world
        .receive_allied_building_payload(&assets, friendly, yard)
        .unwrap();
    assert_eq!(
        world.building(yard).unwrap().cargo_status,
        CargoStatus::Ready
    );
    world.demolish_building(&assets, yard).unwrap();
    assert!(world.unit(friendly).is_none());
    assert!(world.building(yard).is_none());
    assert!(world.allocated_building(child).is_none());
}

#[test]
fn saboteur_arrival_uses_its_suspended_position_for_the_hostile_blast() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 45, y: 43 };
    let yard = world.map.at(site).building.unwrap();
    let defender = world.building(yard).unwrap().owner;
    let health = world.building(yard).unwrap().health;
    let mut random = GameRandom::new([92, 184, 27]);
    let actor = world
        .create_positioned_ground(
            &assets,
            OWNER,
            FieldKind::from_id(6).unwrap(),
            Cell { x: 40, y: 39 },
            Heading::from_byte(23),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let arrival = Position::center(site);
    assert_eq!(
        world.enter_building_at(&assets, actor, yard, arrival, &mut random),
        Ok(arrival)
    );
    assert!(world.unit(actor).is_none());
    assert_eq!(world.building(yard).unwrap().owner, defender);
    assert_eq!(world.building(yard).unwrap().health, health);
    assert!(world
        .impact_cues
        .iter()
        .any(|impact| impact.effect == 4 && impact.position == Position::OFF_MAP));
}
