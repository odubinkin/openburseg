//! Independent discrete reference for synthetic colors and coverage.
use super::filter::*;
use macroquad::prelude::*;
use openburseg::pause::EFFECTS as MODES;
/// Evaluate one output position from independent neighboring pixels.
///
/// - `data` Synthetic opaque picture.
/// - `w` Source width.
/// - `h` Source height.
/// - `x` Destination column.
/// - `y` Destination row.
/// - `mode` Menu choice.
///
/// Returns the expected opaque output.
pub(super) fn reference(
    data: &[[u8; 4]],
    w: usize,
    h: usize,
    x: usize,
    y: usize,
    mode: usize,
) -> [u8; 4] {
    let scale = match mode {
        1 => 2,
        2 => 3,
        _ => 1,
    };
    let (i, j) = (x / scale, y / scale);
    let at = |dx: isize, dy: isize| {
        let p = data
            [j.saturating_add_signed(dy).min(h - 1) * w + i.saturating_add_signed(dx).min(w - 1)];
        if p[3] == 0 {
            [0; 4]
        } else {
            p
        }
    };
    let [a, b, c, d, e, f, g, h, k] = [
        at(-1, -1),
        at(0, -1),
        at(1, -1),
        at(-1, 0),
        at(0, 0),
        at(1, 0),
        at(-1, 1),
        at(0, 1),
        at(1, 1),
    ];
    if mode == 1 || mode == 2 {
        if b == h || d == f {
            return e;
        }
        let tl = d == b;
        let tr = b == f;
        let bl = d == h;
        let br = h == f;
        let row = y % scale;
        let col = x % scale;
        return match (row * 2 / (scale - 1), col * 2 / (scale - 1)) {
            (0, 0) if tl => d,
            (0, 2) if tr => f,
            (2, 0) if bl => d,
            (2, 2) if br => f,
            (0, 1) if tl && e != c || tr && e != a => b,
            (2, 1) if bl && e != k || br && e != g => h,
            (1, 0) if tl && e != g || bl && e != a => d,
            (1, 2) if tr && e != k || br && e != c => f,
            _ => e,
        };
    }
    if e[3] == 0 {
        return e;
    }
    let mut out = e;
    for ch in 0..3 {
        let adjacent = [b, d, f, h]
            .iter()
            .map(|v| i32::from(if v[3] == 0 { e[ch] } else { v[ch] }))
            .sum::<i32>();
        let mut v = e[ch] as i32;
        match mode {
            3 => v = (5 * v - adjacent).clamp(0, i32::from(e[3])),
            4 => v = ((4 * v + adjacent + 4) / 8).min(i32::from(e[3])),
            5 | 6 => {
                if j % 2 == 1 {
                    v = v * 3 / 4
                }
                if mode == 6 && i % 3 != ch {
                    v = v * 3 / 4
                }
            }
            _ => {}
        }
        out[ch] = v as u8;
    }
    out
}
/// Coverage must survive enlargement, convolution and premultiplied sampling.
fn alpha_reference() {
    let (w, h) = (5, 7);
    let data: Vec<_> = (0..w * h)
        .map(|i| match (i % w + i / h) % 5 {
            0 | 1 => [251, 13, 197, 0],
            2 => [64, 32, 0, 64],
            _ => [30, 224, 75, 255],
        })
        .collect();
    let source = Texture2D::from_rgba8(w as u16, h as u16, data.as_flattened());
    let mut chain = Chain::default();
    for mode in 1..=4 {
        SETTINGS.set(Settings {
            mode,
            ..Default::default()
        });
        let result = chain.apply(&source, true).get_texture_data();
        let width = usize::from(result.width);
        for (i, pixel) in result.bytes.chunks_exact(4).enumerate() {
            let (x, y) = (i % width, i / width);
            assert!(
                pixel == reference(&data, w, h, x, y, mode),
                "premultiplied filter {mode} at ({x}, {y})"
            );
        }
    }
    SETTINGS.set(Default::default());
}

/// Check all sampling and reconstruction modes.
pub(super) fn run() {
    alpha_reference();
    let mut chain = Chain::default();
    let pair = Texture2D::from_rgba8(2, 1, &[0, 0, 0, 255, 240, 240, 240, 255]);
    let target = super::device::Surface::new((4, 1)).unwrap();
    for linear in [true, false, true] {
        SETTINGS.set(Settings {
            linear,
            ..Default::default()
        });
        let fit =
            openburseg::presentation::live::view::View::classic((1280., 720.), 1., false).unwrap();
        assert_eq!(fit.extent(), (1029, 720));
        assert_eq!(fit.world(fit.offset), Some((0., 0.)));
        let picture = chain.apply(&pair, false);
        target.pass(None, || {
            draw_texture_ex(
                &picture,
                0.,
                0.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(4., 1.)),
                    ..Default::default()
                },
            )
        });
        let image = target.target.texture.get_texture_data();
        let expected = if linear {
            [0, 60, 180, 240]
        } else {
            [0, 0, 240, 240]
        };
        assert!(image
            .bytes
            .chunks_exact(4)
            .zip(expected)
            .all(|(p, e)| p[0] == e));
    }
    assert!(extent((4096, 200), 2).is_err());
    for (w, h) in [(1, 1), (19, 11), (515, 9)] {
        let data: Vec<[u8; 4]> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let v = if x == y || x == w - 1 || x == w / 2 {
                    247
                } else {
                    (((x / 3 + y / 2) % 4) * 39) as u8
                };
                [v, 255 - v, v / 3, 255]
            })
            .collect();
        let source = Texture2D::from_rgba8(w as u16, h as u16, data.as_flattened());
        for mode in (0..MODES.len()).chain((0..MODES.len()).rev()) {
            SETTINGS.set(Settings {
                mode,
                ..Default::default()
            });
            let output = chain.apply(&source, true);
            assert!(SETTINGS.get().warning.is_none());
            let size = if mode == 0 {
                (w as u32, h as u32)
            } else {
                extent((w as u32, h as u32), mode).unwrap()
            };
            assert_eq!((output.width() as u32, output.height() as u32), size);
            let result = chain.apply(&source, false).get_texture_data();
            for (i, pixel) in result.bytes.chunks_exact(4).enumerate() {
                let (x, y) = (i % size.0 as usize, i / size.0 as usize);
                assert!(
                    pixel == reference(&data, w, h, x, y, mode),
                    "effect {mode} x={x} y={y}"
                );
            }
        }
        SETTINGS.set(Settings {
            mode: usize::MAX,
            linear: true,
            ..Default::default()
        });
        chain.apply(&source, true);
        assert!(
            SETTINGS.get().warning.is_some()
                && SETTINGS.get().linear
                && SETTINGS.get().mode == usize::MAX
        );
    }
    // A fixed-size pause picture can run Scale3x while a wide battlefield
    // exceeds the target limit. Return to the same effect at a supported size.
    let oversized = Texture2D::from_rgba8(1400, 1, &vec![0; 1400 * 4]);
    let supported = Texture2D::from_rgba8(320, 224, &vec![0; 320 * 224 * 4]);
    SETTINGS.set(Settings {
        mode: 2,
        linear: true,
        ..Default::default()
    });
    assert_eq!(chain.apply(&supported, true).width(), 960.);
    for _ in 0..2 {
        assert_eq!(chain.apply(&oversized, true).width(), 1400.);
        assert!(SETTINGS.get().warning.is_some());
        assert!(SETTINGS.get().linear);
        assert_eq!(SETTINGS.get().mode, 2);
    }
    assert_eq!(chain.apply(&supported, true).width(), 960.);
    assert!(SETTINGS.get().warning.is_none());
    SETTINGS.set(Default::default());
    info!("audit effects exact, retention and fallback passed");
}
