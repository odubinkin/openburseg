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
    pub remainder: f32,
    pub direction: i8,
    region: Option<Region>,
}

impl WheelInput {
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

/// Choose a complete scene and projection without advancing the mission clock.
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
    let previous = previous.filter(|(last, view)| {
        last.generation == scene.generation
            && view.is_some_and(|view| view.region == sprites.region)
    });
    let compatible = previous.filter(|(_, view)| {
        let view = view.unwrap();
        let window = view.hud().window;
        view.dpi == requested.dpi
            && (window.0 - requested.window.0).abs() <= 1e-7
            && (window.1 - requested.window.1).abs() <= 1e-7
    });
    if previous.is_some() && compatible.is_none() {
        return previous.map(|(last, view)| (last.clone(), view));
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
        return covered.map(|view| (scene, Some(view)));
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
pub fn projection(
    display: &mut Graphics,
    input: &mut WheelInput,
    delta: f32,
    window: (f64, f64),
    dpi: f64,
    region: Region,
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
    let steps = input.update(delta);
    display.zoom = display
        .zoom
        .saturating_add_signed(steps * 4)
        .clamp(display.minimum_zoom, 100);
    Some(zoom_preferences(*display, window, dpi, classic.scale))
}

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
