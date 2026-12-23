use super::*;

#[test]
fn navigation_scripted_displacement_and_button_edges() {
    let mut s = ScriptedDisplacement::new((35, -21));
    assert_eq!(s.consume(), Some((16, -16)));
    assert_eq!(s.consume(), Some((16, -5)));
    assert_eq!(s.consume(), Some((3, 0)));
    assert_eq!(s.consume(), None);
    let mut b = Buttons::default();
    assert_eq!(Buttons::action(b.sample(0xf8)), Some(Button::Start));
    assert_eq!(b.sample(0xf8), 0x28);
    assert_eq!(Buttons::action(b.sample(0)), None);
    assert_eq!(Buttons::action(b.sample(0x50)), Some(Button::A));
    b.reset(16);
    assert_eq!(Buttons::action(b.sample(16)), None);
    assert_eq!(Buttons::action(b.sample(0)), None);
    assert_eq!(Buttons::action(b.sample(16 | 32)), Some(Button::B));
    assert_eq!(Buttons::action(b.sample(16 | 32)), Some(Button::C));
}

#[test]
fn mission_entry_preserves_the_previous_cell_and_consumes_each_press_once() {
    use crate::{mission::House, test_fixtures, world::scripts::GameRandom};

    let assets = test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([0, 6, 0]), 0, u64::MAX);
    let camera = Camera { x: 640, y: 640 };
    let point = (160, 112);
    let accept = MissionEntryInput {
        button: Some(Button::A),
        held: 64,
    };
    let mut cold = Navigation::cold_after_briefing(point, accept);
    assert_eq!(
        cold.take_mission_entry_input(&mut sim),
        Some(Input::A(Cell::new(0, 0).unwrap()))
    );
    assert_eq!(cold.take_mission_entry_input(&mut sim), None);

    let mut old = Navigation::new(point);
    old.mouse(Some((96, 96)), true);
    let mut next = old.reload_after_briefing((128, 96), camera, accept);
    assert_eq!(next.point(), (128, 96));
    assert_eq!(
        next.take_mission_entry_input(&mut sim),
        camera.cell(96, 96).map(Input::A)
    );
    let cancel = MissionEntryInput {
        button: Some(Button::B),
        held: 16,
    };
    assert_eq!(
        cold.reload_after_briefing(point, camera, cancel)
            .take_mission_entry_input(&mut sim),
        Some(Input::B)
    );
    let start = MissionEntryInput {
        button: Some(Button::Start),
        held: 128,
    };
    let mut next = cold.reload_after_briefing(point, camera, start);
    assert!(next.settings_requested());
    assert_eq!(next.take_mission_entry_input(&mut sim), None);
    assert!(!next.settings_requested());
}

#[test]
fn navigation_mouse_and_relative_inputs_do_not_steal_each_other() {
    let mut n = Navigation::new((160, 112));
    let mut camera = Camera { x: 700, y: 700 };
    n.mouse(Some((160, 112)), false);
    n.step(&mut camera, Region::Full, CursorMode::Ordinary, 8, 0, 0);
    assert!(n.relative());
    assert_eq!(n.point(), (161, 112));
    n.mouse(Some((160, 112)), false);
    assert_eq!(n.point(), (161, 112));
    n.mouse(Some((319, 223)), false);
    assert!(!n.relative());
    assert_eq!(n.point(), (319, 223));
    n.mouse(Some((0, 0)), true);
    assert_eq!(n.point(), (0, 0));
    n.mouse(None, false);
    assert_eq!(
        n.step(&mut camera, Region::Full, CursorMode::Ordinary, 0, 0, 0)
            .scroll,
        (0, 0)
    );
}

mod keyboard_pan;

#[test]
fn navigation_pan_acceleration_and_relative_grid_completion() {
    let mut p = PanSpeed::default();
    for _ in 0..60 {
        assert_eq!(p.sample(32 | 8), 7);
    }
    assert_eq!(p.sample(32 | 8), 14);
    p.sample(0);
    assert_eq!(p.sample(32 | 8), 7);
    let mut c = Camera { x: 640, y: 640 };
    let mut n = RelativeCursor::new((128, 96));
    n.set_mode(
        c,
        CursorMode::Grid {
            limit: (256, 192),
            extent: (32, 16),
        },
    );
    for t in 0..100 {
        let o = n.step(c, Region::Full, if t == 0 { 8 } else { 0 });
        c.x += o.scroll.0;
        c.y += o.scroll.1;
    }
    assert_eq!(c.x + n.point().0, 800);
    assert_eq!(c.y + n.point().1, 736);
}
