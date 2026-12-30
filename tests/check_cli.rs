use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const CHECK: &str = env!("CARGO_BIN_EXE_openburseg-check");

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("check-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stock_assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

#[test]
#[cfg(all(target_os = "macos", feature = "graphical"))]
fn native_graphical_entry_rejects_missing_assets_before_opening_the_window() {
    use std::{
        process::Stdio,
        thread,
        time::{Duration, Instant},
    };

    let assets = Scratch::new("native-launch");
    let mut child = Command::new(env!("CARGO_BIN_EXE_openburseg"))
        .arg(&assets.0)
        .args(["o", "2"])
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            child.wait().unwrap();
            panic!("native launch timed out");
        }
        thread::sleep(Duration::from_millis(20));
    }
    let output = child.wait_with_output().unwrap();
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{error}");
    assert!(error.contains("OpenBurseg: missing asset"), "{error}");
    assert!(error.contains("asset-format.txt"), "{error}");
}

#[test]
#[ignore = "requires locally extracted stock assets"]
fn layout_loaders_reject_changed_bytes_and_reordered_entries() {
    use openburseg::{
        assets::{AssetSource, FileAssets, Result},
        catalog::TypeCatalog,
        screens::ScreenAssets,
        world::geometry::Geometry,
    };

    struct Override<'a> {
        root: FileAssets<'a>,
        name: &'a str,
        bytes: Vec<u8>,
    }

    impl AssetSource for Override<'_> {
        fn resource(&self, relative: &str) -> Result<Vec<u8>> {
            if relative == self.name {
                Ok(self.bytes.clone())
            } else {
                self.root.resource(relative)
            }
        }
    }

    let root = stock_assets();
    let catalog = TypeCatalog::load(&root).unwrap();
    assert_eq!((catalog.fields.len(), catalog.buildings.len()), (27, 19));
    for (name, width) in [
        ("ui/screens/menu/keyboard.txt", 1),
        ("gameplay/movement/adjacent-x.bin", 2),
        ("gameplay/movement/adjacent-y.bin", 2),
        ("gameplay/movement/direction-cells.bin", 2),
        ("gameplay/movement/spice-neighbors.bin", 2),
        ("gameplay/construction/yard-callback-offsets.bin", 2),
    ] {
        let mut pack = Override {
            root: FileAssets(&root),
            name,
            bytes: fs::read(root.join(name)).unwrap(),
        };
        let load = |source: &dyn AssetSource| {
            if name.starts_with("ui/") {
                ScreenAssets::load_from(source).map(|_| ())
            } else {
                Geometry::load(source).map(|_| ())
            }
        };
        load(&pack).unwrap();
        for i in 0..pack.bytes.len() {
            pack.bytes[i] ^= 1;
            assert!(load(&pack).is_err(), "{name} byte {i}");
            pack.bytes[i] ^= 1;
        }
        pack.bytes.rotate_left(width);
        assert!(load(&pack).is_err(), "{name} order");
    }
}

fn assert_success(output: std::process::Output, message: &str) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains(message));
}

#[test]
fn usage_errors_fail_with_the_relevant_command_syntax() {
    for (args, usage) in [
        (&[][..], "verify-assets|tutorial"),
        (&["simulate"][..], "openburseg-check simulate"),
        (&["map-preview"][..], "openburseg-check map-preview"),
        (&["pcm-wav"][..], "openburseg-check pcm-wav"),
    ] {
        let result = Command::new(CHECK).args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.contains(usage), "{stderr}");
    }
}

#[test]
fn extraction_hint_is_for_missing_resources_only() {
    let scratch = Scratch::new("missing-resources");
    let error = || {
        let result = Command::new(CHECK)
            .arg("verify-assets")
            .arg(&scratch.0)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        String::from_utf8(result.stderr).unwrap()
    };
    let marker = scratch.0.join("asset-format.txt");
    let missing = error();
    assert!(missing.contains("asset-format.txt") && missing.contains("openburseg-extractor"));
    fs::write(&marker, "unknown").unwrap();
    let invalid = error();
    assert!(
        invalid.contains("unsupported asset format") && !invalid.contains("openburseg-extractor")
    );
    fs::write(&marker, openburseg::assets::FORMAT).unwrap();
    let incomplete = error();
    assert!(incomplete.contains("SCENA001.INI") && incomplete.contains("openburseg-extractor"));
}

#[test]
fn invalid_directory_format_and_truncated_bundle_fail_through_cli() {
    let scratch = Scratch::new("invalid-assets");
    fs::write(scratch.0.join("asset-format.txt"), b"unsupported\n").unwrap();
    let bundle = scratch.0.join("truncated.pack");
    fs::write(&bundle, openburseg::assets::bundle::MAGIC).unwrap();
    for (command, path, error) in [
        ("verify-assets", &scratch.0, "unsupported asset format"),
        (
            "verify-bundle",
            &bundle,
            "invalid asset bundle: truncated entry",
        ),
    ] {
        let result = Command::new(CHECK).arg(command).arg(path).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.contains(error), "{stderr}");
    }
}

#[test]
#[ignore = "requires locally extracted stock assets"]
fn validates_all_missions_and_advances_live_simulation() {
    let assets = stock_assets();
    let verified = Command::new(CHECK)
        .arg("verify-assets")
        .arg(&assets)
        .output()
        .unwrap();
    assert!(
        verified.status.success(),
        "{}",
        String::from_utf8_lossy(&verified.stderr)
    );
    assert!(String::from_utf8_lossy(&verified.stdout).contains("Decoded 27 typed missions"));

    let simulated = Command::new(CHECK)
        .arg("simulate")
        .arg(&assets)
        .args(["a", "1", "12"])
        .output()
        .unwrap();
    assert!(
        simulated.status.success(),
        "{}",
        String::from_utf8_lossy(&simulated.stderr)
    );
    assert!(String::from_utf8_lossy(&simulated.stdout).contains("Completed 12 ticks"));
}

#[cfg(unix)]
#[test]
#[ignore = "requires locally extracted stock assets for the unmodified campaign resources"]
fn simulation_cli_reports_defeat_and_blocked_actor_passes() {
    use openburseg::{
        assets::{scenario_name, sha256_hex},
        catalog::FIELD_COUNT,
        mission::Order,
        resources::{Scenario, ScenarioRecord},
    };
    use std::os::unix::fs::symlink;

    let assets = stock_assets();
    let scratch = Scratch::new("empty-base-scenario");
    for entry in fs::read_dir(&assets).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != "scenarios" && entry.file_name() != "scripts" {
            symlink(entry.path(), scratch.0.join(entry.file_name())).unwrap();
        }
    }
    let scenario_name = scenario_name('A', 1).unwrap();
    let scenario_dir = scratch.0.join("scenarios");
    fs::create_dir(&scenario_dir).unwrap();
    for entry in fs::read_dir(assets.join("scenarios")).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != scenario_name.as_str() {
            symlink(entry.path(), scenario_dir.join(entry.file_name())).unwrap();
        }
    }
    let script_dir = scratch.0.join("scripts");
    fs::create_dir(&script_dir).unwrap();
    for entry in fs::read_dir(assets.join("scripts")).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != "UNIT.EMC" {
            symlink(entry.path(), script_dir.join(entry.file_name())).unwrap();
        }
    }
    // Call the delay callback without the required argument to stop the actor pass.
    let bytecode = [0x4e, 16, 0x48, 1];
    let order_size = (FIELD_COUNT as u32) * 2;
    let mut script = b"FORM".to_vec();
    script.extend([0; 4]);
    script.extend(b"EMC2ORDR");
    script.extend(order_size.to_be_bytes());
    script.resize(script.len() + order_size as usize, 0);
    script.extend(b"DATA");
    script.extend((bytecode.len() as u32).to_be_bytes());
    script.extend(bytecode);
    script.extend([255; 4]);
    let form_size = u32::try_from(script.len() - 4).unwrap();
    script[4..8].copy_from_slice(&form_size.to_be_bytes());

    let mut scenario = Scenario {
        strings: [
            b"OUTPOST LOST\0".to_vec(),
            b"RETURN SAFE\0".to_vec(),
            b"TRIAL\0".to_vec(),
        ],
        scalars: [0, 1, 594, 594, 1, 1],
        records: [
            (0x0153, 1),
            (0x0342, u16::from(b'H')),
            (0x0343, 913),
            (0x034d, 6),
            (0x0351, 2813),
        ]
        .into_iter()
        .map(|(key, value)| ScenarioRecord {
            key,
            values: vec![value],
        })
        .collect(),
    };
    let manifest = fs::read_to_string(assets.join("asset-manifest.tsv")).unwrap();
    let write_fixture = |path, bytes: &[u8]| {
        let digest = sha256_hex(bytes);
        assert!(!manifest.lines().any(|row| row.ends_with(&digest)));
        fs::write(path, bytes).unwrap();
    };
    let scenario_path = scenario_dir.join(scenario_name);
    write_fixture(script_dir.join("UNIT.EMC"), &script);
    write_fixture(scenario_path.clone(), &scenario.encode().unwrap());
    let simulate = || {
        Command::new(CHECK)
            .arg("simulate")
            .arg(&scratch.0)
            .args(["a", "1", "200"])
            .output()
            .unwrap()
    };
    assert_success(simulate(), "Mission ended: Defeat");

    scenario.records.push(ScenarioRecord {
        key: 0x0801,
        values: vec![1, 9, 256, 594, 87, Order::Guard as u16],
    });
    write_fixture(scenario_path, &scenario.encode().unwrap());
    let failure = simulate();
    assert_eq!(failure.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&failure.stderr);
    assert!(stderr.contains("completed ticks:") && stderr.contains("missing EMC argument"));
}

#[test]
#[ignore = "requires locally extracted stock assets"]
fn loads_a_stock_bundle_and_completes_the_tutorial() {
    let assets = stock_assets();
    let scratch = Scratch::new("stock-bundle");
    let bundle = scratch.0.join("assets.pack");
    let manifest = fs::read_to_string(assets.join("asset-manifest.tsv")).unwrap();
    let names: Vec<_> = std::iter::once("asset-format.txt")
        .chain(
            manifest
                .lines()
                .skip(1)
                .map(|row| row.split_once('\t').unwrap().0),
        )
        .collect();
    let mut bytes = openburseg::assets::bundle::MAGIC.to_vec();
    bytes.extend(u32::try_from(names.len()).unwrap().to_le_bytes());
    for name in names {
        let contents = fs::read(assets.join(name)).unwrap();
        bytes.extend(u16::try_from(name.len()).unwrap().to_le_bytes());
        bytes.extend(u32::try_from(contents.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(&contents);
    }
    fs::write(&bundle, bytes).unwrap();

    assert_success(
        Command::new(CHECK)
            .arg("verify-bundle")
            .arg(&bundle)
            .output()
            .unwrap(),
        "Decoded 27 typed missions",
    );
    assert_success(
        Command::new(CHECK)
            .arg("tutorial")
            .arg(&assets)
            .output()
            .unwrap(),
        "Tutorial complete:",
    );
}

#[cfg(unix)]
#[test]
#[ignore = "requires locally extracted assets for the unchanged tutorial graphics and banks"]
fn tutorial_cli_bounds_a_generated_scene_that_keeps_waiting() {
    use openburseg::{assets::sha256_hex, tutorial::SCENE_HEADER};
    use std::os::unix::fs::symlink;

    let assets = stock_assets();
    let scratch = Scratch::new("tutorial-loop");
    let tutorial = scratch.0.join("tutorial");
    fs::create_dir(&tutorial).unwrap();
    for entry in fs::read_dir(&assets).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != "tutorial" {
            symlink(entry.path(), scratch.0.join(entry.file_name())).unwrap();
        }
    }
    for entry in fs::read_dir(assets.join("tutorial")).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != "scene-0.txt" {
            symlink(entry.path(), tutorial.join(entry.file_name())).unwrap();
        }
    }
    let scene = format!("{SCENE_HEADER}\nwait 47\njump 0\nend\n");
    let manifest = fs::read_to_string(assets.join("asset-manifest.tsv")).unwrap();
    let digest = sha256_hex(scene.as_bytes());
    assert!(!manifest.lines().any(|row| row.ends_with(&digest)));
    fs::write(tutorial.join("scene-0.txt"), scene).unwrap();

    let result = Command::new(CHECK)
        .arg("tutorial")
        .arg(&scratch.0)
        .output()
        .unwrap();
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert_eq!(result.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("tutorial did not terminate within smoke-test budget"),
        "{stderr}"
    );
}

#[test]
#[ignore = "requires locally extracted stock assets"]
fn exports_playable_pcm_and_map_images_without_overwriting_files() {
    let assets = stock_assets();
    let scratch = Scratch::new("stock-media");
    let wav = scratch.0.join("sample.wav");
    let ppm = scratch.0.join("map.ppm");
    let mut audio = Command::new(CHECK);
    audio
        .arg("pcm-wav")
        .arg(&assets)
        .args(["game", "0", "24000"])
        .arg(&wav);
    assert_success(audio.output().unwrap(), "at caller-selected 24000 Hz");
    let wave = fs::read(&wav).unwrap();
    assert_eq!(&wave[..4], b"RIFF");
    assert_eq!(&wave[8..12], b"WAVE");
    assert_eq!(u32::from_le_bytes(wave[24..28].try_into().unwrap()), 24000);
    assert!(wave.len() > 44);
    assert_eq!(audio.output().unwrap().status.code(), Some(2));
    assert_eq!(fs::read(&wav).unwrap(), wave);

    let mut map = Command::new(CHECK);
    map.arg("map-preview").arg(&assets).arg("1").arg(&ppm);
    assert_success(map.output().unwrap(), "ground-only template preview");
    let image = fs::read(&ppm).unwrap();
    assert!(image.starts_with(b"P6\n"));
    assert_eq!(map.output().unwrap().status.code(), Some(2));
    assert_eq!(fs::read(&ppm).unwrap(), image);
}

#[test]
#[ignore = "requires locally extracted stock assets"]
fn rejects_invalid_subcommand_and_parameters_after_loading_assets() {
    let assets = stock_assets();
    let scratch = Scratch::new("invalid-stock-arguments");
    let destination = scratch.0.join("untouched");
    let cases: &[(&str, &[&str], &str)] = &[
        ("simulate", &["other", "1", "1"], "expected a, h or o"),
        ("simulate", &["a", "first", "1"], "invalid digit"),
        ("simulate", &["a", "1", "many"], "invalid digit"),
        ("simulate", &["a", "0", "1"], "unknown campaign scenario"),
        ("map-preview", &["unmapped"], "invalid digit"),
        ("map-preview", &["9999"], "absent map or tile"),
        ("pcm-wav", &["unknown", "0", "24000"], "unknown audio bank"),
        ("pcm-wav", &["game", "sound", "24000"], "invalid digit"),
        ("pcm-wav", &["game", "0", "fast"], "invalid digit"),
        ("pcm-wav", &["game", "255", "24000"], "absent sample"),
        ("unknown", &[], "unknown native command"),
    ];
    for (command, parameters, expected) in cases {
        let mut child = Command::new(CHECK);
        child.arg(command).arg(&assets).args(*parameters);
        if matches!(*command, "map-preview" | "pcm-wav") {
            child.arg(&destination);
        }
        let result = child.output().unwrap();
        assert_eq!(result.status.code(), Some(2), "{command} {parameters:?}");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains(expected),
            "{command} {parameters:?}: {stderr}"
        );
        assert!(!destination.exists());
    }
}
