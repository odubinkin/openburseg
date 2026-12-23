use super::*;
use openburseg::{
    mission::{Cell, FieldKind},
    presentation::live::navigation::CursorMode,
    world::{
        combat::Shot,
        geometry::{Displacement, Position},
        traversal::Target,
    },
};

#[test]
#[ignore = "requires locally extracted battlefield graphics and a native audio device"]
fn the_host_restores_cursor_and_grid_pan_changes_made_during_the_actor_pass() {
    let mut host = direct_mission();
    let origin = Position::center(Cell { x: 29, y: 35 });
    let kind = FieldKind::from_id(18).unwrap();
    let missile = host
        .simulation
        .world_mut()
        .unwrap()
        .spawn_projectile(
            &host.assets,
            Shot {
                origin,
                kind,
                owner: House::Atreides,
                strength: 81,
                target: Target::Cell(Cell { x: 30, y: 35 }),
                source: None,
                heavy_bullet: false,
            },
            &mut GameRandom::new([121, 176, 87]),
        )
        .unwrap()
        .unwrap();
    host.assets
        .world_rules
        .missile_offsets
        .fill(Displacement::default());
    let mut nav = Navigation::new((144, 149));
    let mut camera = host.camera;
    let region = host.simulation.world().map.region;
    nav.step(&mut camera, region, CursorMode::Ordinary, 8, 0, 0);
    let starting_y = nav.point().1;
    let starting_pan = nav.battlefield_grid_pan().unwrap();
    let mut probe = host.simulation.clone();
    let mut probe_tick = host.tick;
    let mut probe_nav = nav;
    let mut probe_frames = host.sprite_frames.clone();
    let mut probe_control = host.control;
    let mut waiting = probe.clone();
    let (mut waiting_control, mut waiting_navigation) = (probe_control, probe_nav);
    let mut stale_tick = waiting.tick() - 1;
    let random_before = waiting.random();
    assert!(!finish_input_pass(
        &host.assets,
        &mut waiting,
        &mut waiting_control,
        &mut probe_frames.clone(),
        camera,
        &mut waiting_navigation,
        &mut stale_tick,
        false,
    ));
    assert_eq!(stale_tick, waiting.tick());
    assert_eq!(waiting.random(), random_before);
    let contact = (0..120)
        .find_map(|_| {
            let previous = probe.world().impact_cues.len();
            assert!(!finish_input_pass(
                &host.assets,
                &mut probe,
                &mut probe_control,
                &mut probe_frames,
                camera,
                &mut probe_nav,
                &mut probe_tick,
                false
            ));
            if probe.world().unit(missile).is_some() {
                return None;
            }
            Some(
                probe.world().impact_cues[previous..]
                    .last()
                    .unwrap()
                    .position,
            )
        })
        .expect("the unguided missile never finished its flight");

    let base = host.assets.world_rules.wall_base;
    let cursor_word = starting_y as u16;
    let expected_y = i32::from((cursor_word & 0xfe00 | base) as i16);
    let expected_direction = base as u8;
    assert_ne!(starting_y, expected_y);
    assert_ne!(starting_pan.previous_direction, expected_direction);
    host.assets.battlefield.classes[usize::from(cursor_word & 0x01ff)] = 11;
    host.assets.battlefield.classes[usize::from(starting_pan.previous_direction)] = 11;
    for (index, x) in [(0, 30), (1, 43)] {
        host.assets.world_rules.missile_offsets[index] = Displacement {
            x: x * 256 + 128 - contact.x,
            y: 65 * 256 + 128 - contact.y,
        };
    }
    host.navigation = nav;
    while host.tick < probe_tick {
        assert!(!finish_input_pass(
            &host.assets,
            &mut host.simulation,
            &mut host.control,
            &mut host.sprite_frames,
            camera,
            &mut host.navigation,
            &mut host.tick,
            false
        ));
    }
    assert!(host.simulation.world().unit(missile).is_none());
    assert_eq!(host.navigation.point().1, expected_y);
    assert_eq!(
        host.navigation
            .battlefield_grid_pan()
            .unwrap()
            .previous_direction,
        expected_direction
    );
    assert_eq!(host.simulation.battlefield_cursor_y(), Some(expected_y));
}

#[test]
fn h_and_y_pan_to_the_same_yard_without_changing_selection() {
    use openburseg::world::control::Selection;
    let mut destinations = Vec::new();
    for shortcut in [
        graphics::Frame {
            keys: &[KeyCode::H],
            ..Default::default()
        },
        graphics::Frame {
            gamepad: 256,
            ..Default::default()
        },
    ] {
        let mut host = authored_mission();
        let world = host.simulation.world();
        let yard = world
            .buildings()
            .iter()
            .find(|b| b.owner == world.mission.house && b.kind.id() == 8)
            .unwrap();
        let selected = Some(Selection::Building(yard.id));
        host.control.selection = selected;
        let mut target = host.camera;
        let right = yard.footprint.iter().map(|c| c.x).max().unwrap();
        let bottom = yard.footprint.iter().map(|c| c.y).max().unwrap();
        target.pan(
            world.map.region,
            (i32::from(yard.origin.x) + i32::from(right) + 1) * 16 - 160 - target.x,
            (i32::from(yard.origin.y) + i32::from(bottom) + 1) * 16 - 112 - target.y,
        );
        host.camera.pan(world.map.region, 512, 512);
        let start = host.camera;
        let mut steps = Vec::new();
        for _ in 0..16 {
            let before = host.camera;
            observe(&mut host, shortcut);
            assert!(host.camera.x < before.x && host.camera.x >= target.x);
            assert!(host.camera.y < before.y && host.camera.y >= target.y);
            steps.push(before.x - host.camera.x);
            assert_eq!(host.control.selection, selected);
        }
        assert_ne!(start, target);
        assert_eq!(host.camera, target);
        assert!(steps[0] < steps[7] && steps[15] < steps[8]);
        assert!(host.camera_mouse.base_pan.is_none());
        destinations.push(host.camera);
    }
    assert_eq!(destinations[0], destinations[1]);
}

#[test]
fn manual_pan_interrupts_return_and_held_y_does_not_restart_it() {
    let mut host = authored_mission();
    host.camera
        .pan(host.simulation.world().map.region, 512, 512);
    let held = graphics::Frame {
        gamepad: 256,
        ..Default::default()
    };
    observe(&mut host, held);
    assert!(host.camera_mouse.base_pan.is_some());
    let x = host.camera.x;
    observe(
        &mut host,
        graphics::Frame {
            keys: &[KeyCode::Right],
            ..held
        },
    );
    assert!(host.camera_mouse.base_pan.is_none());
    assert!(host.camera.x > x);
    observe(&mut host, held);
    assert!(host.camera_mouse.base_pan.is_none());
}

#[test]
fn return_to_base_ignores_other_houses_when_the_player_has_no_yard() {
    let mut host = authored_mission();
    let world = host.simulation.world_mut().unwrap();
    world.mission.house = House::Ordos;
    assert!(mouse::BasePan::new(world, host.camera).is_none());
}
