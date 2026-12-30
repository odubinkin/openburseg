//! Exact pre-filter publication checks. Keep all local pixels in memory.
use super::{battle::Battle, compare, Readback};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    mission::House,
    presentation::{
        live::{
            navigation::Navigation, scene::Scene, BattlefieldPaint, Camera, MissionFrames, WIDTH,
        },
        retained,
    },
    world::{control::Control, World},
};

/// Compare a pinned publication using the actual Software and Classic compositors.
fn check(assets: &GameAssets, gpu: &mut Battle, scene: &Scene, n: u64, steps: u8) {
    let previous = retained::select(false);
    let cpu = BattlefieldPaint::default()
        .paint_faded(assets, scene, false, steps)
        .unwrap()
        .unwrap();
    retained::select(previous);
    gpu.render_faded(assets, scene, steps).unwrap();
    let image = gpu.color.target.texture.get_texture_data();
    compare(
        n,
        &cpu.rgba,
        Readback {
            bytes: &image.bytes,
            stride: WIDTH * 4,
            bottom_up: false,
            bgra: false,
        },
    )
    .expect("Classic observation, x, y");
}

/// Exercise initial state, camera motion, map corners and palette transitions on each mission.
pub(super) async fn campaign(assets: &GameAssets) {
    let mut count = 0;
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        for stage in 1..=9 {
            let mut world = World::from_assets(assets, house, stage).unwrap();
            let mut camera = Camera::new(&world);
            let nav = Navigation::new(camera.initial_cursor(&world));
            let control = Control::default();
            let mut frames = MissionFrames::default();
            let mut gpu = Battle::new(assets).unwrap();
            frames.seed_battlefield(assets, &world, camera, &control, &nav, 0, 0);
            for n in 0..120 {
                if n != 0 {
                    let (dx, dy) = match n {
                        24 => (-2048, -2048),
                        48 => (2048, -2048),
                        72 => (2048, 2048),
                        96 => (-2048, 2048),
                        _ => (
                            if n < 48 || n >= 96 { 3 } else { -3 },
                            if n < 72 { 1 } else { -1 },
                        ),
                    };
                    camera.pan(world.map.region, dx, dy);
                    frames.prepare_observed_battlefield(
                        assets, &mut world, camera, &control, &nav, 100, n,
                    );
                    frames.publish_prepared(assets, &world, 100);
                }
                let steps = if n < 16 {
                    (7 - (n as i32 - 8).abs()).max(0) as u8
                } else {
                    0
                };
                check(assets, &mut gpu, &frames.scene(0).unwrap(), count, steps);
                count += 1;
            }
            info!(
                "Classic {:?} stage={} frames=120 total={}",
                house, stage, count
            );
            next_frame().await;
        }
    }
    assert_eq!(count, 3240);
}

/// Check visible footprints, group digits, filtered seat frames and world-only replay seeks.
pub(super) fn interactions() {
    use openburseg::{
        mission::{Cell, FieldKind, Heading},
        network::{replay::Replay, Identity, Projection, Settings, Stream, EMPTY, RULES, SCHEMA},
        presentation::live::{
            placement_observations,
            projection::{DescriptorId, UiRole},
            view::View,
        },
        world::{
            allocation::FieldPresence,
            control::{SeatScene, Selection},
            scripts::GameRandom,
        },
    };
    let mut placements = [0; 2];
    placement_observations(|assets, frames, _, valid| {
        let scene = frames.scene(0).unwrap();
        let camera = scene.sprites().camera;
        let cell = Cell {
            x: (camera.x / 32 + 2) as u8,
            y: (camera.y / 32 + 2) as u8,
        };
        let visible = scene.audit_placement(cell);
        let mut gpu = Battle::new(assets).unwrap();
        check(assets, &mut gpu, &visible, placements[valid as usize], 0);
        placements[valid as usize] += 1;
    });
    assert!(placements.iter().all(|n| *n > 0));
    info!(
        "Classic placement invalid={} valid={}",
        placements[0], placements[1]
    );
    let a = &openburseg::authored_host_assets();
    let mut world = World::from_assets(a, House::Atreides, 5).unwrap();
    let first = world.map.at(Cell { x: 23, y: 26 }).unit.unwrap();
    let second = world
        .create_positioned_ground(
            a,
            House::Atreides,
            FieldKind::from_id(9).unwrap(),
            Cell { x: 22, y: 26 },
            Heading::from_byte(59),
            FieldPresence::Deployed,
            &mut GameRandom::new([75, 125, 38]),
        )
        .unwrap()
        .unwrap();
    let camera = Camera { x: 640, y: 736 };
    let nav = Navigation::new((100, 80));
    let mut control = Control::default();
    control.selection = Some(Selection::Unit(first));
    let mut frames = MissionFrames::default();
    frames.modern_mouse = true;
    frames.request_group(&[first, second]);
    frames.seed_battlefield(a, &world, camera, &control, &nav, 100, 0);
    let mut gpu = Battle::new(a).unwrap();
    for tick in 1..=25 {
        frames.prepare_observed_battlefield(a, &mut world, camera, &control, &nav, 100, tick);
        frames.publish_prepared(a, &world, 100);
        let scene = frames.scene(0).unwrap();
        assert!(scene
            .sprites()
            .pieces()
            .iter()
            .any(|p| p.id == DescriptorId::Ui(UiRole::GroupCount)));
        check(a, &mut gpu, &scene, tick.into(), 0);
    }
    info!("Classic group count frames=25");
    let projection = Projection::new(
        Identity {
            room: 5,
            match_id: 1 << 45,
            seat: 0,
            stream: 1 << 44,
            setup: [42; 32],
        },
        Settings {
            schema: SCHEMA,
            rules: RULES,
            players: 3,
            credits: 2000,
            map_id: 18,
            houses: [1, 0, 2],
            bot: EMPTY,
            fast: false,
        },
        &world,
        a,
    )
    .unwrap();
    let mut stream = Stream::new(projection.view()).unwrap();
    let mut replay = Replay::new(stream.cut(1, 0).unwrap()).unwrap();
    replay.checkpoint(3250).unwrap();
    let mut player = replay.player().unwrap();
    let mut seat = SeatScene::new(a, player.view(), 0).unwrap();
    let mut playback = Battle::new(a).unwrap();
    for (tick, x) in [(0, 640), (3250, 960), (0, 640)] {
        player.seek(tick).unwrap();
        seat.sync(a, player.view(), tick).unwrap();
        let mut frames = MissionFrames::default();
        let camera = Camera { x, y: 640 };
        frames.seed_battlefield(a, seat.world(), camera, &seat.control, &nav, 0, tick as u32);
        let scene = frames.scene(1).unwrap();
        check(a, &mut gpu, &scene, tick, 0);
        check(a, &mut gpu, &scene.clone().without_cursor(), tick, 0);
        let view = View::logical(camera, seat.world().map.region);
        playback.configure(Some(view)).unwrap();
        playback.render(a, &scene).unwrap();
        let image = playback.color.target.texture.get_texture_data();
        let cpu = scene.world_reference_crop(a, view.capture()).unwrap();
        compare(
            tick,
            &cpu.raster.rgba,
            Readback {
                bytes: &image.bytes,
                stride: WIDTH * 4,
                bottom_up: false,
                bgra: false,
            },
        )
        .expect("replay tick, x, y");
    }
    info!("Classic seat frames=6 replay frames=3");
}

/// Check the entire tutorial and both independent briefing histories through deployment.
pub(super) async fn sequences(a: &GameAssets) {
    use openburseg::{
        campaign::briefing::{BriefingFlow, Outcome},
        presentation as p,
        startup::new_session,
        tutorial::{Player, Wait},
    };
    let mut gpu = super::screen::Screens::new().unwrap();
    let mut verify = |n, cpu: p::Raster, native: p::Raster| {
        let image = gpu.render(&native).unwrap().get_texture_data();
        compare(
            n,
            &cpu.rgba,
            Readback {
                bytes: &image.bytes,
                stride: WIDTH * 4,
                bottom_up: false,
                bgra: false,
            },
        )
        .expect("screen frame, x, y");
    };
    let prior = retained::select(false);
    let mut tutorial = Player::new(&a.tutorial, false, [0; 64]).unwrap();
    for n in 1.. {
        let wait = tutorial.step(Some(0)).unwrap();
        let cpu = p::startup::tutorial(&a.tutorial, &tutorial).unwrap();
        retained::select(true);
        let native = p::startup::tutorial(&a.tutorial, &tutorial).unwrap();
        retained::select(false);
        verify(n, cpu, native);
        if wait == Wait::Complete {
            info!("Classic tutorial frames={}", n);
            break;
        }
        if n % 100 == 0 {
            next_frame().await;
        }
    }
    assert_eq!(tutorial.wait(), Wait::Complete);
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        for stage in 1..=9 {
            info!("Classic briefing {:?} stage={}", house, stage);
            let start = |native| {
                retained::select(native);
                let mut sim = new_session(a, house, stage).unwrap();
                let flow = BriefingFlow::begin_campaign(a, &mut sim, house, stage).unwrap();
                (sim, flow)
            };
            let (mut c, mut cpu) = start(false);
            let (mut g, mut native) = start(true);
            for n in 1..=3000 {
                let buttons = if n % 10 == 0 { 64 } else { 0 };
                retained::select(false);
                let left = cpu.step(a, &mut c, buttons).unwrap();
                let image = p::briefing::briefing(a, &cpu).unwrap();
                retained::select(true);
                let right = native.step(a, &mut g, buttons).unwrap();
                assert_eq!(left, right);
                verify(n, image, p::briefing::briefing(a, &native).unwrap());
                if matches!(left, Outcome::BeginMission { .. }) {
                    info!("Classic deployment frames={}", n);
                    break;
                }
                assert!(n < 3000, "briefing did not reach mission");
                if n % 100 == 0 {
                    next_frame().await;
                }
            }
            next_frame().await;
        }
    }
    retained::select(prior);
}

/// Compare every selectable product on every producer in the initial mission layouts.
pub(super) fn panels(a: &GameAssets) {
    use openburseg::presentation::live::production_panel_frame_observed;
    let mut gpu = super::screen::Screens::new().unwrap();
    let prior = retained::select(false);
    let mut n = 0;
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        for stage in 1..=9 {
            let world = World::from_assets(a, house, stage).unwrap();
            for building in world.buildings() {
                let id = building.id;
                if building.owner != house {
                    continue;
                }
                for selected in 0..a.live.product_grid(a, &world, id).len() {
                    let paint = |native| {
                        retained::select(native);
                        production_panel_frame_observed(
                            a, &world, id, selected, 1200, None, None, None,
                        )
                        .unwrap()
                        .0
                    };
                    let cpu = paint(false);
                    let native = paint(true);
                    let image = gpu.render(&native).unwrap().get_texture_data();
                    n += 1;
                    if let Err((_, x, y)) = compare(
                        n,
                        &cpu.rgba,
                        Readback {
                            bytes: &image.bytes,
                            stride: WIDTH * 4,
                            bottom_up: false,
                            bgra: false,
                        },
                    ) {
                        panic!("Classic panel {house:?} stage={stage} producer={} selection={selected} at ({x},{y})",building.kind.id());
                    }
                }
            }
        }
    }
    retained::select(prior);
    assert!(n > 0);
    info!("Classic product panels={}", n);
}

/// Compare both menu layouts with identical inputs first, then compare actual session output.
pub(super) fn graphics_menu(a: &GameAssets) {
    use openburseg::{
        pause::{Graphics, PauseOpening},
        presentation::pause::pause,
        startup::new_session,
    };
    let mut gpu = super::screen::Screens::new().unwrap();
    let prior = retained::select(false);
    let mut sim = new_session(a, House::Atreides, 1).unwrap();
    let mut opening = PauseOpening::new(a, 0, false);
    while !opening.observe(&mut sim) {}
    let mut session = |native| {
        let mut menu = opening.menu().clone();
        menu.sync_graphics(
            a,
            Graphics {
                native,
                extended: false,
                ..Default::default()
            },
        );
        menu.step_with_pointer(a, &mut sim, 64, Some((48, super::GRAPHICS_ROW)))
            .unwrap();
        assert!(menu.graphics_menu);
        retained::select(false);
        let cpu = pause(a, &menu, &sim).unwrap();
        retained::select(true);
        let picture = pause(a, &menu, &sim).unwrap();
        let image = gpu.render(&picture).unwrap().get_texture_data();
        assert!(
            cpu.rgba == image.bytes,
            "Graphics compositor mismatch native={native}"
        );
        if native {
            image.bytes
        } else {
            cpu.rgba
        }
    };
    let software = session(false);
    let classic = session(true);
    retained::select(prior);
    let mut differences = software
        .chunks_exact(4)
        .zip(classic.chunks_exact(4))
        .enumerate()
        .filter(|(_, (a, b))| a != b);
    if let Some((i, _)) = differences.next() {
        info!("Approved Graphics session difference: first ({},{}), {} pixels. Both same-input comparisons passed.", i%WIDTH,i/WIDTH,1+differences.count());
    }
}
