use super::*;
use crate::{test_fixtures, world::scheduler::MissionSimulation};

#[test]
fn refinery_placement_rolls_back_if_its_carryall_cannot_be_started() {
    let assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let kind = BuildingKind::from_id(12).unwrap();
    let mut random = GameRandom::new([26, 171, 91]);
    assert_eq!(
        world.request_production(&assets, yard, Product::Structure(kind), &mut random),
        Ok(true)
    );
    let child = world.structure_child(yard).unwrap();
    world.buildings[yard.0]
        .construction
        .production
        .as_mut()
        .unwrap()
        .remaining = 1;
    world
        .building_economy_tick(&assets, yard, &mut random)
        .unwrap();

    let site = (0..4096)
        .map(|i| Cell {
            x: (i % 64) as u8,
            y: (i / 64) as u8,
        })
        .find(|&cell| world.placement(&assets, OWNER, kind, cell).valid)
        .unwrap();
    let viewport = Viewport { origin: YARD };
    let mut control = Control {
        selection: Some(Selection::Building(yard)),
        retained_building: Some(yard),
        ..Control::default()
    };
    assert_eq!(control.ready_placement(&world), Some((yard, kind)));
    let mut sim = MissionSimulation::new(world, random, 0, u64::MAX);
    let mut broken = test_fixtures::assets();
    broken.programs.remove(&crate::emc::Module::Unit);
    assert_eq!(
        sim.apply_input(&broken, &mut control, Input::A(site), viewport),
        Err(LiveError::InvalidPosition)
    );
    assert_eq!(sim.random(), random);
    assert_eq!(control.ready_placement(sim.world()), Some((yard, kind)));
    assert!(sim.world().map.building_at(site).is_none());
    assert_eq!(sim.world().structure_child(yard), Some(child));

    assert_eq!(
        sim.apply_input(&assets, &mut control, Input::A(site), viewport),
        Ok(InputResult::Changed)
    );
    assert_eq!(sim.world().map.building_at(site), Some(child));
}

#[test]
fn an_inactive_aim_selection_does_not_consume_the_palace_charge() {
    let mut assets = test_fixtures::assets();
    let mut world = World::from_assets(&assets, OWNER, 5).unwrap();
    let yard = world.map.at(YARD).building.unwrap();
    let power = world.map.at(POWER).building.unwrap();
    assets.catalog.buildings[9].stats.flags &= !2;
    let mut control = Control {
        selection: Some(Selection::Building(power)),
        ..Control::default()
    };
    let viewport = Viewport { origin: YARD };
    let mut random = GameRandom::new([18, 149, 57]);
    assert_eq!(
        control.apply_with_panel_entry(&assets, &mut world, &mut random, Input::B, viewport, true),
        Ok(InputResult::Changed)
    );

    world.palace.targeting = Some(yard);
    let cell = Cell { x: 21, y: 24 };
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::A(cell),
            viewport,
            true
        ),
        Ok(InputResult::Changed)
    );
    assert_eq!(world.palace.targeting, Some(yard));
    control.selection = None;
    assert_eq!(
        control.apply_with_panel_entry(
            &assets,
            &mut world,
            &mut random,
            Input::A(cell),
            viewport,
            true
        ),
        Ok(InputResult::Changed)
    );
    assert_eq!(world.palace.targeting, Some(yard));
}
