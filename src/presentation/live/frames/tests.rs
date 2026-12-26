use super::*;
use crate::mission::House;

mod modal_callbacks;
mod paint_cache;
mod radar;
mod selection;

#[test]
fn modal_fades_keep_the_actor_clock_and_publish_the_final_hidden_callback() {
    use crate::{
        pause::PauseMenu,
        presentation::{
            live::navigation::Button,
            palette::{FadeDirection, RasterFade, MISSION_FADE_DELAY},
        },
        test_fixtures,
        world::{scheduler::MissionSimulation, scripts::GameRandom},
    };

    let assets = test_fixtures::mission_return_assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 17, u64::MAX);
    let mut camera = Camera::new(sim.world());
    let mut navigation = Navigation::new(camera.initial_cursor(sim.world()));
    let control = Control::default();
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, sim.world(), camera, &control, &navigation, 0, 17);
    let start_point = navigation.point();
    let mut fade = RasterFade::battlefield(
        assets.battlefield.atlas.palette,
        FadeDirection::Black,
        MISSION_FADE_DELAY,
    );
    let finished_at = (1..=32)
        .find(|_| {
            frames.advance_settings_fade(
                &mut fade,
                &assets,
                &mut sim,
                &control,
                &mut camera,
                &mut navigation,
                [8, 0],
            )
        })
        .unwrap();
    assert!(finished_at >= 25);
    let scene = frames.scene(0).unwrap();
    let black = BattlefieldPaint::default()
        .paint_faded(&assets, &scene, false, fade.blackening_steps())
        .unwrap()
        .unwrap();
    assert!(black
        .rgba
        .chunks_exact(4)
        .all(|pixel| pixel == [0, 0, 0, 255]));
    assert_ne!(navigation.point(), start_point);
    assert_eq!(sim.game_tick(), 17);

    let still_visible = frames.published().unwrap().clone();
    let mut loading = sim.return_loading();
    let mut completed = false;
    for _ in 0..16 {
        let previous = frames.prepared().unwrap().clone();
        completed = frames.observe_return_loading(
            &mut loading,
            &assets,
            &mut sim,
            &control,
            &mut camera,
            &mut navigation,
            Some([0, 8]),
        );
        if completed {
            assert_eq!(frames.published().unwrap().tick, previous.tick);
            assert_eq!(frames.published().unwrap().camera, previous.camera);
            assert!(frames.prepared().unwrap().tick > previous.tick);
            break;
        }
        assert_eq!(frames.published(), Some(&still_visible));
    }
    assert!(completed);
    assert_eq!(sim.game_tick(), 17);

    let mut menu = PauseMenu::open(&assets, &mut sim, 0).unwrap();
    frames.project_password_battlefield(
        &assets,
        &mut sim,
        &control,
        &mut camera,
        &mut navigation,
        &mut menu,
        [0, 0],
        16,
    );
    assert_eq!(menu.last_polled_buttons(), 16);
    assert_eq!(navigation.queued_controller_button(), Some(Button::B));
}

#[test]
fn native_radar_frame_publication_retains_geometry_across_image_changes() {
    use crate::test_fixtures::{radar_pixel, RADAR_OFF, RADAR_ON};

    let assets = crate::test_fixtures::assets();
    let mut observations = 0;
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        let mut world = World::from_assets(&assets, house, 1).unwrap();
        world.set_radar_enabled(true);
        let camera = Camera::new(&world);
        let nav = Navigation::new(camera.initial_cursor(&world));
        let control = Control::default();
        let mut frames = MissionFrames::default();
        let mut tick = 0;
        frames.seed_battlefield(&assets, &world, camera, &control, &nav, 1000, tick);
        let radar_id = DescriptorId::Ui(UiRole::Radar);
        let bank = |frame: &SpriteFrameSnapshot| {
            frame
                .pieces()
                .iter()
                .find(|p| p.id == radar_id)
                .unwrap()
                .private_graphic()
                .unwrap()
                .bytes
                .clone()
        };
        let geometry = |frame: &SpriteFrameSnapshot| {
            frame
                .pieces()
                .iter()
                .filter(|p| p.id == radar_id)
                .map(|p| (p.piece, p.position))
                .collect::<Vec<_>>()
        };
        let initial = bank(frames.prepared().unwrap());
        let mut expected = initial.clone();
        for (ready, sequence) in [(true, RADAR_ON), (false, RADAR_OFF)] {
            world.houses[house.id()].technology |= 1 << 18;
            world.houses[house.id()].power_used = 10;
            world.houses[house.id()].power_produced = if ready { 10 } else { 9 };
            assert!(world.update_radar());
            if !ready {
                expected.clone_from(&initial);
            }
            let mut elapsed = 1;
            for (duration, image) in sequence {
                for (at, byte) in expected[..512].iter_mut().enumerate() {
                    let x = (at / 128) * 8 + (at % 4) * 2;
                    let y = (at / 32 % 4) * 8 + (at % 32) / 4;
                    *byte = radar_pixel(image, x, y) << 4 | radar_pixel(image, x + 1, y);
                }
                let before = frames.prepared().unwrap().clone();
                let old_published = frames.published().unwrap().clone();
                world.advance_radar(&assets.radar, elapsed);
                assert!(world.radar.animation_active());
                assert_eq!(frames.published(), Some(&old_published));
                frames.publish_battlefield(&assets, &world, 1000);
                assert_eq!(frames.prepared(), Some(&before));
                assert_eq!(geometry(frames.published().unwrap()), geometry(&before));
                assert_eq!(bank(frames.published().unwrap()), expected);
                tick += 1;
                frames.prepare(
                    &assets,
                    &world,
                    camera,
                    &control,
                    nav.point(),
                    1000,
                    None,
                    nav.relative_grid(),
                    tick,
                    None,
                    false,
                );
                let published = frames.published().unwrap().clone();
                assert_eq!(bank(frames.prepared().unwrap()), expected);
                assert_eq!(frames.published(), Some(&published));
                elapsed = duration.max(1);
                observations += 1;
            }
            // Stream completion starts the first ordinary row while
            // the already prepared list still has mirrored geometry.
            let before = frames.prepared().unwrap().clone();
            world.advance_radar(&assets.radar, elapsed);
            assert!(!world.radar.animation_active());
            frames.publish_battlefield(&assets, &world, 1000);
            assert_eq!(geometry(frames.published().unwrap()), geometry(&before));
            let raw = bank(frames.published().unwrap());
            // Only row zero was refreshed in each top quadrant.
            for y in 0..64 {
                for x in (0..64).step_by(2) {
                    let q = (y / 32) * 2 + x / 32;
                    let tile = q * 16 + (x % 32) / 8 * 4 + (y % 32) / 8;
                    let at = tile * 32 + y % 8 * 4 + x % 8 / 2;
                    let pixel = world.radar.color(&assets.radar, house, x, y) << 4
                        | world.radar.color(&assets.radar, house, x + 1, y);
                    assert_eq!(raw[at], pixel);
                }
            }
            tick += 1;
            frames.prepare(
                &assets,
                &world,
                camera,
                &control,
                nav.point(),
                1000,
                None,
                nav.relative_grid(),
                tick,
                None,
                false,
            );
            assert_ne!(geometry(&before), geometry(frames.prepared().unwrap()));
        }
    }
    assert_eq!(observations, 3 * (RADAR_ON.len() + RADAR_OFF.len()));
}

#[test]
fn native_cursor_frame_publication_uses_independent_image_observations() {
    use super::super::cursor::CursorImage;
    use crate::world::control::Selection;
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let none = Control::default();
    let selected = Control {
        selection: Some(Selection::Unit(
            world
                .units()
                .iter()
                .find(|u| u.owner == House::Atreides && u.kind.id() != 6 && u.position().is_some())
                .unwrap()
                .id,
        )),
        ..Default::default()
    };
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &none, &nav, 1000, 0);
    let original = frames.published().unwrap().clone();
    frames.refresh_cursor(&assets, &world, camera, &selected, &nav);
    assert_eq!(
        frames.cursor_state().pending(0),
        Some((CursorImage::Slot(5), false))
    );
    assert_eq!(frames.published(), Some(&original));
    frames.publish_battlefield(&assets, &world, 1000);
    assert_eq!(
        frames.cursor_state().pending(0),
        Some((CursorImage::Slot(5), true))
    );
    assert_eq!(frames.published(), Some(&original));
    frames.prepare(
        &assets,
        &world,
        camera,
        &selected,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        1,
        None,
        false,
    );
    let prepared = frames.prepared().unwrap().clone();
    assert_eq!(prepared.cursor_banks(), original.cursor_banks());
    let raster_before = frames.raster(&assets).unwrap();
    assert_eq!(frames.raster(&assets).unwrap(), raster_before);
    frames.publish_battlefield(&assets, &world, 1000);
    assert!(frames.cursor_state().pending(0).is_none());
    let published = frames.published().unwrap().clone();
    assert_eq!(published.pieces(), prepared.pieces());
    assert_eq!(published.cursor_banks().unwrap().0[0], CursorImage::Slot(5));
    assert_ne!(published.cursor_banks(), prepared.cursor_banks());
    frames.refresh_cursor(&assets, &world, camera, &none, &nav);
    assert_eq!(frames.published(), Some(&published));
    frames.prepare_ceremony(&assets, &world, camera, 1000, None, 2);
    assert!(!frames.cursor_state().visible(0) && !frames.cursor_state().visible(1));
    frames.publish_prepared(&assets, &world, 1000);
    assert_eq!(
        frames.cursor_state().pending(0),
        Some((CursorImage::Slot(0), false))
    );
}

#[test]
fn native_frame_publication_retains_input_tail_hud() {
    use crate::world::control::Selection;
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let none = Control::default();
    let mut selected = Control::default();
    selected.selection = Some(Selection::Building(
        world
            .buildings()
            .iter()
            .find(|b| b.owner == House::Atreides)
            .unwrap()
            .id,
    ));
    let mut frames = MissionFrames::default();
    let has_primary = |f: &SpriteFrameSnapshot| {
        f.pieces()
            .iter()
            .any(|p| p.id == DescriptorId::Ui(UiRole::Primary))
    };
    frames.seed_battlefield(&assets, &world, camera, &none, &nav, 1000, 0);
    frames.prepare(
        &assets,
        &world,
        camera,
        &selected,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        1,
        None,
        false,
    );
    assert!(!has_primary(frames.prepared().unwrap()));
    frames.refresh_hud(&assets, &world, &selected);
    assert!(frames.history().hud_history().unwrap().portrait(false).1);
    assert!(!has_primary(frames.prepared().unwrap()));
    frames.publish_prepared(&assets, &world, 1000);
    frames.prepare(
        &assets,
        &world,
        camera,
        &none,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        2,
        None,
        false,
    );
    assert!(has_primary(frames.prepared().unwrap()));
    assert!(!has_primary(frames.published().unwrap()));
    let history = std::mem::take(&mut frames.history);
    frames.publish_prepared(&assets, &world, 1000);
    assert!(has_primary(frames.published().unwrap()));
    frames.history = history;
    frames.refresh_hud(&assets, &world, &none);
    frames.publish_prepared(&assets, &world, 1000);
    frames.prepare(
        &assets,
        &world,
        camera,
        &none,
        nav.point(),
        1000,
        None,
        nav.relative_grid(),
        3,
        None,
        false,
    );
    assert!(!has_primary(frames.prepared().unwrap()));
    assert!(has_primary(frames.published().unwrap()));
}

#[test]
fn native_frame_publication_retains_prior_camera_pieces_and_private_graphics() {
    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let ctl = Control::default();
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &ctl, &nav, 1000, 0);
    let previous = frames.published().unwrap().clone();
    let initial_raster = frames.raster(&assets).unwrap();
    let direct = super::super::render::battlefield_with_navigation_observed(
        &assets,
        &world,
        camera,
        &ctl,
        &nav,
        1000,
        Some((&mut SpriteTimeline::default(), 0)),
    )
    .unwrap();
    let first_difference = initial_raster
        .rgba
        .chunks_exact(4)
        .zip(direct.rgba.chunks_exact(4))
        .position(|(a, b)| a != b);
    assert_eq!(
        first_difference, None,
        "the initial publication differs from direct rendering" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    let original_surface = frames.published_terrain().unwrap().clone();
    let original_background = original_surface.raster(&assets).unwrap();
    let mut changed_cells = 0;
    for y in camera.y / 32..=(camera.y + HEIGHT as i32 - 1) / 32 {
        for x in camera.x / 32..=(camera.x + WIDTH as i32 - 1) / 32 {
            let cell = Cell {
                x: x as u8,
                y: y as u8,
            };
            if world.map.active(cell)
                && world.map.at(cell).building.is_none()
                && world.map.at(cell).unit.is_none()
            {
                changed_cells += usize::from(world.map.change_spice(&assets, cell, 1));
            }
        }
    }
    assert!(changed_cells > 0);
    world.hide_shroud = true;
    assert_eq!(frames.published_terrain(), Some(&original_surface));
    assert_eq!(frames.raster(&assets).unwrap(), initial_raster);
    assert_ne!(
        TerrainSnapshot::capture(&assets, &world, camera)
            .raster(&assets)
            .unwrap(),
        original_background
    );
    let actor = previous
        .pieces
        .iter()
        .find_map(|p| match p.id {
            DescriptorId::UnitBody(id) => Some(id),
            _ => None,
        })
        .expect("visible stock field");
    let credit = |snapshot: &SpriteFrameSnapshot| {
        snapshot
            .pieces
            .iter()
            .find(|p| p.id == DescriptorId::Ui(UiRole::Credits))
            .unwrap()
            .graphic
            .clone()
    };
    let original_credit = credit(&previous);
    world.release_unit(&assets, actor).unwrap();
    let mut next_camera = camera;
    next_camera.pan(world.map.region, 7, 7);
    let next_nav = Navigation::new((100, 80));
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        1777,
        None,
        next_nav.relative_grid(),
        1,
        None,
        false,
    );
    let prepared = frames.prepared().unwrap().clone();
    assert_eq!(prepared.tick, 1);
    assert_eq!(prepared.camera, next_camera);
    assert_ne!(prepared.camera, previous.camera);
    assert!(!prepared
        .pieces
        .iter()
        .any(|p| p.id == DescriptorId::UnitBody(actor)));
    assert!(previous
        .pieces
        .iter()
        .any(|p| p.id == DescriptorId::UnitBody(actor)));
    assert_ne!(credit(&prepared), original_credit);
    assert_eq!(frames.published(), Some(&previous));
    let stable = frames.clone();
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        9999,
        None,
        next_nav.relative_grid(),
        1,
        None,
        false,
    );
    assert_eq!(
        frames, stable,
        "a duplicate observation cannot replace prepared state" // coverage-exclude: This diagnostic runs only when the test fails.
    );
    let a = frames.raster(&assets).unwrap();
    assert_eq!(
        a,
        previous
            .raster(&assets, frames.published_terrain().unwrap())
            .unwrap()
    );
    assert_eq!(a, frames.raster(&assets).unwrap());
    assert_eq!(a, initial_raster);
    assert_eq!(frames, stable);
    frames.publish_prepared(&assets, &world, 1777);
    assert_eq!(frames.published(), Some(&prepared));
    assert_eq!(
        frames.published_terrain(),
        Some(&TerrainSnapshot::capture(&assets, &world, next_camera))
    );
    // Two more callbacks with no raster in between must not skip the
    // old-list publication or consume a pulse on repaint.
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        2000,
        None,
        next_nav.relative_grid(),
        2,
        None,
        false,
    );
    let second = frames.prepared().unwrap().clone();
    frames.publish_prepared(&assets, &world, 2000);
    frames.prepare(
        &assets,
        &world,
        next_camera,
        &ctl,
        next_nav.point(),
        3000,
        None,
        next_nav.relative_grid(),
        3,
        None,
        false,
    );
    assert_eq!(frames.published(), Some(&second));
    assert_eq!(frames.prepared().unwrap().tick, 3);
    frames.resume_after_modal();
    assert!(frames.published().is_none() && frames.prepared().is_none());
    frames.seed_battlefield(&assets, &world, camera, &ctl, &nav, 4000, 8);
    assert_eq!(frames.published(), frames.prepared());
    assert_eq!(frames.published().unwrap().tick, 8);
}

#[test]
fn field_selection_loss_hides_the_retained_marker_without_replacing_the_primary_cursor() {
    use crate::{
        mission::{FieldKind, Heading},
        world::{allocation::FieldPresence, scripts::GameRandom},
    };

    let assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let enemy = world
        .create_positioned_ground(
            &assets,
            House::Harkonnen,
            FieldKind::from_id(9).unwrap(),
            Cell { x: 22, y: 26 },
            Heading::from_byte(59),
            FieldPresence::Deployed,
            &mut GameRandom::new([75, 125, 38]),
        )
        .unwrap()
        .unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let mut frames = MissionFrames::default();
    let selected = Some(Selection::Unit(enemy));
    let mut control = Control {
        selection: selected,
        ..Control::default()
    };
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 100, 0);
    frames.apply_field_selection_loss(&assets, &world, &mut control);
    assert_eq!(control.selection, selected);
    assert!(frames.cursor_state().visible(1));

    frames.observe_cursor_action(selected, None);
    assert!(!frames.cursor_state().visible(1));
    frames.refresh_hud(&assets, &world, &control);
    assert!(frames.cursor_state().visible(1));
    let primary = frames.cursor_state().keys()[0];
    world.release_unit(&assets, enemy).unwrap();
    frames.refresh_hud(&assets, &world, &control);
    assert_eq!(control.selection, selected);
    frames.apply_field_selection_loss(&assets, &world, &mut control);
    assert_eq!(control.selection, None);
    assert!(!frames.cursor_state().visible(1));
    assert_eq!(frames.cursor_state().keys()[0], primary);
}

#[test]
fn duplicate_mission_entry_keeps_the_first_published_frame() {
    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let navigation = Navigation::new(camera.initial_cursor(&world));
    let mut frames = MissionFrames::default();
    let mut control = Control::default();

    frames.apply_field_selection_loss(&assets, &world, &mut control);
    assert_eq!(
        frames.navigation_mode(&assets, &world, &control, camera, &navigation),
        navigation.mode(&assets, &world, &control, camera)
    );
    frames.seed_mission_entry(&assets, &world, camera, &navigation, 217, 2);
    let first = frames.published().unwrap().clone();

    frames.seed_mission_entry(&assets, &world, camera, &navigation, 901, 3);
    assert_eq!(frames.published(), Some(&first));
}

#[test]
fn frigate_raster_uses_the_image_bank_saved_with_the_sprite_snapshot() {
    use crate::battlefield::TileRef;

    let assets = crate::test_fixtures::mission_return_assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut camera = Camera::new(&world);
    let terrain = TerrainSnapshot::capture(&assets, &world, camera);
    let actor = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let (x, y) = (103, 72);
    let mut snapshot = SpriteFrameSnapshot {
        hud_selection: None,
        region: world.map.region,
        placement: None,
        placement_mode: false,
        relative_cursor: None,
        capture: None,
        tick: 12,
        camera,
        pieces: vec![FramePiece {
            id: DescriptorId::UnitBody(actor),
            piece: SpritePiece {
                cull_width: 8,
                cull_height: 8,
                x: 0,
                y: 0,
                size: 0,
                tile: TileRef(assets.battlefield.sprites.frigate_variants[0].first),
            },
            position: (x, y),
            graphic: Some(PieceGraphic::FrigateBank),
        }],
        cursor_banks: None,
        frigate_variant: Some(0),
        shared_sprite_images: SharedSpriteImages::default(),
    };
    assert!(snapshot.pieces()[0].private_graphic().is_none());
    let first = snapshot.raster(&assets, &terrain).unwrap();
    snapshot.frigate_variant = Some(1);
    let next = snapshot.raster(&assets, &terrain).unwrap();
    assert_ne!(first.rgba, next.rgba);
    for (index, (before, after)) in first
        .rgba
        .chunks_exact(4)
        .zip(next.rgba.chunks_exact(4))
        .enumerate()
    {
        if before != after {
            assert!((x..x + 8).contains(&((index % WIDTH) as i32)));
            assert!((y..y + 8).contains(&((index / WIDTH) as i32)));
        }
    }
    camera.displace(32, 0);
    assert!(snapshot
        .raster(&assets, &TerrainSnapshot::capture(&assets, &world, camera))
        .unwrap_err()
        .to_string()
        .contains("viewport mismatch"));
}

#[test]
fn observed_sprite_banks_change_images_while_preserving_prepared_geometry() {
    use crate::{
        battlefield::{sprites::SharedSpriteBank, TileChunk},
        mission::{FieldKind, Heading, HealthRatio, MissionDefinition, Order, Setup, UnitSpawn},
        test_fixtures,
        world::{combat::Shot, geometry::Position, scripts::GameRandom, traversal::Target},
    };

    let mut assets = test_fixtures::mission_return_assets();
    let ship = &mut assets.battlefield.animations.fields[26];
    ship.mode = 1;
    for (index, direction) in assets
        .battlefield
        .animations
        .directions
        .octants
        .iter_mut()
        .enumerate()
    {
        direction.variant = if index == 0 { 0 } else { 2 };
    }
    let sprites = &mut assets.battlefield.sprites;
    let variants = sprites.frigate_variants.clone();
    sprites.slots[usize::from(ship.base)].frame =
        Some(test_fixtures::sprite_frame(variants[0].first));
    for (kind, slot, graphic) in [(19, 0x116, &variants[0]), (20, 0x117, &variants[1])] {
        let animation = &mut assets.battlefield.animations.fields[kind];
        animation.base = slot;
        animation.mode = 0;
        sprites.slots[usize::from(slot)].frame = Some(test_fixtures::sprite_frame(graphic.first));
        sprites.slots[usize::from(slot)].graphic = Some(graphic.clone());
    }

    let house = House::Atreides;
    let mut mission = MissionDefinition::from_assets(&assets, house, 1).unwrap();
    mission.setup.push(Setup::Unit(UnitSpawn {
        owner: house,
        kind: FieldKind::from_id(26).unwrap(),
        health: HealthRatio::from_raw(256),
        cell: Cell { x: 25, y: 25 },
        heading: Heading::from_byte(0),
        order: Order::Guard,
    }));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let frigate = world
        .units()
        .iter()
        .find(|unit| unit.kind.id() == 26)
        .unwrap()
        .id;
    let mut rng = GameRandom::new([109, 67, 233]);
    let mut launch = |world: &mut World, kind| {
        world
            .spawn_projectile(
                &assets,
                Shot {
                    origin: Position::center(Cell { x: 25, y: 27 }),
                    kind: FieldKind::from_id(kind).unwrap(),
                    owner: house,
                    strength: 27,
                    target: Target::Cell(Cell { x: 29, y: 26 }),
                    source: None,
                    heavy_bullet: false,
                },
                &mut rng,
            )
            .unwrap()
            .unwrap()
    };
    let missile = launch(&mut world, 19);
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &Control::default(), &nav, 17, 1);
    let prepared = frames.prepared().unwrap().clone();
    assert_eq!(prepared.frigate_variant, Some(0));
    let body = |frame: &SpriteFrameSnapshot, id| {
        frame
            .pieces()
            .iter()
            .find(|p| p.id == DescriptorId::UnitBody(id))
            .unwrap()
            .clone()
    };
    assert_eq!(
        body(&prepared, frigate).graphic,
        Some(PieceGraphic::FrigateBank)
    );
    assert_eq!(
        body(&prepared, missile).graphic,
        Some(PieceGraphic::SharedBank(SharedSpriteBank::Missile))
    );
    frames.observe_battlefield(&assets, &mut world, 17);
    let pixels = |frame: &SpriteFrameSnapshot, id| -> TileChunk {
        body(frame, id).private_graphic().unwrap().clone()
    };
    let first = frames.published().unwrap().clone();
    assert_eq!(pixels(&first, frigate), variants[0]);
    assert_eq!(pixels(&first, missile), variants[0]);

    world
        .request_turn(&assets, frigate, Heading::from_byte(64), false)
        .unwrap();
    for _ in 0..6 {
        world.turn_unit(&assets, frigate).unwrap();
    }
    assert_eq!(world.map.frigate_variant(), Some(2));
    launch(&mut world, 20);
    frames.publish_prepared(&assets, &world, 17);
    assert_eq!(frames.published().unwrap().frigate_variant, Some(2));
    assert_eq!(
        frames.published().unwrap().shared_sprite_images,
        world.map.shared_sprite_images()
    );
    frames.observe_battlefield(&assets, &mut world, 17);
    let published = frames.published().unwrap();
    assert_eq!(pixels(published, frigate), variants[2]);
    assert_eq!(pixels(published, missile), variants[1]);
    assert_eq!(
        body(published, frigate).position,
        body(&first, frigate).position
    );
    assert_eq!(
        body(published, missile).position,
        body(&first, missile).position
    );
    assert_eq!(pixels(&first, frigate), variants[0]);
    assert_eq!(pixels(&first, missile), variants[0]);
    assert_eq!(frames.prepared(), Some(&prepared));
}

#[test]
fn panel_reveal_refreshes_primary_cursor_art_without_publishing_the_secondary_early() {
    use crate::presentation::live::cursor::{CursorImage, CursorShape};

    let assets = crate::test_fixtures::assets();
    let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let control = Control::default();
    let mut frames = MissionFrames::default();
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 100, 0);
    let house = world.mission.house;
    frames
        .cursor_state
        .request(&assets, house, CursorShape::Slot(0), Some(29));
    frames.cursor_state.show(1);
    frames.cursor_state.advance();
    let pending = frames.cursor_state.pending(1);
    assert_eq!(pending, Some((CursorImage::Slot(29), true)));
    assert!(frames.cursor_state.deferred_show(1));

    frames.resume_after_panel();
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 1_000_003, 1);
    assert_eq!(frames.cursor_state.pending(1), pending);
    assert!(frames.cursor_state.deferred_show(1));
    assert!(!frames.cursor_state.visible(1));
    frames.publish_battlefield(&assets, &world, 1_000_003);
    assert_eq!(frames.cursor_state.pending(1), None);
    assert!(frames.cursor_state.visible(1));
    assert_eq!(
        frames.published().unwrap().cursor_banks().unwrap().0[1],
        CursorImage::Slot(29)
    );
}

#[test]
fn a_boundary_impact_does_not_leave_a_paint_on_the_aliased_cell() {
    use crate::world::{geometry::Position, scripts::GameRandom};

    let assets = crate::test_fixtures::mission_return_assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera { x: 52 * 32, y: 0 };
    let nav = Navigation::new(camera.initial_cursor(&world));
    let mut frames = MissionFrames::default();
    frames.seed_mission_entry(&assets, &world, camera, &nav, 210, 0);
    assert!(frames.published().unwrap().pieces().is_empty());
    let wrapped = Cell { x: 59, y: 1 };
    let original = *world.map.at(wrapped);
    world.starport.price_timer = 40;
    world
        .impact(
            &assets,
            1,
            Position {
                x: 59 * 256 + 128,
                y: 65 * 256 + 128,
            },
            assets.catalog.buildings[14].stats.max_health,
            None,
            &mut GameRandom::new([19, 141, 58]),
        )
        .unwrap();
    assert_eq!(*world.map.at(wrapped), original);
    frames.observe_battlefield(&assets, &mut world, 210);
    let terrain = frames.published_terrain().unwrap();
    let pat = terrain.pattern(wrapped).unwrap();
    assert_eq!(
        (pat.ground, pat.overlay),
        (original.ground, original.overlay)
    );
    assert!(world.impact_cues.iter().any(|cue| cue.effect == 1));

    let misaligned = TerrainSnapshot::capture(
        &assets,
        &world,
        Camera {
            x: camera.x + 1,
            ..camera
        },
    );
    assert!(frames
        .published()
        .unwrap()
        .raster(&assets, &misaligned)
        .is_err());
}

#[test]
fn the_first_bloom_publication_shows_the_restored_ground() {
    use crate::{
        mission::{MissionDefinition, Setup},
        world::{combat::BloomMode, scripts::GameRandom},
    };

    let mut assets = crate::test_fixtures::mission_return_assets();
    let base = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let camera = Camera { x: 0, y: 0 };
    let cell = Cell { x: 4, y: 3 };
    let original = base.map.original_ground(cell);
    assert_ne!(u16::from(original), assets.world_rules.ground_patch);
    // Rock accepts the ground restoration without also gaining a spice layer.
    assets.battlefield.classes[usize::from(original)] = 4;
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 1).unwrap();
    mission.setup.push(Setup::GroundPatch(vec![cell]));
    let mut world = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    world.hide_shroud = true;
    let logical = u16::from(world.map.original_ground(cell));
    let previous = assets.world_rules.ground_patch;
    assert_eq!(world.map.at(cell).ground, previous);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let mut frames = MissionFrames::default();
    frames.seed_mission_entry(&assets, &world, camera, &nav, 210, 0);
    world
        .apply_spice_bloom(
            &assets,
            cell,
            None,
            BloomMode::Burst,
            &mut GameRandom::new([43, 117, 213]),
        )
        .unwrap();
    assert_eq!(world.map.at(cell).ground, logical);
    frames.observe_ceremony(&assets, &mut world, 210);

    let displayed = frames.published_terrain().unwrap().pattern(cell).unwrap();
    assert_eq!(displayed.ground, logical);
    assert!(world.impact_cues.iter().any(|cue| cue.effect == 19));
    let fresh = TerrainSnapshot::capture(&assets, &world, camera);
    assert_eq!(fresh.pattern(cell).unwrap(), displayed);
}

#[test]
fn hud_hides_a_lethally_hit_units_marker_before_the_unit_slot_is_freed() {
    use crate::world::scripts::GameRandom;

    let mut assets = crate::test_fixtures::assets();
    let mut world = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let cell = Cell { x: 23, y: 26 };
    let id = world.map.at(cell).unit.unwrap();
    let actor = world.unit(id).unwrap();
    let health = actor.health;
    assets.catalog.fields[actor.kind.id()].movement_flags |= 0x8000;
    let camera = Camera::new(&world);
    let nav = Navigation::new(camera.initial_cursor(&world));
    let mut frames = MissionFrames::default();
    let control = Control {
        selection: Some(Selection::Unit(id)),
        ..Control::default()
    };
    frames.seed_battlefield(&assets, &world, camera, &control, &nav, 100, 0);
    assert!(frames.cursor_state().visible(1));
    assert_eq!(
        world.damage_unit(
            &assets,
            id,
            health,
            false,
            &mut GameRandom::new([47, 127, 183])
        ),
        Ok(true)
    );
    assert_eq!(world.unit(id).unwrap().cell(), Some(cell));
    assert_eq!(world.unit(id).unwrap().health, 0);
    frames.refresh_hud(&assets, &world, &control);
    assert!(!frames.cursor_state().visible(1));
    assert_eq!(control.selection, Some(Selection::Unit(id)));
}
