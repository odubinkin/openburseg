//! Load the optional OpenBurseg desktop application icon.

use macroquad::{
    miniquad::conf::Icon,
    prelude::{Image, ImageFormat},
};
use std::path::Path;

#[cfg(target_os = "windows")]
#[path = "windows_icon.rs"]
mod windows_icon;

/// Filename shared by packaged and source-checkout builds.
const FILE_NAME: &str = "openburseg-icon.png";

/// Width and height of the source asset in pixels.
const SIDE: usize = 64;

/// Find the PNG in the installed package or in the source checkout.
/// Returns the platform icon sizes when an asset can be loaded.
pub(crate) fn load() -> Option<Icon> {
    #[cfg(target_os = "windows")]
    let embedded = windows_icon::icon();
    #[cfg(not(target_os = "windows"))]
    let embedded = None;
    choose(embedded, packaged, || {
        let branding = Path::new(env!("CARGO_MANIFEST_DIR")).join("branding");
        load_png(&branding.join(FILE_NAME))
    })
}

/// Select the first decodable icon, reading fallback files lazily.
/// - `embedded` Executable resource, if available.
/// - `package` Installed icon lookup.
/// - `source` Checkout icon lookup.
/// Returns the first usable icon.
fn choose(
    embedded: Option<Icon>,
    package: impl FnOnce() -> Option<Icon>,
    source: impl FnOnce() -> Option<Icon>,
) -> Option<Icon> {
    embedded.or_else(package).or_else(source)
}

/// Returns the sidecar or platform package icon when available.
fn packaged() -> Option<Icon> {
    std::env::current_exe().ok().and_then(|executable| {
        load_png(&executable.with_file_name(FILE_NAME)).or_else(|| {
            let prefix = executable.parent()?.parent()?;
            #[cfg(target_os = "macos")]
            return load_png(&prefix.join("Resources").join(FILE_NAME));
            #[cfg(target_os = "linux")]
            return load_png(&prefix.join("share/icons/hicolor/64x64/apps/openburseg.png"));
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            {
                let _ = prefix;
                None
            }
        })
    })
}

/// Decode the square PNG and sample it at the three native icon sizes.
/// - `path` Location of the optional PNG.
/// Returns the icon, or none if the file is missing, invalid, or incorrectly sized.
fn load_png(path: &Path) -> Option<Icon> {
    let encoded = std::fs::read(path).ok()?;
    decode_png(&encoded)
}

/// Convert the packaged PNG into the three native window icon sizes.
/// - `encoded` Bytes of the original 64 by 64 PNG.
/// Returns the supported icon sizes, or none for an invalid image.
fn decode_png(encoded: &[u8]) -> Option<Icon> {
    let image = Image::from_file_with_format(encoded, Some(ImageFormat::Png)).ok()?;
    if usize::from(image.width) != SIDE || usize::from(image.height) != SIDE {
        return None;
    }
    Some(Icon {
        small: rgba(&image, 16),
        medium: rgba(&image, 32),
        big: rgba(&image, SIDE),
    })
}

/// Sample the center of each destination pixel to keep the pixel art sharp.
/// - `image` Decoded 64 by 64 pixel source.
/// - `side` Width and height of the destination.
/// Returns the row-major RGBA pixels.
fn rgba<const BYTES: usize>(image: &Image, side: usize) -> [u8; BYTES] {
    let step = SIDE / side;
    let mut pixels = [0; BYTES];
    for (index, pixel) in pixels.chunks_exact_mut(4).enumerate() {
        let row = index / side * step + step / 2;
        let column = index % side * step + step / 2;
        let offset = (row * SIDE + column) * 4;
        pixel.copy_from_slice(&image.bytes[offset..offset + 4]);
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_invalid_icon_files_are_optional() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(load_png(&root.join("branding/missing-openburseg-icon.png")).is_none());
        assert!(load_png(&root.join("Cargo.toml")).is_none());
    }

    // Authored gradient. Coordinates identify every sampled source pixel.
    fn gradient(tag: u8) -> Vec<u8> {
        use flate2::{write::ZlibEncoder, Compression};
        use std::io::Write;

        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut chunk = |kind: &[u8; 4], data: &[u8]| {
            png.extend_from_slice(&(data.len() as u32).to_be_bytes());
            let start = png.len();
            png.extend_from_slice(kind);
            png.extend_from_slice(data);
            let crc = crc32fast::hash(&png[start..]);
            png.extend_from_slice(&crc.to_be_bytes());
        };
        chunk(b"IHDR", &[0, 0, 0, 64, 0, 0, 0, 64, 8, 6, 0, 0, 0]);
        let mut encoded = ZlibEncoder::new(Vec::new(), Compression::fast());
        for y in 0..64 {
            encoded.write_all(&[0]).unwrap();
            for x in 0..64 {
                encoded.write_all(&[x, y, tag, 255]).unwrap();
            }
        }
        chunk(b"IDAT", &encoded.finish().unwrap());
        chunk(b"IEND", &[]);
        png
    }

    #[test]
    fn gradient_centers_at_all_icon_sizes() {
        let bytes = gradient(37);
        assert!(decode_png(&[]).is_none());
        assert!(decode_png(&bytes[..20]).is_none());
        let icon = decode_png(&bytes).unwrap();
        for (side, pixels) in [
            (16, &icon.small[..]),
            (32, &icon.medium[..]),
            (64, &icon.big[..]),
        ] {
            for (i, pixel) in pixels.chunks_exact(4).enumerate() {
                let center = |v: usize| ((2 * v + 1) * 32 / side) as u8;
                assert_eq!(pixel, [center(i % side), center(i / side), 37, 255]);
            }
        }
    }

    #[test]
    fn decoded_resource_precedes_package_then_checkout() {
        let package = || decode_png(&gradient(2));
        let source = || decode_png(&gradient(3));
        let icon = choose(decode_png(&gradient(1)), || panic!(), || panic!()).unwrap();
        assert_eq!(icon.big[2], 1);
        assert_eq!(
            choose(decode_png(&[]), package, source).unwrap().small[2],
            2
        );
        assert_eq!(
            choose(None, || decode_png(b"bad"), source).unwrap().medium[2],
            3
        );
    }
}
