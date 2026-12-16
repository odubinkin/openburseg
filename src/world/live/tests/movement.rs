//! Unit movement commit boundaries.

use super::*;
use crate::{test_fixtures, world::control::Selection};

#[test]
fn stationary_movement_preserves_the_marker_and_the_next_step_moves_it() {
    let assets = test_fixtures::assets();
    let start = Cell { x: 23, y: 20 };
    let destination = Cell { x: 24, y: 20 };
    let mut world = fixture(&assets, &[(House::Atreides, 7, start, Order::Move)]);
    let id = world.units()[0].id;
    let selection = Selection::Unit(id);
    world.observe_selection_marker(Some(selection));
    let mut random = GameRandom::new([39, 87, 193]);
    let seed = random;
    let still = world.move_unit(&assets, id, 0, &mut random).unwrap();
    assert_eq!(still.from, Position::center(start));
    assert_eq!(still.to, still.from);
    assert!(!still.arrived);
    assert_eq!(world.selection_marker_position(selection), Some(still.from));
    assert_eq!(world.map.at(start).unit, Some(id));
    assert_eq!(random, seed);

    motion(&mut world, id, destination);
    let step = world.move_unit(&assets, id, 32, &mut random).unwrap();
    assert!(step.arrived);
    assert_eq!(step.to, Position::center(destination));
    assert_eq!(world.selection_marker_position(selection), Some(step.to));
    assert_eq!(world.map.at(destination).unit, Some(id));
    assert_eq!(random, seed);
}

#[test]
fn ordinary_motion_rejects_a_projectile_without_committing_a_step() {
    let assets = test_fixtures::assets();
    let start = Cell { x: 23, y: 20 };
    let destination = Cell { x: 24, y: 20 };
    let mut world = fixture(&assets, &[(House::Atreides, 19, start, Order::Move)]);
    let id = world.units()[0].id;
    motion(&mut world, id, destination);
    let before = world.unit(id).unwrap().clone();
    let mut random = GameRandom::new([39, 87, 193]);
    let seed = random;
    assert_eq!(
        world.move_unit(&assets, id, 32, &mut random),
        Err(LiveError::Pending(PendingEffect::Projectile))
    );
    assert_eq!(world.unit(id), Some(&before));
    assert!(world.map.at(destination).unit.is_none());
    assert_eq!(random, seed);
}

#[test]
fn a_lethal_arrival_injury_can_retire_the_actor_through_terrain_aftermath() {
    let mut assets = test_fixtures::assets();
    let cell = Cell { x: 0, y: 0 };
    let mut world = fixture(&assets, &[(House::Atreides, 7, cell, Order::Move)]);
    let id = world.units()[0].id;
    let from = Position::center(cell);
    let delta = Displacement { x: 8, y: 0 };
    let actor = world.unit_mut(id).unwrap();
    actor.health = 1;
    actor.birth_trait = true;
    actor.motion.destination = Some(from.wrapped_translation(delta));
    actor.motion.ground_vector = delta;
    let ground = world.map.at(cell).ground;
    assets.battlefield.classes[usize::from(ground)] = 14;
    assets.world_rules.terrain_impact_allowed[14] = true;
    let contact = world.map.at_mut(cell);
    contact.overlay = 0;
    contact.revealed = true;
    assert_eq!(contact.unit, Some(id));
    assert_eq!(world.map.spice_class(&assets, cell), 14);
    let mut random = GameRandom::controlled(0, 0, 0);
    let mut expected_first_draw = random;
    assert_eq!(expected_first_draw.next_byte() & 3, 0);
    let step = world.move_unit(&assets, id, 32, &mut random).unwrap();
    assert!(step.arrived);
    assert_eq!(step.from, from);
    assert_eq!(step.to, from);
    assert!(world.unit(id).is_none());
    assert!(world.allocation_rank(id).is_none());
    assert!(!world.script_target_exists(Target::Unit(id)));
}
