//! Multiplayer destruction credit regressions.
use super::*;

#[test]
fn lethal_hits_credit_only_the_enemy_attacker_once() {
    let mut assets = crate::test_fixtures::assets();
    let host = Host::new(&mut assets, room([1, 0, 2], EMPTY), [7; 3]).unwrap();
    let world = host.world().clone();
    let victim = House::Atreides;
    let attacker = House::Ordos;
    let unit = world
        .units
        .iter()
        .find(|u| u.owner == victim && u.position().is_some())
        .unwrap();
    let pos = unit.position().unwrap();
    let kind = unit.kind.id();
    let yard = world
        .buildings
        .iter()
        .find(|b| b.owner == victim && b.placed())
        .unwrap();
    let building = Position::center(yard.footprint[0]);
    drop(host);
    assets.catalog.fields[kind].movement_flags |= 0x8000;
    for (source, expected) in [(Some(attacker), 1), (Some(victim), 0), (None, 0)] {
        let mut w = world.clone();
        let mut rng = scripts::GameRandom::new([1, 2, 3]);
        for at in [pos, pos, building, building] {
            w.impact_from(&assets, 1, at, 10000, (None, source), &mut rng)
                .unwrap();
        }
        assert_eq!(w.owner_totals(attacker), (0, expected, expected));
        assert_eq!(w.owner_totals(victim), (0, 0, 0));
    }
}
