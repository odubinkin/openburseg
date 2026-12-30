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

/// Window and display choices carried separately from a published camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPreferences {
    /// Window width and height in points.
    pub window: Pair,
    /// Drawable pixels per point.
    pub dpi: f64,
    /// View mode and requested absolute world scale.
    pub mode: Mode,
    /// Snap projection to the drawable grid.
    pub integer: bool,
    /// Drawable pixels per authored HUD pixel.
    pub ui: f64,
}

impl ViewPreferences {
    /// Recompute the view around the camera of a particular observation.
    /// - `camera` Published logical camera.
    /// - `region` Published playable geometry.
    ///
    /// Returns a view when the window is available.
    pub fn project(self, camera: Camera, region: Region) -> Option<View> {
        View::new(
            self.window,
            self.dpi,
            camera,
            region,
            self.mode,
            self.integer,
            self.ui,
        )
    }

    /// Repeat an Extended audit's window and sampling settings.
    /// - `view` The Extended projection to reproduce at a new camera.
    ///
    /// Returns its settings for an unsnapped projection.
    #[cfg(any(test, feature = "test-support"))]
    pub fn for_extended(view: View) -> Self {
        Self {
            window: view.hud().window,
            dpi: view.dpi,
            mode: Mode::Extended(view.scale * view.dpi),
            integer: false,
            ui: view.ui * view.dpi,
        }
    }
}

/// Half-open drawable pixel rectangle used by the radar compositor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelRect {
    /// Inclusive horizontal origin.
    pub x: i32,
    /// Inclusive vertical origin.
    pub y: i32,
    /// Drawable span width.
    pub width: i32,
    /// Drawable span height.
    pub height: i32,
}

/// Disjoint inside edges of the visible viewport indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RadarOutline([PixelRect; 4]);

impl RadarOutline {
    /// Round the drag bounds to drawable pixels, using the radar's inside stroke.
    ///
    /// - `a` First drag endpoint in window coordinates.
    /// - `b` Second drag endpoint in window coordinates.
    /// - `ui` HUD scale that determines stroke width.
    /// - `dpi` Drawable pixels per window unit.
    ///
    /// Returns the drawable outline with non-overlapping corners.
    pub fn drag(a: Pair, b: Pair, ui: f64, dpi: f64) -> Self {
        Self::from_edges(
            (a.0.min(b.0) * dpi).floor() as i32,
            (a.1.min(b.1) * dpi).floor() as i32,
            (a.0.max(b.0) * dpi).ceil() as i32,
            (a.1.max(b.1) * dpi).ceil() as i32,
            ui,
            dpi,
        )
    }

    /// Build a clipped inside stroke from drawable edges.
    ///
    /// - `x` Left edge in drawable pixels.
    /// - `y` Top edge in drawable pixels.
    /// - `right` Exclusive right edge in drawable pixels.
    /// - `bottom` Exclusive bottom edge in drawable pixels.
    /// - `ui` HUD scale determining the nominal stroke width.
    /// - `dpi` Drawable pixels per window unit.
    ///
    /// Returns four disjoint edge rectangles within the supplied bounds.
    fn from_edges(x: i32, y: i32, right: i32, bottom: i32, ui: f64, dpi: f64) -> Self {
        let (w, h) = (right - x, bottom - y);
        let line = (ui * dpi).round().max(1.) as i32;
        let top = line.min(h);
        let base = line.min(h - top);
        let left = line.min(w);
        let edge = line.min(w - left);
        Self([
            PixelRect {
                x,
                y,
                width: w,
                height: top,
            },
            PixelRect {
                x,
                y: bottom - base,
                width: w,
                height: base,
            },
            PixelRect {
                x,
                y: y + top,
                width: left,
                height: h - top - base,
            },
            PixelRect {
                x: right - edge,
                y: y + top,
                width: edge,
                height: h - top - base,
            },
        ])
    }

    /// Visit only drawable spans. Every corner belongs to a single span.
    ///
    /// Returns nonempty, disjoint sections of the outline.
    pub fn spans(self) -> impl Iterator<Item = PixelRect> {
        self.0.into_iter().filter(|r| r.width > 0 && r.height > 0)
    }

    /// Inspect the clipped coordinates of the published spans.
    ///
    /// - `width` Destination width in pixels.
    /// - `height` Destination height in pixels.
    ///
    /// Returns covered destination coordinates.
    #[cfg(test)]
    pub fn pixels(self, width: usize, height: usize) -> impl Iterator<Item = (usize, usize)> {
        self.spans().flat_map(move |r| {
            let x = r.x.max(0) as usize..((r.x + r.width).max(0) as usize).min(width);
            let y = r.y.max(0) as usize..((r.y + r.height).max(0) as usize).min(height);
            y.flat_map(move |y| x.clone().map(move |x| (x, y)))
        })
    }

    /// White after the same quantized blackening steps as the battlefield.
    ///
    /// - `steps` Published palette blackening count.
    ///
    /// Returns the equal RGB byte value after blackening.
    pub fn intensity(steps: u8) -> u8 {
        (u16::from(7u8.saturating_sub(steps)) * 255 / 7) as u8
    }
}

/// Half-open integral world capture, rounded outward from the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capture {
    /// Inclusive world pixel origin.
    pub start: (i32, i32),
    /// Exclusive world pixel limit.
    pub end: (i32, i32),
}

impl Capture {
    /// World bounds required to recover the Classic composition.
    /// - `camera` Published logical origin.
    ///
    /// Returns the unscaled rectangle of the original viewport.
    pub fn logical(camera: Camera) -> Self {
        Self {
            start: (camera.x, camera.y),
            end: (camera.x + WIDTH as i32, camera.y + HEIGHT as i32),
        }
    }

    /// Include both rectangles in the published coverage.
    /// - `other` Additional visible world rectangle.
    ///
    /// Returns their smallest common bounding rectangle.
    pub fn union(self, other: Self) -> Self {
        Self {
            start: (
                self.start.0.min(other.start.0),
                self.start.1.min(other.start.1),
            ),
            end: (self.end.0.max(other.end.0), self.end.1.max(other.end.1)),
        }
    }

    /// Determine whether available coverage includes a requested crop.
    /// - `other` Required world pixels.
    ///
    /// Returns true when every requested world sample is available.
    pub fn contains(self, other: Self) -> bool {
        self.start.0 <= other.start.0
            && self.start.1 <= other.start.1
            && self.end.0 >= other.end.0
            && self.end.1 >= other.end.1
    }
}

impl View {
    /// Classic battlefield before fit into the window.
    ///
    /// - `camera` Published logical camera.
    /// - `region` Published map region.
    ///
    /// Returns the unscaled Classic battlefield projection.
    pub fn logical(camera: Camera, region: Region) -> Self {
        Self {
            region,
            offset: (0., 0.),
            size: (WIDTH as f64, HEIGHT as f64),
            origin: (f64::from(camera.x), f64::from(camera.y)),
            scale: 1.,
            dpi: 1.,
            ui: 1.,
        }
    }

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
        let start = self.hud().radar_origin();
        let (margin, stride) = self.region.radar_grid();
        let origin = (margin * 32) as f64;
        let ratio = self.ui * stride as f64 / 32.;
        let (min, max) = Self::playable_bounds(self.region);
        let axis = |screen: f64, first: f64, extent: f64| {
            let a = first.clamp(min, max);
            let b = (first + extent / self.scale).clamp(min, max);
            (screen + (a - origin) * ratio, (b - a) * ratio)
        };
        let (x, w) = axis(start.0, self.origin.0, self.size.0);
        let (y, h) = axis(start.1, self.origin.1, self.size.1);
        ((x, y), (w, h))
    }

    /// Resolve visible radar geometry to physical pixels before composition.
    ///
    /// - `visible` Whether the published radar image is visible.
    ///
    /// Returns clipped, disjoint inside edges when the radar is visible.
    pub fn radar_outline(self, visible: bool) -> Option<RadarOutline> {
        let ((x, y), (w, h)) = self.radar_rect();
        if !visible || w <= 0. || h <= 0. {
            return None;
        }
        let image = self.hud().radar_origin();
        let range = |a: f64, extent: f64, start: f64| {
            let lo = (start * self.dpi).floor() as i32;
            let hi = ((start + 64. * self.ui) * self.dpi).ceil() as i32;
            (
                ((a * self.dpi).floor() as i32).clamp(lo, hi),
                (((a + extent) * self.dpi).ceil() as i32).clamp(lo, hi),
            )
        };
        let (x, right) = range(x, w, image.0);
        let (y, bottom) = range(y, h, image.1);
        Some(RadarOutline::from_edges(
            x, y, right, bottom, self.ui, self.dpi,
        ))
    }

    /// Convert a radar hit to the center of the represented world area.
    ///
    /// - `point` Window location before world picking.
    /// - `visible` Whether the current publication contains the radar.
    ///
    /// Returns absolute world pixels, excluding hits outside the radar.
    pub fn radar_world(self, point: Pair, visible: bool) -> Option<(i32, i32)> {
        let (x, y) = self.hud().radar(point, visible)?;
        let (margin, stride) = self.region.radar_grid();
        let start = (margin * 32) as i32;
        let step = (32 / stride) as i32;
        Some((start + x * step + step / 2, start + y * step + step / 2))
    }

    /// Invert the radar transform for a captured drag, including beyond the image.
    /// - `point` Pointer in the same coordinates as the radar rectangle.
    /// Returns continuous world pixels so small pointer movements keep their precision.
    pub fn radar_position(self, point: Pair) -> Pair {
        let origin = self.hud().radar_origin();
        let (margin, stride) = self.region.radar_grid();
        let start = (margin * 32) as f64;
        let scale = self.ui * stride as f64 / 32.;
        (
            start + (point.0 - origin.0) / scale,
            start + (point.1 - origin.1) / scale,
        )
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

    /// Map a captured pointer outside the picture to the nearest world edge.
    /// - `point` Pointer in window points.
    /// Returns the world point on or within the visible terrain.
    pub fn world_clamped(self, point: Pair) -> Pair {
        (
            self.origin.0 + (point.0 - self.offset.0).clamp(0., self.size.0) / self.scale,
            self.origin.1 + (point.1 - self.offset.1).clamp(0., self.size.1) / self.scale,
        )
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
            Radar if self.window.1 < 208. * self.scale => (x - 224. * self.scale, bottom + y),
            Radar => (right + x, bottom + y),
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
        let origin = self.radar_origin();
        let (x, y) = ((p.0 - origin.0) / self.scale, (p.1 - origin.1) / self.scale);
        (visible && (0.0..64.).contains(&x) && (0.0..64.).contains(&y))
            .then_some((x.floor() as i32, y.floor() as i32))
    }

    /// Locate the image within the HUD.
    ///
    /// Returns the upper-left point of the radar image.
    fn radar_origin(self) -> Pair {
        self.place(super::projection::UiRole::Radar, (240, 144))
    }
}

#[cfg(test)]
#[test]
fn radar_clips_to_playable_bounds_and_fills_narrow_spans_once() {
    let full = View::logical(Camera { x: 0, y: 0 }, Region::Full);
    let outline = full.radar_outline(true).unwrap();
    let pixels: Vec<_> = outline.pixels(WIDTH, HEIGHT).collect();
    assert_eq!(pixels.len(), 2 * (9 + 6) - 4);
    assert!(pixels.contains(&(241, 145)) && pixels.contains(&(249, 150)));
    assert!(!pixels.contains(&(240, 144)));
    assert!(full.radar_outline(false).is_none());
    // A tiny clipped view still has one pixel of coverage in each axis.
    let mut narrow = View::logical(Camera { x: 2015, y: 2015 }, Region::Full);
    narrow.dpi = 1.25;
    narrow.ui = 0.5;
    let raw: Vec<_> = narrow.radar_outline(true).unwrap().spans().collect();
    assert_eq!(raw.iter().map(|r| r.width * r.height).sum::<i32>(), 1);
    for step in 0..=7 {
        assert_eq!(
            RadarOutline::intensity(step),
            ((7 - u16::from(step)) * 255 / 7) as u8
        );
    }
}

#[cfg(test)]
#[test]
fn radar_projection_uses_the_current_view_and_one_inverse_for_both_regions() {
    for region in [Region::Full, Region::Centered] {
        let min = if region == Region::Full { 32 } else { 512 };
        let max = if region == Region::Full { 2016 } else { 1536 };
        let first = View::logical(Camera { x: min, y: min }, region);
        let moved = View::logical(
            Camera {
                x: max - 320,
                y: max - 224,
            },
            region,
        );
        assert_ne!(first.radar_outline(true), moved.radar_outline(true));
        assert_eq!(first.radar_world((239.99, 150.), true), None);
        assert_eq!(first.radar_world((304., 150.), true), None);
        assert_eq!(
            first.radar_world((243.5, 149.5), true),
            moved.radar_world((243.5, 149.5), true)
        );
        let (step, margin) = if region == Region::Full {
            (32, 0)
        } else {
            (16, 512)
        };
        assert_eq!(
            first.radar_world((243.5, 149.5), true),
            Some((margin + 3 * step + step / 2, margin + 5 * step + step / 2))
        );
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

#[test]
fn drag_and_radar_share_drawable_stroke_at_fractional_scales() {
    for (ui, dpi) in [(1., 1.), (1.25, 2.), (2.5, 1.)] {
        let mut view = View::classic((960., 672.), dpi, false).unwrap();
        view.ui = ui;
        let radar = view.radar_outline(true).unwrap();
        let drag = RadarOutline::drag((98., 77.), (5., 10.), ui, dpi);
        assert_eq!(
            drag.spans().next().unwrap().height,
            radar.spans().next().unwrap().height
        );
        assert_eq!(
            drag.spans().nth(2).unwrap().width,
            radar.spans().nth(2).unwrap().width
        );
    }
}
