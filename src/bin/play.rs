//! Macroquad entry point for startup, campaign selection, and direct mission launch.
#![deny(
    unsafe_code,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks
)]

use macroquad::prelude::*;
use openburseg::{
    assets::{AssetError, GameAssets},
    audio::{dispatch::Preferences, AudioBank, Tuning},
    mission::House,
    startup,
    world::{scheduler::MissionSimulation, scripts::GameRandom},
};

#[cfg(all(test, not(target_arch = "wasm32")))]
use openburseg::presentation::live::{HEIGHT, WIDTH};

#[cfg(not(target_arch = "wasm32"))]
#[path = "host/app_icon.rs"]
mod app_icon;
mod audio_output;
mod frame_clock;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "host/test_graphics.rs"]
mod graphics;
#[cfg(not(target_arch = "wasm32"))]
#[path = "host/native_launch.rs"]
mod native_launch;
#[cfg(not(target_arch = "wasm32"))]
#[path = "host/shutdown.rs"]
mod shutdown;
/// Graphics and input for the host's frame loop.
#[cfg(not(all(test, not(target_arch = "wasm32"))))]
mod graphics {
    pub(super) use macroquad::prelude::*;
}
mod host;
#[cfg(not(test))]
mod multiplayer;
#[path = "multiplayer/input.rs"]
mod multiplayer_input;
mod startup_host;
#[cfg(target_arch = "wasm32")]
mod web_pack;
// The extractor depends on the engine library. Share its modules in this
// binary without creating a circular Cargo dependency.
#[cfg(target_arch = "wasm32")]
#[path = "../../extractor/src/lib.rs"]
#[allow(
    dead_code,
    reason = "Browser extraction skips the offline filesystem writer"
)]
mod extractor;
// The shared decoders use crate-relative paths.
#[cfg(target_arch = "wasm32")]
use extractor::*;
#[cfg(any(test, target_arch = "wasm32"))]
#[path = "web_pack/transfer.rs"]
mod web_transfer;

use audio_output::HostAudio;
use host::settings::Settings;

/// Set the initial title, dimensions, and other properties of the graphical window.
/// - `settings` Preferences loaded before the window is opened.
///
/// Returns the configuration consumed by the graphical host entry point.
fn window_config(settings: &Settings) -> Conf {
    Conf {
        window_title: "OpenBurseg".into(),
        window_width: 960,
        window_height: 672,
        high_dpi: true,
        window_resizable: true,
        fullscreen: settings.start_fullscreen(),
        #[cfg(not(target_arch = "wasm32"))]
        icon: app_icon::load(),
        #[cfg(target_os = "linux")]
        platform: macroquad::miniquad::conf::Platform {
            linux_wm_class: "openburseg",
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Load the game resources and choose the initial mission and entry mode.
///
/// Returns the loaded assets, starting house, mission number, and direct-entry flag, or the load error.
#[cfg(target_arch = "wasm32")]
async fn load_mission() -> Result<(GameAssets, House, u8, bool), AssetError> {
    Ok((web_pack::select().await, House::Atreides, 1, false))
}
/// Parse the native launch arguments before opening the asset directory.
///
/// - `args` Arguments after the program name, in their original OS encoding.
///
/// Returns the asset path, house, stage and direct-entry flag, or an invalid argument error.
#[cfg(not(target_arch = "wasm32"))]
fn mission_args(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<(Option<std::ffi::OsString>, House, u8, bool), AssetError> {
    let path = args.next();
    let house_arg = args.next();
    let direct = house_arg.is_some();
    let house = match house_arg
        .as_ref()
        .and_then(|a| a.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        None | Some("a" | "atreides") => House::Atreides,
        Some("h" | "harkonnen") => House::Harkonnen,
        Some("o" | "ordos") => House::Ordos,
        _ => return Err(AssetError::invalid("expected atreides, harkonnen or ordos")),
    };
    let stage = match args.next() {
        Some(v) => v
            .to_str()
            .and_then(|s| s.parse::<u8>().ok())
            .filter(|n| (1..=9).contains(n))
            .ok_or_else(|| AssetError::invalid("expected mission number 1..9"))?,
        None => 1,
    };
    Ok((path, house, stage, direct))
}

/// Configure the browser canvas.
/// Returns the window defaults used by the browser entry point.
#[cfg(target_arch = "wasm32")]
fn browser_config() -> Conf {
    window_config(&Settings::default())
}

/// Run the browser entry point.
#[cfg(target_arch = "wasm32")]
#[macroquad::main(browser_config)]
async fn main() {
    launch(load_mission().await, Settings::load(), HostAudio::load).await;
}

/// Resolve native launch arguments before opening the graphical window.
/// Returns failure if the requested ROM or asset pack cannot be loaded.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    let Ok((path, house, stage, direct)) =
        mission_args(std::env::args_os().skip(1)).inspect_err(|e| eprintln!("OpenBurseg: {e}"))
    else {
        return ExitCode::FAILURE;
    };
    let assets = native_launch::load_assets(path.as_deref());
    if let Err(error) = &assets {
        eprintln!("OpenBurseg: {error}");
        if direct
            && !path
                .as_deref()
                .is_some_and(|p| std::path::Path::new(p).is_file())
        {
            return ExitCode::FAILURE;
        }
    }
    let settings = Settings::load();
    let config = window_config(&settings);
    let session = async move {
        let assets = match assets {
            Ok(assets) => assets,
            Err(_) => {
                let Some(assets) = native_launch::prompt(path.as_deref()).await else {
                    return;
                };
                assets
            }
        };
        launch(
            Ok((assets, house, stage, direct)),
            settings,
            HostAudio::load,
        )
        .await;
    };
    #[cfg(target_os = "linux")]
    shutdown::install_signal_handler();
    macroquad::Window::from_config(config, shutdown::run(session));
    eprintln!("OpenBurseg shutdown: window closed");
    ExitCode::SUCCESS
}

/// Initialize the simulation and run the graphical host after loading the requested mission.
///
/// - `mission` contains the loaded assets and startup options, or the load error.
/// - `settings` Preferences shared with the graphical host.
/// - `open_audio` Opens the device for the loaded mission bank.
async fn launch(
    mission: Result<(GameAssets, House, u8, bool), AssetError>,
    settings: Settings,
    open_audio: impl AsyncFnOnce(&AudioBank, &Tuning) -> Result<HostAudio, AssetError>,
) {
    let (assets, house, stage, direct) = match mission {
        Ok(v) => v,
        Err(e) => {
            #[cfg(target_arch = "wasm32")]
            error!("OpenBurseg: {}", e);
            #[cfg(not(target_arch = "wasm32"))]
            eprintln!("OpenBurseg: {e}");
            return;
        }
    };
    let mut simulation = match if direct {
        MissionSimulation::load_scenario(&assets, house, stage, GameRandom::cold_start())
    } else {
        startup::new_session(&assets, house, stage)
    } {
        Ok(v) => v,
        Err(e) => {
            eprintln!("OpenBurseg: {e}");
            return;
        }
    };
    if direct {
        simulation.enable_sound(Preferences::default());
    }
    let audio = match open_audio(&assets.audio.game, &assets.audio.tuning).await {
        Ok(output) => output,
        Err(e) => {
            eprintln!("OpenBurseg audio: {e}");
            return;
        }
    };
    host::run(assets, simulation, audio, direct, settings).await;
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn native_window_starts_at_three_times_the_logical_resolution() {
        let window = window_config(&Settings::default());
        assert_eq!(window.window_title, "OpenBurseg");
        assert_eq!(window.window_width as usize, WIDTH * 3);
        assert_eq!(window.window_height as usize, HEIGHT * 3);
        assert!(window.high_dpi && window.window_resizable);
    }

    #[test]
    fn native_window_uses_the_sand_horizon_icon() {
        let icon = window_config(&Settings::default())
            .icon
            .expect("OpenBurseg has an application icon");
        for (pixels, side) in [
            (&icon.small[..], 16),
            (&icon.medium[..], 32),
            (&icon.big[..], 64),
        ] {
            let at = |x: usize, y: usize| {
                let offset = (y * side + x) * 4;
                &pixels[offset..offset + 4]
            };
            assert_eq!(at(0, 0), &[13, 1, 37, 255]);
            assert_eq!(at(side * 5 / 16, side * 5 / 16), &[251, 182, 29, 255]);
            assert_eq!(at(side * 11 / 16, side * 10 / 16), &[250, 161, 79, 255]);
        }
    }

    #[test]
    fn launch_returns_immediately_when_resources_cannot_be_loaded() {
        use std::{pin::pin, task::Poll};

        let mut task = pin!(launch(
            Err(AssetError::invalid("missing generated asset pack")),
            Settings::default(),
            HostAudio::load,
        ));
        let (flow, draw) = graphics::step(task.as_mut(), graphics::Frame::default());
        assert!(matches!(flow, Poll::Ready(())));
        assert!(draw.is_none());
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn launch_checks_the_selected_mission_before_creating_the_host() {
        use std::{pin::pin, task::Poll};

        for direct in [false, true] {
            let mut assets =
                GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap();
            let key = openburseg::assets::scenario_name('O', 3).unwrap();
            assert!(assets.scenarios.remove(&key).is_some());
            let mut task = pin!(launch(
                Ok((assets, House::Ordos, 3, direct)),
                Settings::default(),
                HostAudio::load,
            ));
            let (flow, draw) = graphics::step(task.as_mut(), graphics::Frame::default());
            assert!(matches!(flow, Poll::Ready(())));
            assert!(draw.is_none());
        }
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn launch_reports_audio_startup_failure_without_starting_the_frame_loop() {
        use std::{cell::Cell, pin::pin, task::Poll};

        let mut assets = GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap();
        assets.audio.game = AudioBank {
            samples: Vec::new(),
            sequences: Vec::new(),
            instruments: Vec::new(),
            envelopes: Vec::new(),
        };
        let attempted = Cell::new(false);
        let mut task = pin!(launch(
            Ok((assets, House::Atreides, 1, true)),
            Settings::default(),
            async |bank: &AudioBank, _: &Tuning| {
                assert!(bank.sequences.is_empty());
                attempted.set(true);
                Err(AssetError::invalid(
                    "generated audio device startup failure",
                ))
            },
        ));
        let (flow, draw) = graphics::step(task.as_mut(), graphics::Frame::default());
        assert!(attempted.get());
        assert!(matches!(flow, Poll::Ready(())));
        assert!(draw.is_none());
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn direct_launch_draws_the_mission_and_exits_after_a_blocked_script() {
        use openburseg::{
            catalog::FIELD_COUNT,
            emc::{Module, Program},
            resources::EmcScript,
        };
        use std::{pin::pin, task::Poll};

        let mut assets = GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap();
        let scripted_boundary = EmcScript {
            order: vec![0; FIELD_COUNT],
            bytecode: [0x4e02u16, 0x4801]
                .into_iter()
                .flat_map(u16::to_be_bytes)
                .collect(),
        };
        assets.programs.insert(
            Module::Unit,
            Program::decode(Module::Unit, &scripted_boundary).unwrap(),
        );
        let mut task = pin!(launch(
            Ok((assets, House::Atreides, 1, true)),
            Settings::default(),
            HostAudio::load,
        ));
        let mut drew = false;
        let mut returned = false;
        for frame in 0..96 {
            let input = graphics::Frame {
                elapsed: 0.080,
                keys: if frame > 45 && frame % 2 == 0 {
                    &[KeyCode::Escape]
                } else {
                    &[]
                },
                ..Default::default()
            };
            let (flow, draw) = graphics::step(task.as_mut(), input);
            drew |= draw.is_some();
            if flow == Poll::Ready(()) {
                returned = true;
                break;
            }
        }
        assert!(drew && returned);
    }

    #[test]
    fn native_launch_selects_title_or_valid_direct_mission() {
        assert_eq!(
            mission_args(std::iter::empty()).unwrap(),
            (None, House::Atreides, 1, false)
        );
        assert_eq!(
            mission_args(["custom assets"].into_iter().map(OsString::from)).unwrap(),
            (
                Some(OsString::from("custom assets")),
                House::Atreides,
                1,
                false
            )
        );

        for (selector, house) in [
            ("a", House::Atreides),
            ("ATREIDES", House::Atreides),
            ("H", House::Harkonnen),
            ("harkonnen", House::Harkonnen),
            ("O", House::Ordos),
            ("ORDOS", House::Ordos),
        ] {
            let parsed =
                mission_args(["assets", selector, "9"].into_iter().map(OsString::from)).unwrap();
            assert_eq!(parsed, (Some(OsString::from("assets")), house, 9, true));
        }
    }

    #[test]
    fn native_launch_rejects_invalid_houses_and_out_of_range_stages() {
        let invalid_house = mission_args(["assets", "other"].into_iter().map(OsString::from));
        assert!(invalid_house
            .unwrap_err()
            .to_string()
            .contains("expected atreides"));
        for number in ["0", "10", "-1", "256", "one", ""] {
            let invalid_stage =
                mission_args(["assets", "o", number].into_iter().map(OsString::from));
            assert!(invalid_stage
                .unwrap_err()
                .to_string()
                .contains("expected mission number"));
        }
    }

    pub(super) fn stock_graphics_with_silent_audio() -> (GameAssets, HostAudio) {
        use openburseg::audio::AudioBank;

        let mut assets = GameAssets::load(concat!(env!("CARGO_MANIFEST_DIR"), "/assets")).unwrap();
        let silent = AudioBank {
            samples: Vec::new(),
            sequences: Vec::new(),
            instruments: Vec::new(),
            envelopes: Vec::new(),
        };
        assets.audio.title = silent.clone();
        assets.audio.game = silent;
        let audio = HostAudio::without_device(&assets.audio.game, &assets.audio.tuning);
        (assets, audio)
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn native_title_advances_from_boot_to_house_selection() {
        use std::{pin::pin, task::Poll};

        let (mut assets, mut audio) = stock_graphics_with_silent_audio();
        let mut sim = startup::new_session(&assets, House::Atreides, 1).unwrap();
        let texture = graphics::Texture2D::default();
        let mut settings = host::settings::Settings::default();
        let mut task = pin!(startup_host::run(
            &mut assets,
            &mut sim,
            &mut audio,
            &texture,
            &mut settings
        ));
        let mut seen_color = false;
        for tick in 0..1600 {
            let frame = graphics::Frame {
                elapsed: 0.080,
                keys: if tick % 4 == 0 {
                    &[KeyCode::Enter]
                } else {
                    &[]
                },
                ..Default::default()
            };
            let (result, draw) = graphics::step(task.as_mut(), frame);
            seen_color |= draw.is_some_and(|frame| frame.has_content());
            if let Poll::Ready(result) = result {
                let startup::Destination::ChooseHouse { outgoing, .. } = result.unwrap() else {
                    panic!("the title confirmed an unexpected destination"); // coverage-exclude: Diagnostic for a failing title navigation test.
                };
                assert_eq!(
                    (usize::from(outgoing.width), usize::from(outgoing.height)),
                    (WIDTH, HEIGHT)
                );
                assert!(seen_color, "boot and title never drew a visible picture");
                return;
            }
        }
        panic!("the title never accepted Start Game"); // coverage-exclude: The title navigation test fails if it never receives the expected destination.
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn native_direct_entry_draws_a_letterboxed_battlefield_and_moves_the_cursor() {
        use std::{pin::pin, task::Poll};

        let play = |keys: &'static [KeyCode]| {
            let (assets, audio) = stock_graphics_with_silent_audio();
            let sim = MissionSimulation::load_scenario(
                &assets,
                House::Atreides,
                1,
                GameRandom::cold_start(),
            )
            .unwrap();
            let mut task = pin!(host::run(assets, sim, audio, true, Settings::default()));
            let frame = graphics::Frame {
                window: (1000.0, 720.0),
                ..Default::default()
            };
            let mut last = None;
            for tick in 0..35 {
                let input = graphics::Frame {
                    keys: if tick > 10 { keys } else { &[] },
                    ..frame
                };
                let (result, draw) = graphics::step(task.as_mut(), input);
                assert!(
                    matches!(result, Poll::Pending),
                    "mission ended at frame {tick}" // coverage-exclude: Evaluated only when the direct-entry test fails.
                );
                let draw = draw.expect("the battlefield was not drawn");
                assert_eq!(draw.position, (0.0, 10.0));
                assert_eq!(draw.size, (1000.0, 700.0));
                last = draw.publication;
            }
            last
        };
        assert_ne!(play(&[]), play(&[KeyCode::Right]));
    }

    #[test]
    fn native_modal_input_reports_both_button_edges_and_held_actions() {
        use std::{pin::pin, task::Poll};

        let frame = graphics::Frame::default();
        let mut task = pin!(graphics::next_frame());
        assert_eq!(graphics::step(task.as_mut(), frame).0, Poll::Pending);
        let frame = graphics::Frame {
            keys: &[KeyCode::Up, KeyCode::P],
            buttons: &[MouseButton::Left, MouseButton::Right],
            ..frame
        };
        assert_eq!(graphics::step(task.as_mut(), frame).0, Poll::Ready(()));
        assert_eq!(host::modal_buttons(true, true), 0xd1);
        assert_eq!(host::modal_buttons(false, true), 0xd1);

        let mut task = pin!(graphics::next_frame());
        assert_eq!(graphics::step(task.as_mut(), frame).0, Poll::Pending);
        assert_eq!(host::modal_buttons(true, true), 0);
        assert_eq!(host::modal_buttons(false, true), 0xd1);
    }

    pub(super) fn won_mission(stage: u8) -> (GameAssets, MissionSimulation, HostAudio) {
        won_mission_with_score(stage, 0)
    }

    pub(super) fn won_mission_with_score(
        stage: u8,
        score: u16,
    ) -> (GameAssets, MissionSimulation, HostAudio) {
        use openburseg::{
            mission::{
                BuildingKind, Cell, HealthRatio, MissionDefinition, Setup, StructureMode,
                StructureSpawn,
            },
            presentation::live::Camera,
            world::{economy::MissionOutcome, scheduler::Progress, World},
        };
        let (assets, audio) = stock_graphics_with_silent_audio();
        let house = House::Atreides;
        let mut mission = MissionDefinition::from_assets(&assets, house, stage).unwrap();
        mission
            .setup
            .retain(|entry| matches!(entry, Setup::Map(_) | Setup::House(_)));
        mission.conditions.ending_flags = 1;
        mission.conditions.victory_flags = 1;
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner: house,
            kind: BuildingKind::from_id(9).unwrap(),
            cell: Cell::new(24, 24).unwrap(),
            mode: StructureMode::FindOrCreate {
                scenario_id: 9,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
        let mut world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        world.combat_statistics.score = score;
        let viewport = Camera::new(&world).viewport();
        let mut sim = MissionSimulation::new(world, GameRandom::new([19, 141, 58]), 0, u64::MAX);
        for tick in 1..=600 {
            assert!(matches!(
                sim.advance(&assets, tick, viewport),
                Progress::Completed(_)
            ));
            if sim.outcome() != MissionOutcome::Running {
                break;
            }
        }
        assert_eq!(sim.outcome(), MissionOutcome::Victory);
        (assets, sim, audio)
    }

    #[test]
    #[cfg_attr(not(has_game_assets), ignore = "requires local game assets")]
    fn native_result_screen_accepts_escape_and_stops_the_frame_loop() {
        use std::{pin::pin, task::Poll};

        let (assets, sim, audio) = won_mission(9);
        let mut task = pin!(host::run(assets, sim, audio, true, Settings::default()));
        let frame = graphics::Frame {
            elapsed: 0.080,
            ..Default::default()
        };
        for _ in 0..20 {
            assert_eq!(graphics::step(task.as_mut(), frame).0, Poll::Pending);
        }
        let quit = graphics::Frame {
            keys: &[KeyCode::Escape],
            ..frame
        };
        assert_eq!(graphics::step(task.as_mut(), quit).0, Poll::Ready(()));
    }
}
