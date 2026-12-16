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
