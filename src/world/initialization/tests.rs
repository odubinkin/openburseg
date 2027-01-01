//! Admission and finalization of authored scenario records.

use super::*;
use crate::{
    mission::{HealthRatio, Reinforcement, StructureSpawn, UnitSpawn},
    test_fixtures,
};

const HOUSE: House = House::Atreides;

fn empty_scenario(assets: &GameAssets) -> MissionDefinition {
    let mut mission = MissionDefinition::from_assets(assets, HOUSE, 5).unwrap();
    mission
        .setup
        .retain(|record| matches!(record, Setup::Map(_) | Setup::House(_)));
    mission
}

fn initialize(assets: &GameAssets, mission: MissionDefinition) -> World {
    World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap()
}

#[test]
fn fremen_area_guard_enters_the_world_with_the_deploy_order() {
    let assets = test_fixtures::assets();
    let mut mission = empty_scenario(&assets);
    for (owner, x) in [(House::Fremen, 31), (HOUSE, 35)] {
        mission.setup.push(Setup::Unit(UnitSpawn {
            owner,
            kind: FieldKind::from_id(3).unwrap(),
            cell: Cell { x, y: 32 },
            health: HealthRatio::from_raw(256),
            heading: Heading::from_byte(56),
            order: Order::AreaGuard,
        }));
    }
    let world = initialize(&assets, mission);
    assert_eq!(world.units()[0].owner, House::Fremen);
    assert_eq!(world.units()[0].order, Order::Deploy);
    assert_eq!(world.units()[1].order, Order::AreaGuard);
}

#[test]
fn direct_scenario_structure_uses_foundation_health_and_lookup_reuses_it() {
    let mut assets = test_fixtures::assets();
    let mut mission = empty_scenario(&assets);
    let map = &mut assets.battlefield.maps[usize::from(mission.map_id) - 1];
    map.cells.fill(127);
    let kind = BuildingKind::from_id(9).unwrap();
    let cell = Cell { x: 31, y: 32 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: HOUSE,
        kind,
        cell,
        mode: StructureMode::Direct,
    }));
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: House::Ordos,
        kind: BuildingKind::from_id(8).unwrap(),
        cell,
        mode: StructureMode::FindOrCreate {
            scenario_id: 205,
            declared_health: HealthRatio::from_raw(69),
        },
    }));
    let world = initialize(&assets, mission);
    assert_eq!(world.buildings().len(), 1);
    let building = &world.buildings()[0];
    assert_eq!(world.map.building_at(cell), Some(building.id));
    assert_eq!(building.kind, kind);
    assert_eq!(building.owner, HOUSE);
    assert!(building.construction.foundation_damage);
    let maximum = assets.catalog.buildings[kind.id()].stats.max_health;
    assert_eq!(building.health, maximum - maximum / 2);
    assert_eq!(building.cargo_status, refinery::CargoStatus::Unavailable);
}

#[test]
fn scenario_roster_skips_structures_beyond_the_general_admission_limit() {
    let mut assets = test_fixtures::assets();
    assets.catalog.buildings[15].footprint_id = 0;
    let mut mission = test_fixtures::mission(HOUSE, 5, vec![]);
    let mut sites = (2..36).flat_map(|y| (2..36).map(move |x| Cell { x, y }));
    let capacity = allocation::BUILD_ADMISSION_COUNT - allocation::TERRAIN_ADMISSION_COUNT;
    let mut last = None;
    for site in sites.by_ref().take(capacity + 1) {
        last = Some(site);
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: HOUSE,
            kind: BuildingKind::from_id(15).unwrap(),
            cell: site,
            mode: StructureMode::Direct,
        }));
    }
    let world = initialize(&assets, mission);
    assert_eq!(world.buildings().len(), capacity);
    assert_eq!(world.building_counts(HOUSE)[15], 1024);
    assert!(world.first_free_admission().is_none());
    assert!(world.map.building_at(last.unwrap()).is_none());
}

#[test]
fn aircraft_reinforcements_replace_the_slot_schedule_and_respect_capacity() {
    let assets = test_fixtures::assets();
    let mut mission = empty_scenario(&assets);
    let kind = FieldKind::from_id(0).unwrap();
    let capacity = Category::for_kind(kind).capacity();
    for index in 0..=capacity {
        mission.setup.push(Setup::Reinforcement(Reinforcement {
            slot: index.saturating_sub(1) as u8,
            owner: HOUSE,
            kind,
            location_code: 1 + index as u16,
            delay_passes: 17 + index as u16,
            repeat: index == 1,
        }));
    }
    let world = initialize(&assets, mission);
    assert_eq!(world.units().len(), capacity);
    assert_eq!(world.reinforcements.len(), capacity - 1);
    let first = &world.reinforcements[0];
    assert_eq!(first.slot, 0);
    assert_eq!(first.unit, world.units()[1].id);
    assert_eq!(first.location_code, 2);
    assert_eq!(first.remaining_passes, 18);
    assert!(first.repeat);
    assert_eq!(world.units()[1].location, UnitLocation::Reserve);
    assert_eq!(
        world.units()[1].motion.speed,
        motion::Speed::tune(assets.world_rules.fields[kind.id()].speed_coefficient, 255)
    );
    assert!(!world.field_capacity_available(kind));
}

#[test]
fn mission_snapshot_detaches_conditions_and_preserves_the_legacy_payload() {
    use crate::save::{Input, Save};
    let assets = test_fixtures::assets();
    let mission = MissionDefinition::from_assets(&assets, HOUSE, 5).unwrap();
    let mut legacy = Vec::new();
    mission.write(&mut legacy);
    let original = initialize(&assets, mission);
    let mut trial = original.clone();
    assert!(std::ptr::eq(&*original.mission, &*trial.mission));
    let mut bytes = Vec::new();
    trial.mission.write(&mut bytes);
    assert!(bytes == legacy);
    let mut input = Input::new(&legacy);
    let restored = crate::world::WorldMission::read(&mut input).unwrap();
    assert!(input.bytes.is_empty());
    trial.mission.conditions.ending_flags ^= 1;
    trial.mission.legacy_labels[0].clear();
    trial.mission.setup.clear();
    assert_ne!(trial.mission.conditions, original.mission.conditions);
    assert_eq!(restored, original.mission);
    assert!(!original.mission.setup.is_empty());
}
