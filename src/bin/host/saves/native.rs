//! Platform storage for local mission saves.
use openburseg::{native_storage, save::MAX_BYTES};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

/// Returns the platform-specific per-user save directory.
fn directory() -> Option<PathBuf> {
    native_storage::data_directory().map(|root| root.join("saves"))
}
/// Returns milliseconds since the Unix epoch.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
/// Returns the timestamps found in storage.
pub fn ids() -> Vec<u64> {
    directory()
        .and_then(|dir| fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            entry
                .ok()?
                .file_name()
                .to_str()?
                .strip_suffix(".obs")?
                .parse()
                .ok()
        })
        .collect()
}
/// Read one bounded save record.
/// - `id` Creation timestamp in milliseconds.
/// Returns the saved bytes when readable.
pub fn read(id: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(directory()?.join(format!("{id}.obs")))
        .ok()?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}
/// Write a new save without replacing an existing record.
/// - `bytes` Complete encoded record.
/// - `id` Creation timestamp in milliseconds.
/// Returns whether storage succeeded.
pub fn write(id: u64, bytes: &[u8]) -> bool {
    let Some(dir) = directory() else { return false };
    if fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let path = dir.join(format!("{id}.obs"));
    let Ok(mut file) = fs::File::create_new(&path) else {
        return false;
    };
    if file.write_all(bytes).and_then(|_| file.sync_all()).is_err() {
        drop(file);
        let _ = fs::remove_file(path);
        return false;
    }
    true
}
