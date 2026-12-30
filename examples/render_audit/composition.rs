//! Pixel checks on the final host draw, with independently authored HUD patterns.
use super::reference::ClassicReadback;
use super::{battle::Battle, device::Surface, effects, filter, parity};
use macroquad::prelude::*;
use openburseg::{
    assets::GameAssets,
    battlefield::{sprites::SpritePiece, TileChunk, TileRef},
    mission::{Cell, House, Region},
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

#[path = "composition/display.rs"]
mod display;
pub(super) use display::mask as mask_pixels;
#[path = "composition/hud.rs"]
mod hud;

/// Window coordinates of the free pointer in the composition fixture.
const POINTER: (i32, i32) = (176, 151);
/// HUD roles checked for visible representative samples.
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

/// An authored HUD test shape with deterministic indexed artwork.
#[derive(Clone, Copy)]
struct Shape {
    /// Role that determines where the HUD places the shape.
    role: UiRole,
    /// Origin in authored HUD pixels.
    origin: (i32, i32),
    /// Width and height in tiles.
    tiles: (usize, usize),
    /// Offset that varies the color pattern between shapes.
    seed: usize,
    /// Tile-reference bits selecting the mirrored axes.
    flips: u16,
}

/// HUD shapes covering the overlapping layers in the fixture.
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

/// Deliberate deviations the composition audit should detect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    /// Render the reference case without an injected fault.
    None,
    /// Omit the primary status bar from the fixture.
    BypassedBar,
    /// Fill the transparent credit sample.
    OpaqueHole,
    /// Shift the primary portrait's indexed pattern.
    StalePortrait,
    /// Apply an extra palette darkening pass.
    DoubleFade,
}

/// Encode a diagnostic shape as indexed sprite tiles.
///
/// - `shape` Placement and pattern for the authored shape.
/// - `fault` Optional deviation represented by the fixture.
///
/// Returns the role, sprite descriptor, origin and tile data.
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

/// Seed a deterministic battlefield for composition checks.
///
/// - `assets` Game data used to seed the mission and graphics.
/// - `region` Map region to expose.
/// - `camera` Initial camera origin.
/// - `prefs` Projection preferences used for coverage.
///
/// Returns the first complete scene publication.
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

/// Install the diagnostic HUD shapes on a pinned battlefield.
///
/// - `base` Publication providing the world and original camera.
/// - `fault` Deviation to apply when authoring the HUD.
///
/// Returns a scene containing the synthetic HUD.
fn shapes(base: &Scene, fault: Fault) -> Scene {
    base.audit_ui(
        SHAPES
            .into_iter()
            .filter(|shape| !(fault == Fault::BypassedBar && shape.role == PrimaryBar))
            .map(|shape| authored(shape, fault)),
    )
}

/// Compose the independent CPU reference for an audited draw.
///
/// - `assets` Resources used to resolve terrain, sprites and palettes.
/// - `scene` Pinned publication to compose.
/// - `view` World and HUD projection.
/// - `mode` Pixel filter index.
/// - `fade` Number of palette darkening steps.
/// - `phase` World subpixel choices at nearest-sampling ties.
/// - `hud_phase` HUD subpixel choices at nearest-sampling ties.
/// - `linear` Whether to use linear sampling.
/// - `display_effect` Drawable mask index.
///
/// Returns the composed RGBA8 picture including the free pointer.
fn expected(
    assets: &GameAssets,
    scene: &Scene,
    view: View,
    mode: usize,
    fade: u8,
    phase: (bool, bool),
    hud_phase: (bool, bool),
    linear: bool,
    display_effect: usize,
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
            let x = (i % WIDTH) * scale;
            let y = (i / WIDTH) * scale;
            let value = if mode == 1 && linear {
                let samples = [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(dx, dy)| {
                    effects::reference(&source, WIDTH, HEIGHT, x + dx, y + dy, mode)
                });
                std::array::from_fn(|ch| {
                    ((samples.iter().map(|p| u16::from(p[ch])).sum::<u16>() + 2) / 4) as u8
                })
            } else {
                let subpixel = |upper| match scale {
                    2 => usize::from(upper),
                    3 => 1,
                    _ => 0,
                };
                effects::reference(
                    &source,
                    WIDTH,
                    HEIGHT,
                    x + subpixel(phase.0),
                    y + subpixel(phase.1),
                    mode,
                )
            };
            pixel.copy_from_slice(&value);
        }
    }
    let pointer = vec2(POINTER.0 as f32, POINTER.1 as f32);
    let mask = |raster: &mut openburseg::presentation::Raster| {
        display::mask(&mut raster.rgba, raster.width as usize, display_effect, 0);
    };
    if mode == 0 && !linear {
        parity::composed_with(assets, scene, view, pointer, world, fade, mask)
    } else {
        hud::over(
            &mut world, assets, scene, view, mode, linear, hud_phase, fade,
        );
        parity::overlay_finish(assets, scene, view, pointer, world, fade, mask)
    }
}

/// Render the same composition through the production GPU path.
///
/// - `assets` Current game resources.
/// - `battle` Battle and HUD renderer.
/// - `chain` Reusable world filter chain.
/// - `target` Surface that captures the final output.
/// - `scene` Pinned publication to render.
/// - `view` Projection to use for the draw.
/// - `settings` Filtering and display effect settings.
/// - `fade` Number of palette darkening steps.
///
/// Returns the final RGBA8 readback.
fn draw(
    assets: &GameAssets,
    battle: &mut Battle,
    chain: &mut filter::Chain,
    target: &Surface,
    scene: &Scene,
    view: View,
    settings: filter::Settings,
    fade: u8,
) -> Vec<u8> {
    filter::SETTINGS.set(filter::Settings {
        warning: filter::SETTINGS.get().warning,
        ..settings
    });
    battle.configure_display(Some(view), settings).unwrap();
    let changed = battle.render_faded(assets, scene, fade).unwrap() != 0;
    let color = chain.apply_world_for(&battle.color.target.texture, changed, view);
    target.pass(None, || {
        battle.compose(
            &color,
            Some(vec2(POINTER.0 as f32, POINTER.1 as f32)),
            vec2(WIDTH as f32, HEIGHT as f32),
            1.,
        );
    });
    target.target.texture.get_texture_data().bytes
}

/// Locate the first differing pixel at the audit's fixed width.
///
/// - `a` First RGBA8 picture.
/// - `b` Second RGBA8 picture of equal length.
///
/// Returns the differing pixel coordinate, or none if the pictures match.
fn difference(a: &[u8], b: &[u8]) -> Option<(i32, i32)> {
    assert_eq!(a.len(), b.len());
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .position(|(a, b)| a != b)
        .map(|i| ((i % WIDTH) as i32, (i / WIDTH) as i32))
}

/// Find the first authored HUD shape covering a point.
///
/// - `x` Horizontal pixel coordinate.
/// - `y` Vertical pixel coordinate.
///
/// Returns the covering shape's role, if any.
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

/// Check that repeated draws reuse caches and that injected failures recover.
///
/// - `assets` Game resources used by the renderer.
/// - `base` Unmodified battlefield used to build alternate publications.
/// - `scene` Initial publication with diagnostic HUD shapes.
/// - `target` Readback surface for comparing draws.
/// - `view` Fixed projection for the comparisons.
fn cache_and_recovery(
    assets: &GameAssets,
    base: &Scene,
    scene: &Scene,
    target: &Surface,
    view: View,
) {
    use super::device::{FAIL, METRICS};
    let mut battle = Battle::new(assets).unwrap();
    let mut chain = filter::Chain::default();
    let settings = filter::Settings {
        pixel_filter: 3,
        linear: true,
        ..Default::default()
    };
    let counts = || {
        METRICS.with_borrow(|stats| {
            (
                stats.hud_rebuilds,
                stats.hud_filter_pixels,
                stats.indexed,
                stats.world_filter_draws,
            )
        })
    };
    let initial = draw(
        assets,
        &mut battle,
        &mut chain,
        target,
        scene,
        view,
        settings,
        0,
    );
    let before = counts();
    let idle = draw(
        assets,
        &mut battle,
        &mut chain,
        target,
        scene,
        view,
        settings,
        0,
    );
    assert_eq!(difference(&initial, &idle), None);
    assert_eq!(counts(), before, "idle rebuilt a surface");

    let changed = shapes(base, Fault::OpaqueHole);
    let next = draw(
        assets,
        &mut battle,
        &mut chain,
        target,
        &changed,
        view,
        settings,
        0,
    );
    assert_eq!(difference(&initial, &next).and_then(role_at), Some(Credits));
    let after = counts();
    assert_eq!(
        after.0,
        before.0 + 1,
        "the credits update must rebuild exactly one group"
    );
    assert!(after.1 > before.1);
    assert_eq!(
        (after.2, after.3),
        (before.2, before.3),
        "credits changed world work"
    );

    for ui in [0.5, 1., 1.15, 1.5] {
        let view = View { ui, ..view };
        let faded = draw(
            assets,
            &mut battle,
            &mut chain,
            target,
            &changed,
            view,
            settings,
            2,
        );
        let before = counts();
        let moved = draw(
            assets,
            &mut battle,
            &mut chain,
            target,
            &changed,
            View { ui: 1.2, ..view },
            settings,
            2,
        );
        assert_eq!(counts(), before, "UI placement rebuilt source pixels");
        if ui != 1.2 {
            assert!(
                difference(&faded, &moved).is_some(),
                "UI placement did not move"
            );
        }
        battle.force_redraw();
        let forced = draw(
            assets,
            &mut battle,
            &mut chain,
            target,
            &changed,
            view,
            settings,
            2,
        );
        assert_eq!(
            difference(&faded, &forced),
            None,
            "forced HUD redraw at UI scale {ui}"
        );
    }

    let direct = filter::Settings::default();
    let direct_pixels = draw(
        assets,
        &mut battle,
        &mut chain,
        target,
        scene,
        view,
        direct,
        0,
    );
    // With a 1:1 transparent group it is safe to recover using the direct
    // indexed path while leaving the user's interpolation preference intact.
    let linear = filter::Settings {
        linear: true,
        ..direct
    };
    FAIL.set(Some("allocation failed"));
    let recovered = draw(
        assets,
        &mut battle,
        &mut chain,
        target,
        scene,
        view,
        linear,
        0,
    );
    assert_eq!(
        FAIL.get(),
        None,
        "the HUD allocation failure was not exercised"
    );
    assert_eq!(difference(&direct_pixels, &recovered), None);
    assert!(filter::SETTINGS.get().linear && filter::SETTINGS.get().warning.is_some());
    let before = counts();
    let targets = METRICS.with_borrow(|stats| stats.targets);
    let repeated = draw(
        assets,
        &mut battle,
        &mut chain,
        target,
        &changed,
        view,
        linear,
        0,
    );
    assert_eq!(counts(), before);
    assert_eq!(
        METRICS.with_borrow(|stats| stats.targets),
        targets,
        "failed HUD allocation retried"
    );
    assert!(difference(&recovered, &repeated).is_some());
    filter::SETTINGS.set(Default::default());
}

/// Follow the pause controller's normal pixel filter row into the device.
///
/// - `assets` Game resources for the pause menu backdrop and mission.
fn menu_filters(assets: &GameAssets) {
    use openburseg::pause::{Outcome, PauseOpening, PIXEL_FILTERS};
    let mut mission = openburseg::startup::new_session(assets, House::Atreides, 1).unwrap();
    let mut opening = PauseOpening::new(assets, 0, false);
    while !opening.observe(&mut mission) {}
    let mut menu = opening.menu().clone();
    let select = |menu: &mut openburseg::pause::PauseMenu, mission: &mut _, y| {
        menu.step(assets, mission, 0).unwrap();
        assert_eq!(
            menu.step_with_pointer(assets, mission, 64, Some((40, y)))
                .unwrap(),
            Outcome::Active
        );
    };
    select(&mut menu, &mut mission, crate::GRAPHICS_ROW);
    assert!(menu.graphics_menu && menu.graphics.extended);

    let prefs = ViewPreferences {
        window: (960., 672.),
        dpi: 1.,
        mode: Mode::Extended(3.),
        integer: false,
        ui: 3.,
    };
    let camera = Camera { x: 640, y: 640 };
    let scene = shapes(&fixture(assets, Region::Full, camera, prefs), Fault::None);
    let view = prefs.project(camera, Region::Full).unwrap();
    let target = Surface::new((960, 672)).unwrap();
    let mut battle = Battle::new(assets).unwrap();
    let mut chain = filter::Chain::default();
    let mut unfiltered = Vec::new();
    for (mode, name) in PIXEL_FILTERS.into_iter().enumerate() {
        if mode != 0 {
            select(&mut menu, &mut mission, 104);
        }
        let settings = filter::Settings::from(menu.graphics);
        assert_eq!(
            (settings.pixel_filter, settings.mode),
            (mode, 0),
            "menu filter {name}"
        );
        filter::SETTINGS.set(settings);
        battle.configure_display(Some(view), settings).unwrap();
        let changed = battle.render(assets, &scene).unwrap() != 0;
        let color = chain.apply_world_for(&battle.color.target.texture, changed, view);
        target.pass(None, || battle.compose(&color, None, vec2(960., 672.), 1.));
        let pixels = target.target.texture.get_texture_data().bytes;
        if mode == 0 {
            unfiltered = pixels;
        } else {
            assert!(
                pixels != unfiltered,
                "menu-selected filter {name} did not change the battlefield"
            );
            assert!(
                filter::SETTINGS.get().warning.is_none(),
                "menu-selected filter {name} was bypassed"
            );
        }
    }
    filter::SETTINGS.set(Default::default());
    info!(
        "audit menu pixel filters with visible results={}",
        PIXEL_FILTERS.len() - 1
    );
}

/// Exercise opaque and transparent positions after final GPU composition.
///
/// - `assets` Game resources for the audited battlefield and HUD.
pub(super) fn run(assets: &GameAssets) {
    menu_filters(assets);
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
        let original = expected(
            assets,
            &scene,
            view,
            0,
            0,
            (true, true),
            (true, true),
            false,
            0,
        );
        for role in ROLES {
            let omitted = expected(
                assets,
                &scene.audit_without_role(role),
                view,
                0,
                0,
                (true, true),
                (true, true),
                false,
                0,
            );
            let at =
                difference(&original, &omitted).unwrap_or_else(|| panic!("missing role {role:?}"));
            assert_eq!(role_at(at), Some(role), "role {role:?} at {at:?}");
        }
        for display_effect in 0..=2 {
            let fades: &[u8] = if display_effect == 0 {
                &[0, 1, 2, 3, 4, 5, 6, 7]
            } else {
                &[0, 3, 7]
            };
            for linear in [false, true] {
                for mode in 0..=4 {
                    let settings = filter::Settings {
                        pixel_filter: mode,
                        linear,
                        display_effect,
                        ..Default::default()
                    };
                    for &fade in fades {
                        let phases: &[(bool, bool)] = if mode == 1 && !linear {
                            &[(false, false), (true, false), (false, true), (true, true)]
                        } else {
                            &[(true, true)]
                        };
                        let oracles: Vec<_> = phases
                            .iter()
                            .flat_map(|&phase| {
                                phases.iter().map(move |&hud_phase| (phase, hud_phase))
                            })
                            .map(|(phase, hud_phase)| {
                                expected(
                                    assets,
                                    &scene,
                                    view,
                                    mode,
                                    fade,
                                    phase,
                                    hud_phase,
                                    linear,
                                    display_effect,
                                )
                            })
                            .collect();
                        let actual = draw(
                            assets,
                            &mut battle,
                            &mut chain,
                            &target,
                            &scene,
                            view,
                            settings,
                            fade,
                        );
                        let tolerance = u8::from(linear);
                        if let Some(index) =
                            actual.chunks_exact(4).enumerate().position(|(i, actual)| {
                                oracles.iter().all(|image| {
                                    image[i * 4..i * 4 + 4]
                                        .iter()
                                        .zip(actual)
                                        .any(|(a, b)| a.abs_diff(*b) > tolerance)
                                })
                            })
                        {
                            let at = ((index % WIDTH) as i32, (index / WIDTH) as i32);
                            panic!("composition observation {comparisons}, region {region:?}, mode {mode}, display {display_effect}, linear {linear}, fade {fade}, role {:?}, coordinate {at:?}", role_at(at));
                        }
                        if display_effect == 0 && linear && mode == 3 {
                            battle.force_redraw();
                            let rebuilt = draw(
                                assets,
                                &mut battle,
                                &mut chain,
                                &target,
                                &scene,
                                view,
                                settings,
                                fade,
                            );
                            assert_eq!(
                                difference(&actual, &rebuilt),
                                None,
                                "forced final picture at fade {fade}"
                            );
                        }
                        comparisons += 1;
                    }
                }
            }
        }
        let placement = scene.audit_placement(Cell { x: 25, y: 24 });
        let projected = expected(
            assets,
            &placement,
            view,
            3,
            0,
            (true, true),
            (true, true),
            false,
            2,
        );
        let actual = draw(
            assets,
            &mut battle,
            &mut chain,
            &target,
            &placement,
            view,
            filter::Settings {
                pixel_filter: 3,
                display_effect: 2,
                ..Default::default()
            },
            0,
        );
        assert_eq!(
            difference(&projected, &actual),
            None,
            "filtered world placement, region {region:?}"
        );
        let bare = expected(
            assets,
            &placement.audit_without_role(Cursor),
            view,
            3,
            0,
            (true, true),
            (true, true),
            false,
            2,
        );
        assert!(
            difference(&projected, &bare).is_some(),
            "invisible placement footprint"
        );
        comparisons += 1;
        cache_and_recovery(assets, &base, &scene, &target, view);
        let reference = expected(
            assets,
            &scene,
            view,
            0,
            1,
            (true, true),
            (true, true),
            false,
            0,
        );
        for (fault, role) in [
            (Fault::BypassedBar, Some(PrimaryBar)),
            (Fault::OpaqueHole, Some(Credits)),
            (Fault::StalePortrait, Some(Primary)),
            (Fault::DoubleFade, None),
        ] {
            let faulty = shapes(&base, fault);
            let fade = if fault == Fault::DoubleFade { 2 } else { 1 };
            let expected = expected(
                assets,
                &faulty,
                view,
                0,
                fade,
                (true, true),
                (true, true),
                false,
                0,
            );
            let actual = draw(
                assets,
                &mut battle,
                &mut chain,
                &target,
                &faulty,
                view,
                Default::default(),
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

        let original = draw(
            assets,
            &mut battle,
            &mut chain,
            &target,
            &scene,
            view,
            filter::Settings {
                pixel_filter: 3,
                ..Default::default()
            },
            0,
        );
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
            filter::Settings {
                pixel_filter: 3,
                ..Default::default()
            },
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
    }
    failures += display::run(assets);
    filter::SETTINGS.set(Default::default());
    info!("audit composed pixels regions=2 comparisons={comparisons} checked_roles={} detected_faults={failures}", ROLES.len());
}
