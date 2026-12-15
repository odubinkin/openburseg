//! Macroquad entry point for startup, campaign selection, and direct mission launch.

use macroquad::prelude::*;
use openburseg::{
    assets::{AssetError, GameAssets},
    audio::dispatch::Preferences,
    mission::House,
    presentation::live::{HEIGHT, WIDTH},
    startup,
    world::{scheduler::MissionSimulation, scripts::GameRandom},
};

mod audio_output;
mod frame_clock;
mod host;
mod startup_host;

use audio_output::HostAudio;

/// Set the initial title, dimensions, and other properties of the graphical window.
///
/// Returns the configuration consumed by the graphical host entry point.
fn config() -> Conf {
    Conf {
        window_title: "OpenBurseg".into(),
        window_width: 960,
        window_height: 672,
        high_dpi: true,
        window_resizable: true,
        ..Default::default()
    }
}

/// Load the game resources and choose the initial mission and entry mode.
///
/// Returns the loaded assets, starting house, mission number, and direct-entry flag, or the load error.
#[cfg(target_arch = "wasm32")]
async fn load_mission() -> Result<(GameAssets, House, u8, bool), AssetError> {
    use openburseg::assets::bundle;
    let bytes = macroquad::file::load_file("assets.pack")
        .await
        .map_err(|e| AssetError::invalid(format!(
            "assets.pack: {e}. Check the local server. If game data is missing, run openburseg-extractor with your local ROM and rebuild the web bundle."
        )))?;
    Ok((
        GameAssets::load_from(&bundle::decode(&bytes)?)?,
        House::Atreides,
        1,
        false,
    ))
}
/// Load the game resources and choose the initial mission and entry mode.
///
/// Returns the loaded assets, starting house, mission number, and direct-entry flag, or the load error.
#[cfg(not(target_arch = "wasm32"))]
async fn load_mission() -> Result<(GameAssets, House, u8, bool), AssetError> {
    let (path, house, stage, direct) = mission_args(std::env::args_os().skip(1))?;
    Ok((GameAssets::load(path)?, house, stage, direct))
}

/// Parse the native launch arguments before opening the asset directory.
///
/// - `args` Arguments after the program name, in their original OS encoding.
///
/// Returns the asset path, house, stage and direct-entry flag, or an invalid argument error.
#[cfg(not(target_arch = "wasm32"))]
fn mission_args(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<(std::ffi::OsString, House, u8, bool), AssetError> {
    let path = args.next().unwrap_or_else(|| "assets".into());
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

/// Run the program entry point.
#[macroquad::main(config)]
async fn main() {
    let (assets, house, stage, direct) = match load_mission().await {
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
    let audio = match HostAudio::load(&assets.audio.game, &assets.audio.tuning).await {
        Ok(output) => output,
        Err(e) => {
            eprintln!("OpenBurseg audio: {e}");
            return;
        }
    };
    host::run(assets, simulation, audio, direct).await;
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn native_launch_selects_title_or_valid_direct_mission() {
        assert_eq!(
            mission_args(std::iter::empty()).unwrap(),
            (OsString::from("assets"), House::Atreides, 1, false)
        );
        assert_eq!(
            mission_args(["custom assets"].into_iter().map(OsString::from)).unwrap(),
            (OsString::from("custom assets"), House::Atreides, 1, false)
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
            assert_eq!(parsed, (OsString::from("assets"), house, 9, true));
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
}
