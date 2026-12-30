//! Offline extraction from the verified cartridge.
use crate::{
    cartridge::{sha256_hex, Cartridge},
    emc::EmcModule,
    missions::Mission,
    resources,
};
use openburseg::{
    assets::{self, AssetError, AssetSource, GameAssets, FORMAT},
    resources::{EmcScript, Ini, Scenario},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

mod audio;
mod battlefield;
mod campaign;
mod gameplay;
mod presentation;
mod production;
mod screens;
mod tutorial;
/// Type alias for the result used by asset export.
type Result<T> = std::result::Result<T, String>;
/// Obtain the err for the asset export.
///
/// - `e` The source error to convert or report.
///
/// Returns the err.
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// The files used by the asset export module.
#[derive(Default)]
struct Files {
    /// The entries stored for this files.
    entries: BTreeMap<String, Vec<u8>>,
}
impl Files {
    /// Obtain the add for the files.
    ///
    /// - `name` The resource or item name to look up.
    /// - `data` The data to process.
    /// - `source` The source record or origin of the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    fn add(
        &mut self,
        name: impl Into<String>,
        data: Vec<u8>,
        source: impl Into<String>,
    ) -> Result<()> {
        let name = name.into();
        if data.is_empty() || data.len() > openburseg::assets::MAX_ASSET_BYTES {
            return Err(format!("invalid asset length: {name} ({})", source.into()));
        }
        if self.entries.insert(name.clone(), data).is_some() {
            return Err(format!(
                "duplicate extracted asset: {name} ({})",
                source.into()
            ));
        }
        Ok(())
    }
    /// Obtain the manifest for the files.
    ///
    /// Returns the manifest.
    fn manifest(&self) -> String {
        let mut out = String::from("asset\tbytes\tsha256\n");
        for (name, data) in &self.entries {
            out.push_str(&format!("{name}\t{}\t{}\n", data.len(), sha256_hex(data)));
        }
        out
    }
}

/// Decode a browser-selected cartridge directly into the running game.
/// - `bytes` Raw cartridge image from the browser.
/// Returns validated game resources or a decoding error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn load_rom(bytes: Vec<u8>) -> Result<GameAssets> {
    let rom = Cartridge::from_bytes(bytes).map_err(err)?;
    let files = build(&rom)?;
    GameAssets::load_from(&AssetSelection {
        files: &files,
        used: RefCell::default(),
    })
    .map_err(err)
}

/// The eager engine loader defines the required set for both desktop and web.
struct AssetSelection<'a> {
    /// The files stored for this asset selection.
    files: &'a Files,
    /// The used stored for this asset selection.
    used: RefCell<BTreeSet<String>>,
}
impl AssetSource for AssetSelection<'_> {
    /// Obtain the resource for the asset selection.
    ///
    /// - `name` The resource or item name to look up.
    ///
    /// Returns the resource.
    fn resource(&self, name: &str) -> assets::Result<Vec<u8>> {
        if name == "asset-format.txt" {
            return Ok(FORMAT.as_bytes().to_vec());
        }
        let data =
            self.files.entries.get(name).ok_or_else(|| {
                AssetError::invalid(format!("missing extracted resource: {name}"))
            })?;
        self.used.borrow_mut().insert(name.to_owned());
        Ok(data.clone())
    }
}
/// Details of the export report from this operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportReport {
    /// The loaded game assets and tables used for this operation.
    pub assets: usize,
    /// The byte sequence to read, copy, or interpret.
    pub bytes: usize,
}
/// Obtain the build for the asset export.
///
/// - `rom` The cartridge image from which to read.
///
/// Returns the resulting `Files`, or an error if the operation cannot complete.
fn build(rom: &Cartridge) -> Result<Files> {
    if rom.sha256() != assets::ROM_SHA256 {
        return Err("unsupported cartridge revision for asset extraction".into());
    }
    let mut files = Files::default();
    let dir = resources::directory(rom).map_err(err)?;
    if dir.len() != 37 {
        return Err("unexpected resource directory size".into());
    }
    for item in dir {
        let start = item.data_offset;
        let (folder, data, end) = if item.name.starts_with("SCEN") && item.name.ends_with(".INI") {
            let mission = Mission::from_resource(rom, &item).map_err(err)?;
            let raw = mission.raw_bytes().map_err(err)?;
            let parsed = Scenario::decode(&raw).map_err(err)?;
            if parsed.encode().map_err(err)? != raw
                || parsed.records.len() != mission.body_records().map_err(err)?.len()
            {
                return Err(format!("scenario round-trip mismatch: {}", item.name));
            }
            ("scenarios", raw, mission.end)
        } else if item.name.ends_with(".EMC") {
            let module = EmcModule::from_resource(rom, &item).map_err(err)?;
            let data = rom.slice(start, module.end - start).map_err(err)?.to_vec();
            let parsed = EmcScript::decode(&data).map_err(err)?;
            if parsed.order != module.order || parsed.bytecode != module.bytecode {
                return Err(format!("EMC round-trip mismatch: {}", item.name));
            }
            ("scripts", data, module.end)
        } else if openburseg::assets::CONFIG_NAMES.contains(&item.name.as_str()) {
            let payload = resources::bounded_payload(rom, &item).map_err(err)?;
            let end = payload
                .iter()
                .position(|&v| v == 0)
                .ok_or_else(|| format!("unterminated config: {}", item.name))?;
            if payload[end..].iter().any(|&v| v != 0) {
                return Err(format!(
                    "unexpected data after INI terminator: {}",
                    item.name
                ));
            }
            let data = payload[..end].to_vec();
            Ini::decode(&data).map_err(err)?;
            ("config", data, start + end)
        } else {
            return Err(format!("unknown resource type: {}", item.name));
        };
        files.add(
            format!("{folder}/{}", item.name),
            data,
            format!("source data {start:06X}..{end:06X}"),
        )?;
    }
    tutorial::extract(rom, &mut files)?;
    production::extract(rom, &mut files)?;
    audio::extract(rom, &mut files)?;
    battlefield::extract(rom, &mut files)?;
    screens::extract(rom, &mut files)?;
    campaign::extract(rom, &mut files)?;
    gameplay::extract(rom, &mut files)?;
    presentation::extract(rom, &mut files)?;
    Ok(files)
}

/// Write the pack.
///
/// - `files` The files used by this operation.
/// - `staging` The staging used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn write_pack(files: &Files, staging: &Path) -> Result<()> {
    for (name, data) in &files.entries {
        let path = staging.join(name);
        fs::create_dir_all(path.parent().unwrap()).map_err(err)?;
        fs::write(&path, data).map_err(err)?;
    }
    fs::write(staging.join("asset-manifest.tsv"), files.manifest()).map_err(err)?;
    fs::write(staging.join("asset-format.txt"), FORMAT).map_err(err)?;
    Ok(())
}

/// Obtain the staging directory for the asset export.
///
/// - `parent` The parent used by this operation.
///
/// Returns the staging directory.
fn staging_directory(parent: &Path) -> io::Result<PathBuf> {
    /// Next ID used by staging directory.
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    loop {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let staging = parent.join(format!(".openburseg-extract-{}-{id}", std::process::id()));
        match fs::create_dir(&staging) {
            Ok(()) => return Ok(staging),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

/// Obtain the publish for the asset export.
///
/// - `staging` The staging used by this operation.
/// - `output` Destination that receives the result.
///
/// Returns the publish.
fn publish(staging: &Path, output: &Path) -> io::Result<()> {
    // Windows cannot rename over an empty directory. remove_dir refuses
    // to remove a filled directory, including one another extractor created.
    #[cfg(windows)]
    match fs::remove_dir(output) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::rename(staging, output)
}

/// Validate before exposing the pack, and never overwrite a populated directory.
///
/// - `rom` The cartridge image from which to read.
/// - `output` Destination that receives the result.
///
/// Returns the resulting `ExportReport`, or an error if the operation cannot complete.
pub(crate) fn export_assets(rom: &Cartridge, output: impl AsRef<Path>) -> Result<ExportReport> {
    let output = output.as_ref();
    let parent = output
        .parent()
        .filter(|_| output.file_name().is_some())
        .ok_or_else(|| format!("invalid asset directory: {}", output.display()))?;
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    match fs::symlink_metadata(output) {
        Ok(meta) if meta.is_dir() && fs::read_dir(output).map_err(err)?.next().is_none() => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Ok(_) => {
            return Err(format!(
                "asset directory must be empty: {}",
                output.display()
            ))
        }
        Err(error) => return Err(err(error)),
    }

    let mut files = build(rom)?;
    let selection = AssetSelection {
        files: &files,
        used: RefCell::default(),
    };
    GameAssets::load_from(&selection)
        .map_err(|error| format!("extracted asset validation failed: {error}"))?;
    let used = selection.used.into_inner();
    files.entries.retain(|name, _| used.contains(name));

    fs::create_dir_all(parent).map_err(err)?;
    let staging = staging_directory(parent).map_err(err)?;
    let result = write_pack(&files, &staging).and_then(|()| publish(&staging, output).map_err(err));
    if let Err(error) = result {
        let _ = fs::remove_dir_all(staging);
        return Err(format!("cannot publish {}: {error}", output.display()));
    }

    Ok(ExportReport {
        assets: files.entries.len(),
        bytes: files.entries.values().map(Vec::len).sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn publishes_complete_packs_to_new_or_empty_destinations() {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target");
        fs::create_dir_all(&target).unwrap();
        let scratch = Scratch(staging_directory(&target).unwrap());
        let mut files = Files::default();
        files
            .add("nested/item.bin", b"abc".to_vec(), "fixture")
            .unwrap();
        let manifest = concat!(
            "asset\tbytes\tsha256\n",
            "nested/item.bin\t3\tba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\n",
        );

        for (name, exists) in [("new", false), ("empty", true)] {
            let staging = staging_directory(&scratch.0).unwrap();
            let destination = scratch.0.join(name);
            if exists {
                fs::create_dir(&destination).unwrap();
            }
            write_pack(&files, &staging).unwrap();
            assert!(!destination.join("nested/item.bin").exists());
            publish(&staging, &destination).unwrap();
            assert!(!staging.exists());
            assert_eq!(
                fs::read(destination.join("nested/item.bin")).unwrap(),
                b"abc"
            );
            assert_eq!(
                fs::read_to_string(destination.join("asset-format.txt")).unwrap(),
                FORMAT
            );
            assert_eq!(
                fs::read_to_string(destination.join("asset-manifest.tsv")).unwrap(),
                manifest
            );
        }
    }
}
