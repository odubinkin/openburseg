use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const EXTRACTOR: &str = env!("CARGO_BIN_EXE_openburseg-extractor");
const ROM_BYTES: usize = 1 << 20;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("extractor-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn help_succeeds_and_missing_or_excess_arguments_fail() {
    let help = Command::new(EXTRACTOR).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage: openburseg-extractor"));

    for args in [&[][..], &["rom.md", "output", "extra"][..]] {
        let result = Command::new(EXTRACTOR).args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("Usage: openburseg-extractor"));
    }
}

#[test]
fn bad_roms_leave_no_output_or_staging_directory() {
    let scratch = Scratch::new("bad-roms");
    let input = scratch.0.join("input.md");
    let output = scratch.0.join("output");
    let mut unsupported = vec![0; ROM_BYTES];
    unsupported[0x100..0x104].copy_from_slice(b"SEGA");
    let cases = [
        (vec![0; ROM_BYTES - 1], "expected a 1 MiB"),
        (vec![0; ROM_BYTES + 1], "expected a 1 MiB"),
        (vec![0; ROM_BYTES], "missing SEGA header signature"),
        (unsupported, "unsupported cartridge revision"),
    ];
    for (bytes, message) in cases {
        fs::write(&input, bytes).unwrap();
        let result = Command::new(EXTRACTOR)
            .arg(&input)
            .arg(&output)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.contains(message), "{stderr}");
        assert!(!output.exists());
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 1);
    }
}

#[test]
fn reports_a_missing_input_without_creating_output() {
    let scratch = Scratch::new("missing-rom");
    let input = scratch.0.join("missing.md");
    let output = scratch.0.join("output");
    let expected_error = fs::File::open(&input).unwrap_err();
    let result = Command::new(EXTRACTOR)
        .arg(input)
        .arg(output)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert_eq!(
        String::from_utf8(result.stderr).unwrap().trim_end(),
        expected_error.to_string()
    );
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);
}

#[test]
fn rejects_populated_directories_and_files_without_modifying_them() {
    let scratch = Scratch::new("occupied-output");
    let input = scratch.0.join("input.md");
    let mut image = vec![0; ROM_BYTES];
    image[0x100..0x104].copy_from_slice(b"SEGA");
    fs::write(&input, image).unwrap();
    let directory = scratch.0.join("populated");
    fs::create_dir(&directory).unwrap();
    let preserved = directory.join("keep");
    let file = scratch.0.join("file-output");
    fs::write(&preserved, b"original asset").unwrap();
    fs::write(&file, b"existing file").unwrap();

    for output in [&directory, &file] {
        let result = Command::new(EXTRACTOR)
            .arg(&input)
            .arg(output)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("asset directory must be empty"));
    }
    assert_eq!(fs::read(&preserved).unwrap(), b"original asset");
    assert_eq!(fs::read(&file).unwrap(), b"existing file");
    assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 3);
}

#[test]
#[ignore = "requires the locally supplied stock European Mega Drive ROM"]
fn extracts_default_asset_pack_that_loads_all_campaign_missions() {
    use openburseg::{assets::GameAssets, mission::House, world::World};

    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let rom = std::env::var_os("OPENBURSEG_TEST_ROM")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("rom/Dune II - The Battle for Arrakis (Europe).md"));
    let rom = checkout.join(rom);
    assert!(rom.is_file(), "missing stock ROM: {}", rom.display());
    let scratch = Scratch::new("stock-export");
    let result = Command::new(EXTRACTOR)
        .current_dir(&scratch.0)
        .arg(&rom)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("game resources"));
    let output = scratch.0.join("assets");
    let manifest = fs::read_to_string(output.join("asset-manifest.tsv")).unwrap();
    assert!(manifest.starts_with("asset\tbytes\tsha256\n"));
    assert!(manifest.contains("scenarios/SCENA001.INI\t"));
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 1);
    let assets = GameAssets::load(output).unwrap();
    assert_eq!(assets.scenarios.len(), 27);
    for house in [House::Atreides, House::Harkonnen, House::Ordos] {
        for stage in 1..=9 {
            let world = World::from_assets(&assets, house, stage).unwrap();
            assert_eq!(world.mission.house, house);
            assert_eq!(world.mission.stage, stage);
        }
    }
}
