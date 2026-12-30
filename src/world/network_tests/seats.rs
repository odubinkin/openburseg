//! Seat selection, placement and display tests.
use super::*;

#[test]
fn seat_scene_shares_campaign_selection_and_emits_visible_handles() {
    use crate::world::control::{SeatScene, Selection};
    let (a, w) = fixture();
    let p = projection(&a, &w, 0);
    let v = p.view();
    let mut s = SeatScene::new(&a, v, 0).unwrap();
    assert!(!s.world().map.at(Cell { x: 50, y: 24 }).revealed);
    assert!(s.click(&a, v, Cell { x: 24, y: 24 }).is_none());
    assert!(matches!(s.control.selection, Some(Selection::Unit(_))));
    let (ids, intent) = s.click(&a, v, Cell { x: 26, y: 24 }).unwrap();
    assert_eq!(v.entities[&ids[0]].owner, v.house());
    assert!(matches!(intent,orders::Intent::Click(_,Some(h)) if v.entities[&h].owner==2));
}

#[test]
fn seat_yard_uses_campaign_panel_and_submits_without_local_production() {
    let mut assets = crate::test_fixtures::assets();
    let mut game = Authority::prepare(&mut assets, 1, room([0, 1, 2], 2), [1; 32], [7; 3]).unwrap();
    game.go();
    for seat in [0, 1] {
        let v = game.view(seat).unwrap();
        let a = game.assets();
        let (&yard, e) = v
            .entities
            .iter()
            .find(|(h, e)| h.kind == BUILDING && e.model == 8 && e.owner == v.house())
            .unwrap();
        let pose = e.pose.as_ref().unwrap();
        let cell = Position {
            x: pose.x,
            y: pose.y,
        }
        .cell()
        .unwrap();
        let mut scene = control::SeatScene::new(a, v, 0).unwrap();
        scene.cancel();
        scene.click(a, v, cell);
        // Both seats route a lower portrait press through the quick-production order.
        let (subjects, intent) = scene.secondary(a, false).unwrap();
        assert_eq!(subjects, vec![yard]);
        assert!(matches!(intent, orders::Intent::Repeat(_)));
        assert!(scene.control.panel.is_none());
        scene.click(a, v, cell);
        let id = scene.control.panel.unwrap();
        assert!(scene
            .world()
            .building(id)
            .unwrap()
            .construction
            .production
            .is_none());
        let maximum = a.catalog.buildings[8].stats.max_health;
        assert_eq!(e.health, maximum);
        assert_eq!(scene.world().building(id).unwrap().health, maximum);
        let grid = a.live.product_grid(a, scene.world(), id);
        let slot = grid.iter().position(|&k| (0..19).contains(&k)).unwrap();
        let modal = control::product::ProductModal::new(0, 0, a.live.modal_positions(false)[slot]);
        crate::presentation::live::production_panel_frame_observed(
            a,
            scene.world(),
            id,
            slot,
            0,
            Some(modal.cursor),
            Some(&modal),
            None,
        )
        .unwrap();
        let (subjects, intent) = scene.product(v, grid[slot]).unwrap();
        assert_eq!(subjects, vec![yard]);
        assert_eq!(intent, orders::Intent::Produce(grid[slot] as u8));
        assert!(scene
            .world()
            .building(id)
            .unwrap()
            .construction
            .production
            .is_none());
        assert!(scene.control.panel.is_none());
    }
}

#[test]
fn seat_selection_survives_roster_compaction_but_not_replacement() {
    let (a, w) = fixture();
    let mut v = projection(&a, &w, 0).view().clone();
    let own = *v
        .entities
        .iter()
        .find(|(h, e)| h.kind == UNIT && e.owner == v.house())
        .unwrap()
        .0;
    let mut extra = v.entities[&own].clone();
    let other = Handle {
        kind: UNIT,
        serial: own.serial + 100,
    };
    extra.pose.as_mut().unwrap().x += 256;
    v.entities.insert(other, extra);
    let mut scene = control::SeatScene::new(&a, &v, 0).unwrap();
    scene.rectangle((24 * 32, 24 * 32), (26 * 32, 25 * 32));
    assert_eq!(scene.group.members().len(), 2);
    v.entities.remove(&own);
    scene.sync(&a, &v, 1).unwrap();
    let (ids, _) = scene.click(&a, &v, Cell { x: 28, y: 24 }).unwrap();
    assert_eq!(ids, vec![other]);
    let replacement = v.entities.remove(&other).unwrap();
    v.entities.insert(own, replacement);
    scene.sync(&a, &v, 2).unwrap();
    assert!(scene.control.selection.is_none());
    assert!(scene.group.members().is_empty());
}

#[test]
fn seat_placement_matches_owned_and_foreign_concrete() {
    let (mut assets, mut world) = fixture();
    assets.battlefield.classes[usize::from(assets.world_rules.concrete)] = 10;
    let house = House::Atreides;
    let origin = Cell { x: 24, y: 22 };
    let kind = BuildingKind::from_id(9).unwrap();
    let shape = &assets.battlefield.animations.footprints
        [assets.catalog.buildings[kind.id()].footprint_id as usize];
    let footprint = cells(origin, shape).unwrap();
    world.buildings[0].construction.production = Some(construction::ProductionOrder {
        product: construction::Product::Structure(kind),
        unit: None,
        structure: None,
        dependency_managed: false,
        remaining: 0,
        completion_observed: true,
        pickup_dispatched: false,
        fraction: 0,
        paid: 20,
        paused: false,
    });
    let mut p = projection(&assets, &world, 0);
    assert!(footprint
        .iter()
        .all(|cell| p.view().visible(cell.index() as u16)));
    let mut stream = Stream::new(p.view()).unwrap();
    let mut replica = WorldReplica::default();
    replica
        .install(deliver(&stream.cut(1, 0).unwrap()))
        .unwrap();
    replica.caught_up(p.view().identity.stream, 0, 0).unwrap();
    let mut scene = control::SeatScene::new(&assets, replica.view().unwrap(), 0).unwrap();
    scene.cancel();
    scene.click(&assets, replica.view().unwrap(), world.buildings[0].origin);
    assert!(scene.ready_placement(replica.view().unwrap()).is_some());
    assert_eq!(scene.focus(&assets, Some(true), false), None);
    assert_eq!(scene.focus(&assets, None, true), None);
    assert!(scene.ready_placement(replica.view().unwrap()).is_some());
    // The yard portrait forwards primary input at its own origin even when ready.
    let yard = world.buildings[0].origin;
    assert!(scene
        .primary_input(&assets, replica.view().unwrap(), yard, false, false)
        .is_none());
    assert_eq!(scene.control.panel, Some(BuildingId(0)));
    scene.product(replica.view().unwrap(), -1);
    assert!(scene.control.panel.is_none());
    for (tick, owner) in [(1, house), (2, House::Ordos), (3, house)] {
        for &cell in &footprint {
            let tile = world.map.at_mut(cell);
            tile.ground = assets.world_rules.concrete;
            tile.overlay = 0;
            tile.owner = Some(owner);
        }
        p.observe(&world, &assets, tick, running()).unwrap();
        let batch = stream
            .observe(p.view(), &[], tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
            .unwrap();
        replica
            .apply(&Batch::parse(&batch.encode()).unwrap())
            .unwrap();
        let v = replica.view().unwrap();
        scene.sync(&assets, v, tick).unwrap();
        let expected = world.placement(&assets, house, kind, origin);
        assert_eq!(
            expected.valid,
            owner == house,
            "host placement {expected:?}"
        );
        assert_eq!(
            scene.world().placement(&assets, house, kind, origin),
            expected
        );
        assert_eq!(scene.world().map.at(origin).owner, Some(owner));
        let mut frames = MissionFrames::default();
        frames.request_pointer(Some(origin));
        let mut nav = Navigation::new((128, 64));
        nav.mouse(Some((128, 64)), true);
        frames.seed_battlefield(
            &assets,
            scene.world(),
            Camera { x: 640, y: 640 },
            &scene.control,
            &nav,
            0,
            tick as u32,
        );
        assert_eq!(
            frames.cursor_state().geometry()[0],
            crate::presentation::live::cursor::CursorShape::Slot(
                shape.placement_selectors[usize::from(!expected.valid)]
            )
        );
        assert!(!v
            .cells
            .contains_key(&(Cell { x: 50, y: 24 }.index() as u16)));
    }
}

#[test]
fn seat_sprite_and_tile_clocks_follow_campaign_with_skips_and_seeks() {
    let (assets, mut world) = fixture();
    let mut p = projection(&assets, &world, 0);
    let mut scene = control::SeatScene::new(&assets, p.view(), 0).unwrap();
    let initial = scene.world().units()[0].sprite;
    let marker = Cell { x: 22, y: 22 };
    for tick in 1..=66 {
        world.map.advance_marker_display(1);
        world.advance_visual_animations(&assets, 1);
        if !matches!(tick, 1 | 11 | 16 | 30 | 31 | 66) {
            continue;
        }
        // BUILD stamps the flag after the initial construction tiles settle.
        if tick == 66 {
            world.map.paint_owner_marker(marker, House::Atreides);
        }
        let u = &mut world.units[0];
        u.motion.primary.current = Heading::from_byte(64);
        u.motion.secondary.current = Heading::from_byte(128);
        u.combat.firing = tick == 16;
        if u.combat.firing {
            world.publish_firing_sprite(&assets, UnitId(0)).unwrap();
        } else {
            world.refresh_unit_sprite(&assets, UnitId(0)).unwrap();
        }
        p.observe(&world, &assets, tick, running()).unwrap();
        let view = deliver(&Snapshot::new(tick, 0, p.view().clone()).unwrap()).view;
        for _ in 0..2 {
            scene.sync(&assets, &view, tick).unwrap();
            let display = scene.world();
            assert_eq!(display.units()[0].sprite, world.units()[0].sprite);
            assert_ne!(display.units()[0].sprite, initial);
            assert_eq!(
                display.map.periodic_tile_phases(),
                world.map.periodic_tile_phases()
            );
            assert_eq!(
                display.map.building_marker_frame(),
                world.map.building_marker_frame()
            );
            assert_eq!(display.map.owner_marker_stamp(marker).is_some(), tick == 66);
        }
    }
    scene.sync(&assets, p.view(), 1).unwrap();
    assert_eq!(scene.world().map.periodic_tile_phases(), [Some(2); 2]);
    assert_eq!(scene.world().map.building_marker_frame(), 0);
}

#[test]
fn seat_terrain_animation_matches_running_host_after_snapshot_and_deltas() {
    let mut assets = crate::test_fixtures::assets();
    let mut host = Host::new(&mut assets, room([1, 0, 2], EMPTY), [7; 3]).unwrap();
    let mut p = projection(host.assets(), host.world(), 0);
    let mut stream = Stream::new(p.view()).unwrap();
    let mut replica = WorldReplica::default();
    replica
        .install(deliver(&stream.cut(1, 0).unwrap()))
        .unwrap();
    replica.caught_up(p.view().identity.stream, 0, 0).unwrap();
    let mut scene = control::SeatScene::new(host.assets(), p.view(), 0).unwrap();
    let camera = Camera {
        x: 8 * 32,
        y: 8 * 32,
    };
    for _ in 0..95 {
        host.step().unwrap();
        let tick = host.tick();
        let world = host.world();
        let assets = host.assets();
        let cues = p
            .observe(world, assets, tick, host.status().clone())
            .unwrap();
        if let Some(batch) = stream
            .observe(p.view(), &cues, tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
        {
            replica
                .apply(&Batch::parse(&batch.encode()).unwrap())
                .unwrap();
        }
        scene.sync(assets, replica.view().unwrap(), tick).unwrap();
        let terrain =
            |w: &World| crate::presentation::live::TerrainSnapshot::capture(assets, w, camera);
        let original = terrain(world);
        let projected = terrain(scene.world());
        assert_eq!(projected.phases(), original.phases(), "tick {tick}");
        assert_eq!(
            projected.marker_image(),
            original.marker_image(),
            "tick {tick}"
        );
    }
}

#[test]
fn disclosed_cards_capture_and_stream_replacement() {
    let (a, w) = fixture();
    let mut v = projection(&a, &w, 0).view().clone();
    let h = *v.entities.keys().find(|h| h.kind == BUILDING).unwrap();
    let mut scene = control::SeatScene::new(&a, &v, 0).unwrap();
    let id = BuildingId(0);
    let original = a.live.product_grid(&a, scene.world(), id);
    assert_eq!(scene.panel_cards(&a, &v, id).unwrap().1, original);
    let f = v.entities.get_mut(&h).unwrap().facility.as_mut().unwrap();
    f.products = 0;
    f.upgradable = false;
    scene.sync(&a, &v, 1).unwrap();
    let cards = scene.panel_cards(&a, &v, id).unwrap().1;
    assert_eq!(cards.len(), 3);
    assert_eq!(cards, a.live.product_grid(&a, scene.world(), id));
    scene.control.panel = Some(id);
    scene.control.selection = Some(control::Selection::Building(id));
    let b = v.entities.get_mut(&h).unwrap();
    b.owner = 2;
    b.facility = None;
    scene.sync(&a, &v, 2).unwrap();
    assert!(scene.panel_cards(&a, &v, id).is_none());
    assert!(scene.control.panel.is_none() && scene.control.selection.is_none());
    for rematch in [false, true] {
        scene.click(&a, &v, Cell { x: 24, y: 24 });
        assert!(scene.control.selection.is_some());
        if rematch {
            v.identity.match_id += 1;
        } else {
            v.identity.stream += 1;
        }
        assert!(scene.click(&a, &v, Cell { x: 26, y: 24 }).is_none());
        scene.sync(&a, &v, 3).unwrap();
        assert!(scene.control.selection.is_none() && scene.group.members().is_empty());
    }
}

#[test]
fn invisible_health_cannot_change_seat_frame_or_click() {
    let (a, mut w) = fixture();
    w.houses[1].technology |= 1 << 18;
    w.houses[1].power_produced = 500;
    let first = projection(&a, &w, 0);
    let hidden = w
        .units
        .iter()
        .find(|u| u.owner == House::Harkonnen)
        .unwrap();
    assert!(!first.view().visible(hidden.cell().unwrap().index() as u16));
    let id = hidden.id;
    w.units[id.0].health -= 1;
    let second = projection(&a, &w, 0);
    assert_eq!(first.view(), second.view());
    let observe = |v: &PlayerWorldView| {
        let mut scene = control::SeatScene::new(&a, v, 0).unwrap();
        // Even an undisclosed cell has a display-only fog palette entry.
        let mut legacy = scene.world().clone();
        legacy.refresh_radar(&a.radar);
        for y in 0..64 {
            for x in 0..64 {
                let house = legacy.mission.house;
                assert_eq!(
                    scene.world().radar.color(&a.radar, house, x, y),
                    legacy.radar.color(&a.radar, house, x, y),
                    "radar at {x},{y}"
                );
            }
        }
        scene.click(&a, v, Cell { x: 24, y: 24 });
        let mut frames = MissionFrames::default();
        frames.seed_battlefield(
            &a,
            scene.world(),
            Camera { x: 640, y: 640 },
            &scene.control,
            &Navigation::new((160, 160)),
            0,
            0,
        );
        let pixels = frames.raster(&a).unwrap().rgba;
        let cards = scene.panel_cards(&a, v, BuildingId(0));
        let order = scene.click(&a, v, Cell { x: 26, y: 24 });
        (pixels, cards, order, scene.take_sounds())
    };
    assert!(observe(first.view()) == observe(second.view()));
}

#[test]
fn seat_recall_preserves_camera_and_focus_shortcuts_respect_panels() {
    let (a, w) = fixture();
    let p = projection(&a, &w, 0);
    let v = p.view();
    let mut scene = control::SeatScene::new(&a, v, 0).unwrap();
    scene.click(&a, v, Cell { x: 24, y: 24 });
    let selected = scene.control.selection;
    assert!(matches!(selected, Some(control::Selection::Unit(_))));
    scene.cancel();
    assert_eq!(scene.focus(&a, None, true), None);
    assert_eq!(scene.control.selection, selected);
    assert_eq!(scene.focus(&a, Some(true), false), selected);
    scene.cancel();
    let yard = w.buildings[0].origin;
    scene.click(&a, v, yard);
    scene.click(&a, v, yard);
    assert!(scene.control.panel.is_some());
    let focus = scene.control.selection;
    assert_eq!(scene.focus(&a, None, true), None);
    assert_eq!(scene.focus(&a, Some(false), false), None);
    assert_eq!(scene.control.selection, focus);
}

#[test]
fn seat_focus_shortcuts_leave_palace_targeting_intact() {
    let (a, mut w) = fixture();
    let palace = BuildingId(0);
    w.buildings[0].kind = BuildingKind::from_id(2).unwrap();
    w.buildings[0].construction.palace.ready = true;
    w.tick_building_indicator(&a, palace);
    let p = projection(&a, &w, 0);
    let v = p.view();
    let mut scene = control::SeatScene::new(&a, v, 0).unwrap();
    scene.click(&a, v, Cell { x: 24, y: 24 });
    scene.cancel();
    let origin = w.buildings[0].origin;
    scene.click(&a, v, origin);
    scene.click(&a, v, origin);
    assert_eq!(scene.world().palace.targeting, Some(palace));
    assert_eq!(scene.focus(&a, None, true), None);
    assert_eq!(scene.focus(&a, Some(true), false), None);
    assert_eq!(
        scene.control.selection,
        Some(control::Selection::Building(palace))
    );
    assert_eq!(scene.world().palace.targeting, Some(palace));
}
