//! Retained cursor state during placement and password transitions.

use super::*;

#[test]
fn finishing_grid_placement_consumes_the_relative_offset_and_releases_its_pan() {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, crate::mission::House::Atreides, 5).unwrap();
    let mut camera = Camera { x: 640, y: 640 };
    let control = Control::default();
    let mode = CursorMode::Grid {
        limit: (256, 192),
        extent: (24, 16),
    };
    let mut nav = Navigation::new((130, 97));
    assert_eq!(
        nav.observe_gameplay_input(Some(Button::A), None, camera, &assets, &world, &control),
        None
    );
    assert_eq!(nav.queued_controller_button(), Some(Button::A));
    nav.finish_input(camera, mode);
    assert_eq!(nav.queued_controller_button(), None);
    assert_eq!(nav.point(), (128, 96));
    assert_eq!(
        nav.placement_return_mode((16, 8)),
        CursorMode::Grid {
            limit: (256, 192),
            extent: (16, 8)
        }
    );
    nav.move_without_poll(&mut camera, mode, Some((19, -7)));
    nav.move_without_poll(&mut camera, mode, None);
    assert_eq!((camera.x, camera.y), (678, 626));
    nav.finish_placement(camera);
    assert_eq!(nav.point(), (144, 112));
    assert_eq!(nav.placement_return_mode((16, 8)), CursorMode::Ordinary);
    nav.move_without_poll(&mut camera, CursorMode::Ordinary, None);
    assert_eq!((camera.x, camera.y), (678, 626));
}

#[test]
fn password_battlefield_samples_confirm_after_the_scripted_cursor_offset_finishes() {
    let mut camera = Camera { x: 640, y: 640 };
    let mut nav = Navigation::new((128, 96));
    nav.cursor.queue_displacement((21, -8));
    let mode = CursorMode::Ordinary;
    assert_eq!(
        nav.step_password_battlefield(&mut camera, Region::Full, mode, [0, 0], 64),
        None
    );
    assert_eq!(nav.cursor.scripted.unwrap().remaining(), (5, 0));
    assert_eq!(nav.queued_controller_button(), None);
    assert_eq!(
        nav.step_password_battlefield(&mut camera, Region::Full, mode, [0, 0], 64),
        None
    );
    assert_eq!(nav.cursor.scripted.unwrap().remaining(), (0, 0));
    assert_eq!(
        nav.step_password_battlefield(&mut camera, Region::Full, mode, [0, 0], 64),
        None
    );
    assert!(nav.cursor.scripted.is_none());
    assert_eq!(
        nav.step_password_battlefield(&mut camera, Region::Full, mode, [0, 8], 0),
        Some(40)
    );
    assert_eq!(nav.queued_controller_button(), None);
    assert_eq!(
        nav.step_password_battlefield(&mut camera, Region::Full, mode, [0, 0], 64),
        Some(64)
    );
    assert_eq!(nav.queued_controller_button(), Some(Button::A));
    nav.apply_battlefield_cursor_y(117);
    assert_eq!(nav.point().1, 117);
}

#[test]
fn committing_a_palace_target_clears_the_next_queued_controller_press() {
    use crate::{
        mission::{
            BuildingKind, HealthRatio, House, MissionDefinition, Setup, StructureMode,
            StructureSpawn,
        },
        world::{palace::Weapon, scripts::GameRandom},
    };

    let house = House::Harkonnen;
    let mut assets = crate::test_fixtures::assets();
    assets.world_rules.palace_weapon[house.id()] = Weapon::Missile;
    let mut mission = MissionDefinition::from_assets(&assets, house, 5).unwrap();
    let origin = Cell { x: 34, y: 32 };
    mission.setup.push(Setup::Structure(StructureSpawn {
        owner: house,
        kind: BuildingKind::from_id(2).unwrap(),
        cell: origin,
        mode: StructureMode::FindOrCreate {
            scenario_id: 37,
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
    let camera = Camera::new(&world);
    let palace = world.map.at(origin).building.unwrap();
    let mut random = GameRandom::new([31, 88, 217]);
    for _ in 0..120 {
        if world.palace_ready(palace) {
            break;
        }
        world
            .palace_tick(&assets, palace, camera.viewport(), &mut random)
            .unwrap();
    }
    assert!(world.palace_ready(palace));
    let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
    let mut control = Control::default();
    let mut nav = Navigation::new((128, 96));
    for _ in 0..2 {
        assert_eq!(
            nav.dispatch_gameplay_input(&assets, &mut sim, &mut control, camera, Input::A(origin)),
            Ok(InputResult::Changed),
        );
    }
    assert_eq!(sim.world().palace.targeting, Some(palace));
    assert_eq!(
        nav.observe_gameplay_input(
            Some(Button::A),
            None,
            camera,
            &assets,
            sim.world(),
            &control
        ),
        None
    );
    assert_eq!(nav.queued_controller_button(), Some(Button::A));
    let target = Cell { x: 40, y: 39 };
    assert_eq!(
        nav.dispatch_gameplay_input(&assets, &mut sim, &mut control, camera, Input::A(target)),
        Ok(InputResult::Changed)
    );
    assert_eq!(nav.queued_controller_button(), None);
    assert_eq!(sim.world().palace.targeting, None);
    assert!(!sim.world().palace_ready(palace));
}
