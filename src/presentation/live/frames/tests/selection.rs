use super::*;
use crate::presentation::live::descriptors::credit_tile;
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
    assert!(world
        .buildings()
        .iter()
        .all(|building| building.kind.id() != 13));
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

#[test]
fn modern_group_shares_the_stock_marker_and_displays_the_live_count() {
    use crate::{mission::Heading, world::allocation::FieldPresence};
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let first = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let second = world
        .create_positioned_ground(
            &assets,
            House::Atreides,
            FieldKind::from_id(9).unwrap(),
            Cell { x: 22, y: 26 },
            Heading::from_byte(59),
            FieldPresence::Deployed,
            &mut GameRandom::new([75, 125, 38]),
        )
        .unwrap()
        .unwrap();
    let camera = Camera {
        x: 20 * 32,
        y: 23 * 32,
    };
    let mut nav = Navigation::new(camera.initial_cursor(&world));
    nav.mouse(Some((100, 80)), true);
    let control = Control {
        selection: Some(Selection::Unit(first)),
        ..Default::default()
    };
    let mut frames = MissionFrames {
        modern_mouse: true,
        ..Default::default()
    };
    frames.request_group(&[first, second]);
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 100, 0);
    assert_eq!(frames.cursor_state().keys()[0], Some(CursorShape::Slot(5)));
    let mut visible = false;
    let mut hidden = false;
    for tick in 1..=25 {
        frames.prepare_observed_battlefield(&assets, &mut world, camera, &control, &nav, 100, tick);
        frames.publish_prepared(&assets, &world, 100);
        let pieces = frames.published().unwrap().pieces();
        let role = |role| {
            pieces
                .iter()
                .filter(move |piece| piece.id == DescriptorId::Ui(role))
        };
        assert!(role(UiRole::Cursor).next().is_some());
        let markers: Vec<_> = role(UiRole::Selection).collect();
        if markers.is_empty() {
            hidden = true;
        } else {
            visible = true;
            let n = markers.len() / 2;
            assert!(n > 0);
            assert_eq!(markers.len(), n * 2);
            for (a, b) in markers[..n].iter().zip(&markers[n..]) {
                assert_eq!(a.piece, b.piece);
                assert_eq!(a.position, (b.position.0 + 32, b.position.1));
            }
        }
        let count = role(UiRole::GroupCount).next().unwrap();
        let icon = role(UiRole::Primary).next().unwrap();
        assert!(count.position.0 >= icon.position.0 + icon.piece.columns() as i32 * 8);
        assert_eq!(
            count.private_graphic().unwrap().tile(0).unwrap(),
            credit_tile(&assets, b'2')
        );
    }
    assert!(visible && hidden);
    // Pan the primary outside the Classic crop while its teammate remains visible.
    let cropped = Camera { x: 408, ..camera };
    let mut teammate_visible = false;
    for tick in 26..=50 {
        frames
            .prepare_observed_battlefield(&assets, &mut world, cropped, &control, &nav, 100, tick);
        let pieces = frames.prepared().unwrap().pieces();
        for part in pieces
            .iter()
            .filter(|p| p.id == DescriptorId::Ui(UiRole::Selection))
        {
            assert_eq!(
                part.position.0 - i32::from(part.piece.x),
                22 * 32 + 16 - cropped.x
            );
            teammate_visible = true;
        }
    }
    assert!(teammate_visible);
    frames.request_group(&[first]);
    frames.prepare_observed_battlefield(&assets, &mut world, camera, &control, &nav, 100, 51);
    assert!(!frames
        .prepared()
        .unwrap()
        .pieces()
        .iter()
        .any(|piece| piece.id == DescriptorId::Ui(UiRole::GroupCount)));
}

#[test]
fn two_digit_count_fits_beside_a_portrait_at_the_right_edge() {
    let assets = test_fixtures::assets();
    let piece = assets.live.primary.pieces[0];
    let mut pieces = vec![FramePiece {
        id: DescriptorId::Ui(UiRole::Primary),
        piece,
        position: (WIDTH as i32 - piece.columns() as i32 * 8, 48),
        graphic: None,
    }];
    sprites::append_group_count(&mut pieces, &assets, 12);
    let count = &pieces[0];
    let icon = &pieces[1];
    assert_eq!(count.id, DescriptorId::Ui(UiRole::GroupCount));
    assert_eq!(
        count.position.0,
        icon.position.0 + piece.columns() as i32 * 8 + 2
    );
    assert_eq!(count.piece.columns(), 2);
    assert!(count.position.0 + 16 <= WIDTH as i32);
    let graphic = count.private_graphic().unwrap();
    assert_eq!(graphic.tile(0).unwrap(), credit_tile(&assets, b'1'));
    assert_eq!(graphic.tile(1).unwrap(), credit_tile(&assets, b'2'));
}
