use super::*;

#[test]
fn captured_vehicle_factory_reads_the_child_in_its_cargo_slot() {
    use crate::mission::{HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn};

    let assets = crate::test_fixtures::assets();
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 33, y: 34 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: OWNER,
        kind: BuildingKind::from_id(4).unwrap(),
        cell: site,
        mode: StructureMode::FindOrCreate {
            scenario_id: 49,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let id = world.map.at(site).building.unwrap();
    let product = Product::Field(FieldKind::from_id(9).unwrap());
    let mut rng = GameRandom::new([53, 83, 207]);
    assert_eq!(
        world.request_production(&assets, id, product, &mut rng),
        Ok(true)
    );
    let child = world.building(id).unwrap().access.occupant.unwrap();
    let factory = &mut world.buildings[id.0];
    factory.construction.faction = House::Ordos;
    factory.construction.choice = 11;
    let control = Control {
        selection: Some(Selection::Building(id)),
        ..Control::default()
    };
    world.observe_selected_production_status(&control);
    assert_eq!(world.building(id).unwrap().construction.choice, 9);

    world.release_unit(&assets, child).unwrap();
    assert_eq!(
        world.captured_product_kind(world.building(id).unwrap()),
        None
    );
}

#[test]
fn vehicle_click_distinguishes_an_available_repair_bay_a_busy_bay_and_an_enemy_structure() {
    use crate::{
        mission::{HealthRatio, MissionDefinition, Order, Setup, StructureMode, StructureSpawn},
        presentation::live::Camera,
    };

    let assets = crate::test_fixtures::assets();
    let mut mission = MissionDefinition::from_assets(&assets, OWNER, 5).unwrap();
    let bay_cell = Cell { x: 39, y: 33 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: OWNER,
        kind: BuildingKind::from_id(13).unwrap(),
        cell: bay_cell,
        mode: StructureMode::FindOrCreate {
            scenario_id: 63,
            declared_health: HealthRatio::from_raw(256),
        },
    }));
    let world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let tank = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let blocker = world.map.at(Cell { x: 24, y: 26 }).unit.unwrap();
    let bay = world.map.at(bay_cell).building.unwrap();
    let enemy_cell = Cell { x: 45, y: 43 };
    let enemy = world.map.at(enemy_cell).building.unwrap();
    let viewport = Camera::new(&world).viewport();

    for (occupied, cell, order, building) in [
        (false, bay_cell, Order::Retreat, bay),
        (true, bay_cell, Order::AreaGuard, bay),
        (false, enemy_cell, Order::Move, enemy),
    ] {
        let mut world = world.clone();
        if occupied {
            world.buildings[bay.0].access.occupant = Some(blocker);
        }
        let mut rng = GameRandom::new([83, 97, 209]);
        let mut control = Control {
            selection: Some(Selection::Unit(tank)),
            retained_building: Some(bay),
            ..Control::default()
        };
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut rng,
                Input::A(cell),
                viewport,
                true,
            ),
            Ok(InputResult::Changed)
        );
        let actor = world.unit(tank).unwrap();
        assert_eq!(actor.order, order);
        assert_eq!(actor.movement_target, Some(Target::Building(building)));
        if order == Order::Retreat {
            assert_eq!(world.building(bay).unwrap().access.reserved_for, Some(tank));
            assert_eq!(actor.attack_target, None);
        } else {
            assert_eq!(actor.attack_target, Some(Target::Building(building)));
            assert_eq!(world.building(bay).unwrap().access.reserved_for, None);
        }
        assert_eq!(control.selection, Some(Selection::Building(bay)));
    }
}
