//! CPU oracle for filtering and blending already assembled HUD pixels.
use super::{effects, parity, GameAssets, Scene, UiRole, View};
use openburseg::presentation::{live::projection::DescriptorId, Raster};

/// Classify a HUD role for grouping consecutive draws.
///
/// - `role` Role of an authored HUD element.
///
/// Returns the group identifier, with ordinary panel roles in group zero.
fn stack(role: UiRole) -> u8 {
    match role {
        UiRole::Credits => 1,
        UiRole::Notice => 2,
        UiRole::Radar => 3,
        _ => 0,
    }
}

/// Filter HUD groups on their local grids and alpha-blend them over the world.
///
/// - `world` Destination raster, updated in place.
/// - `assets` Graphics and palettes used to resolve HUD pieces.
/// - `scene` Pinned publication containing the ordered pieces.
/// - `view` Projection that places and scales each group.
/// - `mode` Neighborhood filter index.
/// - `linear` Whether to interpolate the filtered colors.
/// - `upper` Horizontal and vertical tie choices for nearest sampling.
/// - `fade` Palette darkening steps for HUD colors.
pub(super) fn over(
    world: &mut Raster,
    assets: &GameAssets,
    scene: &Scene,
    view: View,
    mode: usize,
    linear: bool,
    upper: (bool, bool),
    fade: u8,
) {
    let pieces = scene.sprites().pieces();
    let mut ui = pieces
        .iter()
        .enumerate()
        .rev()
        .filter_map(|(i, piece)| match piece.id {
            DescriptorId::Ui(role) if role != UiRole::Selection && role != UiRole::Cursor => {
                Some((i, role))
            }
            _ => None,
        })
        .peekable();
    while let Some(first) = ui.next() {
        let mut indices = vec![first.0];
        while ui
            .peek()
            .is_some_and(|(_, role)| stack(*role) == stack(first.1))
        {
            indices.push(ui.next().unwrap().0);
        }
        let mut left = i32::MAX;
        let mut top = i32::MAX;
        let mut right = i32::MIN;
        let mut bottom = i32::MIN;
        for &index in &indices {
            let p = &pieces[index];
            left = left.min(p.position.0 - 1);
            top = top.min(p.position.1 - 1);
            right = right.max(p.position.0 + 1 + 8 * p.piece.columns() as i32);
            bottom = bottom.max(p.position.1 + 1 + 8 * p.piece.rows() as i32);
        }
        let (w, h) = ((right - left) as usize, (bottom - top) as usize);
        let mut source = vec![0u8; w * h * 4];
        for index in indices {
            let (x, y) = pieces[index].position;
            parity::hud_piece(
                &mut source,
                scene,
                assets,
                index,
                (w, h),
                ((x - left) as f64, (y - top) as f64),
                1.,
                fade,
            );
        }
        let source: Vec<[u8; 4]> = source
            .chunks_exact(4)
            .map(|p| p.try_into().unwrap())
            .collect();
        let factor = match mode {
            1 => 2,
            2 => 3,
            _ => 1,
        };
        let size = (w * factor, h * factor);
        let filtered: Vec<_> = (0..size.1)
            .flat_map(|y| (0..size.0).map(move |x| (x, y)))
            .map(|(x, y)| effects::reference(&source, w, h, x, y, mode))
            .collect();
        let origin = parity::hud_origin(first.1, view, (left, top));
        let width = usize::from(world.width);
        let height = usize::from(world.height);
        let range = |at: f64, len: usize, edge: usize| {
            let clip = |v: f64| (v - 0.5).ceil().clamp(0., edge as f64) as usize;
            clip(at)..clip(at + len as f64 * view.ui)
        };
        let bias = |above| if above { 1e-9 } else { -1e-9 };
        for y in range(origin.1, h, height) {
            for x in range(origin.0, w, width) {
                let sx = (x as f64 + 0.5 - origin.0) * factor as f64 / view.ui;
                let sy = (y as f64 + 0.5 - origin.1) * factor as f64 / view.ui;
                let sample = if linear {
                    bilinear(&filtered, size, sx, sy)
                } else {
                    at(
                        &filtered,
                        size,
                        (sx + bias(upper.0)).floor() as isize,
                        (sy + bias(upper.1)).floor() as isize,
                    )
                    .map(f64::from)
                };
                let dst = (y * width + x) * 4;
                for (channel, value) in world.rgba[dst..dst + 4].iter_mut().zip(sample) {
                    *channel =
                        (value + f64::from(*channel) * (1. - sample[3] / 255.)).round() as u8;
                }
            }
        }
    }
}

/// Read one RGBA texel with edge replication.
///
/// - `data` Texels stored in row-major order.
/// - `w` Texture width.
/// - `h` Texture height.
/// - `x` Requested column before clamping.
/// - `y` Requested row before clamping.
///
/// Returns the four byte channels at the clamped coordinate.
fn at(data: &[[u8; 4]], (w, h): (usize, usize), x: isize, y: isize) -> [u8; 4] {
    data[y.clamp(0, h as isize - 1) as usize * w + x.clamp(0, w as isize - 1) as usize]
}

/// Interpolate a color between four neighboring texel centers.
///
/// - `data` Source RGBA texels.
/// - `size` Texture width and height.
/// - `x` Horizontal coordinate in texel units.
/// - `y` Vertical coordinate in texel units.
///
/// Returns the interpolated channels before byte rounding.
fn bilinear(data: &[[u8; 4]], size: (usize, usize), x: f64, y: f64) -> [f64; 4] {
    let (x, y) = (x - 0.5, y - 0.5);
    let (i, j) = (x.floor() as isize, y.floor() as isize);
    let (dx, dy) = (x - x.floor(), y - y.floor());
    let taps = [
        at(data, size, i, j),
        at(data, size, i + 1, j),
        at(data, size, i, j + 1),
        at(data, size, i + 1, j + 1),
    ];
    let weights = [
        (1. - dx) * (1. - dy),
        dx * (1. - dy),
        (1. - dx) * dy,
        dx * dy,
    ];
    std::array::from_fn(|channel| {
        taps.iter()
            .zip(weights)
            .map(|(p, w)| w * f64::from(p[channel]))
            .sum()
    })
}
