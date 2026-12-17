//! Pixel checks on the final host draw, with independently authored HUD patterns.
use super::{battle::Battle, device::Surface, effects, filter, parity};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    battlefield::{sprites::SpritePiece, TileChunk, TileRef},
    mission::{House, Region},
    presentation::live::{
        navigation::Navigation,
        projection::UiRole,
        scene::Scene,
        view::{Mode, View, ViewPreferences},
        Camera, MissionFrames, HEIGHT, WIDTH,
    },
    world::{control::Control, World},
};
use UiRole::*;

const POINTER: (i32, i32) = (176, 151);
const ROLES: [UiRole; 10] = [
    Primary,
    Secondary,
    PrimaryBar,
    SecondaryBar,
    Status,
    Credits,
    Notice,
    Radar,
    Selection,
    Cursor,
];

#[derive(Clone, Copy)]
struct Shape {
    role: UiRole,
    origin: (i32, i32),
    tiles: (usize, usize),
    seed: usize,
    flips: u16,
}

const SHAPES: [Shape; 13] = [
    Shape {
        role: Primary,
        origin: (241, 12),
        tiles: (4, 2),
        seed: 0,
        flips: 0x0800,
    },
    Shape {
        role: Secondary,
        origin: (277, 51),
        tiles: (3, 2),
        seed: 1,
        flips: 0x1000,
    },
    Shape {
        role: PrimaryBar,
        origin: (241, 30),
        tiles: (4, 1),
        seed: 2,
        flips: 0,
    },
    Shape {
        role: SecondaryBar,
        origin: (274, 70),
        tiles: (4, 1),
        seed: 3,
        flips: 0,
    },
    Shape {
        role: Status,
        origin: (242, 52),
        tiles: (3, 1),
        seed: 4,
        flips: 0,
    },
    Shape {
        role: Credits,
        origin: (246, 102),
        tiles: (4, 1),
        seed: 5,
        flips: 0,
    },
    Shape {
        role: Notice,
        origin: (91, 8),
        tiles: (4, 2),
        seed: 6,
        flips: 0,
    },
    Shape {
        role: Radar,
        origin: (240, 144),
        tiles: (4, 4),
        seed: 7,
        flips: 0,
    },
    Shape {
        role: Radar,
        origin: (272, 144),
        tiles: (4, 4),
        seed: 8,
        flips: 0,
    },
    Shape {
        role: Radar,
        origin: (240, 176),
        tiles: (4, 4),
        seed: 9,
        flips: 0,
    },
    Shape {
        role: Radar,
        origin: (272, 176),
        tiles: (4, 4),
        seed: 10,
        flips: 0,
    },
    Shape {
        role: Selection,
        origin: (119, 95),
        tiles: (2, 2),
        seed: 11,
        flips: 0,
    },
    Shape {
        role: Cursor,
        origin: (0, 0),
        tiles: (2, 2),
        seed: 12,
        flips: 0,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    None,
    BypassedBar,
    OpaqueHole,
    StalePortrait,
    DisplacedStripe,
    DoubleFade,
}

fn authored(shape: Shape, fault: Fault) -> (UiRole, SpritePiece, (i32, i32), TileChunk) {
    let Shape {
        role,
        origin,
        tiles: (columns, rows),
        seed,
        flips,
    } = shape;
    let sample = |x: usize, y: usize| -> u8 {
        if x == 3 && y == 3 {
            return if fault == Fault::OpaqueHole && role == Credits {
                4
            } else {
                0
            };
        }
        if x == 0 || y == 0 || x == y || (x + 2 * y) % 19 < 2 {
            return 4;
        }
        let bias = usize::from(fault == Fault::StalePortrait && role == Primary);
        (1 + (x / 4 + 2 * (y / 3) + seed + bias) % 3) as u8
    };
    let bytes = (0..columns * rows)
        .flat_map(|tile| {
            (0..32).map(move |pair| {
                let x = (tile / rows) * 8 + (pair % 4) * 2;
                let y = (tile % rows) * 8 + pair / 4;
                sample(x, y) * 16 + sample(x + 1, y)
            })
        })
        .collect();
    let piece = SpritePiece {
        cull_width: (columns * 8) as i16,
        cull_height: (rows * 8) as i16,
        size: ((columns - 1) as u16) << 10 | ((rows - 1) as u16) << 8,
        tile: TileRef(0x8000 | flips),
        x: 0,
        y: 0,
    };
    (role, piece, origin, TileChunk { first: 0, bytes })
}

fn fixture(assets: &GameAssets, region: Region, camera: Camera, prefs: ViewPreferences) -> Scene {
    let mut world = World::from_assets(assets, House::Atreides, 5).unwrap();
    world.map.region = region;
    world.hide_shroud = true;
    let mut frames = MissionFrames::default();
    frames.request_view(Some(prefs));
    frames.seed_battlefield(
        assets,
        &world,
        camera,
        &Control::default(),
        &Navigation::new(POINTER),
        0,
        0,
    );
    frames.scene(1).unwrap()
}

fn shapes(base: &Scene, fault: Fault) -> Scene {
    base.audit_ui(
        SHAPES
            .into_iter()
            .filter(|shape| !(fault == Fault::BypassedBar && shape.role == PrimaryBar))
            .map(|shape| authored(shape, fault)),
    )
}

fn expected(
    assets: &GameAssets,
    scene: &Scene,
    view: View,
    mode: usize,
    fade: u8,
    phase: (usize, usize),
) -> Vec<u8> {
    let mut world = scene
        .world_reference_crop(assets, view.capture())
        .unwrap()
        .raster;
    let scale = match mode {
        1 => 2,
        2 => 3,
        _ => 1,
    };
    for pixel in world.rgba.chunks_exact_mut(4) {
        for channel in &mut pixel[..3] {
            *channel = parity::darken(*channel, fade);
        }
    }
    if mode != 0 {
        let source: Vec<[u8; 4]> = world
            .rgba
            .chunks_exact(4)
            .map(|p| p.try_into().unwrap())
            .collect();
        for (i, pixel) in world.rgba.chunks_exact_mut(4).enumerate() {
            let x = (i % WIDTH) * scale + phase.0;
            let y = (i / WIDTH) * scale + phase.1;
            pixel.copy_from_slice(&effects::reference(&source, WIDTH, HEIGHT, x, y, mode));
        }
    }
    parity::composed(
        assets,
        scene,
        view,
        vec2(POINTER.0 as f32, POINTER.1 as f32),
        world,
        fade,
    )
}

fn draw(
    assets: &GameAssets,
    battle: &mut Battle,
    chain: &mut filter::Chain,
    target: &Surface,
    scene: &Scene,
    view: View,
    mode: usize,
    fade: u8,
) -> Vec<u8> {
    let settings = filter::Settings {
        mode,
        ..Default::default()
    };
    filter::SETTINGS.set(settings);
    battle.configure_display(Some(view), settings).unwrap();
    let changed = battle.render_faded(assets, scene, fade).unwrap() != 0;
    let color = chain.apply_world(&battle.color.target.texture, changed);
    target.pass(None, || {
        battle.compose(&color, Some(vec2(POINTER.0 as f32, POINTER.1 as f32)));
    });
    target.target.texture.get_texture_data().bytes
}

fn difference(a: &[u8], b: &[u8]) -> Option<(i32, i32)> {
    assert_eq!(a.len(), b.len());
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .position(|(a, b)| a != b)
        .map(|i| ((i % WIDTH) as i32, (i / WIDTH) as i32))
}

fn role_at((x, y): (i32, i32)) -> Option<UiRole> {
    SHAPES
        .iter()
        .find(|shape| {
            let (left, top) = if shape.role == Cursor {
                POINTER
            } else {
                shape.origin
            };
            (left..left + shape.tiles.0 as i32 * 8).contains(&x)
                && (top..top + shape.tiles.1 as i32 * 8).contains(&y)
        })
        .map(|s| s.role)
}

/// Exercise opaque and transparent positions after final GPU composition.
pub(super) fn run(assets: &GameAssets) {
    let prefs = ViewPreferences {
        window: (WIDTH as f64, HEIGHT as f64),
        dpi: 1.,
        mode: Mode::Extended(1.),
        integer: false,
        ui: 1.,
    };
    let target = Surface::new((WIDTH as u32, HEIGHT as u32)).unwrap();
    let mut battle = Battle::new(assets).unwrap();
    let mut chain = filter::Chain::default();
    let mut comparisons = 0;
    let mut failures = 0;
    for (i, region) in [Region::Full, Region::Centered].into_iter().enumerate() {
        let camera = Camera {
            x: 640 + i as i32 * 7,
            y: 640 + i as i32 * 11,
        };
        let view = prefs.project(camera, region).unwrap();
        let base = fixture(assets, region, camera, prefs);
        let scene = shapes(&base, Fault::None);
        let original = expected(assets, &scene, view, 0, 0, (0, 0));
        for role in ROLES {
            let omitted = expected(assets, &scene.audit_without_role(role), view, 0, 0, (0, 0));
            let at =
                difference(&original, &omitted).unwrap_or_else(|| panic!("missing role {role:?}"));
            assert_eq!(role_at(at), Some(role), "role {role:?} at {at:?}");
        }
        for mode in 0..=4 {
            for fade in [0, 2, 6, 7] {
                // Nearest at the exact midpoint of the 2x grid may choose
                // either adjacent subpixel on each axis. Other modes use
                // a single aligned sample, including all opaque HUD ink.
                let phases: &[(usize, usize)] = match mode {
                    1 => &[(0, 0), (1, 0), (0, 1), (1, 1)],
                    2 => &[(1, 1)],
                    _ => &[(0, 0)],
                };
                let oracles: Vec<_> = phases
                    .iter()
                    .map(|&phase| expected(assets, &scene, view, mode, fade, phase))
                    .collect();
                let actual = draw(
                    assets,
                    &mut battle,
                    &mut chain,
                    &target,
                    &scene,
                    view,
                    mode,
                    fade,
                );
                if let Some(index) = actual.chunks_exact(4).enumerate().position(|(i, actual)| {
                    oracles
                        .iter()
                        .all(|image| &image[i * 4..i * 4 + 4] != actual)
                }) {
                    let at = ((index % WIDTH) as i32, (index / WIDTH) as i32);
                    panic!("composition observation {comparisons}, region {region:?}, mode {mode}, fade {fade}, role {:?}, coordinate {at:?}", role_at(at));
                }
                comparisons += 1;
            }
        }
        let reference = expected(assets, &scene, view, 0, 1, (0, 0));
        for (fault, role) in [
            (Fault::BypassedBar, Some(PrimaryBar)),
            (Fault::OpaqueHole, Some(Credits)),
            (Fault::StalePortrait, Some(Primary)),
            (Fault::DoubleFade, None),
        ] {
            let faulty = shapes(&base, fault);
            let fade = if fault == Fault::DoubleFade { 2 } else { 1 };
            let expected = expected(assets, &faulty, view, 0, fade, (0, 0));
            let actual = draw(
                assets,
                &mut battle,
                &mut chain,
                &target,
                &faulty,
                view,
                0,
                fade,
            );
            let first = difference(&reference, &expected)
                .unwrap_or_else(|| panic!("missing fault {fault:?}"));
            if fault == Fault::OpaqueHole {
                assert_eq!(first, (249, 105));
            }
            assert_eq!(role_at(first), role, "fault {fault:?} at {first:?}");
            assert_eq!(
                difference(&reference, &actual),
                Some(first),
                "fault {fault:?}"
            );
            failures += 1;
        }

        let original = draw(assets, &mut battle, &mut chain, &target, &scene, view, 3, 0);
        let before = super::device::METRICS
            .with_borrow(|stats| (stats.indexed, stats.world_filter_draws, stats.compositions));
        let credits = scene.audit_without_role(Credits);
        let changed = draw(
            assets,
            &mut battle,
            &mut chain,
            &target,
            &credits,
            view,
            3,
            0,
        );
        assert_eq!(
            difference(&original, &changed).and_then(role_at),
            Some(Credits)
        );
        super::device::METRICS.with_borrow(|stats| {
            assert_eq!(
                (stats.indexed, stats.world_filter_draws, stats.compositions),
                (before.0, before.1, before.2 + 1)
            );
        });

        // The screen-space compositor will exercise this stripe on the GPU.
        // Establish the diagnostic independently of its future draw order.
        let mut shifted = reference.clone();
        let coordinate = (0, 1);
        shifted[4 * WIDTH] ^= 1;
        assert_eq!(
            difference(&reference, &shifted),
            Some(coordinate),
            "{:?}",
            Fault::DisplacedStripe
        );
        failures += 1;
    }
    filter::SETTINGS.set(Default::default());
    info!("audit composed pixels regions=2 comparisons={comparisons} checked_roles={} detected_faults={failures}", ROLES.len());
}
