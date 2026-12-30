//! Versioned filesystem asset contract. No extraction or fallback path.
use crate::{
    audio::AudioAssets,
    battlefield::BattlefieldAssets,
    catalog::{panel::ProductionAssets, TypeCatalog},
    emc::{Module, Program},
    mission::TeamTags,
    resources::{EmcScript, Ini, Scenario},
    screens::ScreenAssets,
    tutorial::TutorialAssets,
    world::{geometry::Geometry, rules::WorldRules},
};
use std::{borrow::Cow, collections::BTreeMap, fmt, fs::File, io::Read, path::Path};

pub mod bundle;
mod digest;
pub use digest::sha256_hex;

/// Supported raw European cartridge image.
pub const ROM_SHA256: &str = "31979d1d9a5d6fe5c9ae95f3cfc1dd6f9f51e9e075268bb8a9f9ca57da847547";

/// Format used by assets.
pub const FORMAT: &str = "DUNE2-ASSETS 8\n";
/// Max asset bytes used by assets.
pub const MAX_ASSET_BYTES: usize = 1 << 20;
/// Config names used by assets.
pub const CONFIG_NAMES: [&str; 6] = [
    "HOUSE.INI",
    "PROFILE.INI",
    "REGION.INI",
    "REGIONA.INI",
    "REGIONH.INI",
    "REGIONO.INI",
];
/// Script names used by assets.
pub const SCRIPT_NAMES: [&str; 4] = ["BUILD.EMC", "PLAYER.EMC", "TEAM.EMC", "UNIT.EMC"];

/// Details of the asset error from this operation.
#[derive(Debug)]
pub struct AssetError(String);
impl AssetError {
    /// Obtain the invalid for the asset error.
    ///
    /// - `message` The message used by this operation.
    ///
    /// Returns the constructed asset error.
    pub fn invalid(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    /// Explain how to supply a missing game resource.
    ///
    /// - `name` File path or bundle entry that could not be found.
    ///
    /// Returns an error with the resource name and extraction instructions.
    fn missing(name: impl fmt::Display) -> Self {
        Self(format!(
            "missing asset: {name}. Run openburseg-extractor with your local ROM and a new or empty output directory."
        ))
    }
}
impl fmt::Display for AssetError {
    /// Write the display representation to the supplied formatter.
    ///
    /// - `f` The formatter receiving the display text.
    ///
    /// Returns the formatter result, including any write error.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for AssetError {}
/// Type alias for the result used by assets.
pub type Result<T> = std::result::Result<T, AssetError>;

/// Read an individual named resource. Implementations may use the filesystem,
/// downloaded bytes, or any other storage; gameplay never needs to know which.
/// Browser hosts can fetch asynchronously before supplying a MemoryAssets store.
pub trait AssetSource {
    /// Obtain the resource for the asset source.
    ///
    /// - `relative` The relative used by this operation.
    ///
    /// Returns the resulting byte buffer, or an error if the operation cannot complete.
    fn resource(&self, relative: &str) -> Result<Vec<u8>>;

    /// Read a resource with borrowed storage when available.
    ///
    /// - `relative` The asset name relative to the source root.
    ///
    /// Returns the resource bytes or a source error.
    fn resource_bytes(&self, relative: &str) -> Result<Cow<'_, [u8]>> {
        self.resource(relative).map(Cow::Owned)
    }
}

/// A filesystem adapter for desktop builds and offline extraction tests.
pub struct FileAssets<'a>(pub &'a Path);
impl AssetSource for FileAssets<'_> {
    /// Obtain the resource for the file assets.
    ///
    /// - `relative` The relative used by this operation.
    ///
    /// Returns the resulting byte buffer, or an error if the operation cannot complete.
    fn resource(&self, relative: &str) -> Result<Vec<u8>> {
        validate_path(relative)?;
        let path = self.0.join(relative);
        let err = |e: std::io::Error| AssetError::invalid(format!("{}: {e}", path.display()));
        let file = File::open(&path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => AssetError::missing(path.display()),
            _ => err(e),
        })?;
        let mut data = Vec::new();
        file.take((MAX_ASSET_BYTES + 1) as u64)
            .read_to_end(&mut data)
            .map_err(err)?;
        validate_size(relative, &data)?;
        Ok(data)
    }
}

/// The same typed loaders can run on a browser without filesystem calls.
#[derive(Debug, Default)]
pub struct MemoryAssets {
    /// The files stored for this memory assets.
    files: BTreeMap<String, Vec<u8>>,
}
impl MemoryAssets {
    /// Insert the memory assets.
    ///
    /// - `relative` The relative used by this operation.
    /// - `bytes` The byte sequence to read, copy, or interpret.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn insert(&mut self, relative: String, bytes: Vec<u8>) -> Result<()> {
        validate_path(&relative)?;
        validate_size(&relative, &bytes)?;
        if self.files.contains_key(&relative) {
            return Err(AssetError::invalid(format!("duplicate asset: {relative}")));
        }
        self.files.insert(relative, bytes);
        Ok(())
    }
}
impl AssetSource for MemoryAssets {
    /// Obtain the resource for the memory assets.
    ///
    /// - `relative` The relative used by this operation.
    ///
    /// Returns the resulting byte buffer, or an error if the operation cannot complete.
    fn resource(&self, relative: &str) -> Result<Vec<u8>> {
        self.resource_bytes(relative).map(Cow::into_owned)
    }

    /// Read directly from the bundle's in-memory storage.
    ///
    /// - `relative` The asset name relative to the source root.
    ///
    /// Returns a borrowed asset slice or a source error.
    fn resource_bytes(&self, relative: &str) -> Result<Cow<'_, [u8]>> {
        validate_path(relative)?;
        self.files
            .get(relative)
            .map(|bytes| Cow::Borrowed(bytes.as_slice()))
            .ok_or_else(|| AssetError::missing(relative))
    }
}
/// Validate the path.
///
/// - `relative` The relative used by this operation.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn validate_path(relative: &str) -> Result<()> {
    if relative.is_empty()
        || relative.contains(['\\', ':', '\0'])
        || relative
            .split('/')
            .any(|part| matches!(part, "" | "." | ".."))
    {
        return Err(AssetError::invalid(format!(
            "invalid resource path: {relative}"
        )));
    }
    Ok(())
}
/// Validate the size.
///
/// - `relative` The relative used by this operation.
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn validate_size(relative: &str, bytes: &[u8]) -> Result<()> {
    if bytes.len() > MAX_ASSET_BYTES {
        return Err(AssetError::invalid(format!(
            "asset exceeds size limit: {relative}"
        )));
    }
    Ok(())
}

/// Validate even custom sources; no paths are read from scripts.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `relative` The relative used by this operation.
///
/// Returns the result of the read operation or its error.
pub(crate) fn read<'a>(root: &'a dyn AssetSource, relative: &str) -> Result<Cow<'a, [u8]>> {
    validate_path(relative)?;
    let data = root.resource_bytes(relative)?;
    validate_size(relative, &data)?;
    Ok(data)
}

/// Obtain the text for the assets.
///
/// - `root` The root of the asset bundle or filesystem operation.
/// - `relative` The relative used by this operation.
///
/// Returns the resulting text, or an error if the operation cannot complete.
pub(crate) fn text(root: &dyn AssetSource, relative: &str) -> Result<String> {
    String::from_utf8(read(root, relative)?.into_owned())
        .map_err(|_| AssetError::invalid(format!("invalid UTF-8: {relative}")))
}
/// Obtain the scenario name for the assets.
///
/// - `house` The house selected for this operation.
/// - `stage` The campaign mission number.
///
/// Returns the resulting text, or an error if the operation cannot complete.
pub fn scenario_name(house: char, stage: u8) -> Result<String> {
    if !matches!(house, 'A' | 'H' | 'O') || !(1..=9).contains(&stage) {
        return Err(AssetError::invalid("unknown campaign scenario"));
    }
    Ok(format!("SCEN{house}{stage:03}.INI"))
}

/// Loaded game resources used by this subsystem.
#[derive(Debug)]
pub struct GameAssets {
    /// The scenarios stored for this game assets.
    pub scenarios: BTreeMap<String, Scenario>,
    /// Ordered action and movement tags for scenario team records.
    pub team_tags: TeamTags,
    /// The scripts stored for this game assets.
    pub scripts: BTreeMap<String, EmcScript>,
    /// The programs stored for this game assets.
    pub programs: BTreeMap<Module, Program>,
    /// The configs stored for this game assets.
    pub configs: BTreeMap<String, Ini>,
    /// The tutorial stored for this game assets.
    pub tutorial: TutorialAssets,
    /// The catalog of field and structure types.
    pub catalog: TypeCatalog,
    /// The world rules stored for this game assets.
    pub world_rules: WorldRules,
    /// The geometry stored for this game assets.
    pub geometry: Geometry,
    /// The production stored for this game assets.
    pub production: ProductionAssets,
    /// The audio stored for this game assets.
    pub audio: AudioAssets,
    /// The terrain and battlefield art resources.
    pub battlefield: BattlefieldAssets,
    /// The screens stored for this game assets.
    pub screens: ScreenAssets,
    /// The campaign stored for this game assets.
    pub campaign: crate::campaign::CampaignAssets,
    /// The live stored for this game assets.
    pub live: crate::presentation::live::LiveAssets,
    /// The radar stored for this game assets.
    pub radar: crate::world::radar::RadarAssets,
}
impl GameAssets {
    /// All resources are decoded/validated before being published.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the game assets on success, or the error that prevented it from being created.
    pub fn load(root: impl AsRef<Path>) -> Result<Self> {
        Self::load_from(&FileAssets(root.as_ref()))
    }
    /// Load the from.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the game assets on success, or the error that prevented it from being created.
    pub fn load_from(root: &dyn AssetSource) -> Result<Self> {
        if text(root, "asset-format.txt")? != FORMAT {
            return Err(AssetError::invalid("unsupported asset format"));
        }
        let mut scenarios = BTreeMap::new();
        let mut scripts = BTreeMap::new();
        let mut programs = BTreeMap::new();
        let mut configs = BTreeMap::new();
        for h in ['A', 'H', 'O'] {
            for stage in 1..=9 {
                let name = scenario_name(h, stage)?;
                let bytes = read(root, &format!("scenarios/{name}"))?;
                scenarios.insert(name, Scenario::decode(&bytes)?);
            }
        }
        for name in SCRIPT_NAMES {
            let bytes = read(root, &format!("scripts/{name}"))?;
            let script = EmcScript::decode(&bytes)?;
            let module =
                Module::from_name(name).ok_or_else(|| AssetError::invalid("unknown EMC module"))?;
            programs.insert(
                module,
                Program::decode(module, &script)
                    .map_err(|e| AssetError::invalid(format!("{name}: {e}")))?,
            );
            scripts.insert(name.to_owned(), script);
        }
        for name in CONFIG_NAMES {
            let bytes = read(root, &format!("config/{name}"))?;
            configs.insert(name.to_owned(), Ini::decode(&bytes)?);
        }
        let tutorial = TutorialAssets::load(root)?;
        Ok(Self {
            scenarios,
            team_tags: TeamTags::load(root)?,
            scripts,
            programs,
            configs,
            tutorial,
            catalog: TypeCatalog::load_from(root)?,
            world_rules: WorldRules::load(root)?,
            geometry: Geometry::load(root)?,
            production: ProductionAssets::load_from(root)?,
            audio: AudioAssets::load_from(root)?,
            battlefield: BattlefieldAssets::load_from(root)?,
            screens: ScreenAssets::load_from(root)?,
            campaign: crate::campaign::CampaignAssets::load(root)?,
            live: crate::presentation::live::LiveAssets::load(root)?,
            radar: crate::world::radar::RadarAssets::load(root)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_loaders_borrow_resource_bytes_but_owned_reads_remain_independent() {
        let mut source = MemoryAssets::default();
        let data = vec![7, 31, 209, 76];
        let allocation = data.as_ptr();
        source.insert("test/chunk.bin".into(), data).unwrap();

        let borrowed = read(&source, "test/chunk.bin").unwrap();
        assert!(matches!(borrowed, Cow::Borrowed(_)));
        assert_eq!(borrowed.as_ptr(), allocation);
        let mut owned = source.resource("test/chunk.bin").unwrap();
        owned[0] = 55;
        assert_eq!(borrowed.as_ref(), [7, 31, 209, 76]);
        assert!(read(&source, "../test/chunk.bin").is_err());
        assert!(read(&source, "test/missing.bin").is_err());
    }

    #[test]
    fn filesystem_assets_reject_directories_and_report_missing_resources() {
        let root = FileAssets(Path::new(env!("CARGO_MANIFEST_DIR")));
        let directory_error = root.resource("src").unwrap_err().to_string();
        assert!(directory_error.contains("src"));
        assert!(!directory_error.starts_with("missing asset: "));

        let missing = "test-fixtures/absent-file.dat";
        let missing_error = root.resource(missing).unwrap_err().to_string();
        assert!(missing_error.contains(missing));
        assert!(missing_error.contains("openburseg-extractor"));

        #[cfg(unix)]
        {
            let invalid = "not-a-filesystem-entry".repeat(30);
            let error = root.resource(&invalid).unwrap_err().to_string();
            assert!(error.contains(&invalid));
            assert!(!error.contains("openburseg-extractor"));
        }

        let manifest = root.resource("Cargo.toml").unwrap();
        assert!(manifest.starts_with(b"[package]"));
        assert!(matches!(read(&root, "Cargo.toml").unwrap(), Cow::Owned(_)));
    }
}
