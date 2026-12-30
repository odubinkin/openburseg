//! Headless native asset/film smoke entrypoint; no console or graphics device.
use openburseg::{
    assets::GameAssets,
    audio::Bank,
    mission::{House, MissionDefinition, Setup},
    tutorial::{Player, Wait},
    world::{scheduler::Progress, World},
};
use std::io::Write;

/// Interpret one simulation result for the headless command.
///
/// - `progress` The result of the latest simulation observation.
/// - `completed` The number of actor ticks already completed.
///
/// Returns a stop message, no message when work can continue, or a simulation error.
fn simulation_progress_message(
    progress: Progress,
    completed: u64,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    match progress {
        Progress::Blocked { at, report } => Err(format!(
            "tick {} after {} completed ticks: {at:?}",
            report.tick, completed
        )
        .into()),
        Progress::Ended(result) => Ok(Some(format!("Mission ended: {result:?}"))),
        Progress::RestartRequested => Ok(Some("Mission requested a restart".into())),
        Progress::Completed(_) | Progress::Waiting => Ok(None),
    }
}

/// Obtain the run for the main.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().and_then(|arg| arg.to_str()) == Some("simulate") {
        use openburseg::{
            presentation::{live::Camera, palette::MissionEntry},
            world::{scheduler::MissionSimulation, scripts::GameRandom},
        };
        if args.len() != 5 {
            return Err(
                "usage: openburseg-check simulate <ASSET-DIRECTORY> <a|h|o> <MISSION> <TICKS>"
                    .into(),
            );
        }
        let assets = GameAssets::load(&args[1])?;
        let house = match args[2].to_str() {
            Some("a") => House::Atreides,
            Some("h") => House::Harkonnen,
            Some("o") => House::Ordos,
            _ => return Err("expected a, h or o".into()),
        };
        let stage = args[3].to_str().ok_or("invalid mission")?.parse::<u8>()?;
        let ticks = args[4].to_str().ok_or("invalid ticks")?.parse::<u64>()?;
        let mut sim =
            MissionSimulation::load_scenario(&assets, house, stage, GameRandom::cold_start())?;
        let mut entry = MissionEntry::new(assets.battlefield.atlas.palette, true);
        while !entry.observe(&assets, &mut sim)? {}
        let camera = Camera::new(sim.world());
        for tick in 1..=ticks {
            sim.sound_tick(&assets, 1);
            let progress = sim.advance(&assets, tick, camera.viewport());
            if let Some(message) = simulation_progress_message(progress, sim.tick())? {
                println!("{message}");
                break;
            }
        }
        println!(
            "Completed {} ticks; credits {}",
            sim.tick(),
            sim.credit().displayed
        );
        return Ok(());
    }
    if args.first().and_then(|arg| arg.to_str()) == Some("pcm-wav") {
        if args.len() != 6 {
            return Err("usage: openburseg-check pcm-wav <ASSET-DIRECTORY> <title|game> <SAMPLE-ID> <RATE-HZ> <NEW-WAV-FILE>".into());
        }
        let assets = GameAssets::load(&args[1])?;
        let bank = match args[2].to_str() {
            Some("title") => Bank::Title,
            Some("game") => Bank::Game,
            _ => return Err("unknown audio bank".into()),
        };
        let id = args[3].to_str().ok_or("invalid sample ID")?.parse::<u8>()?;
        let rate = args[4]
            .to_str()
            .ok_or("invalid sample rate")?
            .parse::<u32>()?;
        let sample = assets.audio.bank(bank).sample(id).ok_or("absent sample")?;
        let wav = sample.wav(rate)?;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&args[5])?
            .write_all(&wav)?;
        println!(
            "Wrote {} PCM bytes at caller-selected {} Hz (source timer divisor {}).",
            sample.data().len(),
            rate,
            sample.timer_divisor()
        );
        return Ok(());
    }
    if args.first().and_then(|arg| arg.to_str()) == Some("map-preview") {
        if args.len() != 4 {
            return Err(
                "usage: openburseg-check map-preview <ASSET-DIRECTORY> <MAP-ID> <NEW-PPM-FILE>"
                    .into(),
            );
        }
        let assets = GameAssets::load(&args[1])?;
        let id = args[2].to_str().ok_or("invalid map ID")?.parse::<usize>()?;
        let preview = assets.battlefield.map_ppm(id).ok_or("absent map or tile")?;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&args[3])?
            .write_all(&preview)?;
        println!("Wrote ground-only template preview for map {id}.");
        return Ok(());
    }
    if args.len() != 2 {
        return Err("usage: openburseg-check verify-assets|tutorial <ASSET-DIRECTORY> or verify-bundle <PACK-FILE>".into());
    }
    let assets = if args[0].to_str() == Some("verify-bundle") {
        use openburseg::assets::bundle;
        use std::io::Read;
        let mut bytes = Vec::new();
        std::fs::File::open(&args[1])?
            .take(bundle::MAX_BUNDLE_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        GameAssets::load_from(&bundle::index(&bytes)?)?
    } else {
        GameAssets::load(&args[1])?
    };
    match args[0].to_str() {
        Some("verify-assets" | "verify-bundle") => {
            let mut spawns = [0usize; 4];
            let mut roster = [0usize; 4];
            for house in [House::Atreides, House::Harkonnen, House::Ordos] {
                for stage in 1..=9 {
                    let mission = MissionDefinition::from_assets(&assets, house, stage)?;
                    let world = World::from_assets(&assets, house, stage)?;
                    roster[0] += world.units().len();
                    roster[1] += world.buildings().len();
                    roster[2] += world.teams().len();
                    roster[3] += world.reinforcements().len();
                    for item in mission.setup {
                        match item {
                            Setup::Unit(_) => spawns[0] += 1,
                            Setup::Structure(_) => spawns[1] += 1,
                            Setup::Team(_) => spawns[2] += 1,
                            Setup::Reinforcement(_) => spawns[3] += 1,
                            _ => {}
                        }
                    }
                }
            }
            println!("Decoded 27 typed missions: {} unit, {} structure, {} team and {} reinforcement definitions.", spawns[0], spawns[1], spawns[2], spawns[3]);
            println!("Initialized {} field entities (including reserves), {} buildings, {} teams and {} pending reinforcements.", roster[0], roster[1], roster[2], roster[3]);
            let records: usize = assets.scenarios.values().map(|s| s.records.len()).sum();
            let frames: usize = assets
                .tutorial
                .sets()
                .values()
                .flat_map(|s| s.streams.iter().flatten())
                .map(|s| s.frames.len())
                .sum();
            println!("Validated {} scenarios ({} records), {} EMC files, {} INI configs, {} tutorial scenes and {} frame deltas.",
                assets.scenarios.len(),records,assets.scripts.len(),assets.configs.len(),assets.tutorial.scenes().len(),frames);
            println!("Validated {} field types, {} building types, {} distinct card pictures and {} icon resources.", assets.catalog.fields.len(), assets.catalog.buildings.len(), assets.production.card_count(), assets.production.icon_count());
            let b = &assets.battlefield;
            println!("Validated {} map templates, {} metatiles, {} terrain tiles, {} common chunks, {} sprite slots, {} tank frames and {} animation clips.",
                b.maps.len(), b.metatiles.len(), b.atlas.terrain.count(), b.atlas.common.len(),
                b.sprites.slots.len(), b.sprites.tanks.len(), b.animations.tile_clips.len()+b.animations.sprite_clips.len());
            println!("Validated {} screen selectors, {} tile banks, {} map banks and {} fixed palettes, plus boot/title/menu/credits data.",
                assets.screens.screens.len(), assets.screens.tiles.len(), assets.screens.maps.len(), assets.screens.palettes.len());
            let banks = [&assets.audio.title, &assets.audio.game];
            println!("Validated {} PCM samples, {} sequence slots, {} tracks, {} instruments and {} pitch envelopes in two audio banks.",
                banks.iter().map(|b| b.samples.iter().flatten().count()).sum::<usize>(),
                banks.iter().map(|b| b.sequences.len()).sum::<usize>(),
                banks.iter().flat_map(|b| &b.sequences).map(|s| s.tracks.len()).sum::<usize>(),
                banks.iter().map(|b| b.instruments.len()).sum::<usize>(),
                banks.iter().map(|b| b.envelopes.len()).sum::<usize>());
        }
        Some("tutorial") => {
            let mut player = Player::new(&assets.tutorial, true, [0; 64])?;
            for _ in 0..100000 {
                if player.step(Some(0))? == Wait::Complete {
                    println!(
                        "Tutorial complete: {} commands, {} frames, {} ticks.",
                        player.command_count(),
                        player.frame_count(),
                        player.ticks()
                    );
                    return Ok(());
                }
            }
            return Err("tutorial did not terminate within smoke-test budget".into());
        }
        _ => return Err("unknown native command".into()),
    }
    Ok(())
}
/// Run the program entry point.
fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_progress_produces_the_simulation_stop_message() {
        assert_eq!(
            simulation_progress_message(Progress::Waiting, 3).unwrap(),
            None
        );
        assert_eq!(
            simulation_progress_message(Progress::RestartRequested, 3)
                .unwrap()
                .as_deref(),
            Some("Mission requested a restart")
        );
    }
}
