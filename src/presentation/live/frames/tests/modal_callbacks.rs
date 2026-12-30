use super::*;
use crate::{
    battlefield::sprites::SpriteImageUpdate,
    pause::{Outcome, Screen},
    test_fixtures,
    world::{scheduler::MissionSimulation, scripts::GameRandom},
};

#[test]
fn returning_to_settings_drains_pending_images_before_clearing_the_screen() {
    const DOWN: u8 = 2;
    const ACCEPT: u8 = 16;
    const START: u8 = 128;
    let assets = test_fixtures::mission_return_assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut simulation =
        MissionSimulation::new(world, GameRandom::new([72, 139, 213]), 12, u64::MAX);
    let mut frames = MissionFrames::default();
    let mut menu = PauseMenu::open(&assets, &mut simulation, 0).unwrap();
    menu.graphics.ui = 115;

    let mut step_until = |menu: &mut PauseMenu,
                          simulation: &mut MissionSimulation,
                          held,
                          ready: fn(&PauseMenu) -> bool| {
        assert_eq!(
            frames.step_pause(&assets, simulation, menu, held).unwrap(),
            Outcome::Active
        );
        for _ in 0..120 {
            if ready(menu) {
                return;
            }
            assert_eq!(
                frames.step_pause(&assets, simulation, menu, 0).unwrap(),
                Outcome::Active
            );
        }
        panic!("settings transition did not complete"); // coverage-exclude: This diagnostic runs only when the test fails.
    };
    for option in 2..=3 {
        step_until(&mut menu, &mut simulation, DOWN, |menu| !menu.moving());
        assert_eq!(menu.option, option);
        step_until(&mut menu, &mut simulation, 0, |menu| !menu.moving());
    }
    step_until(&mut menu, &mut simulation, ACCEPT, |menu| {
        menu.screen == Screen::Password && !menu.moving()
    });
    step_until(
        &mut menu,
        &mut simulation,
        START,
        PauseMenu::settings_clear_pending,
    );
    assert_eq!(menu.graphics.ui, 115);

    let mut images = ImagePublication::seed(&assets, simulation.world(), 27, None);
    let frigate = images.bank(ImageBank::Frigate).unwrap().clone();
    images.stage_frame(
        &assets,
        vec![SpriteImageUpdate::Frigate(1)],
        |_| Vec::new(),
        27,
    );
    assert_eq!(images.bank(ImageBank::Frigate), Some(&frigate));
    frames.images = Some(images);
    let display_tick = simulation.display_tick();

    assert_eq!(
        frames
            .step_pause(&assets, &mut simulation, &mut menu, 0)
            .unwrap(),
        Outcome::Active
    );
    assert!(menu.settings_clear_pending());
    assert_eq!(simulation.display_tick(), display_tick + 1);
    let uploaded = frames
        .images
        .as_ref()
        .unwrap()
        .bank(ImageBank::Frigate)
        .unwrap();
    assert_eq!(
        uploaded.as_ref(),
        &assets.battlefield.sprites.frigate_variants[1]
    );
    assert_eq!(
        frames
            .step_pause(&assets, &mut simulation, &mut menu, 0)
            .unwrap(),
        Outcome::Active
    );
    assert!(!menu.settings_clear_pending());
    assert_eq!(simulation.tick(), 12);
}

#[test]
fn opening_a_facility_panel_hides_the_hud_and_drains_images_before_the_clear() {
    let assets = test_fixtures::mission_return_assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 5).unwrap();
    let power = world
        .buildings()
        .iter()
        .find(|building| building.owner == house && building.kind.id() == 9)
        .unwrap()
        .id;
    world.houses[house.id()].power_used = 31;
    world.houses[house.id()].power_produced = 75;
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let control = Control {
        selection: Some(Selection::Building(power)),
        ..Control::default()
    };
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 73, 8);
    let before = frames.history().hud_history().unwrap();
    assert!(before.visible()[1].is_some());
    let published = frames.published().unwrap().clone();
    frames.begin_panel(&world, power);
    let hidden = frames.history().hud_history().unwrap();
    assert!(hidden.visible()[1].is_none());
    assert_eq!(hidden.images(&assets.live), before.images(&assets.live));
    assert_eq!(frames.published(), Some(&published));

    let mut simulation =
        MissionSimulation::new(world, GameRandom::new([73, 150, 221]), 8, u64::MAX);
    simulation.enable_sound(crate::audio::dispatch::Preferences::default());
    let deadline = simulation.sound().unwrap().music_deadline;
    let display_tick = simulation.display_tick();
    let mut images = ImagePublication::seed(&assets, simulation.world(), 73, Some(hidden));
    let before = images.bank(ImageBank::Frigate).unwrap().clone();
    images.stage_frame(
        &assets,
        vec![SpriteImageUpdate::Frigate(1)],
        |_| Vec::new(),
        73,
    );
    assert_eq!(images.bank(ImageBank::Frigate), Some(&before));
    frames.images = Some(images);

    assert!(frames.observe_panel_clear_wait(&assets, &mut simulation));
    assert_eq!(
        simulation.sound().unwrap().music_deadline,
        deadline.wrapping_sub(1)
    );
    let image = frames
        .images
        .as_ref()
        .unwrap()
        .bank(ImageBank::Frigate)
        .unwrap();
    assert_eq!(
        image.as_ref(),
        &assets.battlefield.sprites.frigate_variants[1]
    );
    assert!(!frames.observe_panel_clear_wait(&assets, &mut simulation));
    assert_eq!(
        simulation.sound().unwrap().music_deadline,
        deadline.wrapping_sub(1)
    );
    assert_eq!(frames.published(), Some(&published));
    assert_eq!(simulation.tick(), 8);
    assert_eq!(simulation.display_tick(), display_tick + 1);
}

#[test]
fn hidden_return_loading_defers_projection_until_the_first_gameplay_callback() {
    let assets = test_fixtures::mission_return_assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut simulation =
        MissionSimulation::new(world, GameRandom::new([117, 59, 219]), 0, u64::MAX);
    simulation.finish_mission_entry(&assets, true).unwrap();
    assert!(simulation.first_callback_pending());
    let mut camera = Camera::new(simulation.world());
    let mut nav = Navigation::new(camera.initial_cursor(simulation.world()));
    let before = nav.point();
    let mut frames = MissionFrames::default();
    let mut loading = simulation.return_loading();
    let mut completed = false;
    for _ in 0..32 {
        if frames.observe_return_loading(
            &mut loading,
            &assets,
            &mut simulation,
            &Control::default(),
            &mut camera,
            &mut nav,
            Some([8, 8]),
        ) {
            completed = true;
            break;
        }
    }
    assert!(completed);
    assert!(frames.prepared().is_none() && frames.published().is_none());
    assert!(simulation.first_callback_pending());
    assert_eq!(nav.point(), before);
    assert_eq!(simulation.tick(), 0);
    assert_eq!(
        frames.project_modal_gameplay(
            &assets,
            &mut simulation,
            &Control::default(),
            &mut camera,
            &mut nav,
            [8, 8],
            true,
            Some(16)
        ),
        None
    );
    assert!(frames.prepared().is_none() && frames.published().is_none());
}

#[test]
fn a_camera_shake_moves_the_hidden_projection_without_consuming_controller_edges() {
    let assets = test_fixtures::mission_return_assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut camera = Camera::new(&world);
    world.camera_effects.request_shake(40);
    let mut simulation =
        MissionSimulation::new(world, GameRandom::new([41, 140, 209]), 9, u64::MAX);
    let mut nav = Navigation::new(camera.initial_cursor(simulation.world()));
    let control = Control::default();
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, simulation.world(), camera, &control, &nav, 27, 9);
    let mut prediction = simulation.clone();
    let (dx, dy) = prediction
        .camera_displacement((camera.x, camera.y), false)
        .unwrap();
    let mut expected = camera;
    expected.displace(dx, dy);

    assert_eq!(
        frames.project_modal_gameplay(
            &assets,
            &mut simulation,
            &control,
            &mut camera,
            &mut nav,
            [8, 0],
            true,
            Some(16)
        ),
        None
    );
    assert_eq!(camera, expected);
    assert_eq!(simulation.random(), prediction.random());
    assert_eq!(simulation.world().camera_effects.remaining(), Some(39));
    assert_eq!(nav.queued_controller_button(), None);

    let published = frames.published().unwrap().clone();
    let mut loading = simulation.return_loading();
    let mut observed = 0;
    let mut completed = false;
    for _ in 0..32 {
        let before = simulation.world().camera_effects.remaining().unwrap();
        let mut prediction = simulation.clone();
        let (dx, dy) = prediction
            .camera_displacement((camera.x, camera.y), false)
            .unwrap();
        let mut expected = camera;
        expected.displace(dx, dy);
        if frames.observe_return_loading(
            &mut loading,
            &assets,
            &mut simulation,
            &control,
            &mut camera,
            &mut nav,
            Some([8, 0]),
        ) {
            completed = true;
            break;
        }
        assert_eq!(
            simulation.world().camera_effects.remaining(),
            Some(before - 1)
        );
        observed += 1;
        assert_eq!(camera, expected);
        assert_eq!(simulation.random(), prediction.random());
        assert!(frames.published() == Some(&published));
        assert_eq!(nav.queued_controller_button(), None);
    }
    assert!(observed > 0);
    assert!(completed);
    assert_eq!(simulation.tick(), 9);
}
