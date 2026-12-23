//! Device-independent wheel input and complete battlefield selection.

use openburseg::{
    mission::Region,
    pause::Graphics,
    presentation::live::{
        scene::Scene,
        view::{Mode, Pair, View, ViewPreferences},
        Camera,
    },
};

/// Wheel and keyboard input use steps. Trigger travel is already time-scaled.
#[derive(Clone, Copy)]
pub enum ZoomDelta {
    /// Relative wheel ticks or a keyboard step.
    Wheel(f32),
    /// Change in percentage points of Classic scale.
    Trigger(f64),
}

/// Ongoing zoom input and the last direction of travel.
#[derive(Default)]
pub struct WheelInput {
    /// Fractional wheel motion carried to the next sample.
    pub remainder: f32,
    /// Sign of the last accepted wheel sample, or zero before input.
    pub direction: i8,
    /// Difference between the rendered percentage and the integer menu value.
    fraction: f64,
    /// Map region that owns the accumulated input.
    region: Option<Region>,
}

impl WheelInput {
    /// Accumulate a clamped delta and clear old motion when the direction reverses.
    ///
    /// - `delta` Wheel delta for the current sample.
    ///
    /// Returns the signed number of whole steps to apply.
    fn update(&mut self, delta: f32) -> i8 {
        if !delta.is_finite() || delta == 0. {
            return 0;
        }
        let direction = if delta > 0. { 1 } else { -1 };
        if direction != self.direction {
            self.direction = direction;
            self.remainder = 0.;
        }
        self.remainder += delta.clamp(-1., 1.);
        let steps = self.remainder.trunc();
        self.remainder -= steps;
        steps as i8
    }
}

/// Check whether a displayed view belongs to the current window.
///
/// - `view` Projection being considered for reuse.
/// - `window` Current logical width and height.
/// - `dpi` Current drawable scale.
///
/// Returns whether the window extent and drawable scale match.
fn same_window(view: View, window: (f64, f64), dpi: f64) -> bool {
    let seen = view.hud().window;
    view.dpi == dpi && (seen.0 - window.0).abs() <= 1e-7 && (seen.1 - window.1).abs() <= 1e-7
}

/// Find the camera center that holds the world point under the mouse as scale increases.
/// - `displayed` The last battlefield projection seen by the player.
/// - `requested` The next zoom and window settings.
/// - `camera` Current logical viewport, used to resolve the requested scale.
/// - `region` Bounds of the current battlefield.
/// - `point` Mouse position in window points.
/// Returns a logical camera center for inward zoom over the displayed world.
pub(super) fn inward_zoom_center(
    displayed: View,
    requested: ViewPreferences,
    camera: Camera,
    region: Region,
    point: Pair,
) -> Option<(i32, i32)> {
    if displayed.region != region || !same_window(displayed, requested.window, requested.dpi) {
        return None;
    }
    let next = requested.project(camera, region)?;
    if next.scale <= displayed.scale {
        return None;
    }
    let (x, y) = displayed.world(point)?;
    Some((
        (x + (requested.window.0 / 2. - point.0) / next.scale).round() as i32,
        (y + (requested.window.1 / 2. - point.1) / next.scale).round() as i32,
    ))
}

/// Choose a complete scene and projection without advancing the mission clock.
///
/// - `scene` Latest complete scene publication.
/// - `requested` Preferred projection, if the Extended view is active.
/// - `previous` Last scene and projection available for fallback.
/// - `direction` Direction of the current wheel gesture.
/// - `awaiting_anchor` Whether an inward zoom is waiting for its camera to be published.
///
/// Returns a compatible scene and optional projection, or none when no complete pair can be shown.
pub fn complete_observation(
    scene: Scene,
    requested: Option<ViewPreferences>,
    previous: Option<(&Scene, Option<View>)>,
    direction: i8,
    awaiting_anchor: bool,
) -> Option<(Scene, Option<View>)> {
    let Some(requested) = requested else {
        return Some((scene, None));
    };
    let sprites = scene.sprites();
    if awaiting_anchor && scene.coverage_view() != Some(requested) {
        if let Some((last, Some(view))) = previous.filter(|(last, _)| {
            last.generation == scene.generation && last.sprites().region == sprites.region
        }) {
            return Some((last.clone(), Some(view)));
        }
    }
    let project = |mode| {
        let view = ViewPreferences { mode, ..requested }.project(sprites.camera, sprites.region)?;
        scene.supports(view).then_some(view)
    };
    if let Some(target) = project(requested.mode) {
        return Some((scene, Some(target)));
    }

    // A resize may use an older complete pair until preparation catches up.
    // A different region or asset generation can never reuse that pair.
    let previous = previous.filter(|(last, _)| {
        last.generation == scene.generation && last.sprites().region == sprites.region
    });
    let compatible = previous.filter(|(_, view)| {
        view.is_some_and(|view| same_window(view, requested.window, requested.dpi))
    });
    let hold = || previous.map(|(last, view)| (last.clone(), view));
    if previous.is_some_and(|(_, view)| view.is_some()) && compatible.is_none() {
        return hold();
    }

    let target = requested.project(sprites.camera, sprites.region)?;
    if let Some((last, _)) = compatible {
        let last_sprites = last.sprites();
        if let Some(view) = requested
            .project(last_sprites.camera, last_sprites.region)
            .filter(|&view| last.supports(view))
        {
            return Some((last.clone(), Some(view)));
        }
    }

    let covered = scene
        .coverage_view()
        .filter(|cover| {
            cover.window == requested.window
                && cover.dpi == requested.dpi
                && cover.integer == requested.integer
        })
        .and_then(|cover| project(cover.mode));
    let Some((last, Some(previous_view))) = compatible else {
        return covered.map(|view| (scene, Some(view))).or_else(hold);
    };

    // A newly prepared outward step can still be behind the newest wheel
    // request. Present it as soon as it advances the visible projection.
    if let Some(view) = covered.filter(|view| {
        direction <= 0 && target.scale <= view.scale && view.scale < previous_view.scale
    }) {
        return Some((scene, Some(view)));
    }
    if let Some(view) = project(Mode::Extended(previous_view.scale * requested.dpi)) {
        return Some((scene, Some(view)));
    }
    Some((last.clone(), Some(previous_view)))
}

/// Convert one host input sample to a requested, camera-independent projection.
///
/// - `display` Graphics preferences whose zoom and minimum are updated.
/// - `input` Wheel accumulator for the active region.
/// - `delta` Current wheel, keyboard or trigger sample.
/// - `window` Logical window dimensions.
/// - `dpi` Drawable pixels per window unit.
/// - `region` Map bounds used to compute the minimum zoom.
/// - `displayed` Last visible projection, used when reversing direction.
///
/// Returns Extended view preferences when the window and graphics mode support them.
pub fn projection(
    display: &mut Graphics,
    input: &mut WheelInput,
    delta: ZoomDelta,
    window: (f64, f64),
    dpi: f64,
    region: Region,
    displayed: Option<View>,
) -> Option<ViewPreferences> {
    let classic = View::classic(window, dpi, false)?;
    let fit = View::map_fit(window, region).min(classic.scale);
    let minimum = (100. * (fit / classic.scale)).min(100.);
    let at_fit = display.zoom == display.minimum_zoom;
    display.minimum_zoom = (minimum.floor() as u8).min(99);
    display.zoom = if at_fit {
        display.minimum_zoom
    } else {
        display.zoom.max(display.minimum_zoom)
    };
    if input.region != Some(region) {
        *input = WheelInput {
            region: Some(region),
            ..WheelInput::default()
        };
    }
    if !display.native || !display.extended {
        *input = WheelInput::default();
        return None;
    }
    // An inward reversal starts from the step the player actually saw.
    // An unfinished outward publication must not move the picture afterward.
    let inward = match delta {
        ZoomDelta::Wheel(d) => d.is_finite() && d > 0.,
        ZoomDelta::Trigger(d) => d > 0.,
    };
    if inward && input.direction < 0 {
        if let Some(view) =
            displayed.filter(|&view| view.region == region && same_window(view, window, dpi))
        {
            let visible = 100. * view.scale / classic.scale;
            if visible > f64::from(display.zoom) + input.fraction {
                display.zoom = visible.round() as u8;
                input.fraction = visible - f64::from(display.zoom);
            }
        }
    }
    let current = (f64::from(display.zoom) + input.fraction).clamp(minimum, 100.);
    let percent = match delta {
        ZoomDelta::Trigger(d) if d != 0. => {
            input.direction = if d > 0. { 1 } else { -1 };
            input.remainder = 0.;
            (current + d).clamp(minimum, 100.)
        }
        ZoomDelta::Wheel(d) => {
            let steps = input.update(d);
            if steps == 0 {
                current
            } else {
                f64::from(display.zoom.saturating_add_signed(steps * 4)).clamp(minimum, 100.)
            }
        }
        _ => current,
    };
    // Keep the minimum menu value reserved for exact map fit, including
    // after resizing. Fractional travel just above it must still be visible.
    if percent == minimum {
        display.zoom = display.minimum_zoom;
        input.fraction = 0.;
    } else {
        display.zoom = (percent.round() as u8).max(display.minimum_zoom + 1);
        input.fraction = percent - f64::from(display.zoom);
    }
    Some(zoom_preferences(
        *display,
        window,
        dpi,
        classic.scale,
        percent,
    ))
}

/// Prepare two extra simulation ticks of terrain during outward trigger travel.
/// - `requested` Exact projection to present this frame.
/// Returns a wider capture request without changing the visible zoom or HUD.
pub fn outward_coverage(mut requested: ViewPreferences) -> ViewPreferences {
    if let (Mode::Extended(scale), Some(classic)) = (
        requested.mode,
        View::classic(requested.window, requested.dpi, false),
    ) {
        requested.mode = Mode::Extended((scale - classic.scale * requested.dpi * 0.02).max(0.));
    }
    requested
}

/// Express stored zoom and HUD choices at the current drawable scale.
///
/// - `display` Graphics preferences for zoom and HUD size.
/// - `window` Logical window dimensions.
/// - `dpi` Drawable pixels per window unit.
/// - `classic_scale` Classic fit scale used as the reference for both percentages.
/// - `percent` Fractional world zoom relative to the Classic scale.
///
/// Returns preferences that can be projected for a published camera.
fn zoom_preferences(
    display: Graphics,
    window: (f64, f64),
    dpi: f64,
    classic_scale: f64,
    percent: f64,
) -> ViewPreferences {
    let reference = classic_scale * dpi;
    let zoom = if display.zoom == display.minimum_zoom {
        0.
    } else {
        reference * (percent / 100.)
    };
    ViewPreferences {
        window,
        dpi,
        mode: Mode::Extended(zoom),
        integer: false,
        ui: reference * (f64::from(display.ui) / 100.),
    }
}

#[cfg(test)]
#[test]
fn inward_zoom_keeps_the_sampled_world_point_under_the_mouse() {
    use openburseg::presentation::live::{HEIGHT, WIDTH};

    for region in [Region::Full, Region::Centered] {
        let settings = ViewPreferences {
            window: (960., 672.),
            dpi: 1.5,
            mode: Mode::Extended(1.6),
            integer: false,
            ui: 3.,
        };
        let camera = Camera { x: 880, y: 928 };
        let displayed = settings.project(camera, region).unwrap();
        let requested = ViewPreferences {
            mode: Mode::Extended(2.4),
            ..settings
        };
        let mouse = (245., 475.);
        let anchor = displayed.world(mouse).unwrap();
        let center = inward_zoom_center(displayed, requested, camera, region, mouse).unwrap();
        let mut moved = camera;
        moved.pan(
            region,
            center.0 - camera.x - WIDTH as i32 / 2,
            center.1 - camera.y - HEIGHT as i32 / 2,
        );
        let zoomed = requested.project(moved, region).unwrap();
        let anchored = zoomed.project(anchor);
        assert!((anchored.0 - mouse.0).abs() <= zoomed.scale / 2.);
        assert!((anchored.1 - mouse.1).abs() <= zoomed.scale / 2.);
        assert_eq!(
            inward_zoom_center(displayed, settings, camera, region, mouse),
            None
        );
        assert_eq!(
            inward_zoom_center(displayed, requested, camera, region, (-1., 475.)),
            None
        );
    }
}

#[test]
fn trigger_coverage_and_limits_keep_the_hud_fixed() {
    let mut display = Graphics::default();
    let mut input = WheelInput::default();
    let camera = Camera { x: 720, y: 800 };
    let region = Region::Full;
    let window = (960., 672.);
    let mut sample =
        |delta| projection(&mut display, &mut input, delta, window, 2., region, None).unwrap();
    let first = sample(ZoomDelta::Trigger(-0.5));
    let ahead = outward_coverage(first).project(camera, region).unwrap();
    let mut previous = first.project(camera, region).unwrap();
    for _ in 0..4 {
        let next = sample(ZoomDelta::Trigger(-0.5))
            .project(camera, region)
            .unwrap();
        assert!(next.scale < previous.scale);
        assert_eq!(next.ui, ahead.ui);
        assert!(ahead.capture().contains(next.capture()));
        previous = next;
    }
    let fit = sample(ZoomDelta::Trigger(-100.))
        .project(camera, region)
        .unwrap();
    assert_eq!(fit.scale, View::map_fit(window, region));
    let above_fit = sample(ZoomDelta::Trigger(0.25))
        .project(camera, region)
        .unwrap();
    assert!(above_fit.scale > fit.scale);
    assert_eq!(
        sample(ZoomDelta::Wheel(0.))
            .project(camera, region)
            .unwrap(),
        above_fit
    );
    let full = sample(ZoomDelta::Trigger(100.))
        .project(camera, region)
        .unwrap();
    assert_eq!(full.scale, View::classic(window, 2., false).unwrap().scale);
}
