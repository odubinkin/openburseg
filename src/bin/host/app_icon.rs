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
    if let Some(icon) = windows_icon::png().and_then(decode_png) {
        return Some(icon);
    }

    std::env::current_exe()
        .ok()
        .and_then(|executable| {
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
        .or_else(|| {
            let branding = Path::new(env!("CARGO_MANIFEST_DIR")).join("branding");
            load_png(&branding.join(FILE_NAME))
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
}
