//! Exploration snapshot regressions.
use super::*;

#[test]
fn overlapping_sight_keeps_the_snapshot_until_a_new_house_discovers_a_cell() {
    let mut assets = crate::test_fixtures::assets();
    let game = host(&mut assets);
    let mut world = game.world().clone();
    let sight = |w: &World| w.skirmish.as_ref().unwrap().sight.as_ptr();
    world.refresh_sight(game.assets());
    assert_eq!(sight(&world), sight(game.world()));
    let cell = Cell { x: 25, y: 25 };
    let owner = House::Atreides;
    world.skirmish.as_mut().unwrap().sight.fill(0);
    let hidden = world.clone();
    world
        .reveal_for_house(game.assets(), owner, cell, 2)
        .unwrap();
    assert_ne!(sight(&world), sight(&hidden));
    assert_eq!(hidden.seat_sight(owner, cell), Some(false));
    assert_eq!(world.seat_sight(owner, cell), Some(true));
    let known = world.clone();
    world
        .reveal_for_house(game.assets(), owner, cell, 1)
        .unwrap();
    assert_eq!(sight(&world), sight(&known));
    let other = House::Ordos;
    world
        .reveal_for_house(game.assets(), other, cell, 1)
        .unwrap();
    assert_eq!(known.seat_sight(other, cell), Some(false));
    assert_eq!(world.seat_sight(owner, cell), Some(true));
    assert_eq!(world.seat_sight(other, cell), Some(true));
}
