//! Device-independent wheel input and complete battlefield selection.

use openburseg::{
    mission::Region,
    pause::Graphics,
    presentation::live::{
        scene::Scene,
        view::{Mode, View, ViewPreferences},
    },
};

/// The wheel's unfinished input and the direction of the latest gesture.
#[derive(Default)]
pub struct WheelInput {
    /// Fractional wheel motion carried to the next sample.
    pub remainder: f32,
    /// Sign of the last accepted wheel sample, or zero before input.
    pub direction: i8,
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

/// Choose a complete scene and projection without advancing the mission clock.
///
/// - `scene` Latest complete scene publication.
/// - `requested` Preferred projection, if the Extended view is active.
/// - `previous` Last scene and projection available for fallback.
/// - `direction` Direction of the current wheel gesture.
///
/// Returns a compatible scene and optional projection, or none when no complete pair can be shown.
pub fn complete_observation(
    scene: Scene,
    requested: Option<ViewPreferences>,
    previous: Option<(&Scene, Option<View>)>,
    direction: i8,
) -> Option<(Scene, Option<View>)> {
    let Some(requested) = requested else {
        return Some((scene, None));
    };
    let sprites = scene.sprites();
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
/// - `delta` Current wheel sample.
/// - `window` Logical window dimensions.
/// - `dpi` Drawable pixels per window unit.
/// - `region` Map bounds used to compute the minimum zoom.
/// - `displayed` Last visible projection, used when reversing direction.
///
/// Returns Extended view preferences when the window and graphics mode support them.
pub fn projection(
    display: &mut Graphics,
    input: &mut WheelInput,
    delta: f32,
    window: (f64, f64),
    dpi: f64,
    region: Region,
    displayed: Option<View>,
) -> Option<ViewPreferences> {
    let classic = View::classic(window, dpi, false)?;
    let fit = View::map_fit(window, region).min(classic.scale);
    let at_fit = display.zoom == display.minimum_zoom;
    display.minimum_zoom = ((100. * fit / classic.scale).floor() as u8).min(99);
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
    if delta.is_finite() && delta > 0. && input.direction < 0 {
        if let Some(view) =
            displayed.filter(|&view| view.region == region && same_window(view, window, dpi))
        {
            let visible = if (view.scale - fit).abs() <= 1e-7 {
                display.minimum_zoom
            } else {
                (100. * view.scale / classic.scale).round() as u8
            };
            display.zoom = display.zoom.max(visible);
        }
    }
    let steps = input.update(delta);
    display.zoom = display
        .zoom
        .saturating_add_signed(steps * 4)
        .clamp(display.minimum_zoom, 100);
    Some(zoom_preferences(*display, window, dpi, classic.scale))
}

/// Express stored zoom and HUD choices at the current drawable scale.
///
/// - `display` Graphics preferences for zoom and HUD size.
/// - `window` Logical window dimensions.
/// - `dpi` Drawable pixels per window unit.
/// - `classic_scale` Classic fit scale used as the reference for both percentages.
///
/// Returns preferences that can be projected for a published camera.
fn zoom_preferences(
    display: Graphics,
    window: (f64, f64),
    dpi: f64,
    classic_scale: f64,
) -> ViewPreferences {
    let reference = classic_scale * dpi;
    let zoom = if display.zoom == display.minimum_zoom {
        0.
    } else {
        reference * (f64::from(display.zoom) / 100.)
    };
    ViewPreferences {
        window,
        dpi,
        mode: Mode::Extended(zoom),
        integer: false,
        ui: reference * (f64::from(display.ui) / 100.),
    }
}
