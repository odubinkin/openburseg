//! Command-line entry point for extracting a local cartridge to an asset directory.

use std::env;
use std::path::Path;
use std::process::ExitCode;

/// Usage used by main.
const USAGE: &str = "Usage: openburseg-extractor <ROM> [ASSET-DIRECTORY]\n\
                     The asset directory defaults to assets and must be empty or new.";

/// Obtain the run for the main.
///
/// Returns success after the operation completes, or the error that interrupted it.
fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let rom = args.next().ok_or(USAGE)?;
    if rom == "--help" || rom == "-h" {
        println!("{USAGE}");
        return Ok(());
    }
    let output = args.next().unwrap_or_else(|| "assets".into());
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let output = Path::new(&output);
    let report = openburseg_extractor::extract(rom, output)?;
    println!(
        "Extracted {} game resources ({} bytes) into {}",
        report.assets,
        report.bytes,
        output.display()
    );
    Ok(())
}

/// Run the program entry point.
///
/// Returns the main.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
