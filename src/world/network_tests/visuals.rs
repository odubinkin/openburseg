//! Inspect published campaign sprites after crossing the actual seat stream.
use super::*;
use crate::presentation::live::projection::DescriptorId;
use control::SeatScene;

fn picture(
    a: &GameAssets,
    s: &SeatScene,
    frames: &mut MissionFrames,
    tick: u32,
    camera: Camera,
) -> Vec<DescriptorId> {
    *frames = frames.next_seat_frame(tick);
    frames.seed_battlefield(
        a,
        s.world(),
        camera,
        &s.control,
        &Navigation::new((155, 115)),
        0,
        tick,
    );
    frames
        .published()
        .unwrap()
        .pieces()
        .iter()
        .map(|p| p.id)
        .collect()
}

#[test]
fn harvester_publishes_changing_collection_frames() {
    let mut assets = crate::test_fixtures::assets();
    let host = Host::new(&mut assets, room([1, 0, 2], EMPTY), [7; 3]).unwrap();
    let a = host.assets();
    let mut w = host.world().clone();
    let id = w
        .units()
        .iter()
        .find(|u| u.owner == House::Atreides)
        .unwrap()
        .id;
    w.unit_mut(id).unwrap().kind = FieldKind::from_id(16).unwrap();
    w.map.release_field_sprites(id);
    w.map
        .admit_field_sprites(&a.battlefield, &w.units, &w.units[id.0], true);
    let c = w.unit(id).unwrap().cell().unwrap();
    let spice = (0..256)
        .find(|&i| a.battlefield.terrain_class(i, 0) == Some(8))
        .unwrap();
    w.map.at_mut(c).ground = spice;
    w.map.at_mut(c).overlay = 0;
    w.request_combat_order(a, id, 5).unwrap();
    let mut p = projection(a, &w, 0);
    let mut scene = SeatScene::new(a, p.view(), 0).unwrap();
    let camera = Camera {
        x: i32::from(c.x) * 32 - 128,
        y: i32::from(c.y) * 32 - 96,
    };
    let mut observed = std::collections::BTreeSet::new();
    let mut frames = MissionFrames::default();
    for tick in 1..=6 {
        w.tick_unit_animation(a, id).unwrap();
        p.observe(&w, a, tick, running()).unwrap();
        let view = deliver(&Snapshot::new(tick, 0, p.view().clone()).unwrap()).view;
        scene.sync(a, &view, tick).unwrap();
        let harvest = scene.world().units()[0]
            .spice
            .terrain_sprite
            .visible_frame()
            .unwrap();
        observed.insert(harvest);
        assert!(picture(a, &scene, &mut frames, tick as u32, camera)
            .contains(&DescriptorId::UnitSecondary(UnitId(0))));
    }
    assert_eq!(observed.len(), 3);
    w.unit_mut(id).unwrap().order = Order::Move;
    for _ in 0..2 {
        w.tick_unit_animation(a, id).unwrap();
    }
    p.observe(&w, a, 7, running()).unwrap();
    scene.sync(a, p.view(), 7).unwrap();
    assert!(scene.world().units()[0]
        .spice
        .terrain_sprite
        .visible_frame()
        .is_none());
}

#[test]
fn repair_marker_pulses_and_releases() {
    let (a, mut w) = fixture();
    let id = BuildingId(0);
    w.set_building_repair(&a, id, true).unwrap();
    let mut p = projection(&a, &w, 0);
    let mut scene = SeatScene::new(&a, p.view(), 0).unwrap();
    let mut frames = MissionFrames::default();
    let camera = Camera { x: 640, y: 608 };
    let marker = |pieces: Vec<DescriptorId>| {
        pieces
            .iter()
            .any(|d| matches!(d, DescriptorId::BuildingMarker(..)))
    };
    for tick in [0, 1, 1, 6, 7, 7, 8, 15, 16] {
        assert_eq!(
            marker(picture(&a, &scene, &mut frames, tick, camera)),
            tick % 8 != 7,
            "tick {tick}"
        );
    }
    w.set_building_repair(&a, id, false).unwrap();
    p.observe(&w, &a, 17, running()).unwrap();
    scene.sync(&a, p.view(), 17).unwrap();
    assert!(!marker(picture(&a, &scene, &mut frames, 17, camera)));
}

#[test]
fn shroud_edges_follow_campaign_masks_without_disclosing_hidden_tiles() {
    let (a, w) = fixture();
    let p = projection(&a, &w, 0);
    let mut v = p.view().clone();
    let c = Cell { x: 24, y: 24 };
    let mut scene = SeatScene::new(&a, &v, 0).unwrap();
    let mut reference = w.clone();
    for mask in 0..16 {
        v.cells.clone_from(&p.view().cells);
        for (bit, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
            let neighbor = Cell {
                x: (24 + dx) as u8,
                y: (24 + dy) as u8,
            };
            reference.map.at_mut(neighbor).revealed = mask & (1 << bit) == 0;
            if mask & (1 << bit) != 0 {
                v.cells.remove(&(neighbor.index() as u16));
            }
        }
        reference.map.at_mut(c).revealed = true;
        v.cells.get_mut(&(c.index() as u16)).unwrap().overlay = 0;
        scene.sync(&a, &v, 0).unwrap();
        let expected = reference
            .map
            .plan_shroud_refresh(c, &a.world_rules, true, false)
            .unwrap();
        assert_eq!(scene.world().map.at(c).overlay, expected);
    }
    let hidden = scene.world().map.at(Cell { x: 24, y: 25 });
    assert!(!hidden.revealed);
    assert_eq!(hidden.overlay, a.world_rules.fog[15]);
    assert_eq!(hidden.ground, 0);
}

#[test]
fn visible_death_keeps_the_clip_after_actor_release_but_lost_contact_has_no_explosion() {
    let (a, mut w) = fixture();
    let mut p = projection(&a, &w, 0);
    let mut stream = Stream::new(p.view()).unwrap();
    let mut guest = WorldReplica::default();
    guest.install(deliver(&stream.cut(1, 0).unwrap())).unwrap();
    guest.caught_up(p.view().identity.stream, 0, 0).unwrap();
    let mut scene = SeatScene::new(&a, p.view(), 0).unwrap();
    let mut frames = MissionFrames::default();
    let camera = Camera { x: 640, y: 640 };
    let enemy = UnitId(1);
    let position = w.unit(enemy).unwrap().location;
    for tick in 1..=11 {
        w.impact_cues.clear();
        match tick {
            1 => {
                w.unit_mut(enemy).unwrap().location =
                    UnitLocation::Deployed(Position::center(Cell { x: 40, y: 24 }))
            }
            2 => w.unit_mut(enemy).unwrap().location = position,
            3 => {
                w.death_animation(&a, enemy).unwrap();
                w.release_unit(&a, enemy).unwrap();
            }
            _ => w.advance_visual_animations(&a, 1),
        }
        let cues = p.observe(&w, &a, tick, running()).unwrap();
        if let Some(batch) = stream
            .observe(p.view(), &cues, tick * 20)
            .unwrap()
            .or_else(|| stream.seal(tick * 20).unwrap())
        {
            guest
                .apply(&Batch::parse(&batch.encode()).unwrap())
                .unwrap();
        }
        let v = guest.view().unwrap();
        scene.sync(&a, v, tick).unwrap();
        let pieces = picture(&a, &scene, &mut frames, tick as u32, camera);
        assert!(pieces.contains(&DescriptorId::UnitBody(UnitId(0))));
        assert_eq!(scene.world().units().len(), if tick == 2 { 2 } else { 1 });
        let effect = pieces.iter().find_map(|id| {
            if let DescriptorId::Effect(_, index) = id {
                Some(*index)
            } else {
                None
            }
        });
        assert_eq!(
            effect,
            match tick {
                3..=5 => Some(0),
                6..=10 => Some(1),
                _ => None,
            },
            "tick {tick}"
        );
        if tick == 6 {
            let fresh = deliver(&stream.cut(2, 120).unwrap());
            let synced = SeatScene::new(&a, &fresh.view, tick).unwrap();
            assert_eq!(synced.world().map.sprite_animations()[0].frame_index, 1);
        }
    }
}

#[test]
fn campaign_effects_play_over_shroud_without_revealing_contacts() {
    let (a, mut w) = fixture();
    let scout = UnitId(0);
    let c = Cell { x: 50, y: 24 };
    w.unit_mut(scout).unwrap().location = UnitLocation::Deployed(Position::center(c));
    let mut p = projection(&a, &w, 0);
    assert!(p.view().visible(c.index() as u16));
    w.death_animation(&a, scout).unwrap();
    w.unit_mut(UnitId(2)).unwrap().location =
        UnitLocation::Deployed(Position::center(Cell { x: 51, y: 24 }));
    w.death_animation(&a, UnitId(2)).unwrap();
    w.release_unit(&a, scout).unwrap();
    let camera = Camera {
        x: i32::from(c.x) * 32 - 128,
        y: i32::from(c.y) * 32 - 96,
    };
    for tick in 1..=9 {
        p.observe(&w, &a, tick, running()).unwrap();
        let v = &deliver(&Snapshot::new(tick, 0, p.view().clone()).unwrap()).view;
        assert!(!v.visible(c.index() as u16));
        let s = SeatScene::new(&a, v, tick).unwrap();
        assert!(s.world().units().is_empty());
        let effects = s.world().map.sprite_animations();
        let expected = w.map.sprite_animations();
        assert_eq!(expected.len(), if tick <= 8 { 2 } else { 0 });
        assert_eq!(effects.len(), expected.len());
        let pieces = picture(&a, &s, &mut MissionFrames::default(), tick as u32, camera);
        for effect in effects {
            assert!(pieces.contains(&DescriptorId::Effect(effect.id, effect.frame_index)));
        }
        for clip in expected {
            assert!(!v.visible(clip.position.cell().unwrap().index() as u16));
            assert!(effects.iter().any(|a| a.position == clip.position
                && a.owner == clip.owner
                && a.effect == clip.effect
                && a.frame_index == clip.frame_index));
        }
        w.advance_visual_animations(&a, 1);
    }
}

#[test]
fn off_map_actor_does_not_drop_the_other_units() {
    let (a, w) = fixture();
    let p = projection(&a, &w, 0);
    let mut scene = SeatScene::new(&a, p.view(), 0).unwrap();
    let mut view = p.view().clone();
    let own = view.house();
    let actor = view
        .entities
        .iter_mut()
        .find(|(h, e)| h.kind == UNIT && e.owner == own)
        .unwrap()
        .1;
    actor.pose.as_mut().unwrap().x = -1;
    scene.sync(&a, &view, 0).unwrap();
    assert_eq!(scene.world().units().len(), 1);
    assert_eq!(scene.world().units()[0].owner, House::Ordos);
    scene.sync(&a, p.view(), 1).unwrap();
    assert_eq!(scene.world().units().len(), 2);
}

#[test]
fn unloading_harvester_stays_on_the_pad_until_redeployment() {
    let mut assets = crate::test_fixtures::assets();
    // Give the synthetic refinery a third column for the unloading pad.
    assets.catalog.buildings[12].footprint_id = 5;
    let shape = &mut assets.battlefield.animations.footprints[5];
    shape.cells.extend([(2, 0), (2, 1)]);
    shape.center_x = 384;
    shape.placement_bounds[0] = 96;
    let host = Host::new(&mut assets, room([1, 0, 2], EMPTY), [7; 3]).unwrap();
    let a = host.assets();
    let mut w = host.world().clone();
    let mut rng = scripts::GameRandom::new([8; 3]);
    let owner = House::Harkonnen;
    let kind = BuildingKind::from_id(12).unwrap();
    let origin = WorldMap::radius_cells(w.buildings[1].origin, 8)
        .find(|&c| w.placement(a, owner, kind, c).valid)
        .unwrap();
    w.construct(a, owner, kind, origin).unwrap();
    let refinery = w.map.building_at(origin).unwrap();
    let id = w.units().iter().find(|u| u.owner == owner).unwrap().id;
    let u = w.unit_mut(id).unwrap();
    u.kind = FieldKind::from_id(16).unwrap();
    u.spice.load = 3;
    w.refresh_sight(a);
    let mut p = projection(a, &w, 1);
    let mut scene = SeatScene::new(a, p.view(), 0).unwrap();
    let pad = w.receive_refinery_payload(a, id, refinery).unwrap();
    let cell = pad.cell().unwrap();
    assert!(!projection(a, &w, 0)
        .view()
        .entities
        .values()
        .any(|e| e.model == 16 && e.visual.is_some()));
    w.skirmish.as_mut().unwrap().sight[cell.index()] |= 1 << House::Atreides.id();
    let observer = projection(a, &w, 0);
    let visible = observer
        .view()
        .entities
        .values()
        .find(|e| e.model == 16 && e.visual.is_some())
        .unwrap();
    assert!(visible.transported && visible.cargo.is_none());
    assert_eq!(visible.pose.as_ref().unwrap().sample(5), (pad.x, pad.y));
    SeatScene::new(a, observer.view(), 0).unwrap();
    let camera = Camera {
        x: i32::from(cell.x) * 32 - 128,
        y: i32::from(cell.y) * 32 - 96,
    };
    let mut frames = MissionFrames::default();
    for tick in 1..=3 {
        p.observe(&w, a, tick, running()).unwrap();
        let view = deliver(&Snapshot::new(tick, 0, p.view().clone()).unwrap()).view;
        scene.sync(a, &view, tick).unwrap();
        let fresh = SeatScene::new(a, &view, tick).unwrap();
        for s in [&scene, &fresh] {
            let world = s.world();
            let harvester = world.units().iter().find(|u| u.kind.id() == 16).unwrap();
            let building = world.map.building_at(cell).unwrap();
            assert_eq!(harvester.location, UnitLocation::InBuilding(building));
            assert_eq!(harvester.script_position(), pad);
            assert!(world.map.at(cell).unit.is_none());
            assert!(picture(a, s, &mut frames, tick as u32, camera)
                .contains(&DescriptorId::UnitBody(harvester.id)));
        }
        w.refine_spice(a, refinery, &mut rng).unwrap();
    }
    assert_eq!(w.unit(id).unwrap().spice.load, 0);
    let exit = w.deliver_refinery(a, refinery, &mut rng).unwrap().unwrap();
    p.observe(&w, a, 4, running()).unwrap();
    scene.sync(a, p.view(), 4).unwrap();
    let harvester = scene
        .world()
        .units()
        .iter()
        .find(|u| u.kind.id() == 16)
        .unwrap();
    assert_eq!(harvester.cell(), Some(exit.cell));
    assert_eq!(scene.world().map.at(exit.cell).unit, Some(harvester.id));
}

#[test]
fn replay_crops_follow_camera_and_zoom_across_a_backward_seek() {
    use crate::presentation::live::view::{Mode, ViewPreferences};
    let (assets, world) = fixture();
    let p = projection(&assets, &world, 0);
    let mut stream = Stream::new(p.view()).unwrap();
    let mut replay = replay::Replay::new(stream.cut(1, 0).unwrap()).unwrap();
    replay.checkpoint(3250).unwrap();
    let data = replay.encode();
    assert_eq!(replay::Replay::summary(&data[..128]).unwrap().seconds, 65);
    let mut player = replay.player().unwrap();
    let mut seat = SeatScene::new(&assets, player.view(), 0).unwrap();
    let mut initial = None;
    for (tick, scale, x) in [(0, 2., 640), (3250, 1., 960), (0, 2., 640)] {
        player.seek(tick).unwrap();
        seat.sync(&assets, player.view(), tick).unwrap();
        let mut frames = MissionFrames::default();
        let camera = Camera { x, y: 640 };
        let prefs = ViewPreferences {
            window: (800., 450.),
            dpi: 1.,
            mode: Mode::Extended(scale),
            integer: false,
            ui: 1.,
        };
        let view = prefs.project(camera, seat.world().map.region).unwrap();
        frames.request_view(Some(prefs));
        frames.seed_battlefield(
            &assets,
            seat.world(),
            camera,
            &seat.control,
            &Navigation::new((155, 115)),
            0,
            tick as u32,
        );
        let scene = frames.scene(0).unwrap();
        assert!(scene.supports(view));
        let image = scene.world_picture(&assets, view.capture()).unwrap();
        assert_eq!(image.width, (800. / scale) as u16);
        assert_eq!(
            image.height,
            (view.capture().end.1 - view.capture().start.1) as u16
        );
        assert!(!image.picture.as_ref().unwrap().planes.is_empty());
        if tick == 0 {
            if let Some(first) = initial.take() {
                assert_eq!(first, image);
            } else {
                initial = Some(image);
            }
        }
    }
}
