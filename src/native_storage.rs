//! Desktop paths shared by game startup, saves, and the extractor.

use std::{
    env, io,
    path::{Path, PathBuf},
};

/// Extensions used for local Mega Drive / Genesis cartridge images.
pub const ROM_EXTENSIONS: &[&str] = &["md", "gen", "bin", "smd", "rom", "mdx"];

/// Check whether a filename has a recognized cartridge image extension.
/// - `path` Candidate filename.
/// Returns whether the extension matches, ignoring ASCII case.
pub fn has_rom_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ROM_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
}

/// Returns the directory containing the current executable.
pub fn executable_directory() -> io::Result<PathBuf> {
    let mut path = env::current_exe()?;
    if path.pop() {
        Ok(path)
    } else {
        Err(io::Error::other("cannot find the executable directory"))
    }
}

/// Returns the per-user OpenBurseg directory for saves and extracted assets.
pub fn data_directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let root = PathBuf::from(env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty())?);
    #[cfg(target_os = "macos")]
    let root = PathBuf::from(env::var_os("HOME").filter(|value| !value.is_empty())?)
        .join("Library/Application Support");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let root = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            let home = env::var_os("HOME").filter(|value| !value.is_empty())?;
            Some(PathBuf::from(home).join(".local/share"))
        })?;
    Some(root.join("OpenBurseg"))
}

/// Returns the default destination for the asset extractor.
pub fn assets_directory() -> io::Result<PathBuf> {
    data_directory()
        .map(|root| root.join("assets"))
        .ok_or_else(|| io::Error::other("cannot find the OpenBurseg user data directory"))
}
