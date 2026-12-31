//! Field guidance and scheduler checkpoint regressions.
use super::*;

#[test]
fn field_reload_guidance_follows_the_reused_aircraft_admission_after_release() {
    use crate::world::combat::Shot;

    let mut assets = crate::test_fixtures::assets();
    assets.catalog.fields[19].movement_class = 4;
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let where_target = Position::center(Cell { x: 32, y: 31 });
    let where_reused = Position::center(Cell { x: 36, y: 32 });
    let from = Position::center(Cell { x: 32, y: 33 });
    let mut random = GameRandom::new([34, 170, 119]);
    let aircraft_kind = FieldKind::from_id(0).unwrap();
    let aircraft = world
        .create_transport_actor(
            &assets,
            House::Harkonnen,
            aircraft_kind,
            UnitLocation::Deployed(where_target),
            Heading::from_byte(25),
            &mut random,
        )
        .unwrap()
        .unwrap();
    let projectile = world
        .spawn_projectile(
            &assets,
            Shot {
                origin: from,
                kind: FieldKind::from_id(19).unwrap(),
                owner: House::Atreides,
                strength: 15,
                target: Target::Unit(aircraft),
                source: None,
                heavy_bullet: false,
            },
            &mut random,
        )
        .unwrap()
        .unwrap();
    let saved_operand = world.unit(projectile).unwrap().attack_target;
    world.release_unit(&assets, aircraft).unwrap();
    // Ordinary release clears deployed incoming targets. Reinstall the saved
    // operand to exercise the guidance callback's retained-admission lookup.
    let steering = world.unit_mut(projectile).unwrap();
    steering.attack_target = saved_operand;
    steering.motion.destination = Some(where_reused);
    let reload = world.unit(projectile).unwrap().combat.reload;
    world.tick_field_reload(&assets, projectile);
    assert_eq!(
        world.unit(projectile).unwrap().motion.primary.desired,
        assets.geometry.bearing(from, where_target)
    );
    assert_eq!(world.unit(projectile).unwrap().combat.reload, reload - 1);

    let replacement = world
        .create_transport_actor(
            &assets,
            House::Harkonnen,
            aircraft_kind,
            UnitLocation::Deployed(where_reused),
            Heading::from_byte(51),
            &mut random,
        )
        .unwrap()
        .unwrap();
    assert_ne!(aircraft, replacement);
    world.unit_mut(projectile).unwrap().motion.destination = Some(where_target);
    world.tick_field_reload(&assets, projectile);
    assert_eq!(
        world.unit(projectile).unwrap().motion.primary.desired,
        assets.geometry.bearing(from, where_reused)
    );
    assert_eq!(world.unit(projectile).unwrap().combat.reload, reload - 2);
}

#[test]
fn scheduled_field_visit_uses_only_the_outer_checkpoint() {
    use crate::world::{scripts::Viewport, WORLD_CLONES};
    let assets = crate::test_fixtures::assets();
    let origin = Cell { x: 23, y: 26 };
    let mut direct = World::from_assets(&assets, House::Atreides, 5).unwrap();
    let id = direct.map.at(origin).unit.unwrap();
    let mut scheduled = direct.clone();
    let mut rng = GameRandom::new([17, 4, 29]);
    let mut outer_rng = rng;
    let due = FieldClock::default().advance(1);
    let viewport = Viewport { origin };
    let count = || WORLD_CLONES.with(|n| n.get());
    let before = count();
    let expected = direct
        .field_unit_pass_elapsed(&assets, id, due, viewport, &mut rng, 1)
        .unwrap();
    let standalone = count() - before;
    let before = count();
    let actual = scheduled
        .scheduled_field_visit(&assets, id, due, viewport, &mut outer_rng, 1)
        .unwrap();
    assert_eq!(standalone, count() - before + 1);
    assert_eq!(actual, expected);
    assert_eq!(outer_rng, rng);
    assert_eq!(scheduled.unit(id), direct.unit(id));
}
