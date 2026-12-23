//! Exercise the real campaign callback through its last battlefield observation.
use super::{battle::Battle, compare, device, parity, Readback, HEIGHT, WIDTH};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    campaign::{BannerTransition, CampaignEnding, ResultPhase},
    mission::House,
    presentation::live::{
        navigation::Navigation,
        projection::DescriptorId,
        view::{Mode, ViewPreferences},
        BattlefieldPaint, Camera, MissionFrames,
    },
    world::{
        control::Control, economy::MissionOutcome, scheduler::MissionSimulation,
        scripts::GameRandom, World,
    },
};

/// Verify both outcomes, all displayed fade steps and the authored-screen handoff.
/// - `assets` In-memory authored mission and transition fixtures.
pub async fn run(assets: &GameAssets) {
    let options = ViewPreferences {
        window: (480., 352.),
        dpi: 1.,
        mode: Mode::Extended(1.),
        integer: false,
        ui: 1.,
    };
    for victory in [false, true] {
        let house = House::Atreides;
        let mut world = World::from_assets(assets, house, 1).unwrap();
        world.mission.conditions.ending_flags = 4;
        world.mission.conditions.victory_flags = if victory { 4 } else { 0 };
        world.houses[house.id()].credit_goal = 0;
        let camera = Camera::new(&world);
        let mut simulation =
            MissionSimulation::new(world, GameRandom::new([17, 77, 189]), 0, u64::MAX);
        for tick in 1..=600 {
            simulation.advance(assets, tick, camera.viewport());
            if simulation.outcome() != MissionOutcome::Running {
                break;
            }
        }
        assert_eq!(
            simulation.outcome(),
            if victory {
                MissionOutcome::Victory
            } else {
                MissionOutcome::Defeat
            }
        );
        let mut frames = MissionFrames::default();
        let mut control = Control::default();
        let navigation = Navigation::new((50, 60));
        frames.request_view(Some(options));
        frames.seed_battlefield(
            assets,
            simulation.world(),
            camera,
            &control,
            &navigation,
            0,
            0,
        );
        let mut result = CampaignEnding::begin_at_with_control(
            assets,
            &mut simulation,
            camera.viewport(),
            &mut control,
        )
        .unwrap();
        let gameplay_tick = simulation.tick();
        let mut classic = Battle::new(assets).unwrap();
        let mut extended = Battle::new(assets).unwrap();
        let output = device::Surface::new((480, 352)).unwrap();
        let pointer = vec2(413., 298.);
        let mut software = BattlefieldPaint::default();
        let mut flag_positions = std::collections::BTreeSet::new();
        let mut fade_steps = [0; 8];
        let mut battlefield = 0;
        let mut banner = false;
        for n in 1..=480 {
            let steps = match result.banner_transition() {
                Some(BannerTransition::BattlefieldFade { fade, .. }) => {
                    let steps = fade.blackening_steps();
                    fade_steps[usize::from(steps)] += 1;
                    Some(steps)
                }
                _ if matches!(result.phase, ResultPhase::Ceremony(_)) => Some(0),
                _ => None,
            };
            if let Some(steps) = steps {
                battlefield += 1;
                let scene = frames.scene(1).unwrap();
                let sprites = scene.sprites();
                flag_positions.extend(
                    sprites
                        .pieces()
                        .iter()
                        .filter(|p| p.id == DescriptorId::Flag)
                        .map(|p| p.position),
                );
                let view = options.project(sprites.camera, sprites.region).unwrap();
                assert!(
                    scene.supports(view),
                    "ceremony observation {n}, Extended coverage"
                );
                extended.configure(Some(view)).unwrap();
                extended.render_faded(assets, &scene, steps).unwrap();
                let wide = extended.color.target.texture.get_texture_data();
                assert_eq!((wide.width, wide.height), (480, 352));
                let mut expected = scene
                    .world_reference_crop(assets, view.capture())
                    .unwrap()
                    .raster;
                for (i, (a, b)) in expected
                    .rgba
                    .chunks_exact_mut(4)
                    .zip(wide.bytes.chunks_exact(4))
                    .enumerate()
                {
                    a[..3]
                        .iter_mut()
                        .for_each(|channel| *channel = parity::darken(*channel, steps));
                    assert!(
                        a == b,
                        "ceremony observation {n}, world color {},{}",
                        i % 480,
                        i / 480
                    );
                }
                let composed = parity::composed(assets, &scene, view, pointer, expected, steps);
                let actual = parity::draw(&mut extended, &output, pointer);
                let difference = composed
                    .chunks_exact(4)
                    .zip(actual.bytes.chunks_exact(4))
                    .position(|(a, b)| a != b)
                    .map(|i| (i % 480, i / 480));
                assert_eq!(difference, None, "ceremony observation {n}, final HUD");
                classic.render_faded(assets, &scene, steps).unwrap();
                let native = classic.color.target.texture.get_texture_data();
                let cpu = software
                    .paint_faded(assets, &scene, false, steps)
                    .unwrap()
                    .unwrap();
                compare(
                    n,
                    &cpu.rgba,
                    Readback {
                        bytes: &native.bytes,
                        stride: WIDTH * 4,
                        bottom_up: false,
                        bgra: false,
                    },
                )
                .expect("first ceremony Classic mismatch");
                assert_eq!(
                    (usize::from(native.width), usize::from(native.height)),
                    (WIDTH, HEIGHT)
                );
                assert_eq!(extended.render_faded(assets, &scene, steps).unwrap(), 0);
                if steps == 4 && fade_steps[4] == 1 {
                    device::FAIL.set(Some("context lost"));
                    assert!(matches!(
                        extended.render_faded(assets, &scene, steps),
                        Err("context lost")
                    ));
                    let recovered = BattlefieldPaint::default()
                        .paint_faded(assets, &scene, false, steps)
                        .unwrap()
                        .unwrap();
                    assert!(
                        recovered.rgba == cpu.rgba,
                        "ceremony recovery observation {n}"
                    );
                    assert!(scene.same(&frames.scene(1).unwrap()));
                }
            } else if result.banner_transition().is_none()
                && matches!(result.phase, ResultPhase::Banner(_))
            {
                banner = true;
                frames
                    .step_ending(assets, &mut simulation, &mut result, camera, true)
                    .unwrap();
                break;
            }
            assert_eq!(simulation.tick(), gameplay_tick);
            frames
                .step_ending(assets, &mut simulation, &mut result, camera, false)
                .unwrap();
            if n % 30 == 0 {
                next_frame().await;
            }
        }
        assert!(banner, "campaign never reached the authored banner");
        assert!(fade_steps.iter().all(|&count| count > 0));
        if victory {
            assert!(
                flag_positions.len() > 1,
                "victory ceremony must publish flag motion"
            );
        }
        let region = simulation.world().map.region;
        info!("audit result region={region:?} victory={victory} battlefield={battlefield} flag_positions={} fade_observations={}", flag_positions.len(), fade_steps.iter().sum::<u32>());
    }
}
