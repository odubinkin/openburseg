//! Native asset discovery and startup from a cartridge image.

use openburseg::{
    assets::{AssetError, GameAssets},
    native_storage,
};
use std::{
    env::consts::EXE_SUFFIX,
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Resolve an optional asset directory or cartridge argument and load the pack.
/// - `input` Explicit asset directory or ROM from the game command line.
/// Returns the loaded resources or an error from extraction or asset loading.
pub(super) fn load_assets(input: Option<&OsStr>) -> Result<GameAssets, AssetError> {
    let assets = match input.map(Path::new) {
        Some(rom) if native_storage::has_rom_extension(rom) && !rom.is_dir() => extract(rom)?,
        Some(directory) => directory.to_owned(),
        None => {
            let executable = native_storage::executable_directory().ok();
            match executable.as_deref().and_then(portable_assets) {
                Some(assets) => assets,
                None => user_assets()?,
            }
        }
    };
    GameAssets::load(assets)
}

/// Identify a portable pack in the executable directory.
/// - `executable_dir` Directory containing the game binary.
/// Returns the local assets directory if it contains an asset format marker.
fn portable_assets(executable_dir: &Path) -> Option<PathBuf> {
    let assets = executable_dir.join("assets");
    assets.join("asset-format.txt").is_file().then_some(assets)
}

/// Returns the per-user asset path or an error explaining what could not be resolved.
fn user_assets() -> Result<PathBuf, AssetError> {
    native_storage::assets_directory().map_err(|error| AssetError::invalid(error.to_string()))
}

/// Run the sibling extractor and resolve the pack it created.
/// - `rom` Cartridge file supplied to the game.
/// Returns the output path on success or a diagnostic on failure.
fn extract(rom: &Path) -> Result<PathBuf, AssetError> {
    let executable_dir = native_storage::executable_directory()
        .map_err(|error| AssetError::invalid(format!("cannot locate the extractor: {error}")))?;
    let extractor = executable_dir.join(format!("openburseg-extractor{EXE_SUFFIX}"));
    let assets = user_assets()?;
    let result = Command::new(&extractor)
        .arg(rom)
        .arg("-o")
        .arg(&assets)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| {
            AssetError::invalid(format!("cannot start {}: {error}", extractor.display()))
        })?;
    if !result.status.success() {
        let error = String::from_utf8_lossy(&result.stderr);
        return Err(AssetError::invalid(format!(
            "extraction of {} failed ({}): {}",
            rom.display(),
            result.status,
            error.trim()
        )));
    }
    print!("{}", String::from_utf8_lossy(&result.stdout));
    Ok(assets)
}

/// Explain a rejected image separately from installation or disk errors.
/// - `path` Image that failed to load.
/// Returns a short recovery message.
fn diagnostic(path: &Path) -> &'static str {
    use std::io::Read;
    let mut bytes = Vec::new();
    match std::fs::File::open(path).and_then(|file| file.take(1_048_577).read_to_end(&mut bytes)) {
        Err(_) => "Cannot read this file. Check its permissions.",
        Ok(_) if openburseg::assets::sha256_hex(&bytes) != openburseg::assets::ROM_SHA256 => {
            "Unsupported ROM. Try another file."
        }
        Ok(_) => "Check the extractor and the assets folder. See README.",
    }
}

/// Wait for a cartridge drop, keeping the instructions visible after errors.
/// - `input` Optional path supplied at startup.
/// Returns loaded resources or None when the player cancels.
pub(super) async fn prompt(input: Option<&OsStr>) -> Option<GameAssets> {
    use macroquad::prelude::*;
    let mut error = input.map(Path::new).filter(|p| !p.is_dir()).map(diagnostic);
    loop {
        draw_prompt(error);
        if is_key_pressed(KeyCode::Escape) {
            return None;
        }
        if let Some(path) = get_dropped_files().into_iter().find_map(|file| file.path) {
            draw_prompt(Some("Extracting game data..."));
            next_frame().await;
            match extract(&path).and_then(GameAssets::load) {
                Ok(assets) => return Some(assets),
                Err(e) => {
                    eprintln!("OpenBurseg: {e}");
                    error = Some(diagnostic(&path));
                }
            }
        }
        next_frame().await;
    }
}

/// Draw the first-run screen using only the built-in font.
/// - `message` Optional extraction status or diagnostic.
fn draw_prompt(message: Option<&str>) {
    use macroquad::prelude::*;
    let gold = Color::from_hex(0xffbd65);
    let muted = Color::from_hex(0xd0bcaa);
    let light = Color::from_hex(0xfff3df);
    let scale = (screen_width() / 760.).min(screen_height() / 480.);
    let x = (screen_width() - 680. * scale) / 2.;
    let y = (screen_height() - 412. * scale) / 2.;
    clear_background(Color::from_hex(0x120f10));
    draw_rectangle(x, y, 680. * scale, 412. * scale, Color::from_hex(0x251e1b));
    draw_rectangle(x, y, 680. * scale, 4. * scale, gold);
    draw_rectangle(
        x + 34. * scale,
        y + 277. * scale,
        612. * scale,
        scale,
        Color::from_hex(0x594535),
    );
    let lines = [
        ("O P E N B U R S E G", 46., 18, gold),
        ("Drop your ROM into this window", 100., 38, light),
        ("Dune II: The Battle for Arrakis (Europe)", 150., 25, light),
        (
            "Sega Mega Drive   /   Raw file   /   1,048,576 bytes",
            181.,
            20,
            muted,
        ),
        (
            "The game will extract the data and start automatically.",
            214.,
            20,
            muted,
        ),
        (
            message.unwrap_or_default(),
            254.,
            22,
            Color::from_hex(0xff917d),
        ),
        ("SHA-256", 308., 17, gold),
        (openburseg::assets::ROM_SHA256, 330., 17, light),
        ("SHA-1", 363., 17, gold),
        ("133cc86b43afe133fc9c9142b448340c17fa668e", 385., 17, light),
    ];
    // Populate the glyph atlas before drawing. Growing it mid-frame can
    // invalidate texture coordinates of text already queued for display.
    let lines = lines.map(|(text, top, size, color)| {
        let font_size = (size as f32 * scale).round().clamp(1., 96.) as u16;
        let width = measure_text(text, None, font_size, 1.).width;
        (text, top, font_size, color, width)
    });
    for (text, top, font_size, color, width) in lines {
        if text.is_empty() {
            continue;
        }
        draw_text_ex(
            text,
            x + 34. * scale,
            y + top * scale,
            TextParams {
                font_size,
                font_scale: (610. * scale / width).min(1.),
                color,
                ..Default::default()
            },
        );
    }
}
