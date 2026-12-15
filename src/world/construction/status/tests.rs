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
        "restriction icon must change pixels"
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
        "completed order must change pixels"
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
