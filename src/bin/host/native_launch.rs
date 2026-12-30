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

/// Open the platform file chooser on the window thread.
/// Returns the selected path or None if the player cancels.
fn pick_rom() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Select a game ROM")
        .add_filter("Mega Drive ROM", native_storage::ROM_EXTENSIONS)
        .add_filter("All files", &["*"])
        .pick_file()
}

/// Wait for a file selection or drop, keeping the instructions visible after errors.
/// - `input` Optional path supplied at startup.
/// Returns loaded resources or None when the player cancels.
pub(super) async fn prompt(input: Option<&OsStr>) -> Option<GameAssets> {
    use macroquad::prelude::*;
    let mut error = input.map(Path::new).filter(|p| !p.is_dir()).map(diagnostic);
    loop {
        let choose = draw_prompt(error, false);
        if is_key_pressed(KeyCode::Escape) {
            return None;
        }
        let dropped = get_dropped_files().into_iter().find_map(|file| file.path);
        let selected = dropped.or_else(|| {
            if choose || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                pick_rom()
            } else {
                None
            }
        });
        if let Some(path) = selected {
            draw_prompt(Some("Extracting game data..."), true);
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
/// - `busy` Whether a selected ROM is being extracted.
/// Returns true when the player clicks the file chooser.
fn draw_prompt(message: Option<&str>, busy: bool) -> bool {
    use macroquad::prelude::*;
    let gold = Color::from_hex(0xffbd65);
    let muted = Color::from_hex(0xd0bcaa);
    let light = Color::from_hex(0xfff3df);
    let panel = Color::from_hex(0x251e1b);
    let scale = (screen_width() / 720.).min(screen_height() / 460.).min(1.);
    let x = (screen_width() - 680. * scale) / 2.;
    let y = (screen_height() - 420. * scale) / 2.;
    clear_background(Color::from_hex(0x120f10));
    draw_rectangle(x, y, 680. * scale, 420. * scale, panel);
    draw_rectangle(x, y, 680. * scale, 4. * scale, gold);
    draw_rectangle(
        x + 34. * scale,
        y + 278. * scale,
        612. * scale,
        scale,
        Color::from_hex(0x594535),
    );
    let button = Rect::new(x + 34. * scale, y + 175. * scale, 156. * scale, 46. * scale);
    let hovered = !busy && button.contains(mouse_position().into());
    draw_rectangle(
        button.x,
        button.y,
        button.w,
        button.h,
        if hovered {
            Color::from_hex(0xffd899)
        } else {
            gold
        },
    );
    let heading = if message.is_some() && !busy {
        Color::from_hex(0xff917d)
    } else {
        light
    };
    let lines = [
        ("O P E N B U R S E G", 34., 42., 20, gold),
        (
            message.unwrap_or("Select a game ROM"),
            34.,
            86.,
            32,
            heading,
        ),
        (
            "Dune II: The Battle for Arrakis (Europe)",
            34.,
            124.,
            24,
            light,
        ),
        (
            "Sega Mega Drive   /   Raw file   /   1,048,576 bytes",
            34.,
            151.,
            24,
            muted,
        ),
        ("Choose ROM", 57., 205., 24, panel),
        ("or drop a ROM here", 210., 204., 24, muted),
        ("Game data is extracted locally.", 34., 254., 24, muted),
        ("SHA-256", 34., 307., 20, gold),
        (openburseg::assets::ROM_SHA256, 34., 330., 21, light),
        ("MD5", 34., 368., 20, gold),
        ("a0797d35cfb48d68ebb8b977d057ba3e", 34., 391., 21, light),
    ];
    // Populate the glyph atlas before drawing. Growing it mid-frame can
    // invalidate texture coordinates of text already queued for display.
    let dpi = screen_dpi_scale();
    let snap = |value: f32| (value * dpi).round() / dpi;
    let lines = lines.map(|(text, left, top, size, color)| {
        let font_size = (size as f32 * scale).round().clamp(1., 96.) as u16;
        let width = measure_text(text, None, font_size, 1.).width;
        // ProggyClean is monospaced. Snap each advance to a physical pixel
        // so later glyphs stay as sharp as the first one.
        let advance = width / text.len() as f32;
        let aspect = (snap(advance) / advance).min(610. * scale / width);
        (text, left, top, font_size, color, aspect)
    });
    for (text, left, top, font_size, color, aspect) in lines {
        draw_text_ex(
            text,
            snap(x + left * scale),
            snap(y + top * scale),
            TextParams {
                font_size,
                font_scale_aspect: aspect,
                color,
                ..Default::default()
            },
        );
    }
    hovered && is_mouse_button_pressed(MouseButton::Left)
}
