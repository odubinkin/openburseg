use super::*;
use crate::{
    mission::FieldKind,
    presentation::live::cursor::CursorShape,
    test_fixtures,
    world::{scripts::GameRandom, traversal::Target},
};

#[test]
fn an_unsuccessful_pickup_resets_the_cursor_while_the_selected_vehicle_stays_deployed() {
    let assets = test_fixtures::assets();
    let house = House::Atreides;
    let mut world = World::from_assets(&assets, house, 1).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let vehicle = world.map.at(cell).unit.unwrap();
    assert!(
        world
            .buildings()
            .iter()
            .all(|building| building.kind.id() != 13)
    );
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let mut control = Control {
        selection: Some(Selection::Unit(vehicle)),
        ..Control::default()
    };
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 50, 0);
    assert_eq!(frames.cursor_state().keys()[0], Some(CursorShape::Slot(5)));
    assert!(frames.cursor_state().visible(1));

    let carrier = world
        .spawn_transport(
            &assets,
            house,
            FieldKind::from_id(0).unwrap(),
            Some(Target::Unit(vehicle)),
            camera.viewport(),
            &mut GameRandom::new([51, 149, 198]),
        )
        .unwrap()
        .unwrap();
    assert_eq!(world.load_carrier(&assets, carrier), Ok(false));
    assert_eq!(world.unit(vehicle).unwrap().cell(), Some(cell));
    assert!(world.unit(carrier).unwrap().transport.cargo.is_empty());

    frames.apply_field_selection_loss(&assets, &world, &mut control);
    assert!(control.selection.is_none());
    assert_eq!(frames.cursor_state().keys()[0], Some(CursorShape::Slot(0)));
    assert!(!frames.cursor_state().visible(1));
    assert!(frames.cursor_request.unwrap().selected.is_none());
}
