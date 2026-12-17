//! Device-independent wheel input and complete battlefield selection.

use openburseg::presentation::live::scene::Scene;

/// Choose the latest complete display observation for the requested geometry.
/// - `scene` Newest published battlefield.
/// - `requested` Window and view preferences.
/// - `previous` The scene and projection the player last saw.
///
/// Returns a coherent scene and its corresponding view, or none before a first complete capture.
pub fn complete_observation(
    scene: Scene,
    requested: Option<openburseg::presentation::live::view::ViewPreferences>,
    previous: Option<(&Scene, Option<openburseg::presentation::live::view::View>)>,
) -> Option<(Scene, Option<openburseg::presentation::live::view::View>)> {
    let sprites = scene.sprites();
    let view = requested.and_then(|p| p.project(sprites.camera, sprites.region));
    if view.is_some_and(|view| !scene.supports(view)) {
        previous.map(|(last, view)| (last.clone(), view))
    } else {
        Some((scene, view))
    }
}

/// Apply relative preferences without changing the logical camera.
///
/// - `display` Session settings, including the last map-fit endpoint.
/// - `pending` Fractional wheel movement.
/// - `delta` Vertical scroll for this observation.
/// - `window` Window dimensions in points.
/// - `dpi` Ratio of drawable pixels to points.
/// - `region` Playable map bounds.
///
/// Returns camera-independent Extended preferences or no override for Classic.
pub fn projection(
    display: &mut openburseg::pause::Graphics,
    pending: &mut f32,
    delta: f32,
    window: (f64, f64),
    dpi: f64,
    region: openburseg::mission::Region,
) -> Option<openburseg::presentation::live::view::ViewPreferences> {
    use openburseg::presentation::live::view::{Mode, View, ViewPreferences};
    let classic = View::classic(window, dpi, false)?;
    let fit = View::map_fit(window, region).min(classic.scale);
    let at_fit = display.zoom == display.minimum_zoom;
    display.minimum_zoom = ((100. * fit / classic.scale).floor() as u8).min(99);
    display.zoom = if at_fit {
        display.minimum_zoom
    } else {
        display.zoom.max(display.minimum_zoom)
    };
    if !display.native || !display.extended {
        return None;
    }
    // A coarse event advances at most four percent of the Classic scale.
    if delta.is_finite() && delta != 0. {
        if delta.signum() != pending.signum() {
            *pending = 0.;
        }
        *pending += delta.clamp(-1., 1.);
        let steps = pending.trunc();
        *pending -= steps;
        display.zoom = display
            .zoom
            .saturating_add_signed(steps as i8 * 4)
            .clamp(display.minimum_zoom, 100);
    }
    let reference = classic.scale * dpi;
    let zoom = if display.zoom == display.minimum_zoom {
        0.
    } else {
        reference * (f64::from(display.zoom) / 100.)
    };
    Some(ViewPreferences {
        window,
        dpi,
        mode: Mode::Extended(zoom),
        integer: false,
        ui: reference * (f64::from(display.ui) / 100.),
    })
}
