use super::*;
use crate::{
    mission::{
        BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode, StructureSpawn,
    },
    presentation::live::{self, Camera},
    world::{
        control::{Control, Selection},
        refinery::CargoStatus,
        scripts::GameRandom,
    },
};

#[test]
fn palace_readiness_marker_stays_hidden_during_aim_and_at_the_ground_limit() {
    use crate::world::control::{Input, InputResult};

    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let site = Cell { x: 29, y: 30 };
    let mission = crate::test_fixtures::mission(
        owner,
        5,
        vec![Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(2).unwrap(),
            cell: site,
            mode: StructureMode::FindOrCreate {
                scenario_id: 163,
                declared_health: HealthRatio::from_raw(256),
            },
        })],
    );
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let palace = world.map.at(site).building.unwrap();
    let viewport = Camera::new(&world).viewport();
    let mut control = Control::default();
    let mut random = GameRandom::new([87, 239, 37]);
    world
        .palace_tick(&assets, palace, viewport, &mut random)
        .unwrap();
    assert!(world.palace_ready(palace));
    world.tick_building_indicator(&assets, palace);
    assert_eq!(world.building_marker(palace), Some(Marker::Ready(6)));
    for _ in 0..2 {
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut random,
                Input::A(site),
                viewport,
                true,
            ),
            Ok(InputResult::Changed)
        );
    }
    assert_eq!(world.palace.targeting, Some(palace));
    world.tick_building_indicator(&assets, palace);
    assert!(world.building_marker(palace).is_none());
    assert_eq!(
        control.apply_with_panel_entry(&assets, &mut world, &mut random, Input::B, viewport, true,),
        Ok(InputResult::Changed)
    );
    assert!(world.palace.targeting.is_none());

    world.field_allocations.availability.ground_blocked = true;
    world.tick_building_indicator(&assets, palace);
    let status = world.building_status(&assets, palace, true).unwrap();
    assert_eq!(status.restriction, Some(Restriction::Ground));
    assert!(status.marker.is_none());
    world.field_allocations.availability.ground_blocked = false;
    world.tick_building_indicator(&assets, palace);
    assert_eq!(world.building_marker(palace), Some(Marker::Ready(6)));
}

#[test]
fn enemy_yard_status_reports_production_without_a_selected_house_indicator() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let yard = world.map.building_at(Cell { x: 45, y: 43 }).unwrap();
    let mut random = GameRandom::new([87, 239, 37]);
    assert_eq!(
        world.request_production(
            &assets,
            yard,
            crate::world::construction::Product::Structure(BuildingKind::from_id(9).unwrap()),
            &mut random,
        ),
        Ok(true)
    );
    world.tick_building_indicator(&assets, yard);
    assert_eq!(
        world.building_status(&assets, yard, true),
        Some(BuildingStatus {
            message: Message::Producing,
            restriction: None,
            hud_restricted: false,
            marker: None,
        })
    );
}

#[test]
fn capacity_limits_select_the_first_applicable_restriction() {
    let all_full = Capacity {
        structures_full: true,
        ground_full: true,
        owner_quota_full: true,
        aircraft_full: true,
    };
    let quota_only = Capacity {
        owner_quota_full: true,
        ..Capacity::default()
    };
    for kind in [3, 4, 7, 10, 11] {
        assert_eq!(
            production_restriction(kind, House::Atreides, false, all_full),
            Some(Restriction::Ground)
        );
        assert_eq!(
            production_restriction(kind, House::Atreides, false, quota_only),
            Some(Restriction::OwnerQuota)
        );
        assert_eq!(
            production_restriction(kind, House::Atreides, true, all_full),
            None
        );
        assert_eq!(
            production_restriction(kind, House::Atreides, false, Capacity::default()),
            None
        );
    }
    for (kind, house, upgrading, expected) in [
        (8, House::Atreides, true, Some(Restriction::Structures)),
        (2, House::Atreides, true, Some(Restriction::Ground)),
        (2, House::Ordos, false, None),
        (5, House::Harkonnen, false, Some(Restriction::Aircraft)),
        (5, House::Harkonnen, true, None),
        (9, House::Atreides, false, None),
    ] {
        assert_eq!(
            production_restriction(kind, house, upgrading, all_full),
            expected
        );
    }
}

#[test]
fn production_messages_prioritize_upgrade_then_link_funds_and_completion() {
    use crate::world::palace::Weapon;
    for (kind, producer, upgrading, linked, blocked, remaining, expected, code) in [
        (8, true, true, false, true, 0, Message::Upgrading, 0x90),
        (8, true, false, false, true, 0, Message::ChooseProduct, 41),
        (
            8,
            true,
            false,
            true,
            true,
            0,
            Message::InsufficientCredits,
            40,
        ),
        (8, true, false, true, false, 1, Message::Producing, 46),
        (8, true, false, true, false, 0, Message::ReadyToPlace, 38),
        (4, true, false, true, false, 0, Message::ReadyToDeploy, 39),
        (
            2,
            false,
            false,
            false,
            false,
            0,
            Message::Palace(Weapon::Missile),
            42,
        ),
        (9, false, false, true, true, 1, Message::None, 0),
    ] {
        let message = production_message(
            kind,
            producer,
            upgrading,
            linked,
            blocked,
            remaining,
            Weapon::Missile,
        );
        assert_eq!(message, expected);
        assert_eq!(message.source_id(), code);
        assert_eq!(
            message.shows_production_progress(),
            matches!(expected, Message::InsufficientCredits | Message::Producing)
        );
    }
    assert_eq!(Message::Palace(Weapon::Fremen).source_id(), 43);
    assert_eq!(Message::Palace(Weapon::Saboteur).source_id(), 44);
}

#[test]
fn native_building_status_markers_and_hud() {
    let a = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut m = MissionDefinition::from_assets(&a, house, 5).unwrap();
    m.setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    for (kind, x, y) in [(8, 23, 23), (3, 27, 23), (9, 23, 27), (5, 27, 27)] {
        m.setup.push(Setup::Structure(StructureSpawn {
            owner: house,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    let mut w =
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap();
    let yard = w.buildings()[0].id;
    let factory = w.buildings()[1].id;
    let windtrap = w.buildings()[2].id;
    let hightech = w.buildings()[3].id;
    let camera = Camera {
        x: 22 * 32,
        y: 22 * 32,
    };
    let draw = |w: &World, selected| {
        live::render::render_battlefield(
            &a,
            w,
            camera,
            &Control {
                selection: Some(Selection::Building(selected)),
                ..Default::default()
            },
            (0, 0),
            1000,
            None,
            None,
            None,
        )
        .unwrap()
    };
    w.houses[house.id()].unit_limit = 100;
    assert_eq!(
        w.building_status(&a, factory, true).unwrap().restriction,
        None
    );
    let allowed = draw(&w, factory);
    w.houses[house.id()].unit_limit = 0;
    w.tick_building_indicator(&a, factory);
    let denied = w.building_status(&a, factory, true).unwrap();
    assert_eq!(denied.restriction, Some(Restriction::OwnerQuota));
    assert!(denied.hud_restricted);
    assert!(
        allowed.rgba != draw(&w, factory).rgba,
        "restriction icon must change pixels" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    assert!(
        !w.building_status(&a, hightech, true)
            .unwrap()
            .hud_restricted
    );
    w.houses[house.id()].credits = 10000;
    let mut rng = GameRandom::new([0, 6, 0]);
    assert_eq!(
        w.building_status(&a, yard, true).unwrap().message,
        Message::ChooseProduct
    );
    assert!(w
        .request_production(
            &a,
            yard,
            Product::Structure(BuildingKind::from_id(9).unwrap()),
            &mut rng
        )
        .unwrap());
    assert_eq!(
        w.building_status(&a, yard, true).unwrap().message,
        Message::Producing
    );
    // Observe the producing bar after the first debit gives it a nonzero width.
    w.building_economy_tick(&a, yard, &mut rng).unwrap();
    let producing = draw(&w, yard);
    for _ in 0..300 {
        w.building_economy_tick(&a, yard, &mut rng).unwrap();
        if w.building(yard).unwrap().cargo_status == CargoStatus::Ready {
            break;
        }
    }
    assert_eq!(
        w.building_status(&a, yard, true).unwrap().message,
        Message::ReadyToPlace
    );
    w.tick_building_indicator(&a, yard);
    assert_eq!(w.building_marker(yard), Some(Marker::Ready(3)));
    w.indicator_selection = Some(yard);
    w.tick_building_indicator(&a, yard);
    assert_eq!(w.building_marker(yard), None);
    assert!(
        producing.rgba != draw(&w, yard).rgba,
        "completed order must change pixels" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    w.set_building_repair(&a, yard, true).unwrap();
    assert_eq!(w.building_marker(yard), Some(Marker::Repair(3)));
    w.indicator_selection = None;
    w.tick_building_indicator(&a, yard);
    assert_eq!(w.building_marker(yard), Some(Marker::Ready(3)));
    w.indicator_selection = Some(yard);
    w.tick_building_indicator(&a, yard);
    assert_eq!(w.building_marker(yard), Some(Marker::Repair(3)));
    w.houses[house.id()].power_used = 101;
    w.houses[house.id()].power_produced = 100;
    w.tick_building_indicator(&a, windtrap);
    assert_eq!(w.building_marker(windtrap), Some(Marker::PowerShortage));
    w.set_building_repair(&a, windtrap, true).unwrap();
    assert_eq!(w.building_marker(windtrap), Some(Marker::Repair(3)));
    w.cancel_production(&a, yard).unwrap();
    assert_eq!(
        w.building_status(&a, yard, true).unwrap().message,
        Message::ChooseProduct
    );
}

#[test]
fn restored_panel_marker_preserves_latches_until_the_adjacent_descriptor_is_released() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let first = Cell { x: 25, y: 31 };
    let second = Cell { x: 28, y: 31 };
    let fillers = [Cell { x: 32, y: 31 }, Cell { x: 36, y: 31 }];
    let mission = crate::test_fixtures::mission(
        owner,
        5,
        [
            Setup::Map(1),
            Setup::Structure(StructureSpawn {
                owner,
                kind: BuildingKind::from_id(8).unwrap(),
                cell: first,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 8,
                    declared_health: HealthRatio::from_raw(256),
                },
            }),
            Setup::Structure(StructureSpawn {
                owner,
                kind: BuildingKind::from_id(9).unwrap(),
                cell: second,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 9,
                    declared_health: HealthRatio::from_raw(256),
                },
            }),
        ]
        .into_iter()
        .chain(fillers.into_iter().enumerate().map(|(index, cell)| {
            Setup::Structure(StructureSpawn {
                owner,
                kind: BuildingKind::from_id(9).unwrap(),
                cell,
                mode: StructureMode::FindOrCreate {
                    scenario_id: 10 + index as u16,
                    declared_health: HealthRatio::from_raw(256),
                },
            })
        }))
        .collect(),
    );
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let yard = world.map.at(first).building.unwrap();
    let adjacent = world.map.at(second).building.unwrap();
    world.refresh_panel_indicator(&assets, yard);
    assert!(world.restored_building_indicator_sprite(yard).is_none());
    world.show_building_indicator(&assets, yard, Marker::Ready(255));
    assert_eq!(world.building_marker(yard), None);
    world.show_building_indicator(&assets, yard, Marker::Ready(3));
    world.show_building_indicator(&assets, yard, Marker::Repair(3));
    let resident = world.published_building_indicator(yard).unwrap();
    let state = world.building(yard).unwrap().construction.indicator;
    assert!(state.latched(IndicatorMode::Ready));
    assert!(state.latched(IndicatorMode::Repair));
    assert_eq!(state.image(), Some(Marker::Repair(3)));
    assert_eq!(state.period(), 6);

    for cell in fillers {
        let id = world.map.at(cell).building.unwrap();
        world.show_building_indicator(&assets, id, Marker::PowerShortage);
    }
    world.show_building_indicator(&assets, adjacent, Marker::PowerShortage);
    assert!(world.map.marker_blocks_adjacent_panel_refresh(adjacent));
    world.refresh_panel_indicator(&assets, yard);
    assert!(world.restored_building_indicator_sprite(yard).is_none());
    let mut always_refresh = world.clone();
    always_refresh.refresh_resident_panel_marker(&assets, yard);
    assert!(always_refresh
        .restored_building_indicator_sprite(yard)
        .is_some());
    assert_eq!(
        always_refresh.published_building_indicator(yard),
        Some(resident)
    );
    let alternate = always_refresh
        .building(yard)
        .unwrap()
        .construction
        .indicator;
    assert_eq!(alternate.latches, state.latches);
    assert_eq!(alternate.period(), state.period());

    let adjacent_before = world.published_building_indicator(adjacent).unwrap();
    world.clear_building_indicator_mode(adjacent, IndicatorMode::Power);
    assert!(!world.map.marker_blocks_adjacent_panel_refresh(adjacent));
    world.show_building_indicator(&assets, adjacent, Marker::PowerShortage);
    assert!(world.map.marker_blocks_adjacent_panel_refresh(adjacent));
    assert_ne!(
        world.published_building_indicator(adjacent).unwrap().2,
        adjacent_before.2
    );
    world.refresh_panel_indicator(&assets, yard);
    assert!(world.restored_building_indicator_sprite(yard).is_none());
    world.clear_building_indicator_mode(adjacent, IndicatorMode::Power);
    world.refresh_panel_indicator(&assets, yard);
    assert!(world.restored_building_indicator_sprite(yard).is_some());
    assert_eq!(world.published_building_indicator(yard), Some(resident));
    assert!(world
        .building(yard)
        .unwrap()
        .construction
        .indicator
        .latched(IndicatorMode::Ready));
}

#[test]
fn selected_palace_retains_its_recharge_hud_till_the_dying_record_is_removed() {
    let assets = crate::test_fixtures::assets();
    let owner = House::Atreides;
    let site = Cell { x: 29, y: 32 };
    let kind = BuildingKind::from_id(2).unwrap();
    let mut mission = MissionDefinition::from_assets(&assets, owner, 9).unwrap();
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner,
        kind,
        cell: site,
        mode: StructureMode::FindOrCreate {
            scenario_id: 2,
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
    let palace = world.map.at(site).building.unwrap();
    world.buildings[palace.0].construction.palace.delay = 7;
    let health = world.building(palace).unwrap().health;
    assert_eq!(world.damage_building(&assets, palace, health), Ok(true));
    assert!(world.building_status(&assets, palace, false).is_none());
    let status = world.building_status(&assets, palace, true).unwrap();
    assert!(status.hud_restricted);
    assert_eq!(
        status.message,
        Message::Palace(crate::world::palace::Weapon::Fremen)
    );
    world.show_building_indicator(&assets, palace, Marker::Ready(6));
    assert_eq!(world.building_marker(palace), None);
    world.demolish_building(&assets, palace).unwrap();
    assert!(world.building_status(&assets, palace, true).is_none());
}
