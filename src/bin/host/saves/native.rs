use openburseg::save::MAX_BYTES;
use std::{
    env, fs,
    io::{Read, Write},
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

fn directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let root = env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    #[cfg(target_os = "macos")]
    let root = PathBuf::from(env::var_os("HOME")?).join("Library/Application Support");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let root = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/share")))?;
    Some(root.join("OpenBurseg/saves"))
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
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
pub fn read(id: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(directory()?.join(format!("{id}.obs")))
        .ok()?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}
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
