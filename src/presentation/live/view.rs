//! Pure host layout. No transform writes to the simulation or its saved camera.
use super::{Camera, HEIGHT, WIDTH};
use crate::mission::{Cell, Region};

/// Presentation choices independent of camera navigation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Original fixed coverage.
    Classic,
    /// Drawable pixels per world pixel.
    Extended(f64),
}

/// Window point coordinates or world pixels, according to the operation.
pub type Pair = (f64, f64);

/// Half-open integral world capture, rounded outward from the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capture {
    /// Inclusive world pixel origin.
    pub start: (i32, i32),
    /// Exclusive world pixel limit.
    pub end: (i32, i32),
}

impl View {
    /// Compute world limits without the surrounding map border.
    ///
    /// - `region` Mission geometry.
    ///
    /// Returns the inclusive start and exclusive end in world pixels.
    fn playable_bounds(region: Region) -> (f64, f64) {
        match region {
            Region::Full => (32., 2016.),
            Region::Centered => (512., 1536.),
        }
    }

    /// Returns a pixel rectangle containing all visible samples.
    pub fn capture(self) -> Capture {
        // Division at exact map fit can exceed the border by a fraction of a pixel.
        let (_, end) = Self::playable_bounds(self.region);
        Capture {
            start: (self.origin.0.floor() as i32, self.origin.1.floor() as i32),
            end: (
                (self.origin.0 + self.size.0 / self.scale).ceil().min(end) as i32,
                (self.origin.1 + self.size.1 / self.scale).ceil().min(end) as i32,
            ),
        }
    }

    /// Returns the drawable world target extent.
    pub fn extent(self) -> (u32, u32) {
        (
            (self.size.0 * self.dpi).round() as u32,
            (self.size.1 * self.dpi).round() as u32,
        )
    }
}

/// One immutable projection shared by drawing, pointer inversion and clipping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Map represented by the 64 by 64 radar image.
    pub region: Region,
    /// Top-left content edge in window points.
    pub offset: Pair,
    /// Projected map area in window points, excluding margins.
    pub size: Pair,
    /// First visible world pixel, before integral picking.
    pub origin: Pair,
    /// Window points per world pixel.
    pub scale: f64,
    /// Drawable pixels per window point.
    pub dpi: f64,
    /// Independent UI scale in window points per authored pixel.
    pub ui: f64,
}

impl View {
    /// Fit Classic without cropping and keep tiny windows operable.
    ///
    /// - `window` Window size in points.
    /// - `dpi` Device pixel ratio.
    /// - `integer` Snap to a whole multiple when possible.
    ///
    /// Returns the centered projection or no view for a detached window.
    pub fn classic(window: Pair, dpi: f64, integer: bool) -> Option<Self> {
        if ![window.0, window.1, dpi]
            .iter()
            .all(|v| v.is_finite() && *v > 0.)
        {
            return None;
        }
        let fit = (window.0 / WIDTH as f64).min(window.1 / HEIGHT as f64) * dpi;
        let scale = if integer && fit >= 1. {
            fit.floor()
        } else {
            fit
        } / dpi;
        let size = (WIDTH as f64 * scale, HEIGHT as f64 * scale);
        Some(Self {
            region: Region::Full,
            offset: ((window.0 - size.0) * 0.5, (window.1 - size.1) * 0.5),
            size,
            origin: (0., 0.),
            scale,
            dpi,
            ui: scale,
        })
    }

    /// Fit the playable map along the longer window axis.
    ///
    /// - `window` Window size in points.
    /// - `region` Active playable area, excluding the full map border.
    ///
    /// Returns window points per world pixel.
    pub fn map_fit(window: Pair, region: Region) -> f64 {
        let (start, end) = Self::playable_bounds(region);
        window.0.max(window.1) / (end - start)
    }

    /// Derive the displayed rectangle from the untouched logical camera.
    ///
    /// - `window` Window point dimensions.
    /// - `dpi` Drawable pixels per point.
    /// - `camera` Published logical origin.
    /// - `region` Playable region.
    /// - `mode` Display coverage and zoom.
    /// - `integer` Snap projection to the drawable grid.
    /// - `ui` Requested drawable pixels per UI pixel.
    ///
    /// Returns a bounded transform or no view when the surface is unavailable.
    pub fn new(
        window: Pair,
        dpi: f64,
        camera: Camera,
        region: Region,
        mode: Mode,
        integer: bool,
        ui: f64,
    ) -> Option<Self> {
        let mut classic = Self::classic(window, dpi, integer)?;
        classic.region = region;
        classic.origin = (camera.x as f64, camera.y as f64);
        let Mode::Extended(zoom) = mode else {
            return Some(classic);
        };
        if !zoom.is_finite() || !ui.is_finite() || ui <= 0. {
            return None;
        }
        let minimum = Self::map_fit(window, region).min(classic.scale);
        let scale = (zoom / dpi).clamp(minimum, classic.scale);
        let zoom = scale * dpi;
        let (start, end) = Self::playable_bounds(region);
        let axis = |points: f64, center: f64| {
            let size = points.min((end - start) * scale);
            let edge = (center - size / scale * 0.5).clamp(start, (end - size / scale).max(start));
            let origin = if integer {
                ((edge * zoom).round() / zoom).clamp(start, (end - size / scale).max(start))
            } else {
                edge
            };
            ((points - size) * 0.5, size, origin)
        };
        let x = axis(window.0, classic.origin.0 + WIDTH as f64 / 2.);
        let y = axis(window.1, classic.origin.1 + HEIGHT as f64 / 2.);
        Some(Self {
            region,
            offset: (x.0, y.0),
            size: (x.1, y.1),
            origin: (x.2, y.2),
            scale,
            dpi,
            ui: ui / dpi,
        })
    }

    /// Returns the visible world rectangle on the radar in window points.
    /// The same margin and stride are used by the radar row generator.
    pub fn radar_rect(self) -> (Pair, Pair) {
        let hud = self.hud();
        let start = hud.place(super::projection::UiRole::Radar, (240, 144));
        let origin = f64::from(self.region.margin()) * 32.;
        let ratio = 64. * self.ui / (self.region.side() as f64 * 32.);
        (
            (
                start.0 + (self.origin.0 - origin) * ratio,
                start.1 + (self.origin.1 - origin) * ratio,
            ),
            (
                self.size.0 / self.scale * ratio,
                self.size.1 / self.scale * ratio,
            ),
        )
    }

    /// Convert a radar hit to the center of the represented world area.
    ///
    /// - `point` Window location before world picking.
    /// - `visible` Whether the current publication contains the radar.
    ///
    /// Returns absolute world pixels, excluding hits outside the radar.
    pub fn radar_world(self, point: Pair, visible: bool) -> Option<(i32, i32)> {
        let (x, y) = self.hud().radar(point, visible)?;
        let start = i32::from(self.region.margin()) * 32;
        let step = self.region.side() as i32 * 32 / 64;
        Some((start + x * step + step / 2, start + y * step + step / 2))
    }

    /// Project a world anchor into window points.
    ///
    /// - `world` Unrounded world coordinates.
    ///
    /// Returns the forward projection, including off-screen points.
    pub fn project(self, world: Pair) -> Pair {
        (
            self.offset.0 + (world.0 - self.origin.0) * self.scale,
            self.offset.1 + (world.1 - self.origin.1) * self.scale,
        )
    }

    /// Reject margins and invert without early pixel rounding.
    ///
    /// - `point` Pointer in window points.
    ///
    /// Returns fractional coordinates inside the half-open world rectangle.
    pub fn world(self, point: Pair) -> Option<Pair> {
        let axis = |p: f64, offset: f64, size: f64, origin: f64| {
            (offset..offset + size)
                .contains(&p)
                .then(|| origin + (p - offset) / self.scale)
        };
        Some((
            axis(point.0, self.offset.0, self.size.0, self.origin.0)?,
            axis(point.1, self.offset.1, self.size.1, self.origin.1)?,
        ))
    }

    /// Pick an absolute cell without clamping to the logical viewport.
    ///
    /// - `point` Pointer in window points.
    ///
    /// Returns the selected cell or no hit.
    pub fn cell(self, point: Pair) -> Option<Cell> {
        let (x, y) = self.world(point)?;
        if !(0.0..2048.).contains(&x) || !(0.0..2048.).contains(&y) {
            return None;
        }
        Cell::new((x / 32.).floor() as u8, (y / 32.).floor() as u8).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fits_and_half_open_margins() {
        assert_eq!(View::classic((0., 1.), 1., false), None);
        assert_eq!(View::classic((1., 0.), 1., true), None);
        let fit = View::classic((1000., 750.), 1.5, true).unwrap();
        assert_eq!(fit.scale * fit.dpi, 4.);
        assert!(fit.world((0., 0.)).is_none());
        assert!(fit
            .world((fit.offset.0 + fit.size.0, fit.offset.1))
            .is_none());
        assert_eq!(View::classic((160., 112.), 1., true).unwrap().scale, 0.5);
    }
    #[test]
    fn resize_and_zoom_do_not_change_logical_coverage() {
        let camera = Camera { x: 800, y: 760 };
        let saved = camera.viewport();
        for region in [Region::Full, Region::Centered] {
            for dpi in [1., 1.25, 1.5, 2.] {
                for window in [
                    (1., 1.),
                    (320., 224.),
                    (960., 672.),
                    (1280., 720.),
                    (1920., 1080.),
                    (3440., 900.),
                    (900., 1600.),
                ] {
                    for zoom in [1., 2.5, 3., 8.] {
                        let view =
                            View::new(window, dpi, camera, region, Mode::Extended(zoom), false, 2.)
                                .unwrap();
                        let p = (
                            view.origin.0 + view.size.0 / view.scale * 0.4,
                            view.origin.1 + view.size.1 / view.scale * 0.6,
                        );
                        let q = view.world(view.project(p)).unwrap();
                        assert!((p.0 - q.0).abs() < 1e-8 && (p.1 - q.1).abs() < 1e-8);
                        assert!(view
                            .cell((view.offset.0, view.offset.1 + view.size.1))
                            .is_none());
                        assert_eq!(camera.viewport(), saved);
                    }
                }
            }
        }
        let wide = View::new(
            (1920., 1080.),
            1.,
            camera,
            Region::Full,
            Mode::Extended(3.),
            true,
            2.,
        )
        .unwrap();
        assert_eq!(
            (wide.size.0 / wide.scale, wide.size.1 / wide.scale),
            (640., 360.)
        );
        assert_eq!(
            wide.cell(wide.project((960., 896.))),
            Some(Cell { x: 30, y: 28 })
        );
        let small = View::new(
            (1920., 1080.),
            1.,
            camera,
            Region::Centered,
            Mode::Extended(1.),
            false,
            2.,
        )
        .unwrap();
        assert_eq!(small.origin.0, 512.);
        assert_eq!(small.extent(), (1920, 1080));
        assert!(small.cell((0., 540.)).is_some());
    }
}

/// Anchorage shared by Extended HUD drawing and consumption of pointer input.
#[derive(Clone, Copy, Debug)]
pub struct Hud {
    /// Window point dimensions.
    pub window: Pair,
    /// Points per glyph pixel.
    pub scale: f64,
}

impl View {
    /// Returns the UI layout, independent of the world zoom and map margins.
    pub fn hud(self) -> Hud {
        Hud {
            window: (
                self.size.0 + 2. * self.offset.0,
                self.size.1 + 2. * self.offset.1,
            ),
            scale: self.ui,
        }
    }
}
impl Hud {
    /// Position a HUD tile using the authored anchor group.
    ///
    /// - `role` Screen-space role.
    /// - `at` Original logical tile position.
    ///
    /// Returns its top-left corner in window points.
    pub fn place(self, role: super::projection::UiRole, at: (i32, i32)) -> Pair {
        use super::projection::UiRole::*;
        let (x, y) = (at.0 as f64 * self.scale, at.1 as f64 * self.scale);
        let right = self.window.0 - 320. * self.scale;
        let bottom = self.window.1 - 224. * self.scale;
        match role {
            // Leave the upper-right status stack clear at larger HUD sizes.
            Radar | RadarCursor if self.window.1 < 208. * self.scale => {
                (x - 224. * self.scale, bottom + y)
            }
            Radar | RadarCursor => (right + x, bottom + y),
            Notice => (right * 0.5 + x, bottom * 0.5 + y),
            _ => (right + x, y),
        }
    }
    /// Resolve the radar before map picking and edge scroll.
    ///
    /// - `p` Pointer in window points.
    /// - `visible` Whether the retained radar is visible.
    ///
    /// Returns radar coordinates when the pixel belongs to the map inset.
    pub fn radar(self, p: Pair, visible: bool) -> Option<(i32, i32)> {
        let origin = self.place(super::projection::UiRole::Radar, (240, 144));
        let (x, y) = ((p.0 - origin.0) / self.scale, (p.1 - origin.1) / self.scale);
        (visible && (0.0..64.).contains(&x) && (0.0..64.).contains(&y))
            .then_some((x.floor() as i32, y.floor() as i32))
    }
}

#[cfg(test)]
#[test]
fn radar_corners_and_ui_independence() {
    let make = |zoom, ui| {
        View::new(
            (1920., 1080.),
            1.,
            Camera { x: 700, y: 700 },
            Region::Full,
            Mode::Extended(zoom),
            false,
            ui,
        )
        .unwrap()
    };
    for scale in [1., 2., 3.] {
        let hud = make(3., scale).hud();
        let start = hud.place(super::projection::UiRole::Radar, (240, 144));
        assert_eq!(
            start,
            make(5., scale)
                .hud()
                .place(super::projection::UiRole::Radar, (240, 144))
        );
        for x in [0, 63] {
            for y in [0, 63] {
                let p = (start.0 + scale * x as f64, start.1 + scale * y as f64);
                assert_eq!(hud.radar(p, true), Some((x, y)));
                assert_eq!(hud.radar(p, false), None);
            }
        }
        assert_eq!(hud.radar((start.0 + 64. * scale, start.1), true), None);
        assert_eq!(make(3., scale).capture(), make(3., 1.).capture());
    }
}

/// The radar covers the entire map texture, including unplayable border cells.
#[test]
fn radar_tracks_visible_world_and_inverts_dots() {
    for region in [Region::Full, Region::Centered] {
        let start = i32::from(region.margin()) * 32;
        let step = region.side() as i32 / 2;
        for zoom in [1., 1.75, 3., 4.] {
            for x in [32, 864, 1696] {
                let view = View::new(
                    (1280., 720.),
                    1.5,
                    Camera { x, y: x },
                    region,
                    Mode::Extended(zoom),
                    true,
                    3.,
                )
                .unwrap();
                let base = view
                    .hud()
                    .place(super::projection::UiRole::Radar, (240, 144));
                let ((left, top), (width, height)) = view.radar_rect();
                let span = if region == Region::Full { 1984. } else { 1024. };
                let ratio = 2. / f64::from(step);
                let zoom = zoom.max(1920. / span);
                assert!((width - (1920. / zoom).min(span) * ratio).abs() < 1e-8);
                assert!((height - (1080. / zoom).min(span) * ratio).abs() < 1e-8);
                assert!(left >= base.0 && left + width <= base.0 + 128. + 1e-8);
                assert!(top >= base.1 && top + height <= base.1 + 128. + 1e-8);
                assert_eq!(view.radar_world(base, false), None);
                assert_eq!(
                    view.radar_world(base, true),
                    Some((start + step / 2, start + step / 2))
                );
                let center = (left + width / 2., top + height / 2.);
                let (cx, cy) = view.radar_world(center, true).unwrap();
                for (actual, edge, size) in [
                    (cx, view.origin.0, view.size.0),
                    (cy, view.origin.1, view.size.1),
                ] {
                    assert!(
                        (f64::from(actual) - edge - size / view.scale / 2.).abs()
                            <= f64::from(step) / 2. + 1e-8
                    );
                }
            }
        }
    }
}
