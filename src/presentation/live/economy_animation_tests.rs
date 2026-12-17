use super::{
    descriptors::{
        hud::hud_descriptors, marker_descriptors, radar::radar_descriptors, unit_descriptors,
    },
    projection::{DescriptorOrder, SpritePass},
    render::Painter,
    *,
};
use crate::mission::{
    Cell, FieldKind, Heading, HealthRatio, House, MissionDefinition, Order, Setup, UnitSpawn,
};
use crate::world::{control::Selection, Unit};

#[test]
fn native_combat_lethal_body_pixels_are_hidden_before_final_release() {
    use crate::world::scripts::GameRandom;
    let a = crate::test_fixtures::assets();
    let house = House::Atreides;
    let mut m = MissionDefinition::from_assets(&a, house, 5).unwrap();
    m.setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    let site = Cell { x: 24, y: 24 };
    m.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind: FieldKind::from_id(9).unwrap(),
        health: HealthRatio::from_raw(256),
        cell: site,
        heading: Heading::from_byte(64),
        order: Order::Guard,
    }));
    let mut w =
        World::initialize(m, &a.catalog, &a.battlefield, &a.world_rules, &a.programs).unwrap();
    let id = w.units()[0].id;
    let camera = Camera {
        x: 24 * 32 - 120,
        y: 24 * 32 - 80,
    };
    let draw = |unit: Option<&Unit>| {
        let mut p = Painter {
            assets: &a,
            raster: Raster::new(WIDTH as u16, HEIGHT as u16),
            priority: vec![false; WIDTH * HEIGHT],
            phases: [None; 2],
        };
        if let Some(u) = unit {
            let mut descriptors = Vec::new();
            unit_descriptors(
                &a,
                u,
                u.position(),
                camera,
                Default::default(),
                &mut descriptors,
            );
            p.paint_descriptors(
                &descriptors,
                &mut DescriptorOrder::default(),
                &mut SpritePass::default(),
                None,
            );
        }
        p.raster.rgba
    };
    assert_ne!(draw(w.unit(id)), draw(None));
    let mut rng = GameRandom::new([147, 91, 130]);
    let hp = w.unit(id).unwrap().health;
    assert!(w.damage_unit(&a, id, hp, false, &mut rng).unwrap());
    assert_eq!(draw(w.unit(id)), draw(None));
    assert!(w.unit(id).unwrap().allocated());
    assert!(w.unit(id).unwrap().combat.body_hidden);
    assert_eq!(w.map.at(site).unit, Some(id));
    assert!(!w.map.sprite_animations().is_empty());
    w.finish_unit_death(&a, id, &mut rng).unwrap();
    assert!(w.unit(id).is_none());
    assert!(!w.map.sprite_animations().is_empty());
}

#[test]
fn native_gameplay_chain_power_and_repair_hud_pixels() {
    use crate::mission::{BuildingKind, StructureMode, StructureSpawn};
    use crate::world::scripts::GameRandom;
    let a = crate::test_fixtures::assets();
    let h = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&a, h, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    for (kind, x, y) in [(9, 23, 23), (13, 27, 23)] {
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: h,
            kind: BuildingKind::from_id(kind).unwrap(),
            cell: Cell { x, y },
            mode: StructureMode::FindOrCreate {
                scenario_id: kind,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
    }
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: h,
        kind: FieldKind::from_id(9).unwrap(),
        health: HealthRatio::from_raw(128),
        cell: Cell { x: 26, y: 23 },
        heading: Heading::from_byte(64),
        order: Order::Guard,
    }));
    let mut w = World::initialize(
        mission,
        &a.catalog,
        &a.battlefield,
        &a.world_rules,
        &a.programs,
    )
    .unwrap();
    let windtrap = w.buildings()[0].id;
    let bay = w.buildings()[1].id;
    let unit = w.units()[0].id;
    let camera = Camera {
        x: 22 * 32,
        y: 22 * 32,
    };
    let draw = |world: &World, selection| {
        let mut p = Painter {
            assets: &a,
            raster: Raster::new(WIDTH as u16, HEIGHT as u16),
            priority: vec![false; WIDTH * HEIGHT],
            phases: [None; 2],
        };
        let control = Control {
            selection,
            ..Default::default()
        };
        let mut descriptors = Vec::new();
        marker_descriptors(&a, world, &control, camera, &mut descriptors);
        p.paint_descriptors(
            &descriptors,
            &mut DescriptorOrder::default(),
            &mut SpritePass::default(),
            None,
        );
        descriptors.clear();
        hud_descriptors(&a, world, &control, 1000, true, None, &mut descriptors);
        radar_descriptors(&a, world, true, &mut descriptors);
        p.paint_descriptors(
            &descriptors,
            &mut DescriptorOrder::default(),
            &mut SpritePass::default(),
            None,
        );
        p.raster.rgba
    };
    w.houses[h.id()].power_used = 10;
    w.houses[h.id()].power_produced = 100;
    let low = draw(&w, Some(Selection::Building(windtrap)));
    let healthy = draw(&w, None);
    w.houses[h.id()].power_used = 120;
    w.tick_building_indicator(&a, windtrap);
    assert_ne!(healthy, draw(&w, None), "source shortage icon");
    assert_ne!(
        low,
        draw(&w, Some(Selection::Building(windtrap))),
        "power bar" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    let empty = draw(&w, Some(Selection::Building(bay)));
    w.enter_repair_bay(&a, unit, bay).unwrap();
    let loaded = draw(&w, Some(Selection::Building(bay)));
    assert_ne!(empty, loaded, "repair cargo portrait");
    w.houses[h.id()].credits = 10000;
    let mut rng = GameRandom::new([0, 6, 0]);
    for _ in 0..20 {
        w.building_economy_tick(&a, bay, &mut rng).unwrap();
    }
    assert_ne!(
        loaded,
        draw(&w, Some(Selection::Building(bay))),
        "repair progress" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    w.release_unit(&a, unit).unwrap();
    assert_eq!(
        empty,
        draw(&w, Some(Selection::Building(bay))),
        "released cargo clears repair HUD" // coverage-exclude: This diagnostic runs only when the test fails.
    );
}

#[test]
fn native_gameplay_chain_harvester_secondary_pixels() {
    use crate::world::{allocation::FieldPresence, scripts::GameRandom};

    let mut assets = crate::test_fixtures::assets();
    let house = House::Atreides;
    let site = Cell::new(24, 24).unwrap();
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    assets.battlefield.maps[usize::from(mission.map_id) - 1].cells[site.index()] = 5;
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    // Choose a source spice cell in an otherwise isolated raster.
    assert!(w.map.change_spice(&assets, site, 1));
    // Positioned scenario records allocate only a body. The normal
    // constructor admits the secondary terrain sprite as well.
    let id = w
        .create_positioned_ground(
            &assets,
            house,
            FieldKind::from_id(16).unwrap(),
            site,
            Heading::from_byte(64),
            FieldPresence::Deployed,
            &mut GameRandom::new([0, 6, 0]),
        )
        .unwrap()
        .unwrap();
    w.request_combat_order(&assets, id, Order::Return as u16)
        .unwrap();
    let camera = Camera {
        x: i32::from(site.x) * 32 - 120,
        y: i32::from(site.y) * 32 - 80,
    };
    let draw = |u: &Unit| {
        let mut p = Painter {
            assets: &assets,
            raster: Raster::new(WIDTH as u16, HEIGHT as u16),
            priority: vec![false; WIDTH * HEIGHT],
            phases: [None; 2],
        };
        let mut descriptors = Vec::new();
        unit_descriptors(
            &assets,
            u,
            u.position(),
            camera,
            Default::default(),
            &mut descriptors,
        );
        p.paint_descriptors(
            &descriptors,
            &mut DescriptorOrder::default(),
            &mut SpritePass::default(),
            None,
        );
        p.raster.rgba
    };
    let mut frames = Vec::new();
    for frame in [1u8, 2, 0] {
        w.tick_unit_animation(&assets, id).unwrap();
        let u = w.unit(id).unwrap();
        assert_eq!(
            u.spice.terrain_sprite.visible_frame(),
            Some(frame * 8 + u.heading().octant() as u8)
        );
        let mut without = u.clone();
        without.spice.terrain_sprite.hide();
        let with = draw(u);
        assert_ne!(
            with,
            draw(&without),
            "secondary source pixels must be visible" // coverage-exclude: This diagnostic runs only when the test fails.
        );
        frames.push(with);
        w.tick_unit_animation(&assets, id).unwrap(); // delay countdown
    }
    assert_ne!(frames[0], frames[1]);
    assert_ne!(frames[1], frames[2]);
    let mut hidden = w.unit(id).unwrap().clone();
    hidden.combat.body_hidden = true;
    let with_secondary = draw(&hidden);
    hidden.spice.terrain_sprite.hide();
    assert_ne!(
        with_secondary,
        draw(&hidden),
        "primary hiding must leave the independently published secondary sprite" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    w.request_combat_order(&assets, id, Order::Stop as u16)
        .unwrap();
    w.tick_unit_animation(&assets, id).unwrap();
    let secondary = w.unit(id).unwrap().spice.terrain_sprite;
    assert!(secondary.visible_frame().is_none());
    assert_eq!(
        secondary.retained_frame(),
        Some(w.unit(id).unwrap().heading().octant() as u8)
    );
}
