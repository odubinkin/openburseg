//! Commands issued to selected field actors.

use super::*;

#[test]
fn confirming_the_selected_vehicle_twice_arms_and_cancels_its_special_action() {
    use crate::{mission::Heading, world::allocation::FieldPresence};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 34, y: 35 };
    let mut random = GameRandom::new([59, 102, 213]);
    let unit = world
        .create_positioned_ground(
            &assets,
            OWNER,
            FieldKind::from_id(11).unwrap(),
            site,
            Heading::from_byte(80),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let mut control = Control::default();
    let viewport = Viewport { origin: site };
    assert!(selectable(&assets, &world, site));
    for (armed, remaining) in [(true, 255), (false, 0)] {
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
        assert!(control.selection.is_none());
        let effect = world.unit(unit).unwrap().combat.effect;
        assert_eq!(effect.armed(), armed);
        assert_eq!(effect.remaining(), remaining);
    }
}

#[test]
fn moving_the_special_vehicle_keeps_its_action_unarmed() {
    use crate::{mission::Heading, world::allocation::FieldPresence};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 34, y: 35 };
    let destination = Cell { x: 37, y: 35 };
    let mut random = GameRandom::new([59, 102, 213]);
    let unit = world
        .create_positioned_ground(
            &assets,
            OWNER,
            FieldKind::from_id(11).unwrap(),
            site,
            Heading::from_byte(80),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let mut control = Control::default();
    let viewport = Viewport { origin: site };
    for cell in [site, destination] {
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut random,
                Input::A(cell),
                viewport,
                true,
            ),
            Ok(InputResult::Changed)
        );
    }
    let actor = world.unit(unit).unwrap();
    assert_eq!(actor.movement_target, Some(Target::Cell(destination)));
    assert!(!actor.combat.effect.armed());
}

#[test]
fn selecting_a_retained_yard_from_an_enemy_unit_restores_the_yard_selection() {
    use crate::{mission::Heading, world::allocation::FieldPresence};

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let site = Cell { x: 34, y: 35 };
    let mut random = GameRandom::new([59, 102, 213]);
    let unit = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(11).unwrap(),
            site,
            Heading::from_byte(80),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    world.reveal_radius(&assets, site, 3).unwrap();
    let mut control = Control::default();
    let viewport = Viewport { origin: YARD };
    assert!(selectable(&assets, &world, site));
    for (cell, selection) in [
        (YARD, Selection::Building(yard)),
        (site, Selection::Unit(unit)),
        (YARD, Selection::Building(yard)),
    ] {
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut random,
                Input::A(cell),
                viewport,
                true,
            ),
            Ok(InputResult::Changed)
        );
        assert_eq!(control.selection, Some(selection));
        assert_eq!(control.panel, None);
    }
}

#[test]
fn a_carryall_with_a_cell_target_does_not_block_a_harvester_command() {
    use crate::{
        mission::Heading,
        world::{allocation::FieldPresence, UnitLocation},
    };

    let mut assets = crate::test_fixtures::assets();
    let kind = FieldKind::from_id(16).unwrap();
    assets.catalog.fields[kind.id()].stats.flags |= 0x100;
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let site = Cell { x: 34, y: 35 };
    let destination = Cell { x: 37, y: 35 };
    let waiting = Target::Cell(Cell { x: 38, y: 33 });
    let mut random = GameRandom::new([59, 102, 213]);
    let harvester = world
        .create_positioned_ground(
            &assets,
            OWNER,
            kind,
            site,
            Heading::from_byte(80),
            FieldPresence::Deployed,
            &mut random,
        )
        .unwrap()
        .unwrap();
    let carryall = world
        .create_transport_actor(
            &assets,
            OWNER,
            FieldKind::from_id(0).unwrap(),
            UnitLocation::Deployed(waiting.inline_position().unwrap()),
            Heading::from_byte(80),
            &mut random,
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        world.request_pickup(&assets, harvester, 0),
        Ok(Some(Target::Unit(carryall)))
    );
    let target = Target::Cell(Cell { x: 37, y: 33 });
    world
        .assign_combat_target(&assets, carryall, Some(target))
        .unwrap();
    assert_eq!(world.unit(carryall).unwrap().attack_target, Some(target));

    let mut control = Control::default();
    let viewport = Viewport { origin: site };
    for cell in [site, destination] {
        assert_eq!(
            control.apply_with_panel_entry(
                &assets,
                &mut world,
                &mut random,
                Input::A(cell),
                viewport,
                true,
            ),
            Ok(InputResult::Changed)
        );
    }
    assert_eq!(
        world.unit(harvester).unwrap().movement_target,
        Some(Target::Cell(destination))
    );
}
